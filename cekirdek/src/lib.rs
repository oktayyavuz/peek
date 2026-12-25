//! Peek'in mantığı: dosyanın türünü anlama, komşularını Dolphin'in sırasıyla dizme ve içeriği okuma.
pub mod dolphin;
use serde_json::{Value, json};
use std::{cmp::Ordering, collections::HashMap, fs, io::{BufRead, BufReader, Read}, path::{Path, PathBuf}, process::{Command, Stdio}, time::UNIX_EPOCH};

// ---------- sıralama ----------
fn harf(c: char) -> (u8, u32) {
    // Türk alfabesinin sırası; aksan ve büyüklük fark etmez.
    const ALFABE: &str = "abcçdefgğhıijklmnoöpqrsştuüvwxyz";
    let k = match c { 'I' => 'ı', 'İ' | 'î' | 'Î' => 'i', 'â' | 'Â' => 'a', 'û' | 'Û' => 'u', _ => c.to_lowercase().next().unwrap_or(c) };
    match ALFABE.chars().position(|a| a == k) { Some(n) => (2, n as u32), None if k.is_alphabetic() => (3, k as u32), None => (0, k as u32) }
}
/// "2.jpg", "10.jpg"den önce gelir.
pub fn dogal(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(p), Some(q)) if p.is_ascii_digit() && q.is_ascii_digit() => {
                let al = |i: &mut std::iter::Peekable<std::str::Chars>| { let mut s = String::new(); while let Some(c) = i.next_if(char::is_ascii_digit) { s.push(c); } s.trim_start_matches('0').to_string() };
                let (m, n) = (al(&mut x), al(&mut y));
                match m.len().cmp(&n.len()).then_with(|| m.cmp(&n)) { Ordering::Equal => {} o => return o }
            }
            (Some(p), Some(q)) => {
                let d = |c: char| if c.is_ascii_digit() { (1, c as u32) } else { harf(c) };
                match d(p).cmp(&d(q)) { Ordering::Equal => { x.next(); y.next(); } o => return o }
            }
        }
    }
}
struct Gorunum { rol: String, ters: bool, once_klasor: bool, gizli: bool }
fn gorunum(d: &Path) -> Gorunum {
    let veri = std::env::var_os("XDG_DATA_HOME").map_or_else(|| ev().join(".local/share"), PathBuf::from);
    let ayar = std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| ev().join(".config"), PathBuf::from);
    let klasore_ozel = fs::read_to_string(ayar.join("dolphinrc")).is_ok_and(|s| s.lines().any(|l| l.trim() == "GlobalViewProps=false"));
    let genel = veri.join("dolphin/view_properties/global");
    let oku = |y: &Path| xattr::get(y, "user.kde.fm.viewproperties#1").ok().flatten().map(|v| String::from_utf8_lossy(&v).into_owned()).or_else(|| fs::read_to_string(y.join(".directory")).ok()).unwrap_or_default();
    let mut m = if klasore_ozel { oku(d) } else { String::new() };
    if !m.contains("[Dolphin]") { m = oku(&genel); }
    let mut grup = ""; let mut k: HashMap<&str, &str> = HashMap::new();
    for l in m.lines() { if l.starts_with('[') { grup = l.trim(); } else if grup == "[Dolphin]" || grup == "[Settings]" { if let Some((a, b)) = l.split_once('=') { k.insert(a.trim(), b.trim()); } } }
    Gorunum { rol: k.get("SortRole").unwrap_or(&"text").to_string(), ters: k.get("SortOrder") == Some(&"1"), once_klasor: k.get("SortFoldersFirst") != Some(&"false"), gizli: k.get("HiddenFilesShown") == Some(&"true") }
}
fn ev() -> PathBuf { std::env::var_os("HOME").unwrap_or_default().into() }

