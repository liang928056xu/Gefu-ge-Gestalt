use std::collections::BTreeMap;

use crate::satz::{Ausdruck, Ausdruckart, Rechenart};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Farbe {
    pub rot: u8,
    pub gruen: u8,
    pub blau: u8,
    pub alpha: u8,
}

impl Farbe {
    pub fn neu(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self {
            rot: r.clamp(0.0, 255.0) as u8,
            gruen: g.clamp(0.0, 255.0) as u8,
            blau: b.clamp(0.0, 255.0) as u8,
            alpha: a.clamp(0.0, 255.0) as u8,
        }
    }

    pub fn mit_alpha(&self, alpha: u8) -> Self {
        Self { alpha, ..*self }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Wert {
    Nichts,
    Schrift(String),
    Ganz(i64),
    Dezimal(f64),
    Wahrheit(bool),
    Folge(Vec<Wert>),
    Objekt(BTreeMap<String, Wert>),
    Farbe(Farbe),
    Paar(f64, f64),
}

impl Wert {
    pub fn als_text(&self) -> String {
        match self {
            Self::Nichts => String::new(),
            Self::Schrift(s) => s.clone(),
            Self::Ganz(n) => n.to_string(),
            Self::Dezimal(d) => {
                let mut s = format!("{d:.4}");
                while s.contains('.') && s.ends_with('0') {
                    s.pop();
                }
                if s.ends_with('.') {
                    s.pop();
                }
                s.replace('.', ",")
            }
            Self::Wahrheit(b) => if *b { "wahr" } else { "falsch" }.into(),
            Self::Folge(f) => f.iter().map(Wert::als_text).collect::<Vec<_>>().join(", "),
            Self::Objekt(_) => "[Objekt]".into(),
            Self::Farbe(_) => "[Farbe]".into(),
            Self::Paar(a, b) => format!("{a} × {b}"),
        }
    }

    pub fn als_zahl(&self) -> Option<f64> {
        match self {
            Self::Ganz(n) => Some(*n as f64),
            Self::Dezimal(d) => Some(*d),
            Self::Schrift(s) => s.replace(',', ".").parse().ok(),
            _ => None,
        }
    }

    pub fn als_ganz(&self) -> Option<i64> {
        match self {
            Self::Ganz(n) => Some(*n),
            Self::Dezimal(d) => Some(*d as i64),
            Self::Schrift(s) => s.parse().ok(),
            _ => None,
        }
    }

    pub fn als_bool(&self) -> Option<bool> {
        match self {
            Self::Wahrheit(b) => Some(*b),
            _ => None,
        }
    }

    pub fn als_folge(&self) -> Option<&[Wert]> {
        match self {
            Self::Folge(f) => Some(f),
            _ => None,
        }
    }

    pub fn feld(&self, name: &str) -> Option<Wert> {
        match self {
            Self::Objekt(o) => o.get(name).cloned(),
            _ => None,
        }
    }

    pub fn aus_json(v: &serde_json::Value) -> Self {
        match v {
            serde_json::Value::Null => Self::Nichts,
            serde_json::Value::Bool(b) => Self::Wahrheit(*b),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    Self::Ganz(i)
                } else {
                    Self::Dezimal(n.as_f64().unwrap_or(0.0))
                }
            }
            serde_json::Value::String(s) => {
                if let Ok(i) = s.parse::<i64>() {
                    Self::Ganz(i)
                } else if let Ok(d) = s.replace(',', ".").parse::<f64>() {
                    if s.chars()
                        .all(|c| c.is_ascii_digit() || c == '-' || c == '.' || c == ',')
                    {
                        Self::Dezimal(d)
                    } else {
                        Self::Schrift(s.clone())
                    }
                } else {
                    Self::Schrift(s.clone())
                }
            }
            serde_json::Value::Array(a) => Self::Folge(a.iter().map(Self::aus_json).collect()),
            serde_json::Value::Object(o) => Self::Objekt(
                o.iter()
                    .map(|(k, v)| (k.clone(), Self::aus_json(v)))
                    .collect(),
            ),
        }
    }

