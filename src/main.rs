//! Peek: dosyaya açmadan bakma. `peek <dosya>` ile açılır, bir süre kullanılmazsa kendiliğinden kapanır.
mod kopru;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use serde_json::{Value, json};
use std::{env, fs, io::{BufRead, BufReader, Write}, os::unix::net::{UnixListener, UnixStream}, path::{Path, PathBuf}, process::ExitCode, thread, time::Duration};

const KIMLIK: &str = "io.github.oktayyavuz.peek";
const YARDIM: &str = "Peek: dosyayı açmadan gör

  peek <dosya...>       bak; tek dosyada oklarla klasördeki diğerlerine geçilir
  peek kapat            arka plandan da çık
  peek bosluk-al        Dolphin'de boşluk tuşunu Peek'e bağla
  peek bosluk-birak     boşluğu Dolphin'in seçim kipine geri ver
  peek --surum";

fn soket() -> Option<PathBuf> { env::var_os("XDG_RUNTIME_DIR").map(|d| Path::new(&d).join("peek.sock")) }
fn gonder(v: &Value) -> bool {
    let Some(mut s) = soket().and_then(|y| UnixStream::connect(y).ok()) else { return false };
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    writeln!(s, "{v}").is_ok()
}
fn dinle() {
    let Some(y) = soket() else { return };
    let _ = fs::remove_file(&y);
    let Ok(d) = UnixListener::bind(&y) else { return };
    thread::spawn(move || for s in d.incoming().flatten() {
        let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
        let mut l = String::new();
        if BufReader::new(s).read_line(&mut l).is_err() { continue; }
        let v: Value = serde_json::from_str(&l).unwrap_or_default();
        if v["kapat"] == true { let _ = fs::remove_file(&y); let _ = fs::remove_dir_all(peek_cekirdek::gecici()); std::process::exit(0) }
        kopru::goster(v);
    });
}

fn main() -> ExitCode {
    let mut a: Vec<String> = env::args().skip(1).collect();
    let bosluk = |al| match peek_cekirdek::dolphin::bosluk(al) { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("peek: {e}"); ExitCode::FAILURE } };
    match a.first().map(String::as_str) {
        None | Some("-h" | "--yardim" | "--help") => { println!("{YARDIM}"); return ExitCode::SUCCESS }
        Some("--surum" | "--version") => { println!("peek {}", env!("CARGO_PKG_VERSION")); return ExitCode::SUCCESS }
        Some("kapat") if a.len() == 1 => { gonder(&json!({ "kapat": true })); return ExitCode::SUCCESS }
        Some("bosluk-al") => return bosluk(true),
        Some("bosluk-birak") => return bosluk(false),
        _ => {}
    }
    let dolphin = a[0] == "--dolphin"; if dolphin { a.remove(0); }
    // Yollar gönderen tarafın klasörüne göredir.
    let y: Vec<String> = a.iter().filter_map(|p| std::path::absolute(p).ok()).filter(|p| p.symlink_metadata().is_ok()).map(|p| p.to_string_lossy().into_owned()).collect();
    if y.is_empty() { eprintln!("peek: dosya bulunamadı"); return ExitCode::FAILURE; }
    let v = json!({ "yollar": y, "dolphin": dolphin, "jeton": env::var("XDG_ACTIVATION_TOKEN").unwrap_or_default() });
    if gonder(&v) { return ExitCode::SUCCESS; }
    dinle();
    kopru::goster(v);
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from(KIMLIK));
    if let Some(a) = app.as_mut() { a.set_application_name(&QString::from("peek")); }
    let mut m = QQmlApplicationEngine::new();
    if let Some(m) = m.as_mut() { m.load(&QUrl::from("qrc:/qt/qml/peek/arayuz/Ana.qml")); }
    let kod = app.as_mut().map_or(1, |a| a.exec());
    if let Some(y) = soket() { let _ = fs::remove_file(y); }
    let _ = fs::remove_dir_all(peek_cekirdek::gecici());
    std::process::exit(kod);
}