/// Bakılacak dosyalar ve ilki. Tek dosya verilirse aynı klasördekiler de gelir.
pub fn dizi(y: &[String]) -> (Vec<String>, usize) { dizi_ile(y, gorunum) }
fn dizi_ile(y: &[String], gorunum: fn(&Path) -> Gorunum) -> (Vec<String>, usize) {
    let y: Vec<PathBuf> = y.iter().filter_map(|p| std::path::absolute(p).ok()).filter(|p| p.symlink_metadata().is_ok()).collect();
    let metin = |v: Vec<PathBuf>| v.into_iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>();
    let ([tek], Some(d)) = (y.as_slice(), y.first().and_then(|p| p.parent())) else { return (metin(y), 0) };
    let g = gorunum(d); let gizli = |a: &str| a.starts_with('.');
    let mut l: Vec<(PathBuf, String, bool, u64, u64)> = fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| {
        let ad = e.file_name().to_string_lossy().into_owned();
        if gizli(&ad) && !g.gizli && e.path() != *tek { return None; }
        let m = fs::metadata(e.path()).ok();
        Some((e.path(), ad, m.as_ref().is_some_and(|m| m.is_dir()), m.as_ref().map_or(0, |m| m.len()), m.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |t| t.as_nanos() as u64)))
    }).collect();
    let uz = |a: &str| Path::new(a).extension().map(|u| u.to_string_lossy().to_lowercase()).unwrap_or_default();
    l.sort_by(|a, b| {
        let o = match g.rol.as_str() { "modificationtime" => a.4.cmp(&b.4), "size" if !a.2 && !b.2 => a.3.cmp(&b.3), "type" => uz(&a.1).cmp(&uz(&b.1)), _ => Ordering::Equal }.then_with(|| dogal(&a.1, &b.1));
        let o = if g.ters { o.reverse() } else { o };
        if g.once_klasor { b.2.cmp(&a.2).then(o) } else { o }
    });
    let n = l.iter().position(|e| e.0 == *tek).unwrap_or(0);
    (metin(l.into_iter().map(|e| e.0).collect()), n)
}

// ---------- tür ----------
pub fn boyut(n: u64) -> String {
    let (d, b) = match n { 0..1000 => return format!("{n} bayt"), 1000..1_000_000 => (1e3, "KB"), 1_000_000..1_000_000_000 => (1e6, "MB"), _ => (1e9, "GB") };
    let x = n as f64 / d; if x >= 100.0 || b == "KB" { format!("{x:.0} {b}") } else { format!("{x:.1} {b}").replace('.', ",") }
}
pub fn sure(s: f64) -> String { let s = s.round() as u64; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }
pub fn tur(y: &Path) -> &'static str {
    if y.is_dir() { return "klasor"; }
    let ad = y.file_name().map(|a| a.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ad.rsplit_once('.').map_or("", |u| u.1) {
        "jpg" | "jpeg" | "jfif" | "png" | "apng" | "webp" | "gif" | "bmp" | "svg" | "svgz" | "ico" | "icns" | "avif" | "heic" | "heif" | "jxl" | "jp2" | "tif" | "tiff" | "tga" | "psd" | "xcf" | "kra" | "exr" | "hdr" | "dds" | "qoi" | "ppm" | "pgm" | "pbm" | "pcx" | "cr2" | "cr3" | "nef" | "arw" | "dng" => "resim",
        "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v" | "mpg" | "mpeg" | "wmv" | "flv" | "ogv" | "3gp" | "m2ts" => "video",
        "mp3" | "flac" | "ogg" | "opus" | "wav" | "m4a" | "aac" | "wma" | "aiff" | "wv" | "mka" => "ses",
        "pdf" => "pdf",
        "md" | "markdown" => "md",
        "zip" | "7z" | "rar" | "tar" | "tgz" | "tbz2" | "txz" | "tzst" | "jar" | "apk" | "iso" | "deb" | "rpm" | "cbz" | "cbr" | "cpio" | "xpi" | "whl" => "arsiv",
        "gz" | "xz" | "zst" | "bz2" if ad.contains(".tar.") => "arsiv",
        "ttf" | "otf" | "ttc" | "woff" | "woff2" => "yazitipi",
        // Uzantı bilinmiyorsa ya da .ts gibi iki anlamlıysa içine bakılır.
        _ => { let mut b = vec![0; 8192]; match fs::File::open(y).and_then(|mut f| f.read(&mut b)) { Ok(n) if metin_mi(&b[..n]) => "metin", _ => if ad.ends_with(".ts") || ad.ends_with(".mts") { "video" } else { "diger" } } }
    }
}
fn metin_mi(b: &[u8]) -> bool { !b.contains(&0) && match std::str::from_utf8(b) { Ok(_) => true, Err(e) => e.error_len().is_none() || b.iter().filter(|c| **c < 32 && !matches!(c, 9 | 10 | 12 | 13 | 27)).count() == 0 && b.len() > 1 } }

fn komut(k: &str, a: &[&str]) -> Option<String> { let o = Command::new(k).args(a).env("LC_ALL", "C.UTF-8").stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?; o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned()) }