    pub fn nach_json(&self) -> serde_json::Value {
        use serde_json::Value as J;
        match self {
            Self::Nichts => J::Null,
            Self::Schrift(s) => J::String(s.clone()),
            Self::Ganz(n) => J::from(*n),
            Self::Dezimal(d) => J::from(*d),
            Self::Wahrheit(b) => J::Bool(*b),
            Self::Folge(f) => J::Array(f.iter().map(Wert::nach_json).collect()),
            Self::Objekt(o) => {
                J::Object(o.iter().map(|(k, v)| (k.clone(), v.nach_json())).collect())
            }
            Self::Farbe(_) | Self::Paar(_, _) => J::String(self.als_text()),
        }
    }
}

pub struct Umgebung<'a> {
    pub werte: &'a BTreeMap<String, Wert>,
    pub lokal: Vec<BTreeMap<String, Wert>>,
}

impl<'a> Umgebung<'a> {
    pub fn neu(werte: &'a BTreeMap<String, Wert>) -> Self {
        Self {
            werte,
            lokal: Vec::new(),
        }
    }

    pub fn oeffne(&mut self) {
        self.lokal.push(BTreeMap::new());
    }

    pub fn schliesse(&mut self) {
        self.lokal.pop();
    }

    pub fn definiere(&mut self, name: &str, wert: Wert) {
        if let Some(e) = self.lokal.last_mut() {
            e.insert(name.to_string(), wert);
        }
    }

    pub fn suche(&self, name: &str) -> Option<&Wert> {
        self.lokal
            .iter()
            .rev()
            .find_map(|e| e.get(name))
            .or_else(|| self.werte.get(name))
    }
}

pub fn werte(a: &Ausdruck, umgebung: &Umgebung) -> Result<Wert, String> {
    match &a.art {
        Ausdruckart::Schrift(s) => Ok(Wert::Schrift(s.clone())),
        Ausdruckart::Zahl(z, _) => {
            if z.fract() == 0.0 {
                Ok(Wert::Ganz(*z as i64))
            } else {
                Ok(Wert::Dezimal(*z))
            }
        }
        Ausdruckart::Wahrheit(b) => Ok(Wert::Wahrheit(*b)),
        Ausdruckart::Nichts => Ok(Wert::Nichts),
        Ausdruckart::Name(n) => umgebung
            .suche(n)
            .cloned()
            .ok_or_else(|| format!("Der Name „{n}“ ist nicht bekannt.")),
        Ausdruckart::Liste(werte_a) => {
            let mut out = Vec::new();
            for x in werte_a {
                out.push(werte(x, umgebung)?);
            }
            Ok(Wert::Folge(out))
        }
        Ausdruckart::Farbe(kanäle) => {
            let mut v = Vec::new();
            for k in kanäle {
                v.push(
                    werte(k, umgebung)?
                        .als_zahl()
                        .ok_or_else(|| "Farbkanal muss eine Zahl sein.".to_string())?,
                );
            }
            Ok(Wert::Farbe(Farbe::neu(
                v[0],
                v[1],
                v[2],
                v.get(3).copied().unwrap_or(255.0),
            )))
        }
        Ausdruckart::Paar(x, y) => Ok(Wert::Paar(
            werte(x, umgebung)?
                .als_zahl()
                .ok_or_else(|| "Paar erwartet Zahlen.".to_string())?,
            werte(y, umgebung)?
                .als_zahl()
                .ok_or_else(|| "Paar erwartet Zahlen.".to_string())?,
        )),
        Ausdruckart::Aufruf { name, argumente } => {
            let mut args = Vec::new();
            for x in argumente {
                args.push(werte(x, umgebung)?);
            }
            rufe(name, &args)
        }
        Ausdruckart::Feld { basis, name } => {
            let b = werte(basis, umgebung)?;
            b.feld(name)
                .ok_or_else(|| format!("Das Feld „{name}“ ist nicht vorhanden."))
        }
        Ausdruckart::Index { basis, index } => {
            let b = werte(basis, umgebung)?;
            let i = werte(index, umgebung)?
                .als_ganz()
                .ok_or_else(|| "Index muss Ganzzahl sein.".to_string())?;
            match b {
                Wert::Folge(f) => f
                    .get(i.max(0) as usize)
                    .cloned()
                    .ok_or_else(|| "Index außerhalb der Folge.".to_string()),
                Wert::Schrift(s) => Ok(Wert::Schrift(
                    s.chars()
                        .nth(i.max(0) as usize)
                        .map(|c| c.to_string())
                        .unwrap_or_default(),
                )),
                _ => Err("Der Wert ist nicht indexierbar.".into()),
            }
        }
        Ausdruckart::Negation(x) => {
            let w = werte(x, umgebung)?;
            match w {
                Wert::Ganz(n) => Ok(Wert::Ganz(-n)),
                Wert::Dezimal(d) => Ok(Wert::Dezimal(-d)),
                _ => Err("Negation erwartet eine Zahl.".into()),
            }
        }
        Ausdruckart::Nicht(x) => {
            let w = werte(x, umgebung)?;
            Ok(Wert::Wahrheit(!w.als_bool().unwrap_or(false)))
        }
        Ausdruckart::Rechnung { art, links, rechts } => {
            if *art == Rechenart::Und {
                let l = werte(links, umgebung)?;
                if !l.als_bool().unwrap_or(false) {
                    return Ok(Wert::Wahrheit(false));
                }
                return Ok(Wert::Wahrheit(
                    werte(rechts, umgebung)?.als_bool().unwrap_or(false),
                ));
            }
            if *art == Rechenart::Oder {
                let l = werte(links, umgebung)?;
                if l.als_bool().unwrap_or(false) {
                    return Ok(Wert::Wahrheit(true));
                }
                return Ok(Wert::Wahrheit(
                    werte(rechts, umgebung)?.als_bool().unwrap_or(false),
                ));
            }
            let l = werte(links, umgebung)?;
            let r = werte(rechts, umgebung)?;
            rechne(*art, l, r)
        }
    }
}

