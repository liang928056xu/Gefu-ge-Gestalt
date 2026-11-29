use unicode_normalization::UnicodeNormalization;

use crate::stelle::{Ergebnis, Stelle, fehler};

#[derive(Debug, Clone, PartialEq)]
pub enum Tokenart {
    Wort(String),
    Schrift(String),
    Zahl(f64, String),
    PfeilLinks,
    PfeilBeides,
    PfeilRechts,
    Kreuz,
    LinkeEck,
    RechteEck,
    LinkeKlammer,
    RechteKlammer,
    Semikolon,
    Komma,
    Punkt,
    Doppelpunkt,
    Gleich,
    Ungleich,
    Kleiner,
    Groesser,
    KleinerGleich,
    GroesserGleich,
    Plus,
    Minus,
    Stern,
    Schraegstrich,
    Prozent,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub art: Tokenart,
    pub stelle: Stelle,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Zeile {
    pub einzug: usize,
    pub nummer: usize,
    pub tokens: Vec<Token>,
}

impl Zeile {
    pub fn erstes_wort(&self) -> Option<&str> {
        match self.tokens.first().map(|t| &t.art) {
            Some(Tokenart::Wort(w)) => Some(w.as_str()),
            _ => None,
        }
    }

    pub fn ist_leer(&self) -> bool {
        self.tokens.is_empty()
    }
}

pub fn analysiere(quelle: &str, datei: &str) -> Ergebnis<Vec<Zeile>> {
    let mut zeilen = Vec::new();
    for (i, roh) in quelle
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .enumerate()
    {
        let nummer = i + 1;
        let ohne_kommentar = entferne_kommentar(roh, datei, nummer)?;
        if ohne_kommentar.trim().is_empty() {
            continue;
        }
        let mut einzug = 0usize;
        let mut spalte = 1usize;
        let mut zeichen = ohne_kommentar.chars().peekable();
        while let Some(c) = zeichen.peek().copied() {
            if c == ' ' {
                einzug += 1;
                spalte += 1;
                zeichen.next();
            } else if c == '\t' {
                return fehler(
                    datei,
                    Stelle::neu(nummer, spalte),
                    "gestalt.tabulator",
                    "Tabulatoren sind in Gestalt nicht zulässig; verwende Leerzeichen.",
                );
            } else if c == '\u{feff}' {
                zeichen.next();
            } else {
                break;
            }
        }
        let inhalt: String = zeichen.collect();
        let tokens = tokenisiere(&inhalt, datei, nummer, spalte)?;
        if tokens.is_empty() {
            continue;
        }
        zeilen.push(Zeile {
            einzug,
            nummer,
            tokens,
        });
    }
    Ok(zeilen)
}

fn entferne_kommentar(roh: &str, datei: &str, nummer: usize) -> Ergebnis<String> {
    let mut out = String::new();
    let mut in_string = false;
    let mut schliesser = '"';
    let mut escaped = false;
    for (i, c) in roh.chars().enumerate() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == schliesser {
                in_string = false;
            }
            continue;
        }
        if c == '#' {
            break;
        }
        if c == '„' || c == '"' {
            in_string = true;
            schliesser = if c == '„' { '“' } else { '"' };
            out.push(c);
            continue;
        }
        if c == '\t' {
            return fehler(
                datei,
                Stelle::neu(nummer, i + 1),
                "gestalt.tabulator",
                "Tabulatoren sind in Gestalt nicht zulässig.",
            );
        }
        out.push(c);
    }
    Ok(out)
}