/// Dosyanın içeriği arayüzün istediği biçimde. Kaynak dosyaya hiç yazmaz.
pub fn bak(yol: &str) -> Value {
    let y = Path::new(yol); let t = tur(y);
    let m = fs::metadata(y); let b = m.as_ref().map_or(0, |m| m.len());
    let mut v = match t { "resim" => resim(y), "video" | "ses" => ortam(yol, t), "pdf" => pdf(yol), "md" | "metin" => metin(y, t, b), "arsiv" => arsiv(yol), "klasor" => klasor(y), "yazitipi" => json!({ "bilgi": "Yazı tipi" }), _ => diger(yol, b) };
    if m.is_err() { v = json!({ "tur": "diger", "bilgi": "Dosya okunamıyor", "simge": "dialog-warning" }); }
    if v["tur"].is_null() { v["tur"] = json!(t); }
    if t != "klasor" && m.is_ok() { v["bilgi"] = json!(format!("{}, {}", v["bilgi"].as_str().unwrap_or("Dosya"), boyut(b))); }
    v["ad"] = json!(y.file_name().map_or_else(|| yol.into(), |a| a.to_string_lossy().into_owned())); v["yol"] = json!(yol);
    v
}
fn resim(y: &Path) -> Value {
    let u = y.extension().map(|u| u.to_string_lossy().to_lowercase()).unwrap_or_default();
    let o = if u.starts_with("svg") { None } else { imagesize::size(y).ok() };
    json!({ "bilgi": o.map_or("Resim".into(), |o| format!("Resim, {} × {}", o.width, o.height)), "hareketli": u == "gif" })
}
fn ortam(yol: &str, t: &str) -> Value {
    let j: Value = komut("ffprobe", &["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height:stream_side_data=rotation:format=duration:format_tags=title,artist", "-of", "json", "--", yol]).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let s = &j["streams"][0]; let (mut w, mut h) = (s["width"].as_u64().unwrap_or(0), s["height"].as_u64().unwrap_or(0));
    let don = s["side_data_list"].as_array().into_iter().flatten().find_map(|d| d["rotation"].as_i64()).unwrap_or(0);
    if don.rem_euclid(180) == 90 { std::mem::swap(&mut w, &mut h); }
    let sn: f64 = j["format"]["duration"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let e = |k: &str| j["format"]["tags"].as_object().and_then(|o| o.iter().find(|(a, _)| a.eq_ignore_ascii_case(k))).and_then(|(_, v)| v.as_str()).unwrap_or("").to_string();
    let olcu = if t == "video" && w > 0 { format!("Video, {w} × {h}, {}", sure(sn)) } else { format!("{}, {}", if t == "video" { "Video" } else { "Ses" }, sure(sn)) };
    json!({ "bilgi": olcu, "en": w, "boy": h, "baslik": e("title"), "sanatci": e("artist") })
}
fn pdf(yol: &str) -> Value {
    let Some(o) = komut("pdfinfo", &["--", yol]) else { return json!({ "tur": "diger", "bilgi": "PDF belgesi, önizleme açılamadı", "simge": "application-pdf" }) };
    let al = |k: &str| o.lines().find_map(|l| l.strip_prefix(k)).map(str::trim).unwrap_or("");
    let n: u32 = al("Pages:").parse().unwrap_or(1);
    let mut p = al("Page size:").split_whitespace().filter_map(|s| s.parse::<f64>().ok());
    let (w, h) = (p.next().unwrap_or(595.0), p.next().unwrap_or(842.0));
    let (w, h) = if al("Page rot:").parse::<i32>().unwrap_or(0) % 180 == 90 { (h, w) } else { (w, h) };
    json!({ "bilgi": format!("PDF, {n} sayfa"), "sayfa": n, "en": w, "boy": h })
}
/// PDF'in tek sayfasını resme çevirir.
pub fn sayfa(yol: &str, n: u64, en: u64) -> Option<String> {
    let d = gecici(); fs::create_dir_all(&d).ok()?;
    let h = d.join(format!("{:x}-{n}-{en}", { use std::hash::{Hash, Hasher}; let mut s = std::hash::DefaultHasher::new(); (yol, fs::metadata(yol).ok()?.modified().ok()).hash(&mut s); s.finish() }));
    let r = h.with_extension("jpg");
    if !r.exists() { let (n, e) = (n.to_string(), en.to_string()); komut("pdftoppm", &["-f", &n, "-l", &n, "-scale-to-x", &e, "-scale-to-y", "-1", "-jpeg", "-singlefile", "--", yol, h.to_str()?])?; }
    Some(r.to_string_lossy().into_owned())
}
pub fn gecici() -> PathBuf { std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from).join("peek") }
fn metin(y: &Path, t: &str, b: u64) -> Value {
    const EN_COK: usize = 300_000; const SATIR: usize = 3000;
    let mut v = vec![]; let _ = fs::File::open(y).map(|f| f.take(EN_COK as u64).read_to_end(&mut v));
    let s = String::from_utf8_lossy(&v); let s = s.trim_start_matches('\u{feff}').replace('\r', "");
    let n = s.lines().count(); let kesik = b as usize > EN_COK || n > SATIR;
    let mut m = if n > SATIR { s.lines().take(SATIR).collect::<Vec<_>>().join("\n") } else { s };
    if t == "md" { m = md_html(&m); }
    json!({ "metin": m, "bilgi": if t == "md" { "Markdown".to_string() } else if kesik { format!("ilk {} satır", n.min(SATIR)) } else { format!("{n} satır") } })
}
/// Markdown'ı Qt'nin anladığı sade HTML'e çevirir. Resimler ve ham HTML atılır: bakmak internete istek göndermesin.
pub fn md_html(s: &str) -> String {
    use pulldown_cmark::{Event as E, Options, Parser, Tag as T, TagEnd, html};
    let mut resimde = false;
    let olaylar = Parser::new_ext(s, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS).filter_map(|e| match e {
        E::Start(T::Image { .. }) => { resimde = true; None }
        E::End(TagEnd::Image) => { resimde = false; None }
        _ if resimde => None,
        E::Html(_) | E::InlineHtml(_) | E::Start(T::HtmlBlock) | E::End(TagEnd::HtmlBlock) => None,
        E::TaskListMarker(x) => Some(E::Text(if x { "☑ " } else { "☐ " }.into())),
        e => Some(e),
    });
    let mut c = String::from("<style>p,li{line-height:150%} p{margin-top:8px;margin-bottom:8px} li{margin-bottom:4px} h1{font-size:34px;font-weight:700;margin-bottom:12px} h2{font-size:25px;font-weight:600;margin-top:26px;margin-bottom:8px} h3,h4{font-size:20px;font-weight:600;margin-top:20px;margin-bottom:6px} code,pre{font-family:monospace;font-size:16px;background-color:#e9ebef} a{color:#1f54d6} td,th{padding:6px 14px}</style>");
    html::push_html(&mut c, olaylar); c.replace("<table>", "<table border=\"1\" cellspacing=\"0\" style=\"border-color:#d5d9e0;border-style:solid;border-collapse:collapse\">")
}
fn arsiv(yol: &str) -> Value {
    const EN_COK: usize = 1500;
    let Ok(mut p) = Command::new("bsdtar").args(["-tvf", yol]).env("LC_ALL", "C.UTF-8").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return json!({ "tur": "diger", "bilgi": "Arşiv", "simge": "application-zip" }) };
    let l: Vec<Value> = BufReader::new(p.stdout.take().unwrap()).split(b'\n').map_while(Result::ok).filter_map(|l| satir(&String::from_utf8_lossy(&l))).take(EN_COK + 1).collect();
    let _ = p.kill(); let _ = p.wait();
    if l.is_empty() { return json!({ "tur": "diger", "bilgi": "Arşiv, içi okunamadı", "simge": "application-zip" }); }
    let n = l.len().min(EN_COK);
    json!({ "bilgi": format!("Arşiv, {}{n} öğe", if l.len() > EN_COK { "ilk " } else { "" }), "liste": &l[..n] })
}
/// bsdtar'ın ayrıntılı satırı: izin, bağ, kişi, grup, boyut, ay, gün, saat, ad
fn satir(l: &str) -> Option<Value> {
    let mut k = l; let mut a = vec![];
    for _ in 0..8 { k = k.trim_start(); let i = k.find(' ')?; a.push(&k[..i]); k = &k[i..]; }
    let ad = k.strip_prefix(' ')?; let d = a[0].starts_with('d');
    Some(json!([ad.trim_end_matches('/'), if d { String::new() } else { boyut(a[4].parse().unwrap_or(0)) }, d]))
}
fn klasor(y: &Path) -> Value {
    let mut l: Vec<(bool, String, u64)> = fs::read_dir(y).into_iter().flatten().flatten().map(|e| { let m = fs::metadata(e.path()); (m.as_ref().is_ok_and(|m| m.is_dir()), e.file_name().to_string_lossy().into_owned(), m.map_or(0, |m| m.len())) }).filter(|e| !e.1.starts_with('.')).collect();
    l.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| dogal(&a.1, &b.1)));
    let n = l.len();
    json!({ "bilgi": if n == 0 { "Klasör, boş".into() } else { format!("Klasör, {n} öğe") }, "liste": l.into_iter().take(1500).map(|(d, a, b)| json!([a, if d { String::new() } else { boyut(b) }, d])).collect::<Vec<_>>() })
}
fn diger(yol: &str, _b: u64) -> Value {
    let m = komut("xdg-mime", &["query", "filetype", yol]).map(|s| s.trim().to_string()).unwrap_or_default();
    let u = Path::new(yol).extension().map(|u| u.to_string_lossy().to_uppercase()).unwrap_or_default();
    json!({ "bilgi": if u.is_empty() { "Dosya".into() } else { format!("{u} dosyası") }, "simge": if m.is_empty() { "unknown".into() } else { m.replace('/', "-") } })
}

