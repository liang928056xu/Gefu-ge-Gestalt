use unicode_normalization::UnicodeNormalization;

use crate::stelle::{Diagnose, Ergebnis, Stelle, fehler};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schluessel {
    Werk,
    Beginn,
    Wert,
    Fest,
    Ausgeben,
    Verfahren,
    Ergibt,
    Ergebnis,
    Gefuege,
    Bedingung,
    Zustandswerk,
    Zustand,
    Anfang,
    Ende,
    Wechsel,
    Voraussetzung,
    Ausfuehren,
    Ueberfuehren,
    Nach,
    Wenn,
    Sonst,
    Solange,
    Fuer,
    In,
    Nicht,
    Wahr,
    Falsch,
    Und,
    Oder,
    Setze,
    Versuche,
    Fange,
    Wirf,
    Dienst,
    Zugang,
    Schnittstelle,
    Tabelle,
    Schluesselwort,
    Eindeutig,
    Optional,
    Importiere,
    Als,
    Benoetigt,
    Speichert,
    Gilt,
    Besitzt,
    Leiht,
    Teilt,
    Von,
    Ist,
    Leer,
    Pruefe,
    Bei,
    Eintritt,
    Austritt,
}

impl Schluessel {
    pub fn aus_wort(wort: &str) -> Option<Self> {
        Some(match wort {
            "werk" => Self::Werk,
            "beginn" => Self::Beginn,
            "wert" => Self::Wert,
            "fest" => Self::Fest,
            "ausgeben" => Self::Ausgeben,
            "verfahren" => Self::Verfahren,
            "ergibt" => Self::Ergibt,
            "ergebnis" => Self::Ergebnis,
            "gefüge" => Self::Gefuege,
            "bedingung" => Self::Bedingung,
            "zustandswerk" => Self::Zustandswerk,
            "zustand" => Self::Zustand,
            "anfang" => Self::Anfang,
            "ende" => Self::Ende,
            "wechsel" => Self::Wechsel,
            "voraussetzung" => Self::Voraussetzung,
            "ausführen" => Self::Ausfuehren,
            "überführen" => Self::Ueberfuehren,
            "nach" => Self::Nach,
            "wenn" => Self::Wenn,
            "sonst" => Self::Sonst,
            "solange" => Self::Solange,
            "für" => Self::Fuer,
            "in" => Self::In,
            "nicht" => Self::Nicht,
            "wahr" => Self::Wahr,
            "falsch" => Self::Falsch,
            "und" => Self::Und,
            "oder" => Self::Oder,
            "setze" => Self::Setze,
            "versuche" => Self::Versuche,
            "fange" => Self::Fange,
            "wirf" => Self::Wirf,
            "dienst" => Self::Dienst,
            "zugang" => Self::Zugang,
            "schnittstelle" => Self::Schnittstelle,
            "tabelle" => Self::Tabelle,
            "schlüssel" => Self::Schluesselwort,
            "eindeutig" => Self::Eindeutig,
            "optional" => Self::Optional,
            "importiere" => Self::Importiere,
            "als" => Self::Als,
            "benötigt" => Self::Benoetigt,
            "speichert" => Self::Speichert,
            "gilt" => Self::Gilt,
            "besitzt" => Self::Besitzt,
            "leiht" => Self::Leiht,
            "teilt" => Self::Teilt,
            "von" => Self::Von,
            "ist" => Self::Ist,
            "leer" => Self::Leer,
            "prüfe" => Self::Pruefe,
            "bei" => Self::Bei,
            "eintritt" => Self::Eintritt,
            "austritt" => Self::Austritt,
            _ => return None,
        })
    }

