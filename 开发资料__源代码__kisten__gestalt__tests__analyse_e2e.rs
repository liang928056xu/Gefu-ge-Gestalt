//! Ende-zu-Ende-Prüfung der Datenanalyse gegen den echten Gefüge-Dienst.

use std::time::{Duration, Instant};

use gestalt_sprache::abbildung;
use gestalt_sprache::laufzeit::{Laufzeit, zeichne};
use gestalt_sprache::satz::Knotenart;
use gestalt_sprache::wert::Wert;

fn warte(lz: &mut Laufzeit, bedingung: impl Fn(&Laufzeit) -> bool, was: &str) {
    let start = Instant::now();
    loop {
        lz.verarbeite_netz();
        if bedingung(lz) {
            return;
        }
        if start.elapsed() > Duration::from_secs(8) {
            panic!("Zeitüberschreitung: {was}; Fehler: {:?}", lz.fehler);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[test]
#[ignore]
fn analyse_laedt_punkte_und_kennzahlen() {
    let basis = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beispiele/datenanalyse");
    let geladen = abbildung::lade_quelle(
        &basis.join("oberflaeche/analyse.gest"),
        None,
        Some(&basis.join("vertraege")),
    )
    .unwrap();
    let adresse = std::env::var("ANALYSE_TEST_DIENST")
        .unwrap_or_else(|_| "http://127.0.0.1:7881".to_string());
    let mut lz = Laufzeit::neu(
        geladen.ir.clone(),
        &format!("{adresse}/aufruf"),
        geladen.stilpfad.clone(),
    )
    .unwrap();
    lz.setze_zustand("benutzer", Wert::Schrift("admin".into()));
    lz.setze_zustand("kennwort", Wert::Schrift("gefuege2026".into()));
    let _ = zeichne(&mut lz, 1180, 900);
    let knopf = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("Anmelden") && matches!(t.art, Knotenart::Steuer(gestalt_sprache::satz::Steuertyp::Taste)))
        .cloned()
        .unwrap();
    lz.klicke(&knopf.id).unwrap();
    warte(
        &mut lz,
        |l| l.zustand.get("punkte").and_then(|w| w.als_folge()).map(|f| f.len() == 8).unwrap_or(false),
        "Messpunkte",
    );
    warte(
        &mut lz,
        |l| l.zustand.get("kennzahlen").and_then(|w| w.als_folge()).map(|f| f.len() == 7).unwrap_or(false),
        "Kennzahlen",
    );
    let pixmap = zeichne(&mut lz, 1180, 900);
    pixmap.save_png("/tmp/datenanalyse-e2e.png").unwrap();
    assert!(lz.zustand["kennzahlen"].als_folge().unwrap()[4].als_text().contains("0,99"));
}
