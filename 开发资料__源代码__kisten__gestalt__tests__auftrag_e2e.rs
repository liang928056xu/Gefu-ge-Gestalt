//! Ende-zu-Ende-Prüfung der Auftragsverwaltung gegen den echten Gefüge-Dienst.
//! Aufruf über werkzeuge/auftrag_pruefung.sh.

use std::time::{Duration, Instant};

use gestalt_sprache::abbildung;
use gestalt_sprache::laufzeit::{Laufzeit, zeichne};
use gestalt_sprache::satz::Knotenart;
use gestalt_sprache::wert::Wert;

fn pfad() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../beispiele/auftragsverwaltung")
}

fn klicke(lz: &mut Laufzeit, name: &str) {
    let treffer = lz
        .treffer
        .iter()
        .find(|t| {
            t.name.as_deref() == Some(name)
                && matches!(
                    t.art,
                    Knotenart::Steuer(
                        gestalt_sprache::satz::Steuertyp::Taste
                            | gestalt_sprache::satz::Steuertyp::Kaestchen
                            | gestalt_sprache::satz::Steuertyp::Schalter
                            | gestalt_sprache::satz::Steuertyp::Schieber
                            | gestalt_sprache::satz::Steuertyp::Auswahl
                    )
                )
        })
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
        if start.elapsed() > Duration::from_secs(8) {
            panic!("Zeitüberschreitung: {was}; Fehler: {:?}", lz.fehler);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn anmelden(lz: &mut Laufzeit, benutzer: &str, kennwort: &str) {
    lz.setze_zustand("benutzer", Wert::Schrift(benutzer.into()));
    lz.setze_zustand("kennwort", Wert::Schrift(kennwort.into()));
    let _ = zeichne(lz, 1180, 900);
    klicke(lz, "Anmelden");
    warte(
        lz,
        |l| !l.zustand.get("sitzung").map(Wert::als_text).unwrap_or_default().is_empty(),
        "Anmeldung",
    );
    lz.setze_zustand("fehler", Wert::Schrift(String::new()));
}

fn finde_auftrag(lz: &Laufzeit, nummer: &str) -> Option<(String, i64)> {
    lz.zustand
        .get("auftraege")?
        .als_folge()?
        .iter()
        .find(|a| a.feld("nummer").map(|n| n.als_text()) == Some(nummer.to_string()))
        .map(|a| {
            (
                a.feld("phase").map(|p| p.als_text()).unwrap_or_default(),
                a.feld("version").and_then(|v| v.als_ganz()).unwrap_or(-1),
            )
        })
}

#[test]
#[ignore]
fn auftrag_durchlauf_mit_konflikt_und_rolle() {
    let basis = pfad();
    let geladen = abbildung::lade_quelle(
        &basis.join("oberflaeche/auftraege.gest"),
        None,
        Some(&basis.join("vertraege")),
    )
    .unwrap();
    let adresse = std::env::var("AUFTRAG_TEST_DIENST")
        .unwrap_or_else(|_| "http://127.0.0.1:7879".to_string());
    let mut lz = Laufzeit::neu(
        geladen.ir.clone(),
        &format!("{adresse}/aufruf"),
        geladen.stilpfad.clone(),
    )
    .unwrap();
    anmelden(&mut lz, "admin", "gefuege2026");
    warte(
        &mut lz,
        |l| l.zustand.get("auftraege").and_then(|w| w.als_folge()).map(|f| !f.is_empty()).unwrap_or(false),
        "Auftragsliste",
    );
    let nummer = format!("AU-{}", std::process::id());
    lz.setze_zustand("neu_nummer", Wert::Schrift(nummer.clone()));
    lz.setze_zustand("neu_bezeichnung", Wert::Schrift("E2E-Testauftrag".into()));
    lz.setze_zustand("neu_menge", Wert::Ganz(4));
    let _ = zeichne(&mut lz, 1180, 900);
    klicke(&mut lz, "Anlegen");
    warte(
        &mut lz,
        |l| finde_auftrag(l, &nummer).is_some(),
        "Auftrag anlegen",
    );
    assert_eq!(finde_auftrag(&lz, &nummer).unwrap().0, "Neu");

    lz.setze_zustand("nummer", Wert::Schrift(nummer.clone()));
    lz.setze_zustand("version", Wert::Ganz(0));
    let _ = zeichne(&mut lz, 1180, 900);
    klicke(&mut lz, "Prüfen");
    warte(
        &mut lz,
        |l| finde_auftrag(l, &nummer).map(|(p, v)| p == "Geprüft" && v == 1).unwrap_or(false),
        "Prüfen",
    );

    lz.setze_zustand("version", Wert::Ganz(1));
    let _ = zeichne(&mut lz, 1180, 900);
    klicke(&mut lz, "Freigeben");
    warte(
        &mut lz,
        |l| finde_auftrag(l, &nummer).map(|(p, v)| p == "Freigegeben" && v == 2).unwrap_or(false),
        "Freigeben",
    );

    // Veraltete Version muss als Konflikt abgelehnt werden.
    lz.setze_zustand("version", Wert::Ganz(1));
    lz.setze_zustand("fehler", Wert::Schrift(String::new()));
    let _ = zeichne(&mut lz, 1180, 900);
    klicke(&mut lz, "Prüfen");
    warte(
        &mut lz,
        |l| l.zustand.get("fehler").map(|w| !w.als_text().is_empty()).unwrap_or(false),
        "Konflikt",
    );
    assert!(lz.zustand["fehler"].als_text().contains("zwischenzeitlich"));
    let pixmap = zeichne(&mut lz, 1180, 900);
    pixmap.save_png("/tmp/auftraege-e2e.png").unwrap();

    // Normaler Benutzer darf nicht prüfen.
    lz.setze_zustand("sitzung", Wert::Schrift(String::new()));
    anmelden(&mut lz, "lager", "lager2026");
    let nummer2 = format!("AU-{}", std::process::id() + 1);
    lz.setze_zustand("neu_nummer", Wert::Schrift(nummer2.clone()));
    lz.setze_zustand("neu_bezeichnung", Wert::Schrift("Rollen-Test".into()));
    lz.setze_zustand("neu_menge", Wert::Ganz(1));
    let _ = zeichne(&mut lz, 1180, 900);
    klicke(&mut lz, "Anlegen");
    warte(
        &mut lz,
        |l| finde_auftrag(l, &nummer2).is_some(),
        "Auftrag als Benutzer anlegen",
    );
    lz.setze_zustand("nummer", Wert::Schrift(nummer2));
    lz.setze_zustand("version", Wert::Ganz(0));
    lz.setze_zustand("fehler", Wert::Schrift(String::new()));
    let _ = zeichne(&mut lz, 1180, 900);
    klicke(&mut lz, "Prüfen");
    warte(
        &mut lz,
        |l| l.zustand.get("fehler").map(|w| !w.als_text().is_empty()).unwrap_or(false),
        "Rollenverweigerung",
    );
    assert!(lz.zustand["fehler"].as_text_contains("Rolle"));
}

trait Textpruefung {
    fn as_text_contains(&self, teil: &str) -> bool;
}

impl Textpruefung for Wert {
    fn as_text_contains(&self, teil: &str) -> bool {
        self.als_text().contains(teil)
    }
}
