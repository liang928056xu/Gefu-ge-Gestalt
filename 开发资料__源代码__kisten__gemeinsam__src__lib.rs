//! Gemeinsame Infrastruktur der beiden Sprachen.
//!
//! Dieser Baustein enthält ausschließlich das Drahtformat und Versionsangaben.
//! Er enthält weder Lexer noch Parser noch Ausführungssemantik einer Sprache.

use serde::{Deserialize, Serialize};

pub const SPRACHVERSION_GEFUEGE: &str = "0.1.0";
pub const SPRACHVERSION_GESTALT: &str = "0.1.0";
pub const PROTOKOLLVERSION: u32 = 1;
pub const VERTRAGSVERSION: u32 = 1;

pub mod fehlerart {
    pub const EINGABE: &str = "eingabe.ungueltig";
    pub const DATENBANK: &str = "datenbank.fehler";
    pub const DATENBANK_KONFLIKT: &str = "datenbank.konflikt";
    pub const NETZWERK: &str = "netzwerk.fehler";
    pub const BERECHTIGUNG: &str = "berechtigung.verweigert";
    pub const ANMELDUNG: &str = "berechtigung.anmeldung";
    pub const ZUSTAND: &str = "zustand.uebergang_abgelehnt";
    pub const VERTRAG: &str = "vertrag.invariante";
    pub const NICHT_GEFUNDEN: &str = "ressource.nicht_gefunden";
    pub const INTERN: &str = "intern.fehler";
}

/// Ein typisierter Aufruf einer Gefüge-Schnittstelle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aufruf {
    pub protokoll: u32,
    pub schnittstelle: String,
    pub zugang: String,
    #[serde(default)]
    pub parameter: serde_json::Value,
    #[serde(default)]
    pub sitzung: Option<String>,
}

impl Aufruf {
    pub fn neu(
        schnittstelle: impl Into<String>,
        zugang: impl Into<String>,
        parameter: serde_json::Value,
        sitzung: Option<String>,
    ) -> Self {
        Self {
            protokoll: PROTOKOLLVERSION,
            schnittstelle: schnittstelle.into(),
            zugang: zugang.into(),
            parameter,
            sitzung,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fehler {
    pub art: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Antwort {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daten: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fehler: Option<Fehler>,
}

impl Antwort {
    pub fn erfolg(daten: serde_json::Value) -> Self {
        Self {
            ok: true,
            daten: Some(daten),
            fehler: None,
        }
    }

    pub fn fehler(art: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            ok: false,
            daten: None,
            fehler: Some(Fehler {
                art: art.into(),
                text: text.into(),
            }),
        }
    }
}

/// Typbeschreibung in einem Schnittstellenvertrag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "art", rename_all = "snake_case")]
pub enum Vertragstyp {
    Ganzzahl,
    Dezimalzahl,
    Schrift,
    Wahrheitswert,
    Nichts,
    Zeitpunkt,
    Folge {
        element: Box<Vertragstyp>,
    },
    Paar {
        erstes: Box<Vertragstyp>,
        zweites: Box<Vertragstyp>,
    },
    Vielleicht {
        innen: Box<Vertragstyp>,
    },
    Struktur {
        name: String,
    },
    Zustand {
        werk: String,
        zustand: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vertragsparameter {
    pub name: String,
    pub typ: Vertragstyp,
    #[serde(default)]
    pub optional: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vertragszugang {
    pub name: String,
    pub parameter: Vec<Vertragsparameter>,
    pub ergebnis: Vertragstyp,
    #[serde(default)]
    pub anmeldung: bool,
    #[serde(default)]
    pub rollen: Vec<String>,
    #[serde(default = "standard_zeitlimit")]
    pub zeitlimit_ms: u64,
    #[serde(default)]
    pub fehler: Vec<String>,
}

fn standard_zeitlimit() -> u64 {
    30_000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Strukturvertrag {
    pub name: String,
    pub felder: Vec<Vertragsparameter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schnittstellenvertrag {
    pub vertragsversion: u32,
    pub protokollversion: u32,
    pub name: String,
    pub zugang: Vec<Vertragszugang>,
    pub strukturen: Vec<Strukturvertrag>,
}

impl Schnittstellenvertrag {
    pub fn zugang(&self, name: &str) -> Option<&Vertragszugang> {
        self.zugang.iter().find(|z| z.name == name)
    }
}

/// Metadaten einer Projektdatei.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vorhaben {
    pub name: String,
    pub version: String,
    pub sprache_gefuege: String,
    pub sprache_gestalt: String,
    #[serde(default)]
    pub hintergrund: Vec<String>,
    #[serde(default)]
    pub oberflaeche: Vec<String>,
    #[serde(default)]
    pub vertraege: Vec<String>,
}

pub fn json_escape(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string())
}
