use gestalt_sprache::abbildung;
use gestalt_sprache::laufzeit::{Laufzeit, zeichne};
use gestalt_sprache::satz::Knotenart;
use gestalt_sprache::wert::Wert;

#[test]
fn wechselt_seiten_mit_parameter_und_verlauf() {
    let pfad = std::env::temp_dir().join(format!("gestalt-nav-{}.gest", std::process::id()));
    let quelle = "ansicht Eins:\n    titel ← „Eins“\n    größe ← 800 × 600\n    zustand name :: Schrift ← „Welt“\n    senkrecht:\n        schrift:\n            inhalt ← name\n        taste Weiter:\n            inhalt ← „Weiter“\n            bei drücken:\n                wechseln Zwei mit name ← name\n\nansicht Zwei:\n    titel ← „Zwei“\n    größe ← 800 × 600\n    zustand name :: Schrift ← „“\n    senkrecht:\n        schrift:\n            inhalt ← name\n        taste Zurück:\n            inhalt ← „Zurück“\n            bei drücken:\n                wechseln Eins\n";
    std::fs::write(&pfad, quelle).unwrap();
    let geladen = abbildung::lade_quelle(&pfad, None, None).unwrap();
    assert_eq!(geladen.ir.ansichten.len(), 2);
    let mut lz = Laufzeit::neu(geladen.ir, "http://127.0.0.1:7878/aufruf", None).unwrap();
    assert_eq!(lz.seitenname(), "Eins");
    let _ = zeichne(&mut lz, 800, 600);
    let weiter = lz
        .treffer
        .iter()
        .find(|t| {
            matches!(
                t.art,
                Knotenart::Steuer(gestalt_sprache::satz::Steuertyp::Taste)
            ) && t.name.as_deref() == Some("Weiter")
        })
        .cloned()
        .unwrap();
    lz.klicke(&weiter.id).unwrap();
    assert_eq!(lz.seitenname(), "Zwei");
    assert_eq!(lz.zustand["name"].als_text(), "Welt");
    assert!(lz.zurueck().is_ok());
    assert_eq!(lz.seitenname(), "Eins");
    assert!(lz.vor().is_ok());
    assert_eq!(lz.seitenname(), "Zwei");
    assert!(lz.neu_laden().is_ok());
    assert_eq!(lz.zustand["name"].als_text(), "");
}
