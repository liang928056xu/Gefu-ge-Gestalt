use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::pruefung;
use crate::satz::{Ansicht, Dokument, Gestaltung, IrDokument};
use crate::stelle::{Diagnose, Ergebnis, Stelle};
use crate::vertrag::{Vertragsregister, lade_vertraege};

/// IR-Version 2 führt alle Ansichten einer Datei und eine Startseite.
pub const IR_VERSION: u32 = 2;

pub struct Geladen {
    pub ir: IrDokument,
    pub quelle: PathBuf,
    pub stilpfad: Option<PathBuf>,
}

pub fn lade_quelle(
    pfad: &Path,
    ansichtsname: Option<&str>,
    vertragsverzeichnis: Option<&Path>,
) -> Ergebnis<Geladen> {
    let text = std::fs::read_to_string(pfad).map_err(|e| {
        Diagnose::neu(
            pfad.display().to_string(),
            Stelle::default(),
            "gestalt.datei_lesen",
            e.to_string(),
        )
    })?;
    let datei = pfad.display().to_string();
    let doc = crate::satzbau::analysiere(&text, &datei)?;
    let vertraege = lade_vertraege(vertragsverzeichnis, &datei)?;
    pruefung::pruefe(&doc, &vertraege, &datei)?;
    if doc.ansichten.is_empty() {
        return Err(Diagnose::neu(
            &datei,
            Stelle::default(),
            "gestalt.ansicht_fehlt",
            "Die Datei enthält keine Ansicht.",
        ));
    }
    let start = waehle_start(&doc, ansichtsname, &datei)?;
    let mut gestaltungen = doc.gestaltungen.clone();
    let mut geladene_stile = BTreeSet::new();
    for ansicht in &doc.ansichten {
        if let Some(sp) = stilpfad(pfad, ansicht) {
            let schluessel = sp.display().to_string();
            if sp.exists() && geladene_stile.insert(schluessel) {
                let stile = lade_stile(&sp, &datei)?;
                crate::pruefung::pruefe_stile(&stile, &datei)?;
                gestaltungen.extend(stile);
            }
        }
    }
    let ir = IrDokument {
        ir_version: IR_VERSION,
        sprachversion: crate::VERSION.to_string(),
        ansichten: doc.ansichten,
        start,
        gestaltungen,
        vertraege: vertraege.vertraege.clone(),
    };
    Ok(Geladen {
        ir,
        quelle: pfad.to_path_buf(),
        stilpfad: None,
    })
}

fn lade_stile(pfad: &Path, datei: &str) -> Ergebnis<Vec<Gestaltung>> {
    let text = std::fs::read_to_string(pfad).map_err(|e| {
        Diagnose::neu(
            datei,
            Stelle::default(),
            "gestalt.stildatei",
            format!(
                "Die Stildatei „{}“ konnte nicht gelesen werden: {e}",
                pfad.display()
            ),
        )
    })?;
    let doc = crate::satzbau::analysiere(&text, &pfad.display().to_string())?;
    Ok(doc.gestaltungen)
}

pub fn waehle_start(doc: &Dokument, name: Option<&str>, datei: &str) -> Ergebnis<String> {
    match name {
        Some(n) => {
            if doc.ansichten.iter().any(|a| a.name == n) {
                Ok(n.to_string())
            } else {
                Err(Diagnose::neu(
                    datei,
                    Stelle::default(),
                    "gestalt.ansicht_unbekannt",
                    format!("Die Ansicht „{n}“ ist nicht deklariert."),
                ))
            }
        }
        None => doc
            .ansichten
            .first()
            .map(|a| a.name.clone())
            .ok_or_else(|| {
                Diagnose::neu(
                    datei,
                    Stelle::default(),
                    "gestalt.ansicht_fehlt",
                    "Die Datei enthält keine Ansicht.",
                )
            }),
    }
}

fn stilpfad(quelldatei: &Path, ansicht: &Ansicht) -> Option<PathBuf> {
    let wert = ansicht
        .eigenschaften
        .iter()
        .find(|e| e.name == "gestaltung")?;
    let text = match &wert.wert.art {
        crate::satz::Ausdruckart::Schrift(s) => s.clone(),
        _ => return None,
    };
    if text.is_empty() {
        return None;
    }
    let p = PathBuf::from(text);
    if p.is_absolute() {
        Some(p)
    } else {
        Some(quelldatei.parent().unwrap_or(Path::new(".")).join(p))
    }
}

pub fn schreibe_ir(ir: &IrDokument, pfad: &Path) -> Result<(), String> {
    let text = serde_json::to_string_pretty(ir).map_err(|e| e.to_string())?;
    if let Some(eltern) = pfad.parent() {
        if !eltern.as_os_str().is_empty() {
            std::fs::create_dir_all(eltern).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(pfad, text).map_err(|e| e.to_string())
}

pub fn lade_ir_datei(pfad: &Path) -> Result<IrDokument, String> {
    let text =
        std::fs::read_to_string(pfad).map_err(|e| format!("IR-Datei „{}“: {e}", pfad.display()))?;
    let ir: IrDokument =
        serde_json::from_str(&text).map_err(|e| format!("Die IR-Datei ist ungültig: {e}"))?;
    if ir.ir_version != IR_VERSION {
        return Err(format!(
            "IR-Version {} wird nicht unterstützt (erwartet {}).",
            ir.ir_version, IR_VERSION
        ));
    }
    if ir.ansichten.is_empty() {
        return Err("Die IR-Datei enthält keine Ansicht.".into());
    }
    if !ir.ansichten.iter().any(|a| a.name == ir.start) {
        return Err(format!(
            "Die Startseite „{}“ ist in der IR-Datei nicht enthalten.",
            ir.start
        ));
    }
    let vertraege = Vertragsregister::neu(ir.vertraege.clone());
    let doc = Dokument {
        ansichten: ir.ansichten.clone(),
        gestaltungen: ir.gestaltungen.clone(),
    };
    crate::pruefung::pruefe(&doc, &vertraege, &pfad.display().to_string())
        .map_err(|e| e.to_string())?;
    Ok(ir)
}