fn rechne(art: Rechenart, l: Wert, r: Wert) -> Result<Wert, String> {
    use Rechenart::*;
    match art {
        Plus => match (&l, &r) {
            (Wert::Schrift(a), Wert::Schrift(b)) => Ok(Wert::Schrift(format!("{a}{b}"))),
            _ => {
                if matches!((&l, &r), (Wert::Ganz(_), Wert::Ganz(_))) {
                    let a = l.als_ganz().unwrap();
                    let b = r.als_ganz().unwrap();
                    a.checked_add(b)
                        .map(Wert::Ganz)
                        .ok_or_else(|| "Zahlüberlauf.".into())
                } else {
                    Ok(Wert::Dezimal(
                        l.als_zahl().ok_or_else(|| "Zahl erwartet.".to_string())?
                            + r.als_zahl().ok_or_else(|| "Zahl erwartet.".to_string())?,
                    ))
                }
            }
        },
        Minus | Mal | Geteilt | Rest => {
            let a = l.als_zahl().ok_or_else(|| "Zahl erwartet.".to_string())?;
            let b = r.als_zahl().ok_or_else(|| "Zahl erwartet.".to_string())?;
            if art == Geteilt && b == 0.0 {
                return Err("Division durch null.".into());
            }
            let wert = match art {
                Minus => a - b,
                Mal => a * b,
                Geteilt => a / b,
                Rest => a % b,
                _ => unreachable!(),
            };
            if matches!((&l, &r), (Wert::Ganz(_), Wert::Ganz(_)))
                && matches!(art, Minus | Mal)
                && wert.fract() == 0.0
            {
                Ok(Wert::Ganz(wert as i64))
            } else {
                Ok(Wert::Dezimal(wert))
            }
        }
        Gleich | Ungleich | Kleiner | KleinerGleich | Groesser | GroesserGleich => {
            let ord = match (&l, &r) {
                (Wert::Schrift(a), Wert::Schrift(b)) => a.cmp(b),
                _ => {
                    let a = l
                        .als_zahl()
                        .ok_or_else(|| "Vergleich nicht möglich.".to_string())?;
                    let b = r
                        .als_zahl()
                        .ok_or_else(|| "Vergleich nicht möglich.".to_string())?;
                    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
                }
            };
            let wert = match art {
                Gleich => l == r || l.als_text() == r.als_text(),
                Ungleich => !(l == r || l.als_text() == r.als_text()),
                Kleiner => ord == std::cmp::Ordering::Less,
                KleinerGleich => ord != std::cmp::Ordering::Greater,
                Groesser => ord == std::cmp::Ordering::Greater,
                GroesserGleich => ord != std::cmp::Ordering::Less,
                _ => unreachable!(),
            };
            Ok(Wert::Wahrheit(wert))
        }
        Und | Oder => unreachable!(),
    }
}

