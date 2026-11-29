use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

use serde::{Deserialize, Serialize};

use crate::stelle::{Diagnose, Ergebnis, Stelle, fehler};

pub const SKALA: i128 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Dezimal(pub i128);

impl Dezimal {
    pub const SKALA: i128 = SKALA;
}

impl Dezimal {
    pub const NULL: Self = Self(0);

    pub fn aus_text(text: &str, datei: &str, stelle: Stelle) -> Ergebnis<Self> {
        let text = text.replace('_', "");
        let (ganz, nach) = text.split_once(',').unwrap_or((&text, ""));
        if nach.len() > 4 {
            return fehler(
                datei,
                stelle,
                "typ.dezimal_zu_genau",
                "Dezimalzahlen haben höchstens vier Nachkommastellen.",
            );
        }
        let negativ = ganz.starts_with('-');
        let ganz = ganz.trim_start_matches(['-', '+']);
        if ganz.is_empty() || !ganz.chars().all(|c| c.is_ascii_digit()) {
            return fehler(
                datei,
                stelle,
                "typ.dezimal_ungueltig",
                format!("„{text}“ ist keine gültige Dezimalzahl."),
            );
        }
        let ganz_wert: i128 = ganz.parse().map_err(|_| {
            Diagnose::neu(
                datei,
                stelle,
                "typ.dezimal_bereich",
                "Der Vorkommateil liegt außerhalb des zulässigen Bereichs.",
            )
        })?;
        let mut nach_wert: i128 = if nach.is_empty() {
            0
        } else {
            nach.parse().map_err(|_| {
                Diagnose::neu(
                    datei,
                    stelle,
                    "typ.dezimal_ungueltig",
                    "Ungültiger Nachkommateil.",
                )
            })?
        };
        for _ in nach.len()..4 {
            nach_wert *= 10;
        }
        let roh = ganz_wert
            .checked_mul(SKALA)
            .and_then(|g| g.checked_add(nach_wert))
            .ok_or_else(|| {
                Diagnose::neu(
                    datei,
                    stelle,
                    "typ.dezimal_bereich",
                    "Die Dezimalzahl liegt außerhalb des zulässigen Bereichs.",
                )
            })?;
        Ok(Self(if negativ { -roh } else { roh }))
    }

    pub fn aus_ganzzahl(n: i64) -> Self {
        Self(n as i128 * SKALA)
    }

    pub fn als_f64(self) -> f64 {
        self.0 as f64 / SKALA as f64
    }

    pub fn aus_f64(wert: f64) -> Self {
        Self((wert * SKALA as f64).round() as i128)
    }

    pub fn kanonisch(self) -> String {
        let negativ = self.0 < 0;
        let abs = self.0.abs();
        let ganz = abs / SKALA;
        let nach = abs % SKALA;
        let vorzeichen = if negativ { "-" } else { "" };
        let mut s = format!("{vorzeichen}{ganz}");
        s.push(',');
        s.push_str(&format!("{nach:04}"));
        s
    }

    pub fn als_text(self) -> String {
        let negativ = self.0 < 0;
        let abs = self.0.abs();
        let ganz = abs / SKALA;
        let nach = abs % SKALA;
        if nach == 0 {
            let vorzeichen = if negativ { "-" } else { "" };
            return format!("{vorzeichen}{ganz}");
        }
        let mut nach_text = format!("{nach:04}");
        while nach_text.len() > 2 && nach_text.ends_with('0') {
            nach_text.pop();
        }
        let vorzeichen = if negativ { "-" } else { "" };
        format!("{vorzeichen}{ganz},{nach_text}")
    }

    pub fn ganzzahl_teil(self) -> i64 {
        (self.0 / SKALA) as i64
    }

    fn runden(roh: i128, divisor: i128) -> i128 {
        if divisor == 0 {
            return roh;
        }
        let negativ = (roh < 0) != (divisor < 0);
        let a = roh.abs();
        let b = divisor.abs();
        let q = a / b;
        let r = a % b;
        let q = if r * 2 >= b { q + 1 } else { q };
        if negativ { -q } else { q }
    }

    pub fn addiert(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn subtrahiert(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }

    pub fn multipliziert(self, other: Self) -> Option<Self> {
        let roh = self.0.checked_mul(other.0)?;
        Some(Self(Self::runden(roh, SKALA)))
    }

    pub fn dividiert(self, other: Self) -> Option<Self> {
        if other.0 == 0 {
            return None;
        }
        let roh = self.0.checked_mul(SKALA)?;
        Some(Self(Self::runden(roh, other.0)))
    }
}

impl fmt::Display for Dezimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.als_text())
    }
}

impl Add for Dezimal {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl Sub for Dezimal {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl Mul for Dezimal {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        self.multipliziert(rhs).unwrap_or(Self(i128::MAX))
    }
}

impl Div for Dezimal {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        self.dividiert(rhs).unwrap_or(Self(i128::MAX))
    }
}

impl Neg for Dezimal {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self(-self.0)
    }
}

impl From<i64> for Dezimal {
    fn from(value: i64) -> Self {
        Self::aus_ganzzahl(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stelle::Stelle;

    fn d(s: &str) -> Dezimal {
        Dezimal::aus_text(s, "t", Stelle::default()).unwrap()
    }

    #[test]
    fn exakte_berechnung() {
        let a = d("18,50");
        let b = d("3");
        assert_eq!(a.multipliziert(b).unwrap().als_text(), "55,50");
        assert_eq!(d("0,1").addiert(d("0,2")).unwrap().als_text(), "0,30");
    }

    #[test]
    fn rundet_kaufmaennisch() {
        assert_eq!(d("10").dividiert(d("3")).unwrap().als_text(), "3,3333");
    }
}