    pub fn als_text(self) -> &'static str {
        match self {
            Self::Werk => "werk",
            Self::Beginn => "beginn",
            Self::Wert => "wert",
            Self::Fest => "fest",
            Self::Ausgeben => "ausgeben",
            Self::Verfahren => "verfahren",
            Self::Ergibt => "ergibt",
            Self::Ergebnis => "ergebnis",
            Self::Gefuege => "gefüge",
            Self::Bedingung => "bedingung",
            Self::Zustandswerk => "zustandswerk",
            Self::Zustand => "zustand",
            Self::Anfang => "anfang",
            Self::Ende => "ende",
            Self::Wechsel => "wechsel",
            Self::Voraussetzung => "voraussetzung",
            Self::Ausfuehren => "ausführen",
            Self::Ueberfuehren => "überführen",
            Self::Nach => "nach",
            Self::Wenn => "wenn",
            Self::Sonst => "sonst",
            Self::Solange => "solange",
            Self::Fuer => "für",
            Self::In => "in",
            Self::Nicht => "nicht",
            Self::Wahr => "wahr",
            Self::Falsch => "falsch",
            Self::Und => "und",
            Self::Oder => "oder",
            Self::Setze => "setze",
            Self::Versuche => "versuche",
            Self::Fange => "fange",
            Self::Wirf => "wirf",
            Self::Dienst => "dienst",
            Self::Zugang => "zugang",
            Self::Schnittstelle => "schnittstelle",
            Self::Tabelle => "tabelle",
            Self::Schluesselwort => "schlüssel",
            Self::Eindeutig => "eindeutig",
            Self::Optional => "optional",
            Self::Importiere => "importiere",
            Self::Als => "als",
            Self::Benoetigt => "benötigt",
            Self::Speichert => "speichert",
            Self::Gilt => "gilt",
            Self::Besitzt => "besitzt",
            Self::Leiht => "leiht",
            Self::Teilt => "teilt",
            Self::Von => "von",
            Self::Ist => "ist",
            Self::Leer => "leer",
            Self::Pruefe => "prüfe",
            Self::Bei => "bei",
            Self::Eintritt => "eintritt",
            Self::Austritt => "austritt",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tokenart {
    Bezeichner(String),
    Schluessel(Schluessel),
    Ganzzahl(i64),
    Dezimalzahl(String),
    Schrift(String),
    LinksGeschweift,
    RechtsGeschweift,
    LinkeKlammer,
    RechteKlammer,
    LinkeEck,
    RechteEck,
    Doppelpunkt,
    DoppelpunktEinfach,
    DoppelpunktGleich,
    Semikolon,
    Komma,
    Punkt,
    At,
    Pfeil,
    Plus,
    Minus,
    Stern,
    Schraegstrich,
    Prozent,
    Gleich,
    Ungleich,
    Kleiner,
    Groesser,
    KleinerGleich,
    GroesserGleich,
    Ende,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub art: Tokenart,
    pub stelle: Stelle,
    pub text: String,
}

impl Token {
    pub fn ist_schluessel(&self, s: Schluessel) -> bool {
        matches!(&self.art, Tokenart::Schluessel(x) if *x == s)
    }

    pub fn ist_art(&self, a: &Tokenart) -> bool {
        &self.art == a
    }

    pub fn beschreibung(&self) -> String {
        match &self.art {
            Tokenart::Bezeichner(n) => format!("Bezeichner „{n}“"),
            Tokenart::Schluessel(s) => format!("Schlüsselwort „{}“", s.als_text()),
            Tokenart::Ganzzahl(n) => format!("Ganzzahl {n}"),
            Tokenart::Dezimalzahl(s) => format!("Dezimalzahl {s}"),
            Tokenart::Schrift(_) => "Zeichenkette".into(),
            Tokenart::LinksGeschweift => "„{“".into(),
            Tokenart::RechtsGeschweift => "„}“".into(),
            Tokenart::LinkeKlammer => "„(“".into(),
            Tokenart::RechteKlammer => "„)“".into(),
            Tokenart::LinkeEck => "„[“".into(),
            Tokenart::RechteEck => "„]“".into(),
            Tokenart::Doppelpunkt => "„::“".into(),
            Tokenart::DoppelpunktEinfach => "„:“".into(),
            Tokenart::DoppelpunktGleich => "„:=“".into(),
            Tokenart::Semikolon => "„;“".into(),
            Tokenart::Komma => "„,“".into(),
            Tokenart::Punkt => "„.“".into(),
            Tokenart::At => "„@“".into(),
            Tokenart::Pfeil => "„->“".into(),
            Tokenart::Plus => "„+“".into(),
            Tokenart::Minus => "„-“".into(),
            Tokenart::Stern => "„*“".into(),
            Tokenart::Schraegstrich => "„/“".into(),
            Tokenart::Prozent => "„%“".into(),
            Tokenart::Gleich => "„=“".into(),
            Tokenart::Ungleich => "„<>“".into(),
            Tokenart::Kleiner => "„<“".into(),
            Tokenart::Groesser => "„>“".into(),
            Tokenart::KleinerGleich => "„<=“".into(),
            Tokenart::GroesserGleich => "„>=“".into(),
            Tokenart::Ende => "Dateiende".into(),
        }
    }
}

pub struct Wortanalyse {
    zeichen: Vec<char>,
    pos: usize,
    zeile: usize,
    spalte: usize,
    datei: String,
}

impl Wortanalyse {
    pub fn neu(quelle: &str, datei: impl Into<String>) -> Self {
        Self {
            zeichen: quelle.chars().collect(),
            pos: 0,
            zeile: 1,
            spalte: 1,
            datei: datei.into(),
        }
    }

    fn stelle(&self) -> Stelle {
        Stelle::neu(self.zeile, self.spalte, self.pos)
    }

    fn aktuell(&self) -> Option<char> {
        self.zeichen.get(self.pos).copied()
    }

    fn vorschau(&self, n: usize) -> Option<char> {
        self.zeichen.get(self.pos + n).copied()
    }

    fn weiter(&mut self) -> Option<char> {
        let c = self.aktuell()?;
        self.pos += 1;
        if c == '\n' {
            self.zeile += 1;
            self.spalte = 1;
        } else {
            self.spalte += 1;
        }
        Some(c)
    }

    pub fn analysieren(&mut self) -> Ergebnis<Vec<Token>> {
        let mut tokens = Vec::new();
        let mut erster = true;
        if self.aktuell() == Some('\u{feff}') {
            self.weiter();
        }
        loop {
            self.ueberspringe_leerraum(&mut tokens, &mut erster)?;
            let stelle = self.stelle();
            let Some(c) = self.aktuell() else {
                tokens.push(Token {
                    art: Tokenart::Ende,
                    stelle,
                    text: String::new(),
                });
                return Ok(tokens);
            };
            if ist_bezeichner_start(c) {
                let text = self.lese_bezeichner();
                let normalisiert: String = text.nfc().collect();
                let art = match Schluessel::aus_wort(&normalisiert) {
                    Some(s) => Tokenart::Schluessel(s),
                    None => Tokenart::Bezeichner(normalisiert.clone()),
                };
                tokens.push(Token {
                    art,
                    stelle,
                    text: normalisiert,
                });
                continue;
            }
            if c.is_ascii_digit() {
                tokens.push(self.lese_zahl(stelle)?);
                continue;
            }
            if c == '„' || c == '"' {
                tokens.push(self.lese_schrift(stelle)?);
                continue;
            }
            let art = match c {
                '{' => {
                    self.weiter();
                    Tokenart::LinksGeschweift
                }
                '}' => {
                    self.weiter();
                    Tokenart::RechtsGeschweift
                }
                '(' => {
                    self.weiter();
                    Tokenart::LinkeKlammer
                }
                ')' => {
                    self.weiter();
                    Tokenart::RechteKlammer
                }
                '[' => {
                    self.weiter();
                    Tokenart::LinkeEck
                }
                ']' => {
                    self.weiter();
                    Tokenart::RechteEck
                }
                ';' => {
                    self.weiter();
                    Tokenart::Semikolon
                }
                ',' => {
                    self.weiter();
                    Tokenart::Komma
                }
                '.' => {
                    self.weiter();
                    Tokenart::Punkt
                }
                '@' => {
                    self.weiter();
                    Tokenart::At
                }
                '+' => {
                    self.weiter();
                    Tokenart::Plus
                }
                '-' => {
                    self.weiter();
                    if self.aktuell() == Some('>') {
                        self.weiter();
                        Tokenart::Pfeil
                    } else {
                        Tokenart::Minus
                    }
                }
                '*' => {
                    self.weiter();
                    Tokenart::Stern
                }
                '/' => {
                    self.weiter();
                    Tokenart::Schraegstrich
                }
                '%' => {
                    self.weiter();
                    Tokenart::Prozent
                }
                ':' => {
                    self.weiter();
                    if self.aktuell() == Some('=') {
                        self.weiter();
                        Tokenart::DoppelpunktGleich
                    } else if self.aktuell() == Some(':') {
                        self.weiter();
                        Tokenart::Doppelpunkt
                    } else {
                        Tokenart::DoppelpunktEinfach
                    }
                }
                '=' => {
                    self.weiter();
                    Tokenart::Gleich
                }
                '<' => {
                    self.weiter();
                    match self.aktuell() {
                        Some('>') => {
                            self.weiter();
                            Tokenart::Ungleich
                        }
                        Some('=') => {
                            self.weiter();
                            Tokenart::KleinerGleich
                        }
                        _ => Tokenart::Kleiner,
                    }
                }
                '>' => {
                    self.weiter();
                    if self.aktuell() == Some('=') {
                        self.weiter();
                        Tokenart::GroesserGleich
                    } else {
                        Tokenart::Groesser
                    }
                }
                '→' => {
                    self.weiter();
                    Tokenart::Pfeil
                }
                _ => {
                    return fehler(
                        &self.datei,
                        stelle,
                        "wort.unbekanntes_zeichen",
                        format!("Das Zeichen „{c}“ ist in Gefüge nicht zulässig."),
                    );
                }
            };
            let text = c.to_string();
            tokens.push(Token { art, stelle, text });
        }
    }

    fn ueberspringe_leerraum(
        &mut self,
        tokens: &mut Vec<Token>,
        erster: &mut bool,
    ) -> Ergebnis<()> {
        loop {
            match self.aktuell() {
                Some(c) if c.is_whitespace() => {
                    self.weiter();
                }
                Some('/') if self.vorschau(1) == Some('/') => {
                    while let Some(c) = self.aktuell() {
                        if c == '\n' {
                            break;
                        }
                        self.weiter();
                    }
                }
                Some('/') if self.vorschau(1) == Some('*') => {
                    let stelle = self.stelle();
                    self.weiter();
                    self.weiter();
                    let mut geschlossen = false;
                    while let Some(c) = self.weiter() {
                        if c == '*' && self.aktuell() == Some('/') {
                            self.weiter();
                            geschlossen = true;
                            break;
                        }
                    }
                    if !geschlossen {
                        return fehler(
                            &self.datei,
                            stelle,
                            "wort.kommentar_offen",
                            "Der Blockkommentar wurde nicht mit „*/“ geschlossen.",
                        );
                    }
                }
                Some('\u{feff}') if *erster => {
                    self.weiter();
                }
                _ => break,
            }
        }
        *erster = false;
        let _ = tokens;
        Ok(())
    }

    fn lese_bezeichner(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.aktuell() {
            if ist_bezeichner_teil(c) {
                s.push(c);
                self.weiter();
            } else {
                break;
            }
        }
        s
    }

    fn lese_zahl(&mut self, stelle: Stelle) -> Ergebnis<Token> {
        let mut roh = String::new();
        while let Some(c) = self.aktuell() {
            if c.is_ascii_digit() || c == '_' {
                roh.push(c);
                self.weiter();
            } else {
                break;
            }
        }
        if self.aktuell() == Some(',') && self.vorschau(1).is_some_and(|c| c.is_ascii_digit()) {
            self.weiter();
            roh.push(',');
            while let Some(c) = self.aktuell() {
                if c.is_ascii_digit() || c == '_' {
                    roh.push(c);
                    self.weiter();
                } else {
                    break;
                }
            }
            let nachkomma = roh.split(',').nth(1).unwrap_or("").replace('_', "");
            if nachkomma.len() > 4 {
                return fehler(
                    &self.datei,
                    stelle,
                    "typ.dezimal_zu_genau",
                    "Dezimalzahlen haben höchstens vier Nachkommastellen.",
                );
            }
            let text = roh.replace('_', "");
            Ok(Token {
                art: Tokenart::Dezimalzahl(text.clone()),
                stelle,
                text,
            })
        } else {
            let text = roh.replace('_', "");
            if text.is_empty() {
                return fehler(&self.datei, stelle, "wort.zahl_leer", "Zahl erwartet.");
            }
            let wert = text.parse::<i64>().map_err(|_| {
                Diagnose::neu(
                    &self.datei,
                    stelle,
                    "wort.ganzzahl_bereich",
                    "Die Ganzzahl liegt außerhalb des Bereichs von 64 Bit.",
                )
            })?;
            Ok(Token {
                art: Tokenart::Ganzzahl(wert),
                stelle,
                text,
            })
        }
    }

    fn lese_schrift(&mut self, stelle: Stelle) -> Ergebnis<Token> {
        let oeffner = self.weiter().unwrap();
        let schliesser = if oeffner == '„' { '“' } else { '"' };
        let mut s = String::new();
        loop {
            let Some(c) = self.weiter() else {
                return fehler(
                    &self.datei,
                    stelle,
                    "wort.schrift_offen",
                    "Die Zeichenkette wurde nicht geschlossen.",
                );
            };
            if c == schliesser {
                break;
            }
            if c == '\\' {
                let Some(f) = self.weiter() else {
                    return fehler(
                        &self.datei,
                        stelle,
                        "wort.flucht_offen",
                        "Fluchtsequenz am Dateiende.",
                    );
                };
                match f {
                    'n' => s.push('\n'),
                    't' => s.push('\t'),
                    'r' => s.push('\r'),
                    '\\' => s.push('\\'),
                    '"' => s.push('"'),
                    '„' => s.push('„'),
                    '“' => s.push('“'),
                    'u' => {
                        if self.aktuell() != Some('{') {
                            return fehler(
                                &self.datei,
                                stelle,
                                "wort.unicode_flucht",
                                "Nach „\\u“ wird „{…}“ erwartet.",
                            );
                        }
                        self.weiter();
                        let mut hex = String::new();
                        while let Some(h) = self.aktuell() {
                            if h == '}' {
                                break;
                            }
                            hex.push(h);
                            self.weiter();
                        }
                        if self.aktuell() != Some('}') {
                            return fehler(
                                &self.datei,
                                stelle,
                                "wort.unicode_flucht",
                                "Unicode-Flucht nicht geschlossen.",
                            );
                        }
                        self.weiter();
                        let wert = u32::from_str_radix(&hex, 16).map_err(|_| {
                            Diagnose::neu(
                                &self.datei,
                                stelle,
                                "wort.unicode_flucht",
                                "Ungültige Unicode-Hexadezimalzahl.",
                            )
                        })?;
                        let zeichen = char::from_u32(wert).ok_or_else(|| {
                            Diagnose::neu(
                                &self.datei,
                                stelle,
                                "wort.unicode_flucht",
                                "Ungültiges Unicode-Zeichen.",
                            )
                        })?;
                        s.push(zeichen);
                    }
                    _ => {
                        return fehler(
                            &self.datei,
                            stelle,
                            "wort.flucht_unbekannt",
                            format!("Unbekannte Fluchtsequenz „\\{f}“."),
                        );
                    }
                }
            } else {
                s.push(c);
            }
        }
        Ok(Token {
            art: Tokenart::Schrift(s.clone()),
            stelle,
            text: s,
        })
    }
}

fn ist_bezeichner_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn ist_bezeichner_teil(c: char) -> bool {
    c == '_' || c.is_alphanumeric() || matches!(c, '\u{0300}'..='\u{036f}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_deutsche_schluesselwoerter_und_dezimalzahlen() {
        let mut a = Wortanalyse::neu(
            "wert preis :: Dezimalzahl := 18,50\nausgeben preis",
            "test.gef",
        );
        let t = a.analysieren().unwrap();
        assert!(t[0].ist_schluessel(Schluessel::Wert));
        assert_eq!(t[1].art, Tokenart::Bezeichner("preis".into()));
        assert!(
            matches!(t[5].art, Tokenart::Dezimalzahl(ref s) if s == "18,50"),
            "{:?}",
            t.iter().map(|x| &x.art).collect::<Vec<_>>()
        );
    }

    #[test]
    fn normalisiert_nfc() {
        let zerlegt = "Cafe\u{301}";
        let mut a = Wortanalyse::neu(zerlegt, "test.gef");
        let t = a.analysieren().unwrap();
        assert_eq!(t[0].art, Tokenart::Bezeichner("Café".into()));
    }

    #[test]
    fn kommentare_werden_uebersprungen() {
        let mut a = Wortanalyse::neu("// x\n/* y */\nwerk X { beginn { } }", "t.gef");
        let t = a.analysieren().unwrap();
        assert!(t[0].ist_schluessel(Schluessel::Werk));
    }
}
