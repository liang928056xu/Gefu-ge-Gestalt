//! Ende-zu-Ende-Prüfung des Projektbüros: Aufgaben, Versionen, Freigabe, Gantt.

use std::time::{Duration, Instant};

use gestalt_sprache::abbildung;
use gestalt_sprache::laufzeit::{Laufzeit, zeichne};
use gestalt_sprache::satz::Knotenart;
use gestalt_sprache::wert::Wert;

fn klicke(lz: &mut Laufzeit, name: &str) {
    let t = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some(name) && matches!(t.art, Knotenart::Steuer(gestalt_sprache::satz::Steuertyp::Taste)))
        .cloned()
        .unwrap_or_else(|| panic!("Taste „{name}“ fehlt"));
    lz.klicke(&t.id).unwrap();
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
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn anmelden(lz: &mut Laufzeit, b: &str, k: &str) {
    lz.setze_zustand("benutzer", Wert::Schrift(b.into()));
    lz.setze_zustand("kennwort", Wert::Schrift(k.into()));
    let _ = zeichne(lz, 1180, 1000);
    klicke(lz, "Anmelden");
    warte(lz, |l| !l.zustand.get("sitzung").map(Wert::als_text).unwrap_or_default().is_empty(), "Anmeldung");
    lz.setze_zustand("fehler", Wert::Schrift(String::new()));
}

fn finde(lz: &Laufzeit, kennung: &str) -> Option<(String, i64, i64)> {
    lz.zustand
        .get("aufgaben")?
        .als_folge()?
        .iter()
        .find(|a| a.feld("kennung").map(|n| n.als_text()) == Some(kennung.to_string()))
        .map(|a| {
            (
                a.feld("status").map(|s| s.als_text()).unwrap_or_default(),
                a.feld("fortschritt").and_then(|v| v.als_ganz()).unwrap_or(-1),
                a.feld("version").and_then(|v| v.als_ganz()).unwrap_or(-1),
            )
        })
}

#[test]
#[ignore]
fn projektaufgabe_durchlauf_mit_konflikt_und_gantt() {
    let basis = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beispiele/projektbuero");
    let geladen = abbildung::lade_quelle(&basis.join("oberflaeche/projekte.gest"), None, Some(&basis.join("vertraege"))).unwrap();
    let adresse = std::env::var("PROJEKT_TEST_DIENST").unwrap_or_else(|_| "http://127.0.0.1:7882".to_string());
    let mut lz = Laufzeit::neu(geladen.ir.clone(), &format!("{adresse}/aufruf"), geladen.stilpfad.clone()).unwrap();
    anmelden(&mut lz, "admin", "gefuege2026");
    warte(&mut lz, |l| l.zustand.get("aufgaben").and_then(|w| w.als_folge()).map(|f| f.len() >= 3).unwrap_or(false), "Aufgaben");

    let nummer = format!("A-{}", std::process::id());
    lz.setze_zustand("neu_kennung", Wert::Schrift(nummer.clone()));
    lz.setze_zustand("neu_titel", Wert::Schrift("E2E-Meilenstein".into()));
    lz.setze_zustand("neu_verantwortlich", Wert::Schrift("anna".into()));
    let _ = zeichne(&mut lz, 1180, 1000);
    klicke(&mut lz, "Anlegen");
    warte(&mut lz, |l| finde(l, &nummer).is_some(), "Aufgabe anlegen");

    lz.setze_zustand("aufgabe_kennung", Wert::Schrift(nummer.clone()));
    lz.setze_zustand("aufgabe_status", Wert::Schrift("Prüfung".into()));
    lz.setze_zustand("aufgabe_fortschritt", Wert::Ganz(100));
    lz.setze_zustand("aufgabe_version", Wert::Ganz(0));
    let _ = zeichne(&mut lz, 1180, 1000);
    klicke(&mut lz, "Speichern");
    warte(&mut lz, |l| finde(l, &nummer).map(|(s, f, _)| s == "Prüfung" && f == 100).unwrap_or(false), "Status speichern");

    lz.setze_zustand("aufgabe_version", Wert::Ganz(1));
    let _ = zeichne(&mut lz, 1180, 1000);
    klicke(&mut lz, "Freigeben");
    warte(&mut lz, |l| finde(l, &nummer).map(|(s, _, _)| s == "Freigegeben").unwrap_or(false), "Freigeben");

    lz.setze_zustand("aufgabe_version", Wert::Ganz(1));
    lz.setze_zustand("fehler", Wert::Schrift(String::new()));
    let _ = zeichne(&mut lz, 1180, 1000);
    klicke(&mut lz, "Speichern");
    warte(&mut lz, |l| l.zustand.get("fehler").map(|w| !w.als_text().is_empty()).unwrap_or(false), "Konflikt");
    assert!(lz.zustand["fehler"].als_text().contains("zwischenzeitlich"));

    let pixmap = zeichne(&mut lz, 1180, 1000);
    pixmap.save_png("/tmp/projektbuero-e2e.png").unwrap();

    // Normaler Benutzer darf nicht freigeben.
    lz.setze_zustand("sitzung", Wert::Schrift(String::new()));
    anmelden(&mut lz, "anna", "anna2026");
    lz.setze_zustand("aufgabe_kennung", Wert::Schrift(nummer.clone()));
    lz.setze_zustand("aufgabe_version", Wert::Ganz(1));
    lz.setze_zustand("fehler", Wert::Schrift(String::new()));
    let _ = zeichne(&mut lz, 1180, 1000);
    klicke(&mut lz, "Freigeben");
    warte(&mut lz, |l| l.zustand.get("fehler").map(|w| !w.als_text().is_empty()).unwrap_or(false), "Rolle");
    assert!(lz.zustand["fehler"].als_text().contains("Rolle"));
}
