use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::stelle::Stelle;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Typ {
    Ganzzahl,
    Dezimalzahl,
    Schrift,
    Wahrheitswert,
    Nichts,
    Zeitpunkt,
    Datenbank,
    Folge(Box<Typ>),
    Paar(Box<Typ>, Box<Typ>),
    Vielleicht(Box<Typ>),
    Benannt(String),
    Zustandlich(String, String),
    Unbekannt,
}

impl Typ {
    pub fn anzeige(&self) -> String {
        match self {
            Self::Ganzzahl => "Ganzzahl".into(),
            Self::Dezimalzahl => "Dezimalzahl".into(),
            Self::Schrift => "Schrift".into(),
            Self::Wahrheitswert => "Wahrheitswert".into(),
            Self::Nichts => "Nichts".into(),
            Self::Zeitpunkt => "Zeitpunkt".into(),
            Self::Datenbank => "Datenbank".into(),
            Self::Folge(t) => format!("Folge[{}]", t.anzeige()),
            Self::Paar(a, b) => format!("Paar[{}, {}]", a.anzeige(), b.anzeige()),
            Self::Vielleicht(t) => format!("Vielleicht[{}]", t.anzeige()),
            Self::Benannt(n) => n.clone(),
            Self::Zustandlich(w, z) => format!("{w}@{z}"),
            Self::Unbekannt => "Unbekannt".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rechenart {
    Plus,
    Minus,
    Mal,
    Geteilt,
    Rest,
    Gleich,
    Ungleich,
    Kleiner,
    KleinerGleich,
    Groesser,
    GroesserGleich,
    Und,
    Oder,
}

impl Rechenart {
    pub fn text(self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Mal => "*",
            Self::Geteilt => "/",
            Self::Rest => "%",
            Self::Gleich => "=",
            Self::Ungleich => "<>",
            Self::Kleiner => "<",
            Self::KleinerGleich => "<=",
            Self::Groesser => ">",
            Self::GroesserGleich => ">=",
            Self::Und => "und",
            Self::Oder => "oder",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ausdruck {
    pub art: Ausdruckart,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Ausdruckart {
    Ganzzahl(i64),
    Dezimalzahl(String),
    Schrift(String),
    Wahrheit(bool),
    Nichts,
    Folge(Vec<Ausdruck>),
    Name(String),
    Aufruf {
        name: String,
        argumente: Vec<Ausdruck>,
    },
    Feld {
        basis: Box<Ausdruck>,
        name: String,
    },
    Index {
        basis: Box<Ausdruck>,
        index: Box<Ausdruck>,
    },
    Struktur {
        name: String,
        felder: Vec<(String, Ausdruck)>,
    },
    Zustandsbau {
        werk: String,
        zustand: String,
        felder: Vec<(String, Ausdruck)>,
    },
    Negation(Box<Ausdruck>),
    Nicht(Box<Ausdruck>),
    Rechnung {
        art: Rechenart,
        links: Box<Ausdruck>,
        rechts: Box<Ausdruck>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vertragsart {
    Vorbedingung,
    Nachbedingung,
    Invariante,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vertragsregel {
    pub art: Vertragsart,
    pub ausdruck: Ausdruck,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feld {
    pub name: String,
    pub typ: Typ,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tabellenfeld {
    pub name: String,
    pub typ: Typ,
    pub schluessel: bool,
    pub eindeutig: bool,
    pub optional: bool,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struktur {
    pub name: String,
    pub felder: Vec<Feld>,
    pub bedingungen: Vec<Ausdruck>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tabelle {
    pub name: String,
    pub felder: Vec<Tabellenfeld>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    pub typ: Typ,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prozedur {
    pub name: String,
    pub parameter: Vec<Parameter>,
    pub ergebnis: Option<Typ>,
    pub vertrag: Vec<Vertragsregel>,
    pub rumpf: Block,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Werk {
    pub name: String,
    pub rumpf: Block,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zustandswerk {
    pub name: String,
    pub zustaende: Vec<String>,
    #[serde(default)]
    pub zustandsdaten: BTreeMap<String, Vec<Feld>>,
    pub anfang: String,
    pub ende: String,
    pub wechsel: Vec<Wechsel>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wechsel {
    pub von: String,
    pub nach: String,
    pub voraussetzung: Option<String>,
    pub ausfuehren: Option<String>,
    pub eintritt: Option<Block>,
    pub austritt: Option<Block>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zugang {
    pub name: String,
    pub parameter: Vec<Parameter>,
    pub ergebnis: Typ,
    pub anmeldung: bool,
    pub rollen: Vec<String>,
    pub zeitlimit_ms: u64,
    pub rumpf: Option<Block>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schnittstelle {
    pub name: String,
    pub zugaenge: Vec<Zugang>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dienst {
    pub name: String,
    pub zugaenge: Vec<Zugang>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Import {
    pub pfad: String,
    pub name: Option<String>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Programm {
    pub datei: String,
    pub importe: Vec<Import>,
    pub strukturen: Vec<Struktur>,
    pub tabellen: Vec<Tabelle>,
    pub prozeduren: Vec<Prozedur>,
    pub werke: Vec<Werk>,
    pub zustandswerke: Vec<Zustandswerk>,
    pub schnittstellen: Vec<Schnittstelle>,
    pub dienste: Vec<Dienst>,
}

impl Programm {
    pub fn leer(datei: impl Into<String>) -> Self {
        Self {
            datei: datei.into(),
            importe: Vec::new(),
            strukturen: Vec::new(),
            tabellen: Vec::new(),
            prozeduren: Vec::new(),
            werke: Vec::new(),
            zustandswerke: Vec::new(),
            schnittstellen: Vec::new(),
            dienste: Vec::new(),
        }
    }

    pub fn struktur(&self, name: &str) -> Option<&Struktur> {
        self.strukturen.iter().find(|s| s.name == name)
    }

    pub fn tabelle(&self, name: &str) -> Option<&Tabelle> {
        self.tabellen.iter().find(|t| t.name == name)
    }

    pub fn prozedur(&self, name: &str) -> Option<&Prozedur> {
        self.prozeduren.iter().find(|p| p.name == name)
    }

    pub fn werk(&self, name: &str) -> Option<&Werk> {
        self.werke.iter().find(|w| w.name == name)
    }

    pub fn zustandswerk(&self, name: &str) -> Option<&Zustandswerk> {
        self.zustandswerke.iter().find(|z| z.name == name)
    }

    pub fn dienst(&self, name: &str) -> Option<&Dienst> {
        self.dienste.iter().find(|d| d.name == name)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub anweisungen: Vec<Anweisung>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anweisung {
    pub art: Anweisungsart,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Anweisungsart {
    Deklaration {
        name: String,
        typ: Option<Typ>,
        wert: Ausdruck,
        fest: bool,
    },
    Zuweisung {
        name: String,
        wert: Ausdruck,
    },
    Ausgabe(Ausdruck),
    Ergebnis(Option<Ausdruck>),
    Wenn {
        zweige: Vec<(Ausdruck, Block)>,
        sonst: Option<Block>,
    },
    Solange {
        bedingung: Ausdruck,
        rumpf: Block,
    },
    Fuer {
        name: String,
        quelle: Ausdruck,
        rumpf: Block,
    },
    Versuch {
        rumpf: Block,
        fehlername: String,
        fang: Block,
    },
    Wirf(Ausdruck),
    Uebergang {
        name: String,
        nach: String,
    },
    Ausdruck(Ausdruck),
}

impl Ausdruck {
    pub fn neu(art: Ausdruckart, stelle: Stelle) -> Self {
        Self { art, stelle }
    }
}

impl Anweisung {
    pub fn neu(art: Anweisungsart, stelle: Stelle) -> Self {
        Self { art, stelle }
    }
}

impl Block {
    pub fn neu(anweisungen: Vec<Anweisung>, stelle: Stelle) -> Self {
        Self {
            anweisungen,
            stelle,
        }
    }
}
