//! Yerel ağda PDF eşitleme: seçilen belgeler ve notları bu bilgisayardan öbür Rablet'lere yazılır.
//! Sunucu yoktur. Alıcı UDP ile bulunur, aktarım TCP ile yapılır; ikisi de aynı kapıyı kullanır.
//! İlk aktarımda alıcı ekranındaki kodu onaylar; sonrakilerde gönderen ortak sırla tanınır.
use crate::app::Msg;
use crate::store::{self, hash_hex, Notes, Trust};
use eframe::egui::Context;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PORT: u16 = 47831;
const ASK: &[u8] = b"rablet-esitle-1?";
const FRAME_MAX: u64 = 8 << 20;
const BLOB_MAX: u64 = 1 << 30;
const WAIT: Duration = Duration::from_secs(30);
/// Alıcının onay vermesi için tanınan süre
const APPROVE: Duration = Duration::from_secs(120);

type Res<T> = Result<T, String>;

pub fn my_name() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Bilgisayar".into())
}

/// Tahmin edilemez 32 bayt, onaltılık
pub fn random_hex() -> String {
    use windows_sys::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
    let mut b = [0u8; 32];
    let r = unsafe { BCryptGenRandom(std::ptr::null_mut(), b.as_mut_ptr(), b.len() as u32, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    assert_eq!(r, 0, "rastgele sayı üretilemedi");
    b.iter().map(|b| format!("{b:02x}")).collect()
}

/// Testler dışarıya açılmaz; Windows güvenlik duvarı da sormaz.
fn local_only() -> bool {
    std::env::var_os("RABLET_HIDDEN").is_some()
}

// ------------------------------------------------------------ iletiler

#[derive(Clone, Serialize, Deserialize)]
pub struct Peer {
    pub id: String,
    pub name: String,
    #[serde(skip)]
    pub addr: Option<SocketAddr>,
}

#[derive(Serialize, Deserialize)]
struct Hello {
    nonce: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    pub key: String,
    pub title: String,
    pub page: usize,
    pub pages: usize,
    /// PDF'in boyu; defterlerde yok
    pub pdf: Option<u64>,
    /// Not dosyasının özeti
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Offer {
    id: String,
    name: String,
    items: Vec<Item>,
}

#[derive(Serialize, Deserialize)]
enum Answer {
    /// Tanımıyorum: sırrı yolla, kullanıcıya sorayım
    Pair,
    /// Her belge için: PDF gerekli mi, not gerekli mi
    Go(Vec<(bool, bool)>),
    No(String),
}

fn io(e: std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        TimedOut | WouldBlock => "Karşı bilgisayar yanıt vermedi.".into(),
        ConnectionRefused => "Karşı bilgisayar bağlantıyı kabul etmedi.".into(),
        _ => format!("Bağlantı koptu: {e}"),
    }
}

fn put_blob(s: &mut impl Write, b: &[u8]) -> Res<()> {
    s.write_all(&(b.len() as u64).to_le_bytes()).and_then(|_| s.write_all(b)).map_err(io)
}

fn get_blob(s: &mut impl Read, max: u64) -> Res<Vec<u8>> {
    let mut n = [0; 8];
    s.read_exact(&mut n).map_err(io)?;
    let n = u64::from_le_bytes(n);
    if n > max {
        return Err("Beklenmeyen veri geldi.".into());
    }
    let mut b = vec![];
    s.take(n).read_to_end(&mut b).map_err(io)?;
    if b.len() as u64 != n { Err("Bağlantı yarıda kesildi.".into()) } else { Ok(b) }
}

fn put<T: Serialize>(s: &mut impl Write, v: &T) -> Res<()> {
    put_blob(s, &serde_json::to_vec(v).map_err(|e| e.to_string())?)
}

fn get<T: DeserializeOwned>(s: &mut impl Read) -> Res<T> {
    serde_json::from_slice(&get_blob(s, FRAME_MAX)?).map_err(|_| "Rablet sürümleri uyuşmuyor. İki bilgisayarda da aynı sürümü kullan.".into())
}

/// Sırrı bilen göndereni ve teklifin yolda değişmediğini kanıtlar.
fn proof(secret: &str, nonce: &str, offer: &[u8]) -> String {
    hash_hex(format!("{secret}|{nonce}|{}", hash_hex(offer)).as_bytes())
}

/// İki ekranda da görünen altı haneli kod
fn code(secret: &str, nonce: &str) -> String {
    let h = hash_hex(format!("kod|{secret}|{nonce}").as_bytes());
    let n = u32::from_str_radix(&h[..8], 16).unwrap_or(0) % 1_000_000;
    format!("{:03} {:03}", n / 1000, n % 1000)
}

/// Anahtar dosya adı olur: başka klasöre yazdıracak hiçbir şey geçmesin.
fn key_ok(i: &Item) -> bool {
    match i.key.strip_prefix("defter-") {
        Some(n) => i.pdf.is_none() && i.notes.is_some() && !n.is_empty() && n.len() < 24 && n.bytes().all(|b| b.is_ascii_digit()),
        None => i.pdf.is_some_and(|n| n <= BLOB_MAX) && i.key.len() == 32 && i.key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
    }
}

// ------------------------------------------------------------ alıcı

/// Tanınmayan gönderen: kullanıcının yanıtı `reply` ile döner.
pub struct Ask {
    pub from: Trust,
    pub code: String,
    pub count: usize,
    pub at: Instant,
    pub reply: Sender<bool>,
}

impl Ask {
    pub fn expired(&self) -> bool {
        self.at.elapsed() > APPROVE
    }
}

/// Gelen belgeler. PDF'ler diske yazıldı; notları uygulama yazar, çünkü belge açık olabilir.
pub struct Incoming {
    pub from: String,
    pub items: Vec<(Item, Option<Notes>)>,
    /// Yazılan her not için bir sonuç
    pub done: Sender<Res<()>>,
}

/// Bırakılınca dinleme durur.
pub struct Listener(Arc<AtomicBool>);

impl Drop for Listener {
    fn drop(&mut self) {
        self.0.store(true, Relaxed);
    }
}

impl Listener {
    pub fn start(id: String, trust: Vec<Trust>, tx: Sender<Msg>, ctx: Context) -> Res<Self> {
        let ip = if local_only() { Ipv4Addr::LOCALHOST } else { Ipv4Addr::UNSPECIFIED };
        let err = |e| format!("PDF alma açılamadı: {e}");
        let tcp = TcpListener::bind((ip, PORT)).map_err(err)?;
        let udp = UdpSocket::bind((ip, PORT)).map_err(err)?;
        tcp.set_nonblocking(true).map_err(err)?;
        udp.set_read_timeout(Some(Duration::from_millis(500))).map_err(err)?;
        let stop = Arc::new(AtomicBool::new(false));
        let me = serde_json::to_vec(&Peer { id, name: my_name(), addr: None }).unwrap();
        let s = stop.clone();
        std::thread::spawn(move || {
            let mut b = [0; 64];
            while !s.load(Relaxed) {
                match udp.recv_from(&mut b) {
                    Ok((n, from)) if &b[..n] == ASK => {
                        let _ = udp.send_to(&me, from);
                    }
                    Ok(_) => {}
                    Err(e) if matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock) => {}
                    Err(_) => std::thread::sleep(Duration::from_millis(100)),
                }
            }
        });
        let s = stop.clone();
        std::thread::spawn(move || {
            let mut trust = trust;
            let send = |m| {
                let _ = tx.send(m);
                ctx.request_repaint();
            };
            while !s.load(Relaxed) {
                match tcp.accept() {
                    Ok((c, _)) => {
                        if let Err(e) = receive(c, &mut trust, &send) {
                            send(Msg::Error(format!("PDF alınamadı: {e}")));
                        }
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(150)),
                }
            }
        });
        Ok(Self(stop))
    }
}

fn receive(mut s: TcpStream, trust: &mut Vec<Trust>, send: &dyn Fn(Msg)) -> Res<()> {
    s.set_nonblocking(false).map_err(io)?;
    s.set_read_timeout(Some(WAIT)).map_err(io)?;
    s.set_write_timeout(Some(WAIT)).map_err(io)?;
    let nonce = random_hex();
    put(&mut s, &Hello { nonce: nonce.clone() })?;
    let (raw, sign) = match get_blob(&mut s, FRAME_MAX).and_then(|b| Ok((b, get::<String>(&mut s)?))) {
        Ok(v) => v,
        // Rablet olmayan bir bağlantı; kullanıcıyı ilgilendirmez.
        Err(_) => return Ok(()),
    };
    let Ok(mut offer) = serde_json::from_slice::<Offer>(&raw) else { return Ok(()) };
    if offer.items.is_empty() || !offer.items.iter().all(key_ok) {
        return put(&mut s, &Answer::No("Gönderilen liste geçersiz.".into()));
    }
    offer.name = offer.name.chars().filter(|c| !c.is_control()).take(40).collect();
    for i in &mut offer.items {
        i.title = i.title.chars().filter(|c| !c.is_control()).take(200).collect();
    }
    if !trust.iter().any(|t| t.id == offer.id && proof(&t.secret, &nonce, &raw) == sign) {
        put(&mut s, &Answer::Pair)?;
        let secret: String = get(&mut s)?;
        if secret.len() != 64 || proof(&secret, &nonce, &raw) != sign {
            return put(&mut s, &Answer::No("Kimlik doğrulanamadı.".into()));
        }
        let from = Trust { id: offer.id.clone(), name: offer.name.clone(), secret };
        let (reply, answer) = channel();
        send(Msg::SyncAsk(Ask { code: code(&from.secret, &nonce), from: from.clone(), count: offer.items.len(), at: Instant::now(), reply }));
        if !answer.recv_timeout(APPROVE).unwrap_or(false) {
            return put(&mut s, &Answer::No("Karşı bilgisayarda kabul edilmedi.".into()));
        }
        trust.retain(|t| t.id != from.id);
        trust.push(from);
    }
    let need: Vec<(bool, bool)> = offer
        .items
        .iter()
        .map(|i| {
            let pdf = i.pdf.is_some_and(|n| !std::fs::metadata(store::pdf_path(&i.key)).is_ok_and(|m| m.len() == n));
            let same = |h: &String| std::fs::read(store::notes_path(&i.key)).is_ok_and(|b| hash_hex(&b) == *h);
            (pdf, i.notes.as_ref().is_some_and(|h| !same(h)))
        })
        .collect();
    put(&mut s, &Answer::Go(need.clone()))?;
    let r = take(&mut s, offer, &need, send);
    put(&mut s, &r)?;
    r.map(|_| ())
}

fn take(s: &mut TcpStream, offer: Offer, need: &[(bool, bool)], send: &dyn Fn(Msg)) -> Res<usize> {
    let mut items = vec![];
    let n = offer.items.len();
    for (i, (pdf, notes)) in offer.items.into_iter().zip(need) {
        if *pdf {
            let b = get_blob(s, BLOB_MAX)?;
            if hash_hex(&b)[..32] != i.key {
                return Err(format!("“{}” bozuk geldi.", i.title));
            }
            store::keep_copy(&i.key, &b)?;
        }
        let mut got = None;
        if *notes {
            let b = get_blob(s, BLOB_MAX)?;
            if Some(hash_hex(&b)) != i.notes {
                return Err(format!("“{}” notları bozuk geldi.", i.title));
            }
            got = Some(serde_json::from_slice::<Notes>(&b).map_err(|_| format!("“{}” notları okunamadı.", i.title))?);
        }
        items.push((i, got));
    }
    let writes = items.iter().filter(|i| i.1.is_some()).count();
    let (done, result) = channel();
    send(Msg::SyncIn(Incoming { from: offer.name, items, done }));
    for _ in 0..writes {
        result.recv_timeout(Duration::from_secs(20)).map_err(|_| "Notlar yazılamadı.".to_string())??;
    }
    Ok(n)
}

// ------------------------------------------------------------ gönderen

/// Gönderilecek belge; notlar açık belgeden ya da dosyadan alınmış son hâldir.
#[derive(Clone)]
pub struct Parcel {
    pub item: Item,
    pub notes: Option<Arc<Vec<u8>>>,
}

#[derive(Clone)]
pub enum Stage {
    Connecting,
    /// Karşı tarafta onay bekliyor
    Code(String),
    Sending(f32),
    Done(usize),
    Failed(String),
}

pub struct Job {
    pub peer: String,
    pub stage: Arc<Mutex<Stage>>,
}

impl Job {
    pub fn now(&self) -> Stage {
        self.stage.lock().unwrap().clone()
    }
    pub fn busy(&self) -> bool {
        !matches!(self.now(), Stage::Done(_) | Stage::Failed(_))
    }
}

pub fn send(peer: &Peer, id: String, secret: String, parcels: Arc<Vec<Parcel>>, ctx: Context) -> Job {
    let stage = Arc::new(Mutex::new(Stage::Connecting));
    let (st, addr) = (stage.clone(), peer.addr);
    std::thread::spawn(move || {
        let set = |s| {
            *st.lock().unwrap() = s;
            ctx.request_repaint();
        };
        let r = addr.ok_or("Bilgisayar bulunamadı.".into()).and_then(|a| TcpStream::connect_timeout(&a, Duration::from_secs(5)).map_err(io)).and_then(|s| deliver(s, id, &secret, &parcels, &set));
        set(match r {
            Ok(n) => Stage::Done(n),
            Err(e) => Stage::Failed(e),
        });
    });
    Job { peer: peer.name.clone(), stage }
}

fn deliver(mut s: TcpStream, id: String, secret: &str, parcels: &[Parcel], set: &dyn Fn(Stage)) -> Res<usize> {
    s.set_read_timeout(Some(WAIT)).map_err(io)?;
    s.set_write_timeout(Some(WAIT)).map_err(io)?;
    let hello: Hello = get(&mut s)?;
    let offer = serde_json::to_vec(&Offer { id, name: my_name(), items: parcels.iter().map(|p| p.item.clone()).collect() }).unwrap();
    put_blob(&mut s, &offer)?;
    put(&mut s, &proof(secret, &hello.nonce, &offer))?;
    let mut a: Answer = get(&mut s)?;
    if let Answer::Pair = a {
        set(Stage::Code(code(secret, &hello.nonce)));
        put(&mut s, &secret)?;
        s.set_read_timeout(Some(APPROVE + Duration::from_secs(10))).map_err(io)?;
        a = get(&mut s)?;
        s.set_read_timeout(Some(WAIT)).map_err(io)?;
    }
    let need = match a {
        Answer::Go(n) if n.len() == parcels.len() => n,
        Answer::No(e) => return Err(e),
        _ => return Err("Beklenmeyen yanıt geldi.".into()),
    };
    let n = need.iter().map(|n| n.0 as usize + n.1 as usize).sum::<usize>().max(1) as f32;
    let mut sent = 0.0;
    set(Stage::Sending(0.0));
    for (p, (pdf, notes)) in parcels.iter().zip(need) {
        if pdf {
            let b = std::fs::read(store::pdf_path(&p.item.key)).map_err(|e| format!("“{}” okunamadı: {e}", p.item.title))?;
            put_blob(&mut s, &b)?;
            sent += 1.0;
            set(Stage::Sending(sent / n));
        }
        if let (true, Some(b)) = (notes, &p.notes) {
            put_blob(&mut s, b)?;
            sent += 1.0;
            set(Stage::Sending(sent / n));
        }
    }
    // Alıcı büyük dosyaları diske yazarken bekletebilir.
    s.set_read_timeout(Some(APPROVE)).map_err(io)?;
    get::<Res<usize>>(&mut s)?
}

// ------------------------------------------------------------ arama

/// Ağdaki Rablet'leri arar; bırakılınca durur.
pub struct Finder {
    stop: Arc<AtomicBool>,
    found: Arc<Mutex<Vec<(Peer, Instant)>>>,
}

impl Drop for Finder {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

impl Finder {
    pub fn start(me: String, ctx: Context) -> Self {
        let f = Self { stop: Default::default(), found: Default::default() };
        let (stop, found) = (f.stop.clone(), f.found.clone());
        std::thread::spawn(move || {
            while !stop.load(Relaxed) {
                let socks = sockets();
                let end = Instant::now() + Duration::from_secs(2);
                while Instant::now() < end && !stop.load(Relaxed) {
                    let mut b = [0; 1024];
                    for s in &socks {
                        while let Ok((n, from)) = s.recv_from(&mut b) {
                            let Ok(mut p) = serde_json::from_slice::<Peer>(&b[..n]) else { continue };
                            if p.id == me || p.id.len() > 80 {
                                continue;
                            }
                            p.name = p.name.chars().filter(|c| !c.is_control()).take(40).collect();
                            p.addr = Some(SocketAddr::new(from.ip(), PORT));
                            let mut v = found.lock().unwrap();
                            match v.iter_mut().find(|x| x.0.id == p.id) {
                                Some(x) => *x = (p, Instant::now()),
                                None => v.push((p, Instant::now())),
                            }
                            ctx.request_repaint();
                        }
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        });
        f
    }

    pub fn peers(&self) -> Vec<Peer> {
        self.found.lock().unwrap().iter().filter(|p| p.1.elapsed().as_secs() < 8).map(|p| p.0.clone()).collect()
    }
}

/// Her ağ kartından ayrı sorulur: yayın yoksa yalnız varsayılan karttan çıkar, sanal kart varsa kaybolur.
fn sockets() -> Vec<UdpSocket> {
    let (ips, to): (HashSet<Ipv4Addr>, _) = if local_only() {
        ([Ipv4Addr::LOCALHOST].into(), Ipv4Addr::LOCALHOST)
    } else {
        let all = (my_name().as_str(), 0).to_socket_addrs().map(|v| v.collect::<Vec<_>>()).unwrap_or_default();
        let mut v: HashSet<_> = all.into_iter().filter_map(|a| if let IpAddr::V4(i) = a.ip() { Some(i) } else { None }).collect();
        v.insert(Ipv4Addr::UNSPECIFIED);
        (v, Ipv4Addr::BROADCAST)
    };
    ips.into_iter()
        .filter_map(|ip| {
            let s = UdpSocket::bind((ip, 0)).ok()?;
            s.set_broadcast(true).ok()?;
            s.set_nonblocking(true).ok()?;
            s.send_to(ASK, (to, PORT)).ok()?;
            Some(s)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str, pdf: Option<u64>) -> Item {
        Item { key: key.into(), title: "t".into(), page: 0, pages: 1, pdf, notes: Some("x".into()) }
    }

    #[test]
    fn only_library_keys_pass() {
        assert!(key_ok(&item(&"a1".repeat(16), Some(5))));
        assert!(key_ok(&item("defter-1735000000000", None)));
        for k in ["..\\..\\x", "defter-", "defter-1/../../a", "C:\\a", &"A1".repeat(16), &"a1".repeat(15)] {
            assert!(!key_ok(&item(k, Some(5))) && !key_ok(&item(k, None)), "{k}");
        }
        assert!(!key_ok(&item(&"a1".repeat(16), Some(u64::MAX))));
    }

    /// Gönderen ile alıcıyı gerçek bağlantı üstünden konuşturur; alıcı `accept` yanıtını verir.
    fn run(trust: &mut Vec<Trust>, secret: &str, accept: bool) -> (Res<usize>, usize, usize) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap();
        let body = br#"{"version":1,"title":"Defter","path":null,"margin":0.0,"last_page":0,"pages":[]}"#.to_vec();
        let mut i = item("defter-990000000000000001", None);
        i.notes = Some(hash_hex(&body));
        let p = vec![Parcel { item: i, notes: Some(Arc::new(body)) }];
        let secret = secret.to_string();
        let shown = Arc::new(Mutex::new(String::new()));
        let sh = shown.clone();
        let t = std::thread::spawn(move || {
            deliver(TcpStream::connect(at).unwrap(), "gonderen".into(), &secret, &p, &|s| {
                if let Stage::Code(c) = s {
                    *sh.lock().unwrap() = c;
                }
            })
        });
        let (asked, got) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
        let r = receive(l.accept().unwrap().0, trust, &|m| match m {
            Msg::SyncAsk(a) => {
                asked.set(asked.get() + 1);
                std::thread::sleep(Duration::from_millis(100));
                assert_eq!(*shown.lock().unwrap(), a.code);
                a.reply.send(accept).unwrap();
            }
            Msg::SyncIn(i) => {
                got.set(got.get() + i.items.len());
                i.done.send(Ok(())).unwrap();
            }
            _ => panic!(),
        });
        r.unwrap();
        (t.join().unwrap(), asked.get(), got.get())
    }

    #[test]
    fn pairs_once_and_refuses_strangers() {
        let mut t = vec![];
        let (a, b) = (random_hex(), random_hex());
        let (r, asked, got) = run(&mut t, &a, false);
        assert!(r.is_err() && (asked, got) == (1, 0) && t.is_empty());
        assert_eq!(run(&mut t, &a, true), (Ok(1), 1, 1));
        // Artık sormadan alır; aynı kimlikle ama başka sırla gelen yine sorulur.
        assert_eq!(run(&mut t, &a, true), (Ok(1), 0, 1));
        assert_eq!(run(&mut t, &b, false).1, 1);
    }
}
