//! PDFium için ince FFI katmanı. Tüm çağrılar tek bir iş parçacığından yapılır (bkz. worker.rs).
#![allow(non_snake_case)]
use crate::ink;
use crate::model::{Kind, Page, Paper, Source};
use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void, CString};
use std::path::Path;
use std::sync::Arc;

type H = *mut c_void;

macro_rules! api {
    ($( fn $n:ident($($a:ty),*) $(-> $r:ty)?; )*) => {
        pub struct Api { $( $n: unsafe extern "system" fn($($a),*) $(-> $r)?, )* _lib: libloading::Library }
        impl Api {
            fn load_dll(path: &Path) -> Result<Self, String> {
                unsafe {
                    let lib = libloading::Library::new(path).map_err(|e| format!("pdfium yüklenemedi: {e}"))?;
                    Ok(Self {
                        $( $n: *lib.get::<unsafe extern "system" fn($($a),*) $(-> $r)?>(concat!(stringify!($n), "\0").as_bytes())
                            .map_err(|e| format!("pdfium: {e}"))?, )*
                        _lib: lib,
                    })
                }
            }
        }
    };
}

#[repr(C)]
#[derive(Default)]
struct SizeF {
    w: f32,
    h: f32,
}

#[repr(C)]
struct FileWrite {
    version: c_int,
    write: unsafe extern "C" fn(*mut FileWrite, *const c_void, c_ulong) -> c_int,
    out: Vec<u8>,
}

/// Bellekteki dosyayı PDFium'a okutur.
#[repr(C)]
struct FileAccess {
    len: c_ulong,
    get: unsafe extern "C" fn(*mut c_void, c_ulong, *mut u8, c_ulong) -> c_int,
    param: *mut c_void,
}

unsafe extern "C" fn read_block(param: *mut c_void, pos: c_ulong, out: *mut u8, n: c_ulong) -> c_int {
    let v = &*(param as *const Vec<u8>);
    match v.get(pos as usize..pos as usize + n as usize) {
        Some(b) => {
            std::ptr::copy_nonoverlapping(b.as_ptr(), out, b.len());
            1
        }
        None => 0,
    }
}

unsafe extern "C" fn write_block(this: *mut FileWrite, data: *const c_void, n: c_ulong) -> c_int {
    (*this).out.extend_from_slice(std::slice::from_raw_parts(data as *const u8, n as usize));
    1
}

api! {
    fn FPDF_InitLibrary();
    fn FPDF_GetLastError() -> c_ulong;
    fn FPDF_LoadMemDocument64(*const c_void, usize, *const c_char) -> H;
    fn FPDF_CreateNewDocument() -> H;
    fn FPDF_CloseDocument(H);
    fn FPDF_GetPageCount(H) -> c_int;
    fn FPDF_GetPageSizeByIndexF(H, c_int, *mut SizeF) -> c_int;
    fn FPDF_LoadPage(H, c_int) -> H;
    fn FPDF_ClosePage(H);
    fn FPDF_RenderPageBitmap(H, H, c_int, c_int, c_int, c_int, c_int, c_int);
    fn FPDFBitmap_CreateEx(c_int, c_int, c_int, *mut c_void, c_int) -> H;
    fn FPDFBitmap_FillRect(H, c_int, c_int, c_int, c_int, u32) -> c_int;
    fn FPDFBitmap_Destroy(H);
    fn FPDF_DeviceToPage(H, c_int, c_int, c_int, c_int, c_int, c_int, c_int, *mut f64, *mut f64) -> c_int;
    fn FPDFText_LoadPage(H) -> H;
    fn FPDFText_ClosePage(H);
    fn FPDFText_FindStart(H, *const u16, c_ulong, c_int) -> H;
    fn FPDFText_FindNext(H) -> c_int;
    fn FPDFText_GetSchResultIndex(H) -> c_int;
    fn FPDFText_GetSchCount(H) -> c_int;
    fn FPDFText_FindClose(H);
    fn FPDFText_CountRects(H, c_int, c_int) -> c_int;
    fn FPDFText_GetRect(H, c_int, *mut f64, *mut f64, *mut f64, *mut f64) -> c_int;
    fn FPDFBookmark_GetFirstChild(H, H) -> H;
    fn FPDFBookmark_GetNextSibling(H, H) -> H;
    fn FPDFBookmark_GetTitle(H, *mut c_void, c_ulong) -> c_ulong;
    fn FPDFBookmark_GetDest(H, H) -> H;
    fn FPDFDest_GetDestPageIndex(H, H) -> c_int;
    fn FPDFPage_New(H, c_int, f64, f64) -> H;
    fn FPDFPage_InsertObject(H, H) -> c_int;
    fn FPDFPage_GenerateContent(H) -> c_int;
    fn FPDFPage_SetMediaBox(H, f32, f32, f32, f32);
    fn FPDFPage_SetCropBox(H, f32, f32, f32, f32);
    fn FPDFPageObj_CreateNewPath(f32, f32) -> H;
    fn FPDFPageObj_SetFillColor(H, c_uint, c_uint, c_uint, c_uint) -> c_int;
    fn FPDFPageObj_SetBlendMode(H, *const c_char);
    fn FPDFPageObj_NewImageObj(H) -> H;
    fn FPDFImageObj_LoadJpegFileInline(*mut H, c_int, H, *mut FileAccess) -> c_int;
    fn FPDFImageObj_SetMatrix(H, f64, f64, f64, f64, f64, f64) -> c_int;
    fn FPDFPageObj_Destroy(H);
    fn FPDFPath_MoveTo(H, f32, f32) -> c_int;
    fn FPDFPath_LineTo(H, f32, f32) -> c_int;
    fn FPDFPath_Close(H) -> c_int;
    fn FPDFPath_SetDrawMode(H, c_int, c_int) -> c_int;
    fn FPDF_SaveAsCopy(H, *mut FileWrite, u32) -> c_int;
}

