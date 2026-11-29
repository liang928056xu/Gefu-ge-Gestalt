use serde::{Deserialize, Serialize};

use crate::stelle::Stelle;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Typ {
    Schrift,
    Ganzzahl,
    Dezimalzahl,
    Wahrheitswert,
    Nichts,
    Folge(Box<Typ>),
    Struktur(String),
    Farbe,
    Paar,
}

impl Typ {
    pub fn anzeige(&self) -> String {
        match self {
            Self::Schrift => "Schrift".into(),
            Self::Ganzzahl => "Ganzzahl".into(),
            Self::Dezimalzahl => "Dezimalzahl".into(),
            Self::Wahrheitswert => "Wahrheitswert".into(),
            Self::Nichts => "Nichts".into(),
            Self::Folge(t) => format!("Folge[{}]", t.anzeige()),
            Self::Struktur(s) => s.clone(),
            Self::Farbe => "Farbe".into(),
            Self::Paar => "Paar".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bindungsart {
    Einweg,
    Zweiweg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Eigenschaft {
    pub name: String,
    pub art: Bindungsart,
    pub wert: Ausdruck,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zustand {
    pub name: String,
    pub typ: Option<Typ>,
    pub wert: Ausdruck,
    pub stelle: Stelle,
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
    Schrift(String),
    Zahl(f64, String),
    Wahrheit(bool),
    Nichts,
    Name(String),
    Liste(Vec<Ausdruck>),
    Farbe(Vec<Ausdruck>),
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
    Rechnung {
        art: Rechenart,
        links: Box<Ausdruck>,
        rechts: Box<Ausdruck>,
    },
    Paar(Box<Ausdruck>, Box<Ausdruck>),
    Negation(Box<Ausdruck>),
    Nicht(Box<Ausdruck>),
}

impl Ausdruck {
    pub fn neu(art: Ausdruckart, stelle: Stelle) -> Self {
        Self { art, stelle }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Behaelterart {
    Senkrecht,
    Waagerecht,
    Raster,
    Ueberlagerung,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Steuertyp {
    Schrift,
    Taste,
    Eingabe,
    Kennwort,
    Mehrzeilig,
    Zahl,
    Auswahl,
    Kaestchen,
    Schalter,
    Schieber,
    Tabelle,
    Liste,
    Karte,
    Diagramm,
    Fortschritt,
    Bild,
    Trennlinie,
    Reiter,
    Menue,
    Seitenleiste,
    Statuszeile,
    Suche,
    Datum,
    Zeit,
    Datei,
    Leerzustand,
    Ladeanzeige,
}

impl Steuertyp {
    pub fn aus_wort(wort: &str) -> Option<Self> {
        Some(match wort {
            "schrift" => Self::Schrift,
            "taste" => Self::Taste,
            "eingabe" => Self::Eingabe,
            "kennwort" => Self::Kennwort,
            "mehrzeilig" => Self::Mehrzeilig,
            "zahl" => Self::Zahl,
            "auswahl" => Self::Auswahl,
            "kaestchen" | "kontrollkaestchen" => Self::Kaestchen,
            "schalter" => Self::Schalter,
            "schieber" => Self::Schieber,
            "tabelle" => Self::Tabelle,
            "liste" => Self::Liste,
            "karte" => Self::Karte,
            "diagramm" => Self::Diagramm,
            "fortschritt" => Self::Fortschritt,
            "bild" => Self::Bild,
            "trennlinie" => Self::Trennlinie,
            "reiter" => Self::Reiter,
            "menue" => Self::Menue,
            "seitenleiste" => Self::Seitenleiste,
            "statuszeile" => Self::Statuszeile,
            "suche" => Self::Suche,
            "datum" => Self::Datum,
            "zeit" => Self::Zeit,
            "datei" => Self::Datei,
            "leerzustand" => Self::Leerzustand,
            "ladeanzeige" => Self::Ladeanzeige,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Schrift => "schrift",
            Self::Taste => "taste",
            Self::Eingabe => "eingabe",
            Self::Kennwort => "kennwort",
            Self::Mehrzeilig => "mehrzeilig",
            Self::Zahl => "zahl",
            Self::Auswahl => "auswahl",
            Self::Kaestchen => "kaestchen",
            Self::Schalter => "schalter",
            Self::Schieber => "schieber",
            Self::Tabelle => "tabelle",
            Self::Liste => "liste",
            Self::Karte => "karte",
            Self::Diagramm => "diagramm",
            Self::Fortschritt => "fortschritt",
            Self::Bild => "bild",
            Self::Trennlinie => "trennlinie",
            Self::Reiter => "reiter",
            Self::Menue => "menue",
            Self::Seitenleiste => "seitenleiste",
            Self::Statuszeile => "statuszeile",
            Self::Suche => "suche",
            Self::Datum => "datum",
            Self::Zeit => "zeit",
            Self::Datei => "datei",
            Self::Leerzustand => "leerzustand",
            Self::Ladeanzeige => "ladeanzeige",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Knotenart {
    Behaelter(Behaelterart),
    Steuer(Steuertyp),
    Wenn { bedingung: Ausdruck },
    Wiederhole { name: String, quelle: Ausdruck },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Knoten {
    pub art: Knotenart,
    pub name: Option<String>,
    pub eigenschaften: Vec<Eigenschaft>,
    pub ereignisse: Vec<Ereignis>,
    pub kinder: Vec<Knoten>,
    #[serde(default)]
    pub sonst: Vec<Knoten>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ereignis {
    pub name: String,
    pub aktionen: Vec<Aktion>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Aktion {
    Anfordern {
        dienst: String,
        zugang: String,
        parameter: Vec<(String, Ausdruck)>,
        empfangen: Option<String>,
        fehler: Option<String>,
        danach: Vec<Aktion>,
        stelle: Stelle,
    },
    Setze {
        name: String,
        wert: Ausdruck,
        stelle: Stelle,
    },
    Wechseln {
        seite: String,
        parameter: Vec<(String, Ausdruck)>,
        stelle: Stelle,
    },
    FensterSchliessen {
        stelle: Stelle,
    },
    Ergebnis {
        wert: Ausdruck,
        stelle: Stelle,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ansicht {
    pub name: String,
    pub eigenschaften: Vec<Eigenschaft>,
    pub zustaende: Vec<Zustand>,
    pub ereignisse: Vec<Ereignis>,
    pub kinder: Vec<Knoten>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stilregel {
    pub name: String,
    pub eigenschaften: Vec<Eigenschaft>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gestaltung {
    pub name: String,
    pub regeln: Vec<Stilregel>,
    pub stelle: Stelle,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Dokument {
    pub ansichten: Vec<Ansicht>,
    pub gestaltungen: Vec<Gestaltung>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IrDokument {
    pub ir_version: u32,
    pub sprachversion: String,
    pub ansichten: Vec<Ansicht>,
    pub start: String,
    pub gestaltungen: Vec<Gestaltung>,
    #[serde(default)]
    pub vertraege: Vec<gemeinsam::Schnittstellenvertrag>,
}