fn tokenisiere(
    inhalt: &str,
    datei: &str,
    nummer: usize,
    start_spalte: usize,
) -> Ergebnis<Vec<Token>> {
    let zeichen: Vec<char> = inhalt.chars().collect();
    let mut i = 0usize;
    let mut tokens = Vec::new();
    while i < zeichen.len() {
        let c = zeichen[i];
        let spalte = start_spalte + i;
        let stelle = Stelle::neu(nummer, spalte);
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '„' || c == '"' {
            let schliesser = if c == '„' { '“' } else { '"' };
            i += 1;
            let mut s = String::new();
            let mut geschlossen = false;
            while i < zeichen.len() {
                let x = zeichen[i];
                if x == '\\' {
                    i += 1;
                    if i >= zeichen.len() {
                        break;
                    }
                    match zeichen[i] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        '\\' => s.push('\\'),
                        '"' => s.push('"'),
                        '„' => s.push('„'),
                        '“' => s.push('“'),
                        other => {
                            s.push('\\');
                            s.push(other);
                        }
                    }
                    i += 1;
                    continue;
                }
                if x == schliesser {
                    geschlossen = true;
                    i += 1;
                    break;
                }
                s.push(x);
                i += 1;
            }
            if !geschlossen {
                return fehler(
                    datei,
                    stelle,
                    "gestalt.schrift_offen",
                    "Die Zeichenkette wurde nicht geschlossen.",
                );
            }
            tokens.push(Token {
                art: Tokenart::Schrift(s.clone()),
                stelle,
                text: s,
            });
            continue;
        }
        if c.is_ascii_digit() {
            let beginn = i;
            while i < zeichen.len() && (zeichen[i].is_ascii_digit() || zeichen[i] == '_') {
                i += 1;
            }
            if i < zeichen.len()
                && zeichen[i] == ','
                && zeichen.get(i + 1).is_some_and(|x| x.is_ascii_digit())
            {
                i += 1;
                while i < zeichen.len() && zeichen[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let text: String = zeichen[beginn..i].iter().collect();
            let normalisiert = text.replace('_', "").replace(',', ".");
            let wert = normalisiert.parse::<f64>().map_err(|_| {
                crate::stelle::Diagnose::neu(
                    datei,
                    stelle,
                    "gestalt.zahl",
                    format!("„{text}“ ist keine gültige Zahl."),
                )
            })?;
            tokens.push(Token {
                art: Tokenart::Zahl(wert, text.clone()),
                stelle,
                text,
            });
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let beginn = i;
            while i < zeichen.len()
                && (zeichen[i].is_alphanumeric()
                    || zeichen[i] == '_'
                    || matches!(zeichen[i], '\u{0300}'..='\u{036f}'))
            {
                i += 1;
            }
            let roh: String = zeichen[beginn..i].iter().collect();
            let wort: String = roh.nfc().collect();
            tokens.push(Token {
                art: Tokenart::Wort(wort.clone()),
                stelle,
                text: wort,
            });
            continue;
        }
        let (art, laenge) = match c {
            '←' => (Tokenart::PfeilLinks, 1),
            '↔' => (Tokenart::PfeilBeides, 1),
            '→' => (Tokenart::PfeilRechts, 1),
            '×' => (Tokenart::Kreuz, 1),
            '[' => (Tokenart::LinkeEck, 1),
            ']' => (Tokenart::RechteEck, 1),
            '(' => (Tokenart::LinkeKlammer, 1),
            ')' => (Tokenart::RechteKlammer, 1),
            ';' => (Tokenart::Semikolon, 1),
            ',' => (Tokenart::Komma, 1),
            '.' => (Tokenart::Punkt, 1),
            ':' => (Tokenart::Doppelpunkt, 1),
            '+' => (Tokenart::Plus, 1),
            '-' => (Tokenart::Minus, 1),
            '*' => (Tokenart::Stern, 1),
            '/' => (Tokenart::Schraegstrich, 1),
            '%' => (Tokenart::Prozent, 1),
            '=' => (Tokenart::Gleich, 1),
            '<' => {
                if zeichen.get(i + 1) == Some(&'=') {
                    (Tokenart::KleinerGleich, 2)
                } else if zeichen.get(i + 1) == Some(&'>') {
                    (Tokenart::Ungleich, 2)
                } else {
                    (Tokenart::Kleiner, 1)
                }
            }
            '>' => {
                if zeichen.get(i + 1) == Some(&'=') {
                    (Tokenart::GroesserGleich, 2)
                } else {
                    (Tokenart::Groesser, 1)
                }
            }
            other => {
                return fehler(
                    datei,
                    stelle,
                    "gestalt.zeichen",
                    format!("Das Zeichen „{other}“ ist in Gestalt nicht zulässig."),
                );
            }
        };
        tokens.push(Token {
            art,
            stelle,
            text: c.to_string(),
        });
        i += laenge;
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_einzug_und_deutsche_tokens() {
        let z = analysiere(
            "ansicht A:\n    titel ← „Hallo“\n    größe ← 800 × 600\n",
            "t.gest",
        )
        .unwrap();
        assert_eq!(z.len(), 3);
        assert_eq!(z[1].einzug, 4);
        assert_eq!(z[1].erstes_wort(), Some("titel"));
        assert!(matches!(z[1].tokens[1].art, Tokenart::PfeilLinks));
    }

    #[test]
    fn lehnt_tabulatoren_ab() {
        let e = analysiere("ansicht A:\n\ttitel ← „x“", "t.gest").unwrap_err();
        assert_eq!(e.code, "gestalt.tabulator");
    }
}