static DLL: &[u8] = include_bytes!("../vendor/pdfium.dll");

/// Tek dosyalık exe için gömülü pdfium.dll'i yerel veri klasörüne açıp yükler.
pub fn init(dir: &Path) -> Result<Api, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("pdfium-{}.dll", &crate::store::hash_hex(DLL)[..12]));
    if std::fs::metadata(&path).map(|m| m.len()).ok() != Some(DLL.len() as u64) {
        let tmp = dir.join(format!("pdfium-{}.tmp", std::process::id()));
        std::fs::write(&tmp, DLL).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    }
    let api = Api::load_dll(&path)?;
    unsafe { (api.FPDF_InitLibrary)() };
    Ok(api)
}

#[derive(Clone, Debug)]
pub struct Outline {
    pub title: String,
    pub page: u32,
    pub depth: usize,
}

pub enum OpenError {
    Password,
    Other(String),
}

pub struct PdfDoc {
    h: H,
    _bytes: Arc<Vec<u8>>,
    pub sizes: Vec<(f32, f32)>,
    /// Son kullanılan sayfalar; pdfium sayfayı her açışta yeniden ayrıştırır.
    open: Vec<(u32, H)>,
}

/// Normalize edilmiş görüntü koordinatından (0..1, sol üst) PDF sayfa uzayına dönüşüm.
#[derive(Clone, Copy)]
struct Affine {
    o: (f64, f64),
    x: (f64, f64),
    y: (f64, f64),
}

impl Affine {
    fn to_page(self, u: f64, v: f64) -> (f32, f32) {
        ((self.o.0 + self.x.0 * u + self.y.0 * v) as f32, (self.o.1 + self.x.1 * u + self.y.1 * v) as f32)
    }
    fn to_norm(self, px: f64, py: f64) -> (f32, f32) {
        let (dx, dy) = (px - self.o.0, py - self.o.1);
        let det = self.x.0 * self.y.1 - self.y.0 * self.x.1;
        if det.abs() < 1e-12 {
            return (0.0, 0.0);
        }
        (((dx * self.y.1 - self.y.0 * dy) / det) as f32, ((self.x.0 * dy - dx * self.x.1) / det) as f32)
    }
}

impl Api {
    fn affine(&self, page: H) -> Affine {
        const N: c_int = 100_000;
        let at = |x, y| {
            let (mut a, mut b) = (0.0, 0.0);
            unsafe { (self.FPDF_DeviceToPage)(page, 0, 0, N, N, 0, x, y, &mut a, &mut b) };
            (a, b)
        };
        let (o, x, y) = (at(0, 0), at(N, 0), at(0, N));
        Affine { o, x: (x.0 - o.0, x.1 - o.1), y: (y.0 - o.0, y.1 - o.1) }
    }

