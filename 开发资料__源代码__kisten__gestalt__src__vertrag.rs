use std::collections::HashMap;
use std::path::Path;

use gemeinsam::{Schnittstellenvertrag, Vertragstyp};

use crate::satz::Typ;
use crate::stelle::{Diagnose, Ergebnis, Stelle};

#[derive(Debug, Clone, Default)]
pub struct Vertragsregister {
    pub vertraege: Vec<Schnittstellenvertrag>,
    strukturen: HashMap<String, HashMap<String, Typ>>,
}

impl Vertragsregister {
    pub fn neu(vertraege: Vec<Schnittstellenvertrag>) -> Self {
        let mut strukturen = HashMap::new();
        for v in &vertraege {
            for s in &v.strukturen {
                let felder = s
                    .felder
                    .iter()
                    .map(|f| (f.name.clone(), typ_aus_vertrag(&f.typ)))
                    .collect();
                strukturen.insert(s.name.clone(), felder);
            }
        }
        Self {
            vertraege,
            strukturen,
        }
    }

    pub fn aus_verzeichnis(verzeichnis: impl AsRef<Path>) -> Result<Self, String> {
        let mut vertraege = Vec::new();
        let pfad = verzeichnis.as_ref();
        if !pfad.exists() {
            return Ok(Self::default());
        }
        let eintraege = std::fs::read_dir(pfad)
            .map_err(|e| format!("Vertragsverzeichnis „{}“: {e}", pfad.display()))?;
        for eintrag in eintraege {
            let pfad = eintrag.map_err(|e| e.to_string())?.path();
            if !pfad
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.ends_with(".schnittstellen.json"))
            {
                continue;
            }
            let text = std::fs::read_to_string(&pfad)
                .map_err(|e| format!("Vertrag „{}“: {e}", pfad.display()))?;
            let vertrag: Schnittstellenvertrag = serde_json::from_str(&text)
                .map_err(|e| format!("Vertrag „{}“ ist ungültig: {e}", pfad.display()))?;
            vertraege.push(vertrag);
        }
        Ok(Self::neu(vertraege))
    }

    pub fn zugang(&self, dienst: &str, zugang: &str) -> Option<&gemeinsam::Vertragszugang> {
        let v = self.vertraege.iter().find(|v| v.name == dienst)?;
        v.zugang(zugang)
    }

    pub fn struktur(&self, name: &str) -> Option<&HashMap<String, Typ>> {
        self.strukturen.get(name)
    }

    pub fn strukturen_namen(&self) -> impl Iterator<Item = &String> {
        self.strukturen.keys()
    }

    pub fn hat_sitzung(&self) -> bool {
        true
    }
}

pub fn typ_aus_vertrag(typ: &Vertragstyp) -> Typ {
    match typ {
        Vertragstyp::Ganzzahl => Typ::Ganzzahl,
        Vertragstyp::Dezimalzahl => Typ::Dezimalzahl,
        Vertragstyp::Schrift => Typ::Schrift,
        Vertragstyp::Wahrheitswert => Typ::Wahrheitswert,
        Vertragstyp::Nichts => Typ::Nichts,
        Vertragstyp::Zeitpunkt => Typ::Ganzzahl,
        Vertragstyp::Folge { element } => Typ::Folge(Box::new(typ_aus_vertrag(element))),
        Vertragstyp::Paar { .. } => Typ::Paar,
        Vertragstyp::Vielleicht { innen } => typ_aus_vertrag(innen),
        Vertragstyp::Struktur { name } => Typ::Struktur(name.clone()),
        Vertragstyp::Zustand { .. } => Typ::Struktur("Zustandswert".into()),
    }
}

pub fn lade_vertraege(verzeichnis: Option<&Path>, datei: &str) -> Ergebnis<Vertragsregister> {
    let verzeichnis = verzeichnis
        .map(|p| p.to_path_buf())
        .or_else(|| {
            let mut p = Path::new(datei).parent()?.to_path_buf();
            loop {
                let kandidat = p.join("vertraege");
                if kandidat.is_dir() {
                    return Some(kandidat);
                }
                if !p.pop() {
                    return None;
                }
            }
        })
        .unwrap_or_else(|| Path::new("vertraege").to_path_buf());
    Vertragsregister::aus_verzeichnis(&verzeichnis)
        .map_err(|e| Diagnose::neu(datei, Stelle::default(), "gestalt.vertraege", e))
}
