//! Ende-zu-Ende-Prüfung des Gerätemonitors gegen Gefüge + SQLite + Simulator.

use std::time::{Duration, Instant};

use gestalt_sprache::abbildung;
use gestalt_sprache::laufzeit::{Laufzeit, zeichne};
use gestalt_sprache::satz::Knotenart;
use gestalt_sprache::wert::Wert;

fn klicke(lz: &mut Laufzeit, name: &str) {
    let treffer = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some(name) && matches!(t.art, Knotenart::Steuer(gestalt_sprache::satz::Steuertyp::Taste)))
        .cloned()
        .unwrap_or_else(|| panic!("Taste „{name}“ fehlt"));
    lz.klicke(&treffer.id).unwrap();
}

fn warte(lz: &mut Laufzeit, bedingung: impl Fn(&Laufzeit) -> bool, was: &str) {
    let start = Instant::now();
    loop {
        lz.verarbeite_netz();
        if bedingung(lz) {
            return;
        }
        if start.elapsed() > Duration::from_secs(10) {
            panic!("Zeitüberschreitung: {was}; Fehler: {:?}", lz.fehler);
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[test]
#[ignore]
fn monitor_aktualisiert_messwerte_per_tick() {
    let basis = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beispiele/geraetemonitor");
    let geladen = abbildung::lade_quelle(
        &basis.join("oberflaeche/monitor.gest"),
        None,
        Some(&basis.join("vertraege")),
    )
    .unwrap();
    let adresse = std::env::var("GERAET_TEST_DIENST")
        .unwrap_or_else(|_| "http://127.0.0.1:7880".to_string());
    let mut lz = Laufzeit::neu(
        geladen.ir.clone(),
        &format!("{adresse}/aufruf"),
        geladen.stilpfad.clone(),
    )
    .unwrap();
    lz.setze_zustand("benutzer", Wert::Schrift("admin".into()));
    lz.setze_zustand("kennwort", Wert::Schrift("gefuege2026".into()));
    let _ = zeichne(&mut lz, 1180, 900);
    klicke(&mut lz, "Anmelden");
    warte(&mut lz, |l| l.seitenname() == "Monitor", "Seitenwechsel");
    warte(
        &mut lz,
        |l| l.zustand.get("messwerte").and_then(|w| w.als_folge()).map(|f| !f.is_empty()).unwrap_or(false),
        "Messwerte",
    );
    let anzahl_vorher = lz.zustand["messwerte"].als_folge().unwrap().len();
    std::thread::sleep(Duration::from_millis(1200));
    lz.tick_pruefen();
    warte(
        &mut lz,
        |l| l.zustand.get("messwerte").and_then(|w| w.als_folge()).map(|f| f.len() >= anzahl_vorher).unwrap_or(false),
        "Tick-Aktualisierung",
    );
    let pixmap = zeichne(&mut lz, 1180, 900);
    pixmap.save_png("/tmp/geraetemonitor-e2e.png").unwrap();
    println!("Messwerte im Monitor: {}", lz.zustand["messwerte"].als_folge().unwrap().len());
}
