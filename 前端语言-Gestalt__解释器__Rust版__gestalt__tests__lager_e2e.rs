//! Echte Ende-zu-Ende-Prüfung gegen einen laufenden Gefüge-Dienst.
//! Aufruf:
//!   GEFUEGE_TEST_DIENST=http://127.0.0.1:7878 \
//!   cargo test -p gestalt --test lager_e2e -- --ignored --nocapture

use std::time::{Duration, Instant};

use gestalt_sprache::abbildung;
use gestalt_sprache::laufzeit::{Laufzeit, zeichne};
use gestalt_sprache::satz::Knotenart;
use gestalt_sprache::wert::Wert;

#[test]
#[ignore]
fn anmeldung_und_warenliste() {
    let wurzel =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beispiele/lagerverwaltung");
    let seite = wurzel.join("oberflaeche/lager.gest");
    let vertraege = wurzel.join("vertraege");
    let geladen = abbildung::lade_quelle(&seite, None, Some(&vertraege)).unwrap();
    let adresse = std::env::var("GEFUEGE_TEST_DIENST")
        .unwrap_or_else(|_| "http://127.0.0.1:7878".to_string());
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
        .find(|t| {
            t.name.as_deref() == Some("Anmelden")
                && matches!(
                    t.art,
                    Knotenart::Steuer(gestalt_sprache::satz::Steuertyp::Taste)
                )
        })
        .cloned()
        .expect("Anmelden-Taste");
    lz.klicke(&knopf.id).unwrap();
    let start = Instant::now();
    loop {
        lz.verarbeite_netz();
        let sitzung = lz
            .zustand
            .get("sitzung")
            .map(Wert::als_text)
            .unwrap_or_default();
        let anzahl = lz
            .zustand
            .get("waren")
            .map(|w| w.als_folge().map(|f| f.len()).unwrap_or(0))
            .unwrap_or(0);
        if !sitzung.is_empty() && anzahl > 0 {
            break;
        }
        if start.elapsed() > Duration::from_secs(8) {
            panic!(
                "Zeitüberschreitung; Fehler: {:?}, Zustand: {:?}",
                lz.fehler,
                lz.zustand.get("fehler")
            );
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(
        lz.zustand
            .get("sitzung")
            .map(Wert::als_text)
            .unwrap_or_default()
            .len()
            >= 32
    );
    assert!(lz.zustand["waren"].als_folge().unwrap().len() >= 4);
    let pixmap = zeichne(&mut lz, 1180, 900);
    pixmap.save_png("/tmp/lager-e2e.png").unwrap();
    println!(
        "angemeldet; Ware: {}",
        lz.zustand["waren"].als_folge().unwrap().len()
    );
}

fn anmelden(lz: &mut Laufzeit, benutzer: &str, kennwort: &str) {
    lz.setze_zustand("benutzer", Wert::Schrift(benutzer.into()));
    lz.setze_zustand("kennwort", Wert::Schrift(kennwort.into()));
    let _ = zeichne(lz, 1180, 900);
    let knopf = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("Anmelden"))
        .cloned()
        .expect("Anmelden");
    lz.klicke(&knopf.id).unwrap();
    let start = Instant::now();
    loop {
        lz.verarbeite_netz();
        let sitzung = lz
            .zustand
            .get("sitzung")
            .map(Wert::als_text)
            .unwrap_or_default();
        let anzahl = lz
            .zustand
            .get("waren")
            .map(|w| w.als_folge().map(|f| f.len()).unwrap_or(0))
            .unwrap_or(0);
        if !sitzung.is_empty() && anzahl > 0 {
            break;
        }
        if start.elapsed() > Duration::from_secs(8) {
            panic!("Anmeldung fehlgeschlagen: {:?}", lz.zustand.get("fehler"));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    lz.setze_zustand("fehler", Wert::Schrift(String::new()));
}

#[test]
#[ignore]
fn ware_ueber_oberflaeche_anlegen() {
    let wurzel =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beispiele/lagerverwaltung");
    let geladen = abbildung::lade_quelle(
        &wurzel.join("oberflaeche/lager.gest"),
        None,
        Some(&wurzel.join("vertraege")),
    )
    .unwrap();
    let adresse = std::env::var("GEFUEGE_TEST_DIENST")
        .unwrap_or_else(|_| "http://127.0.0.1:7878".to_string());
    let mut lz = Laufzeit::neu(
        geladen.ir.clone(),
        &format!("{adresse}/aufruf"),
        geladen.stilpfad.clone(),
    )
    .unwrap();
    anmelden(&mut lz, "admin", "gefuege2026");
    let nummer = format!("T-{}", std::process::id());
    lz.setze_zustand("neu_nummer", Wert::Schrift(nummer.clone()));
    lz.setze_zustand("neu_bezeichnung", Wert::Schrift("Testware".into()));
    lz.setze_zustand("neu_bestand", Wert::Ganz(12));
    lz.setze_zustand("neu_mindest", Wert::Ganz(4));
    lz.setze_zustand("neu_preis", Wert::Dezimal(9.99));
    let _ = zeichne(&mut lz, 1180, 900);
    let knopf = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("Anlegen"))
        .cloned()
        .expect("Anlegen-Taste");
    lz.klicke(&knopf.id).unwrap();
    let start = Instant::now();
    loop {
        lz.verarbeite_netz();
        let vorhanden = lz.zustand["waren"]
            .als_folge()
            .unwrap()
            .iter()
            .any(|w| w.feld("nummer").map(|n| n.als_text()) == Some(nummer.clone()));
        if vorhanden {
            break;
        }
        if start.elapsed() > Duration::from_secs(8) {
            panic!("Anlegen fehlgeschlagen: {:?}", lz.zustand.get("fehler"));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let pixmap = zeichne(&mut lz, 1180, 900);
    pixmap.save_png("/tmp/lager-nach-anlage.png").unwrap();
    println!("Ware {nummer} über Gestalt angelegt");
}

#[test]
#[ignore]
fn normale_rolle_darf_nicht_anlegen() {
    let wurzel =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beispiele/lagerverwaltung");
    let geladen = abbildung::lade_quelle(
        &wurzel.join("oberflaeche/lager.gest"),
        None,
        Some(&wurzel.join("vertraege")),
    )
    .unwrap();
    let adresse = std::env::var("GEFUEGE_TEST_DIENST")
        .unwrap_or_else(|_| "http://127.0.0.1:7878".to_string());
    let mut lz = Laufzeit::neu(
        geladen.ir.clone(),
        &format!("{adresse}/aufruf"),
        geladen.stilpfad.clone(),
    )
    .unwrap();
    anmelden(&mut lz, "lager", "lager2026");
    lz.setze_zustand("neu_nummer", Wert::Schrift("VERBOTEN".into()));
    lz.setze_zustand("neu_bezeichnung", Wert::Schrift("Nicht erlaubt".into()));
    lz.setze_zustand("neu_bestand", Wert::Ganz(1));
    lz.setze_zustand("neu_mindest", Wert::Ganz(1));
    lz.setze_zustand("neu_preis", Wert::Dezimal(1.0));
    let _ = zeichne(&mut lz, 1180, 900);
    let knopf = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("Anlegen"))
        .cloned()
        .expect("Anlegen");
    lz.klicke(&knopf.id).unwrap();
    let start = Instant::now();
    loop {
        lz.verarbeite_netz();
        let fehler = lz
            .zustand
            .get("fehler")
            .map(Wert::als_text)
            .unwrap_or_default();
        if !fehler.is_empty() {
            assert!(
                fehler.to_lowercase().contains("rolle")
                    || fehler.to_lowercase().contains("berechtigung")
                    || fehler.contains("nicht")
            );
            println!("erwartete Ablehnung: {fehler}");
            break;
        }
        if start.elapsed() > Duration::from_secs(8) {
            panic!("Keine Ablehnung erhalten");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[test]
#[ignore]
fn berichtsseite_mit_navigation() {
    let wurzel =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beispiele/lagerverwaltung");
    let geladen = abbildung::lade_quelle(
        &wurzel.join("oberflaeche/lager.gest"),
        None,
        Some(&wurzel.join("vertraege")),
    )
    .unwrap();
    let adresse = std::env::var("GEFUEGE_TEST_DIENST")
        .unwrap_or_else(|_| "http://127.0.0.1:7878".to_string());
    let mut lz = Laufzeit::neu(
        geladen.ir.clone(),
        &format!("{adresse}/aufruf"),
        geladen.stilpfad.clone(),
    )
    .unwrap();
    anmelden(&mut lz, "admin", "gefuege2026");
    let _ = zeichne(&mut lz, 1180, 900);
    let bericht = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("Bericht"))
        .cloned()
        .expect("Bericht-Taste");
    lz.klicke(&bericht.id).unwrap();
    assert_eq!(lz.seitenname(), "Bericht");
    let start = Instant::now();
    loop {
        lz.verarbeite_netz();
        let anzahl = lz
            .zustand
            .get("waren")
            .map(|w| w.als_folge().map(|f| f.len()).unwrap_or(0))
            .unwrap_or(0);
        if anzahl > 0 {
            break;
        }
        if start.elapsed() > Duration::from_secs(8) {
            panic!("Bericht lud keine Waren: {:?}", lz.zustand.get("fehler"));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let pixmap = zeichne(&mut lz, 1180, 900);
    pixmap.save_png("/tmp/lager-bericht.png").unwrap();
}