#[cfg(test)]
mod testler {
    use super::*;
    fn alan(a: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("peek-{a}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    #[test]
    fn dogal_sira() {
        let mut l = vec!["10.jpg", "2.jpg", "Çilek", "Dut", "cam", "ılık", "i", "Zil", "şal", "sal", "a10b2", "a10b10"]; l.sort_by(|a, b| dogal(a, b));
        assert_eq!(l, ["2.jpg", "10.jpg", "a10b2", "a10b10", "cam", "Çilek", "Dut", "ılık", "i", "sal", "şal", "Zil"]);
    }
    #[test]
    fn komsular() {
        let d = alan("komsu"); for f in ["b.txt", "a.txt", ".gizli"] { fs::write(d.join(f), "x").unwrap(); } fs::create_dir(d.join("z")).unwrap();
        let y = |a: &str| d.join(a).to_string_lossy().into_owned();
        let g = |_: &Path| Gorunum { rol: "text".into(), ters: false, once_klasor: true, gizli: false };
        assert_eq!(dizi_ile(&[y("b.txt")], g), (vec![y("z"), y("a.txt"), y("b.txt")], 2));
        let t = |_: &Path| Gorunum { rol: "text".into(), ters: true, once_klasor: false, gizli: true };
        assert_eq!(dizi_ile(&[y("b.txt")], t), (vec![y("z"), y("b.txt"), y("a.txt"), y(".gizli")], 1));
        assert_eq!(dizi(&[y("b.txt"), y("a.txt")]).0.len(), 2);
        assert!(dizi(&[y("yok")]).0.is_empty()); fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn turler() {
        let d = alan("tur"); fs::write(d.join("a.ts"), "const a = 1").unwrap(); fs::write(d.join("b.ts"), [0x47, 0, 0, 1]).unwrap(); fs::write(d.join("Makefile"), "ğ: ş").unwrap(); fs::write(d.join("x"), [1, 0, 2]).unwrap();
        assert_eq!(["a.ts", "b.ts", "Makefile", "x", "y.tar.gz"].map(|f| tur(&d.join(f))), ["metin", "video", "metin", "diger", "arsiv"]);
        assert_eq!(tur(&d), "klasor"); fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn markdown_temiz() {
        let h = md_html("# A ![x](http://y/z.png) b\n\n<img src=\"http://q\">\n\n1 < 2 `k`\n\n- [x] iş\n");
        assert!(!h.contains("<img") && !h.contains("http"), "{h}"); assert!(h.contains("1 &lt; 2 <code>k</code>") && h.contains("☑ iş"), "{h}");
    }
    #[test]
    fn arsiv_satiri() { assert_eq!(satir("-rw-r--r--  0 a b   1234 Jan  1 12:00 bir klasör/iki dosya.txt"), Some(json!(["bir klasör/iki dosya.txt", "1 KB", false]))); assert_eq!(satir("bozuk"), None); }
    #[test]
    fn yazilar() { assert_eq!([boyut(12), boyut(2_500_000), boyut(1_200_000_000)], ["12 bayt", "2,5 MB", "1,2 GB"]); assert_eq!([sure(11.2), sure(3671.0)], ["0:11", "1:01:11"]); }
}
