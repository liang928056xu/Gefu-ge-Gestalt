use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Stelle {
    pub zeile: usize,
    pub spalte: usize,
    pub versatz: usize,
}

impl Stelle {
    pub fn neu(zeile: usize, spalte: usize, versatz: usize) -> Self {
        Self {
            zeile,
            spalte,
            versatz,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Diagnose {
    pub datei: String,
    pub stelle: Stelle,
    pub code: String,
    pub text: String,
}

impl Diagnose {
    pub fn neu(
        datei: impl Into<String>,
        stelle: Stelle,
        code: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            datei: datei.into(),
            stelle,
            code: code.into(),
            text: text.into(),
        }
    }
}

impl fmt::Display for Diagnose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: fehler[{}]: {}",
            self.datei, self.stelle.zeile, self.stelle.spalte, self.code, self.text
        )
    }
}

impl std::error::Error for Diagnose {}

pub type Ergebnis<T> = Result<T, Diagnose>;

pub fn fehler<T>(
    datei: &str,
    stelle: Stelle,
    code: impl Into<String>,
    text: impl Into<String>,
) -> Ergebnis<T> {
    Err(Diagnose::neu(datei, stelle, code, text))
}
