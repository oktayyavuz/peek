//! Dolphin'de boşluk tuşu. Dolphin 26.04'ten beri sağ tık menüsündeki eylemlere kısayol verilebiliyor;
//! kısayollar ~/.local/share/kxmlgui5/dolphin/dolphinui.rc içinde durur.
use std::{fs, path::PathBuf};

const EYLEM: &str = "servicemenu_io.github.oktayyavuz.peek.desktop::bak";
/// Boşluğun Dolphin'deki eski işi buraya taşınır.
const SECIM: (&str, &str) = ("toggle_selection_mode", "Ctrl+Shift+Space");

fn yol() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map_or_else(|| super::ev().join(".local/share"), PathBuf::from).join("kxmlgui5/dolphin/dolphinui.rc")
}
fn cikar(s: &str, ad: &str) -> String {
    let Some(i) = s.find(&format!("name=\"{ad}\"")).and_then(|i| s[..i].rfind("<Action")) else { return s.into() };
    let Some(j) = s[i..].find("/>").map(|j| i + j + 2) else { return s.into() };
    // Yalnız kısayol kaydı silinir; menüdeki <Action name="..."/> yerleri kalır.
    if !s[i..j].contains("shortcut=") { return format!("{}{}", &s[..j], cikar(&s[j..], ad)); }
    format!("{}{}", s[..i].trim_end_matches(' '), s[j..].strip_prefix('\n').unwrap_or(&s[j..]))
}
fn ekle(s: &str) -> String {
    let e = [(EYLEM, "Space"), SECIM].map(|(a, t)| format!("  <Action name=\"{a}\" shortcut=\"{t}\"/>\n")).concat();
    if let Some(i) = s.find("<ActionProperties") {
        let j = i + s[i..].find('>').unwrap_or(0);
        if s[..j].ends_with('/') { return format!("{}>\n{e} </ActionProperties>{}", &s[..j - 1], &s[j + 1..]); }
        return format!("{}\n{e}{}", &s[..=j], s[j + 1..].trim_start_matches('\n'));
    }
    // Sürüm 1: Dolphin kendi menülerini alır, yalnız kısayolları buradan taşır.
    let govde = if s.contains("</gui>") { s.to_string() } else { "<!DOCTYPE gui SYSTEM \"kpartgui.dtd\">\n<gui name=\"dolphin\" version=\"1\">\n</gui>\n".into() };
    govde.replacen("</gui>", &format!(" <ActionProperties scheme=\"Default\">\n{e} </ActionProperties>\n</gui>"), 1)
}
pub fn bosluk(al: bool) -> std::io::Result<()> {
    let y = yol(); let s = fs::read_to_string(&y).unwrap_or_default();
    let temiz = cikar(&cikar(&s, EYLEM), SECIM.0);
    if al { fs::create_dir_all(y.parent().unwrap())?; fs::write(y, ekle(&temiz)) } else if s.is_empty() { Ok(()) } else { fs::write(y, temiz) }
}

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn kisayol_yazilir_ve_geri_alinir() {
        let b = ekle(""); assert!(b.contains("version=\"1\"") && b.contains("::bak\" shortcut=\"Space\""));
        let eski = "<gui name=\"dolphin\" version=\"50\">\n<Menu><Action name=\"toggle_selection_mode\"/></Menu>\n <ActionProperties scheme=\"Default\">\n  <Action name=\"x\" shortcut=\"F9\"/>\n </ActionProperties>\n</gui>\n";
        let y = ekle(eski); assert!(y.contains("F9") && y.matches("ActionProperties").count() == 2);
        assert_eq!(cikar(&cikar(&y, EYLEM), SECIM.0), eski);
        assert_eq!(cikar(&cikar(&ekle(&eski.replace(">\n  <Action name=\"x\" shortcut=\"F9\"/>\n </ActionProperties>", "/>")), EYLEM), SECIM.0).matches("shortcut").count(), 0);
    }
}
