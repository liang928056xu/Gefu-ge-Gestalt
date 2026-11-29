use std::collections::BTreeMap;
use std::fmt;

use crate::dezimal::Dezimal;

#[derive(Debug, Clone, PartialEq)]
pub enum Wert {
    Nichts,
    Ganz(i64),
    Dezimal(Dezimal),
    Schrift(String),
    Wahrheit(bool),
    Zeitpunkt(i64),
    Folge(Vec<Wert>),
    Struktur(Strukturwert),
    Zustand(Zustandswert),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Strukturwert {
    pub typ: String,
    pub felder: BTreeMap<String, Wert>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Zustandswert {
    pub werk: String,
    pub zustand: String,
    pub daten: BTreeMap<String, Wert>,
}

impl Wert {
    pub fn schrift(s: impl Into<String>) -> Self {
        Self::Schrift(s.into())
    }

    pub fn als_wahrheit(&self) -> Option<bool> {
        match self {
            Self::Wahrheit(b) => Some(*b),
            _ => None,
        }
    }

    pub fn als_ganz(&self) -> Option<i64> {
        match self {
            Self::Ganz(n) => Some(*n),
            _ => None,
        }
    }

    pub fn als_zahl(&self) -> Option<f64> {
        match self {
            Self::Ganz(n) => Some(*n as f64),
            Self::Dezimal(d) => Some(d.als_f64()),
            _ => None,
        }
    }

    pub fn als_dezimal(&self) -> Option<Dezimal> {
        match self {
            Self::Dezimal(d) => Some(*d),
            _ => None,
        }
    }

    pub fn als_text(&self) -> String {
        match self {
            Self::Nichts => "nichts".into(),
            Self::Ganz(n) => n.to_string(),
            Self::Dezimal(d) => d.als_text(),
            Self::Schrift(s) => s.clone(),
            Self::Wahrheit(b) => if *b { "wahr" } else { "falsch" }.into(),
            Self::Zeitpunkt(t) => t.to_string(),
            Self::Folge(werte) => {
                let innen: Vec<String> = werte.iter().map(Wert::als_text).collect();
                format!("[{}]", innen.join("; "))
            }
            Self::Struktur(s) => {
                let innen: Vec<String> = s
                    .felder
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.als_text()))
                    .collect();
                format!("{}{{{}}}", s.typ, innen.join(", "))
            }
            Self::Zustand(z) => format!("{}@{}", z.werk, z.zustand),
        }
    }

    pub fn ist_nichts(&self) -> bool {
        matches!(self, Self::Nichts)
    }

    pub fn typname(&self) -> String {
        match self {
            Self::Nichts => "Nichts".into(),
            Self::Ganz(_) => "Ganzzahl".into(),
            Self::Dezimal(_) => "Dezimalzahl".into(),
            Self::Schrift(_) => "Schrift".into(),
            Self::Wahrheit(_) => "Wahrheitswert".into(),
            Self::Zeitpunkt(_) => "Zeitpunkt".into(),
            Self::Folge(_) => "Folge".into(),
            Self::Struktur(s) => s.typ.clone(),
            Self::Zustand(z) => format!("{}@{}", z.werk, z.zustand),
        }
    }
}

impl fmt::Display for Wert {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.als_text())
    }
}

impl From<i64> for Wert {
    fn from(value: i64) -> Self {
        Self::Ganz(value)
    }
}

impl From<bool> for Wert {
    fn from(value: bool) -> Self {
        Self::Wahrheit(value)
    }
}

impl From<String> for Wert {
    fn from(value: String) -> Self {
        Self::Schrift(value)
    }
}

impl From<&str> for Wert {
    fn from(value: &str) -> Self {
        Self::Schrift(value.to_string())
    }
}
