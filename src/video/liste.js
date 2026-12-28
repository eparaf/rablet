// Bir playlist'in (ya da tek videonun) başlık ve sürelerini okur. youtube.com kaynağında çalışır,
// playlist sayfasının kendi verisini kullanır; API anahtarı ya da hesap gerekmez.
async function rabletListe(id, tek) {
  const say = s => (s || "").split(":").reduce((a, b) => a * 60 + (+b || 0), 0);
  const gez = (o, f) => {
    if (!o || typeof o !== "object") return;
    if (f(o)) return;
    for (const k in o) gez(o[k], f);
  };
  if (tek) {
    const r = await fetch("/oembed?format=json&url=" + encodeURIComponent("https://www.youtube.com/watch?v=" + id));
    if (r.status === 404 || r.status === 400) throw "Video bulunamadı.";
    // 401/403: sahibi gömmeyi kapatmış; video sayfasında yine oynar.
    const j = r.ok ? await r.json() : {};
    return { id: "", title: "", channel: j.author_name || "", videos: [{ id, title: j.title || "Video " + id, secs: 0 }] };
  }
  const r = await fetch("/playlist?hl=tr&list=" + encodeURIComponent(id), { credentials: "include" });
  const h = await r.text();
  const bas = h.indexOf("var ytInitialData = ");
  if (bas < 0) throw "YouTube listeyi vermedi. Biraz sonra yeniden dene.";
  const d = JSON.parse(h.slice(bas + 20, h.indexOf(";</script>", bas)));
  const videos = [], var_ = new Set();
  let devam = null;
  const topla = o => {
    devam = null;
    gez(o, x => {
      const l = x.lockupViewModel, e = x.playlistVideoRenderer;
      if (l) {
        if (l.contentType && !/VIDEO|EPISODE/.test(l.contentType)) return true;
        let secs = 0;
        gez(l.contentImage, y => { if (y.thumbnailBadgeViewModel) { const t = y.thumbnailBadgeViewModel.text; if (/^[\d:]+$/.test(t)) secs = say(t); return true; } });
        const title = l.metadata?.lockupMetadataViewModel?.title?.content || "";
        if (l.contentId && !var_.has(l.contentId)) { var_.add(l.contentId); videos.push({ id: l.contentId, title, secs }); }
        return true;
      }
      if (e) {
        if (e.videoId && e.isPlayable !== false && !var_.has(e.videoId)) { var_.add(e.videoId); videos.push({ id: e.videoId, title: (e.title?.runs || []).map(t => t.text).join(""), secs: +e.lengthSeconds || 0 }); }
        return true;
      }
      if (x.continuationCommand?.token) { devam = devam || x.continuationCommand.token; return true; }
    });
  };
  // Yalnızca listenin kendi bölümü; sayfanın altındaki öneriler listeye karışmasın.
  let bolum = null;
  gez(d.contents, x => { bolum = bolum || x.playlistVideoListRenderer || (x.itemSectionRenderer?.contents?.some(c => c.lockupViewModel) ? x.itemSectionRenderer : null); return !!bolum; });
  topla(bolum);
  const ayar = a => (h.match(new RegExp('"' + a + '":"([^"]+)"')) || [])[1];
  const client = { clientName: "WEB", clientVersion: ayar("INNERTUBE_CLIENT_VERSION"), hl: "tr", gl: "TR" };
  for (let n = 0; devam && videos.length && n < 50; n++) {
    const once = videos.length;
    const c = await fetch("/youtubei/v1/browse?prettyPrint=false", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ context: { client }, continuation: devam }) });
    if (!c.ok) throw "Liste yarıda kesildi (" + c.status + "). Yeniden dene.";
    topla(((await c.json()).onResponseReceivedActions || []).map(a => a.appendContinuationItemsAction?.continuationItems));
    if (videos.length === once) break;
  }
  if (!videos.length) throw "Liste boş, gizli ya da bulunamadı.";
  let channel = "";
  gez(d.header, x => { const t = x.avatarStackViewModel?.text?.content; if (t && !channel) channel = t.replace(/^.*? tarafından$/, s => s.slice(0, -11)).replace(/^by /, ""); });
  return { id, title: d.metadata?.playlistMetadataRenderer?.title || "Playlist", channel, videos };
}
