//! Rust ile QML arasındaki tek nesne. Mantık `peek-cekirdek` içinde.
use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use serde_json::{Value, json};
use std::{collections::HashMap, fs, process::Command, sync::Mutex, thread};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type Arka = super::ArkaRust;
        #[qsignal]
        fn olay(self: Pin<&mut Arka>, veri: QString);
        #[qinvokable]
        fn cagir(self: Pin<&mut Arka>, istek: &QString) -> QString;
        /// Haberleri almaya başlar.
        #[qinvokable]
        fn hazir(self: Pin<&mut Arka>);
    }
    impl cxx_qt::Threading for Arka {}
}
#[derive(Default)]
pub struct ArkaRust;

type Yayici = Box<dyn Fn(String) + Send>;
static YAYICI: Mutex<Option<Yayici>> = Mutex::new(None);
/// Arayüz hazır olmadan gelen istek
static BEKLEYEN: Mutex<Option<Value>> = Mutex::new(None);

fn yay(v: Value) { if let Ok(y) = YAYICI.lock() { if let Some(f) = y.as_ref() { f(v.to_string()); } } }
/// İstek: {"yollar": [...], "dolphin": bool, "jeton": "..."}
pub fn goster(i: Value) {
    let y: Vec<String> = i["yollar"].as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect();
    let (l, n) = peek_cekirdek::dizi(&y);
    if l.is_empty() { return; }
    let v = json!({ "o": "goster", "liste": l, "sira": n, "dolphin": i["dolphin"], "jeton": i["jeton"] });
    if YAYICI.lock().is_ok_and(|y| y.is_some()) { yay(v) } else { *BEKLEYEN.lock().unwrap() = Some(v) }
}

/// Gezinme bitince Dolphin'de son bakılan dosya seçili kalsın. Dosya zaten görünmüyorsa hiçbir pencereye dokunmaz.
fn dolphinde_sec(yol: String) -> zbus::Result<()> {
    use zbus::block_on;
    let h = block_on(zbus::connection::Connection::session())?;
    let a: Vec<String> = block_on(h.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "ListNames", &()))?.body().deserialize()?;
    let u = format!("file://{}", yol.bytes().map(|b| if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>());
    for ad in a.iter().filter(|a| a.starts_with("org.kde.dolphin-")) {
        for n in 1..=4 {
            let (y, ara) = (format!("/dolphin/Dolphin_{n}"), Some("org.kde.dolphin.MainWindow"));
            let Ok(c) = block_on(h.call_method(Some(ad.as_str()), y.as_str(), ara, "isItemVisibleInAnyView", &(&u,))) else { break };
            if c.body().deserialize::<bool>().unwrap_or(false) { block_on(h.call_method(Some(ad.as_str()), y.as_str(), ara, "openFiles", &(vec![&u], false)))?; return Ok(()); }
        }
    }
    Ok(())
}

impl ffi::Arka {
    fn cagir(self: Pin<&mut Self>, istek: &QString) -> QString {
        let i: Value = serde_json::from_str(&istek.to_string()).unwrap_or_default();
        let yol = i["yol"].as_str().unwrap_or("").to_string();
        match i["k"].as_str().unwrap_or("") {
            "bak" => { thread::spawn(move || { let mut v = peek_cekirdek::bak(&yol); v["o"] = json!("icerik"); v["no"] = i["no"].clone(); yay(v) }); }
            "sayfa" => { thread::spawn(move || { let n = i["n"].as_u64().unwrap_or(1); let _s = SAYFA.lock(); yay(json!({ "o": "sayfa", "no": i["no"], "n": n, "resim": peek_cekirdek::sayfa(&yol, n, i["en"].as_u64().unwrap_or(1200)) })) }); }
            "ac" => {
                let mut c = Command::new("xdg-open"); c.arg(&yol);
                let e: HashMap<&str, &str> = i["jeton"].as_str().filter(|j| !j.is_empty()).map(|j| ("XDG_ACTIVATION_TOKEN", j)).into_iter().collect();
                if let Ok(mut p) = c.envs(e).spawn() { thread::spawn(move || p.wait()); }
            }
            "sec" => { thread::spawn(move || if let Err(e) = dolphinde_sec(yol) { eprintln!("peek: {e}") }); }
            "temizle" => { let _ = fs::remove_dir_all(peek_cekirdek::gecici()); }
            _ => {}
        }
        QString::from("null")
    }
    fn hazir(self: Pin<&mut Self>) {
        let t = self.qt_thread();
        *YAYICI.lock().unwrap() = Some(Box::new(move |s| { let _ = t.queue(move |a| a.olay(QString::from(&s))); }));
        if let Some(v) = BEKLEYEN.lock().unwrap().take() { yay(v); }
    }
}
/// PDF sayfaları tek tek çizilir, işlemciyi doldurmaz.
static SAYFA: Mutex<()> = Mutex::new(());