    fn load(&self, bytes: &Arc<Vec<u8>>, password: Option<&str>) -> Result<H, OpenError> {
        let pw = password.and_then(|p| CString::new(p).ok());
        let h = unsafe {
            (self.FPDF_LoadMemDocument64)(
                bytes.as_ptr() as _,
                bytes.len(),
                pw.as_ref().map_or(std::ptr::null(), |p| p.as_ptr()),
            )
        };
        if !h.is_null() {
            return Ok(h);
        }
        Err(match unsafe { (self.FPDF_GetLastError)() } {
            4 => OpenError::Password,
            3 => OpenError::Other("Dosya bozuk ya da PDF değil.".into()),
            5 => OpenError::Other("PDF'in güvenlik türü desteklenmiyor.".into()),
            e => OpenError::Other(format!("PDF açılamadı (kod {e}).")),
        })
    }

    pub fn open(&self, bytes: Arc<Vec<u8>>, password: Option<&str>) -> Result<PdfDoc, OpenError> {
        let h = self.load(&bytes, password)?;
        let n = unsafe { (self.FPDF_GetPageCount)(h) };
        let sizes = (0..n)
            .map(|i| {
                let mut s = SizeF::default();
                unsafe { (self.FPDF_GetPageSizeByIndexF)(h, i, &mut s) };
                if s.w < 1.0 || s.h < 1.0 { (595.0, 842.0) } else { (s.w, s.h) }
            })
            .collect::<Vec<_>>();
        if sizes.is_empty() {
            unsafe { (self.FPDF_CloseDocument)(h) };
            return Err(OpenError::Other("PDF'te sayfa yok.".into()));
        }
        Ok(PdfDoc { h, _bytes: bytes, sizes, open: vec![] })
    }

    pub fn close(&self, d: PdfDoc) {
        unsafe {
            for (_, p) in &d.open {
                (self.FPDF_ClosePage)(*p);
            }
            (self.FPDF_CloseDocument)(d.h);
        }
    }

    fn page(&self, d: &mut PdfDoc, i: u32) -> Option<H> {
        if let Some(k) = d.open.iter().position(|(n, _)| *n == i) {
            let e = d.open.remove(k);
            d.open.push(e);
            return Some(e.1);
        }
        let p = unsafe { (self.FPDF_LoadPage)(d.h, i as c_int) };
        if p.is_null() {
            return None;
        }
        if d.open.len() >= 6 {
            unsafe { (self.FPDF_ClosePage)(d.open.remove(0).1) };
        }
        d.open.push((i, p));
        Some(p)
    }

    /// Sayfanın `full` boyutlu görüntüsünden `reg` (x, y, w, h) bölgesini RGBA olarak çizer.
    pub fn render(&self, d: &mut PdfDoc, page: u32, full: [u32; 2], reg: [u32; 4]) -> Option<Vec<[u8; 4]>> {
        let p = self.page(d, page)?;
        let (w, h) = (reg[2] as c_int, reg[3] as c_int);
        let mut buf = vec![[255u8; 4]; reg[2] as usize * reg[3] as usize];
        unsafe {
            let bmp = (self.FPDFBitmap_CreateEx)(w, h, 4, buf.as_mut_ptr() as _, w * 4);
            if bmp.is_null() {
                return None;
            }
            (self.FPDFBitmap_FillRect)(bmp, 0, 0, w, h, 0xFFFF_FFFF);
            // 0x01: PDF'in kendi notlarını da çiz, 0x10: RGBA bayt sırası
            (self.FPDF_RenderPageBitmap)(
                bmp, p, -(reg[0] as c_int), -(reg[1] as c_int), full[0] as c_int, full[1] as c_int, 0, 0x01 | 0x10,
            );
            (self.FPDFBitmap_Destroy)(bmp);
        }
        for px in &mut buf {
            px[3] = 255;
        }
        Some(buf)
    }

