use gestalt_sprache::laufzeit::{Laufzeit, zeichne};
use gestalt_sprache::satz::{IrDokument, Knotenart, Steuertyp};
use gestalt_sprache::vertrag::Vertragsregister;
use gestalt_sprache::wert::Wert;

#[test]
fn kaestchen_schalter_schieber_auswahl_reagieren() {
    let text = "ansicht Steuerung:\n    titel ← „Steuerung“\n    größe ← 800 × 600\n    zustand aktiv :: Wahrheitswert ← falsch\n    zustand lautstaerke :: Ganzzahl ← 20\n    zustand modus :: Schrift ← „A“\n    senkrecht:\n        kaestchen K:\n            inhalt ← „Aktiv“\n            wert ↔ aktiv\n        schalter S:\n            inhalt ← „Schalter“\n            wert ↔ aktiv\n        schieber L:\n            wert ↔ lautstaerke\n        auswahl A:\n            wert ↔ modus\n            optionen ← [„A“; „B“; „C“]\n";
    let doc = gestalt_sprache::satzbau::analysiere(text, "widgets.gest").unwrap();
    gestalt_sprache::pruefung::pruefe(&doc, &Vertragsregister::default(), "widgets.gest").unwrap();
    let ir = IrDokument {
        ir_version: 2,
        sprachversion: "0.1.0".into(),
        ansichten: doc.ansichten.clone(),
        start: "Steuerung".into(),
        gestaltungen: vec![],
        vertraege: vec![],
    };
    let mut lz = Laufzeit::neu(ir, "http://127.0.0.1:7878/aufruf", None).unwrap();
    let _ = zeichne(&mut lz, 800, 600);
    let k = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("K"))
        .cloned()
        .unwrap();
    lz.zeiger = (k.rect.x + 8.0, k.rect.y + 8.0);
    lz.maus_gedrueckt = true;
    lz.verarbeite_maus();
    lz.maus_gedrueckt = false;
    assert_eq!(lz.zustand["aktiv"], Wert::Wahrheit(true));

    let s = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("S"))
        .cloned()
        .unwrap();
    lz.zeiger = (s.rect.x + 8.0, s.rect.y + 8.0);
    lz.maus_gedrueckt = true;
    lz.verarbeite_maus();
    lz.maus_gedrueckt = false;
    assert_eq!(lz.zustand["aktiv"], Wert::Wahrheit(false));

    let a = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("A"))
        .cloned()
        .unwrap();
    lz.zeiger = (a.rect.x + 8.0, a.rect.y + 8.0);
    lz.maus_gedrueckt = true;
    lz.verarbeite_maus();
    lz.maus_gedrueckt = false;
    assert_eq!(lz.zustand["modus"].als_text(), "B");

    let l = lz
        .treffer
        .iter()
        .find(|t| t.name.as_deref() == Some("L"))
        .cloned()
        .unwrap();
    lz.zeiger = (l.rect.x + l.rect.breite * 0.75, l.rect.y + 15.0);
    lz.maus_gedrueckt = true;
    lz.verarbeite_maus();
    lz.maus_gedrueckt = false;
    assert_eq!(lz.zustand["lautstaerke"].als_text(), "75");
    let _ = (Knotenart::Steuer(Steuertyp::Kaestchen),);
}

#[test]
fn tick_ereignis_laeuft_einmal_pro_sekunde() {
    let text = "ansicht Takt:\n    titel ← „Takt“\n    größe ← 800 × 600\n    zustand schlaege :: Ganzzahl ← 0\n    bei tick:\n        setze schlaege ← schlaege + 1\n    schrift:\n        inhalt ← text(schlaege)\n";
    let doc = gestalt_sprache::satzbau::analysiere(text, "takt.gest").unwrap();
    gestalt_sprache::pruefung::pruefe(&doc, &Vertragsregister::default(), "takt.gest").unwrap();
    let ir = IrDokument {
        ir_version: 2,
        sprachversion: "0.1.0".into(),
        ansichten: doc.ansichten.clone(),
        start: "Takt".into(),
        gestaltungen: vec![],
        vertraege: vec![],
    };
    let mut lz = Laufzeit::neu(ir, "http://127.0.0.1:7878/aufruf", None).unwrap();
    assert_eq!(lz.zustand["schlaege"].als_text(), "0");
    std::thread::sleep(std::time::Duration::from_millis(1100));
    lz.tick_pruefen();
    assert_eq!(lz.zustand["schlaege"].als_text(), "1");
}
