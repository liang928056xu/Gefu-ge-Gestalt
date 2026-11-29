use gestalt_sprache::abbildung;
use gestalt_sprache::laufzeit::{Laufzeit, zeichne};
use gestalt_sprache::satz::Knotenart;

#[test]
fn eingabe_und_taste_aktualisieren_zustand() {
    let wurzel =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../beispiele/lagerverwaltung");
    let _geladen = abbildung::lade_quelle(
        &wurzel.join("oberflaeche/lager.gest"),
        None,
        Some(&wurzel.join("vertraege")),
    )
    .unwrap();
    // Eine kleine, netzwerkfreie Seite für den Interaktionstest.
    let text = "ansicht Test:\n    titel ← „Test“\n    größe ← 800 × 600\n    zustand eingabe :: Schrift ← „“\n    senkrecht:\n        eingabe Feld:\n            wert ↔ eingabe\n        taste Knopf:\n            inhalt ← „Los“\n            bei drücken:\n                setze eingabe ← „geklickt“\n        schrift:\n            inhalt ← eingabe\n";
    let doc = gestalt_sprache::satzbau::analysiere(text, "interaktion.gest").unwrap();
    let vertraege = gestalt_sprache::vertrag::Vertragsregister::default();
    gestalt_sprache::pruefung::pruefe(&doc, &vertraege, "interaktion.gest").unwrap();
    let ir = gestalt_sprache::satz::IrDokument {
        ir_version: 1,
        sprachversion: "0.1.0".into(),
        ansichten: doc.ansichten.clone(),
        start: doc.ansichten[0].name.clone(),
        gestaltungen: doc.gestaltungen.clone(),
        vertraege: vec![],
    };
    let mut lz = Laufzeit::neu(ir, "http://127.0.0.1:7878/aufruf", None).unwrap();
    let _ = zeichne(&mut lz, 800, 600);
    let feld = lz
        .treffer
        .iter()
        .find(|t| {
            t.name.as_deref() == Some("Feld")
                && matches!(
                    t.art,
                    Knotenart::Steuer(gestalt_sprache::satz::Steuertyp::Eingabe)
                )
        })
        .cloned()
        .expect("Eingabefeld");
    lz.fokus = Some(feld.id.clone());
    lz.leite_tastatur("Ada", false, false);
    assert_eq!(lz.zustand["eingabe"].als_text(), "Ada");
    let _ = zeichne(&mut lz, 800, 600);
    let knopf = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("Knopf"))
        .cloned()
        .expect("Taste");
    lz.klicke(&knopf.id).unwrap();
    assert_eq!(lz.zustand["eingabe"].als_text(), "geklickt");
}