    pub fn outline(&self, d: &PdfDoc) -> Vec<Outline> {
        fn walk(a: &Api, d: H, node: H, depth: usize, out: &mut Vec<Outline>) {
            let mut n = node;
            while !n.is_null() && out.len() < 3000 {
                unsafe {
                    let len = (a.FPDFBookmark_GetTitle)(n, std::ptr::null_mut(), 0) as usize;
                    let mut b = vec![0u16; len / 2 + 1];
                    (a.FPDFBookmark_GetTitle)(n, b.as_mut_ptr() as _, len as c_ulong);
                    let title = String::from_utf16_lossy(&b).trim_matches('\0').trim().to_string();
                    let dest = (a.FPDFBookmark_GetDest)(d, n);
                    let page = if dest.is_null() { -1 } else { (a.FPDFDest_GetDestPageIndex)(d, dest) };
                    if !title.is_empty() {
                        out.push(Outline { title, page: page.max(0) as u32, depth });
                    }
                    if depth < 6 {
                        walk(a, d, (a.FPDFBookmark_GetFirstChild)(d, n), depth + 1, out);
                    }
                    n = (a.FPDFBookmark_GetNextSibling)(d, n);
                }
            }
        }
        let mut out = vec![];
        walk(self, d.h, unsafe { (self.FPDFBookmark_GetFirstChild)(d.h, std::ptr::null_mut()) }, 0, &mut out);
        out
    }

    /// Eşleşmelerin dikdörtgenleri: normalize x0, y0, x1, y1. Bir eşleşme birden çok parça olabilir.
    pub fn search(&self, d: &mut PdfDoc, page: u32, query: &str) -> Vec<Vec<[f32; 4]>> {
        let Some(p) = self.page(d, page) else { return vec![] };
        let q: Vec<u16> = query.encode_utf16().chain([0]).collect();
        let aff = self.affine(p);
        let mut out = vec![];
        unsafe {
            let t = (self.FPDFText_LoadPage)(p);
            if t.is_null() {
                return out;
            }
            let s = (self.FPDFText_FindStart)(t, q.as_ptr(), 0, 0);
            while !s.is_null() && out.len() < 500 && (self.FPDFText_FindNext)(s) != 0 {
                let n = (self.FPDFText_CountRects)(t, (self.FPDFText_GetSchResultIndex)(s), (self.FPDFText_GetSchCount)(s));
                let mut rects = vec![];
                for i in 0..n {
                    let (mut l, mut tp, mut r, mut b) = (0.0, 0.0, 0.0, 0.0);
                    (self.FPDFText_GetRect)(t, i, &mut l, &mut tp, &mut r, &mut b);
                    let (a, c) = (aff.to_norm(l, tp), aff.to_norm(r, b));
                    rects.push([a.0.min(c.0), a.1.min(c.1), a.0.max(c.0), a.1.max(c.1)]);
                }
                out.push(rects);
            }
            if !s.is_null() {
                (self.FPDFText_FindClose)(s);
            }
            (self.FPDFText_ClosePage)(t);
        }
        out
    }

    unsafe fn add_polys(&self, page: H, polys: &[Vec<(f32, f32)>], rgb: [u8; 3], blend: Option<&str>) {
        let mut obj: H = std::ptr::null_mut();
        for poly in polys.iter().filter(|p| p.len() > 2) {
            if obj.is_null() {
                obj = (self.FPDFPageObj_CreateNewPath)(poly[0].0, poly[0].1);
            } else {
                (self.FPDFPath_MoveTo)(obj, poly[0].0, poly[0].1);
            }
            for p in &poly[1..] {
                (self.FPDFPath_LineTo)(obj, p.0, p.1);
            }
            (self.FPDFPath_Close)(obj);
        }
        if obj.is_null() {
            return;
        }
        (self.FPDFPageObj_SetFillColor)(obj, rgb[0] as _, rgb[1] as _, rgb[2] as _, 255);
        (self.FPDFPath_SetDrawMode)(obj, 2, 0); // 2: nonzero winding
        if let Some(b) = blend {
            let c = CString::new(b).unwrap();
            (self.FPDFPageObj_SetBlendMode)(obj, c.as_ptr());
        }
        (self.FPDFPage_InsertObject)(page, obj);
    }