fn rufe(name: &str, args: &[Wert]) -> Result<Wert, String> {
    match name {
        "länge" => match args.first() {
            Some(Wert::Schrift(s)) => Ok(Wert::Ganz(s.chars().count() as i64)),
            Some(Wert::Folge(f)) => Ok(Wert::Ganz(f.len() as i64)),
            _ => Err("länge erwartet Schrift oder Folge.".into()),
        },
        "text" => Ok(Wert::Schrift(
            args.first().map(Wert::als_text).unwrap_or_default(),
        )),
        "ganzzahl" => Ok(Wert::Ganz(
            args.first().and_then(Wert::als_ganz).unwrap_or(0),
        )),
        "dezimal" => Ok(Wert::Dezimal(
            args.first().and_then(Wert::als_zahl).unwrap_or(0.0),
        )),
        "runde" | "aufrunden" | "abrunden" => {
            let x = args.first().and_then(Wert::als_zahl).unwrap_or(0.0);
            Ok(Wert::Ganz(match name {
                "aufrunden" => x.ceil() as i64,
                "abrunden" => x.floor() as i64,
                _ => x.round() as i64,
            }))
        }
        "obergrenze" => Ok(Wert::Ganz(
            args.first().and_then(Wert::als_zahl).unwrap_or(0.0).ceil() as i64,
        )),
        "untergrenze" => Ok(Wert::Ganz(
            args.first().and_then(Wert::als_zahl).unwrap_or(0.0).floor() as i64,
        )),
        "groß" => Ok(Wert::Schrift(
            args.first()
                .map(Wert::als_text)
                .unwrap_or_default()
                .to_uppercase(),
        )),
        "klein" => Ok(Wert::Schrift(
            args.first()
                .map(Wert::als_text)
                .unwrap_or_default()
                .to_lowercase(),
        )),
        "enthält" => Ok(Wert::Wahrheit(
            args.first()
                .map(Wert::als_text)
                .unwrap_or_default()
                .contains(&args.get(1).map(Wert::als_text).unwrap_or_default()),
        )),
        "verbinde" => {
            let teile = match args.first() {
                Some(Wert::Folge(f)) => f.iter().map(Wert::als_text).collect::<Vec<_>>(),
                _ => vec![],
            };
            let sep = args.get(1).map(Wert::als_text).unwrap_or_default();
            Ok(Wert::Schrift(teile.join(&sep)))
        }
        "summe" | "mittelwert" | "minimum" | "maximum" => {
            let zahlen: Vec<f64> = args
                .first()
                .and_then(Wert::als_folge)
                .unwrap_or(&[])
                .iter()
                .filter_map(Wert::als_zahl)
                .collect();
            if zahlen.is_empty() {
                return Ok(Wert::Ganz(0));
            }
            let summe: f64 = zahlen.iter().sum();
            let wert = match name {
                "summe" => summe,
                "mittelwert" => summe / zahlen.len() as f64,
                "minimum" => zahlen.iter().cloned().fold(f64::INFINITY, f64::min),
                _ => zahlen.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            };
            if zahlen.iter().all(|z| z.fract() == 0.0) && name != "mittelwert" {
                Ok(Wert::Ganz(wert as i64))
            } else {
                Ok(Wert::Dezimal(wert))
            }
        }
        "jetzt" => Ok(Wert::Ganz(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0),
        )),
        _ => Err(format!("Die Funktion „{name}“ ist nicht bekannt.")),
    }
}