    /// Çizimleri PDF'e vektör olarak işler. `pages`, PDF sayfaları sırasıyla + araya eklenmiş boş sayfalardır.
    pub fn export(
        &self,
        bytes: Option<&Arc<Vec<u8>>>,
        password: Option<&str>,
        pages: &[Page],
        margin: f32,
    ) -> Result<Vec<u8>, String> {
        unsafe {
            let doc = match bytes {
                Some(b) => self.load(b, password).map_err(|e| match e {
                    OpenError::Password => "PDF parolası gerekli.".to_string(),
                    OpenError::Other(s) => s,
                })?,
                None => (self.FPDF_CreateNewDocument)(),
            };
            let res = (|| {
                for (i, pg) in pages.iter().enumerate() {
                    let blank = matches!(pg.src, Source::Blank(_));
                    if !blank && pg.strokes.is_empty() && margin <= 0.0 {
                        continue;
                    }
                    let h = if blank {
                        (self.FPDFPage_New)(doc, i as c_int, pg.w as f64, pg.h as f64)
                    } else {
                        (self.FPDF_LoadPage)(doc, i as c_int)
                    };
                    if h.is_null() {
                        return Err(format!("{}. sayfa yazılamadı.", i + 1));
                    }
                    let aff = self.affine(h);
                    let map = |x: f32, y: f32| aff.to_page((x / pg.w) as f64, (y / pg.h) as f64);
                    if margin > 0.0 {
                        let (a, b) = (map(0.0, 0.0), map(pg.w * (1.0 + margin), pg.h));
                        let r = (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
                        (self.FPDFPage_SetMediaBox)(h, r.0, r.1, r.2, r.3);
                        (self.FPDFPage_SetCropBox)(h, r.0, r.1, r.2, r.3);
                    }
                    if let Source::Blank(paper) = pg.src {
                        let polys: Vec<Vec<(f32, f32)>> = paper_rects(paper, pg.w * (1.0 + margin), pg.h)
                            .into_iter()
                            .map(|r| vec![map(r[0], r[1]), map(r[2], r[1]), map(r[2], r[3]), map(r[0], r[3])])
                            .collect();
                        self.add_polys(h, &polys, [205, 214, 226], None);
                    }
                    for s in &pg.strokes {
                        let Some(pic) = &s.pic else { continue };
                        let o = (self.FPDFPageObj_NewImageObj)(doc);
                        let mut fa = FileAccess { len: pic.jpg.len() as c_ulong, get: read_block, param: &pic.jpg as *const Vec<u8> as *mut c_void };
                        let mut hp = h;
                        if (self.FPDFImageObj_LoadJpegFileInline)(&mut hp, 1, o, &mut fa) == 0 {
                            (self.FPDFPageObj_Destroy)(o);
                            return Err(format!("{}. sayfadaki resim yazılamadı.", i + 1));
                        }
                        let b = s.bbox;
                        let (p0, px, py) = (map(b[0], b[3]), map(b[2], b[3]), map(b[0], b[1]));
                        let f = |v: f32| v as f64;
                        (self.FPDFImageObj_SetMatrix)(o, f(px.0 - p0.0), f(px.1 - p0.1), f(py.0 - p0.0), f(py.1 - p0.1), f(p0.0), f(p0.1));
                        (self.FPDFPage_InsertObject)(h, o);
                    }
                    for kind in [Kind::Highlighter, Kind::Pen] {
                        for s in pg.strokes.iter().filter(|s| s.kind == kind) {
                            let polys: Vec<Vec<(f32, f32)>> = ink::outline(s, 3.0)
                                .into_iter()
                                .map(|p| p.into_iter().map(|(x, y)| map(x, y)).collect())
                                .collect();
                            // "Darken" ekrandaki fosforlu görünümünün birebir karşılığı.
                            let blend = (kind == Kind::Highlighter).then_some("Darken");
                            self.add_polys(h, &polys, s.color, blend);
                        }
                    }
                    let ok = (self.FPDFPage_GenerateContent)(h);
                    (self.FPDF_ClosePage)(h);
                    if ok == 0 {
                        return Err(format!("{}. sayfa yazılamadı.", i + 1));
                    }
                }
                let mut w = FileWrite { version: 1, write: write_block, out: vec![] };
                if (self.FPDF_SaveAsCopy)(doc, &mut w, 0) == 0 || w.out.is_empty() {
                    return Err("PDF oluşturulamadı.".into());
                }
                Ok(std::mem::take(&mut w.out))
            })();
            (self.FPDF_CloseDocument)(doc);
            res
        }
    }
}

/// Boş sayfa deseninin ince dikdörtgenleri (ekranda ve dışa aktarmada ortak).
pub fn paper_rects(p: Paper, w: f32, h: f32) -> Vec<[f32; 4]> {
    let (s, t) = (Paper::STEP, 0.35);
    let mut v = vec![];
    let xs = (1..).map(|i| i as f32 * s).take_while(|x| *x < w - 1.0);
    let ys = || (1..).map(|i| i as f32 * s).take_while(|y| *y < h - 1.0);
    match p {
        Paper::Plain => {}
        Paper::Lined => v.extend((3..).map(|i| i as f32 * s * 1.4).take_while(|y| *y < h - 20.0).map(|y| [0.0, y - t, w, y + t])),
        Paper::Grid => {
            v.extend(xs.map(|x| [x - t, 0.0, x + t, h]));
            v.extend(ys().map(|y| [0.0, y - t, w, y + t]));
        }
        Paper::Dots => {
            for x in xs {
                v.extend(ys().map(|y| [x - 0.8, y - 0.8, x + 0.8, y + 0.8]));
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Pt, Stroke};

    #[test]
    fn export_roundtrip() {
        let api = init(&std::env::temp_dir().join("rablet-test")).unwrap();
        // 1) Boş defterden iki sayfalık PDF üret.
        let pen = |c, y: f32| Arc::new(Stroke::new(Kind::Pen, c, false, vec![Pt::new(50.0, y, 10.0), Pt::new(150.0, y, 10.0)]));
        let mut a = Page::new(Source::Blank(Paper::Plain), 200.0, 300.0);
        a.strokes.push(pen([255, 0, 0], 40.0));
        // Sol yarısı yeşil, sağ yarısı mavi resim: yönü ve yeri doğru yazılmalı.
        let img = image::RgbImage::from_fn(64, 64, |x, _| image::Rgb(if x < 32 { [0, 200, 0] } else { [0, 0, 200] }));
        let mut jpg = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 95).encode_image(&img).unwrap();
        let pic = Arc::new(crate::model::Pic { id: 1, jpg });
        let mut b = Page::new(Source::Blank(Paper::Plain), 200.0, 300.0);
        b.strokes.push(Arc::new(Stroke::image(pic, vec![Pt::new(20.0, 200.0, 0.0), Pt::new(120.0, 260.0, 0.0)])));
        let base = Arc::new(api.export(None, None, &[a, b], 0.0).unwrap());

        // 2) Onu aç, araya boş sayfa ve kenar alanı ekleyip üzerine yaz.
        let mut p0 = Page::new(Source::Pdf(0), 200.0, 300.0);
        p0.strokes.push(pen([0, 0, 255], 200.0));
        p0.strokes.push(Arc::new(Stroke::new(
            Kind::Highlighter, [255, 230, 0], false,
            vec![Pt::new(20.0, 40.0, 30.0), Pt::new(180.0, 40.0, 30.0)],
        )));
        p0.strokes.push(Arc::new(Stroke::new(Kind::Pen, [0, 128, 0], false, vec![Pt::new(250.0, 100.0, 20.0)])));
        let mid = Page::new(Source::Blank(Paper::Grid), 200.0, 300.0);
        let p1 = Page::new(Source::Pdf(1), 200.0, 300.0);
        let out = Arc::new(api.export(Some(&base), None, &[p0, mid, p1], 0.5).unwrap());

        let mut d = api.open(out, None).ok().unwrap();
        assert_eq!(d.sizes.len(), 3);
        assert!((d.sizes[0].0 - 300.0).abs() < 0.5, "kenar alanı genişliği: {:?}", d.sizes[0]);
        let px = api.render(&mut d, 0, [300, 300], [0, 0, 300, 300]).unwrap();
        let at = |x: usize, y: usize| px[y * 300 + x];
        assert_eq!(at(100, 200)[..3], [0, 0, 255]);
        assert_eq!(at(100, 40)[..3], [255, 0, 0], "fosforlu altındaki yazıyı kapatmamalı");
        assert_eq!(at(30, 30)[..3], [255, 230, 0]);
        assert_eq!(at(250, 100)[..3], [0, 128, 0], "kenar alanındaki çizim");
        assert_eq!(at(280, 280)[..3], [255, 255, 255]);
        let img = api.render(&mut d, 2, [300, 300], [0, 0, 300, 300]).unwrap();
        let near = |p: [u8; 4], c: [i32; 3]| (0..3).all(|k| (p[k] as i32 - c[k]).abs() < 12);
        assert!(near(img[230 * 300 + 40], [0, 200, 0]) && near(img[230 * 300 + 100], [0, 0, 200]), "resim yeri");
        assert!(near(img[190 * 300 + 40], [255; 3]) && near(img[230 * 300 + 130], [255; 3]), "resim taşmamalı");
        // Bölge çizimi tam çizimle aynı pikseli vermeli.
        let r = api.render(&mut d, 0, [300, 300], [90, 190, 20, 20]).unwrap();
        assert_eq!(r[10 * 20 + 10][..3], [0, 0, 255]);
        api.close(d);
    }
}
