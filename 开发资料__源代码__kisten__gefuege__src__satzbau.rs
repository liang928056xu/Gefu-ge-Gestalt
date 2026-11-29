use crate::satz::*;
use crate::stelle::{Ergebnis, Stelle, fehler};
use crate::wortanalyse::{Schluessel, Token, Tokenart};

pub struct Satzbau {
    tokens: Vec<Token>,
    pos: usize,
    datei: String,
}

impl Satzbau {
    pub fn neu(tokens: Vec<Token>, datei: impl Into<String>) -> Self {
        Self {
            tokens,
            pos: 0,
            datei: datei.into(),
        }
    }

    fn aktuell(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn voraus(&self, n: usize) -> &Token {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)]
    }

    fn weiter(&mut self) -> Token {
        let t = self.aktuell().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        t
    }

    fn stelle(&self) -> Stelle {
        self.aktuell().stelle
    }

    fn fehler<T>(&self, code: &str, text: impl Into<String>) -> Ergebnis<T> {
        fehler(&self.datei, self.stelle(), code, text)
    }

    fn erwarte(&mut self, art: Tokenart, was: &str) -> Ergebnis<Token> {
        if self.aktuell().ist_art(&art) {
            Ok(self.weiter())
        } else {
            self.fehler(
                "satz.zeichen_erwartet",
                format!(
                    "{was} erwartet, gefunden wurde {}.",
                    self.aktuell().beschreibung()
                ),
            )
        }
    }

    fn erwarte_schluessel(&mut self, s: Schluessel, was: &str) -> Ergebnis<Token> {
        if self.aktuell().ist_schluessel(s) {
            Ok(self.weiter())
        } else {
            self.fehler(
                "satz.wort_erwartet",
                format!(
                    "{was} erwartet, gefunden wurde {}.",
                    self.aktuell().beschreibung()
                ),
            )
        }
    }

    fn erwarte_bezeichner(&mut self, was: &str) -> Ergebnis<(String, Stelle)> {
        let stelle = self.stelle();
        match self.aktuell().art.clone() {
            Tokenart::Bezeichner(name) => {
                self.weiter();
                Ok((name, stelle))
            }
            _ => self.fehler(
                "satz.bezeichner_erwartet",
                format!(
                    "{was} erwartet, gefunden wurde {}.",
                    self.aktuell().beschreibung()
                ),
            ),
        }
    }

    fn optional_semikolon(&mut self) {
        if self.aktuell().ist_art(&Tokenart::Semikolon) {
            self.weiter();
        }
    }

    pub fn programm(&mut self) -> Ergebnis<Programm> {
        let mut p = Programm::leer(self.datei.clone());
        while !self.aktuell().ist_art(&Tokenart::Ende) {
            if self.aktuell().ist_schluessel(Schluessel::Importiere) {
                p.importe.push(self.import()?);
                continue;
            }
            if self.aktuell().ist_schluessel(Schluessel::Gefuege) {
                p.strukturen.push(self.struktur()?);
            } else if self.aktuell().ist_schluessel(Schluessel::Tabelle) {
                p.tabellen.push(self.tabelle()?);
            } else if self.aktuell().ist_schluessel(Schluessel::Verfahren) {
                p.prozeduren.push(self.prozedur()?);
            } else if self.aktuell().ist_schluessel(Schluessel::Werk) {
                p.werke.push(self.werk()?);
            } else if self.aktuell().ist_schluessel(Schluessel::Zustandswerk) {
                p.zustandswerke.push(self.zustandswerk()?);
            } else if self.aktuell().ist_schluessel(Schluessel::Schnittstelle) {
                p.schnittstellen.push(self.schnittstelle()?);
            } else if self.aktuell().ist_schluessel(Schluessel::Dienst) {
                p.dienste.push(self.dienst()?);
            } else {
                return self.fehler(
                    "satz.deklaration_erwartet",
                    format!(
                        "Auf oberster Ebene wird eine Deklaration erwartet, gefunden wurde {}.",
                        self.aktuell().beschreibung()
                    ),
                );
            }
        }
        Ok(p)
    }

    fn import(&mut self) -> Ergebnis<Import> {
        let stelle = self.weiter().stelle;
        let pfad = match self.weiter().art {
            Tokenart::Schrift(s) => s,
            _ => {
                return self.fehler(
                    "satz.importpfad",
                    "Nach „importiere“ wird ein Zeichenkettenpfad erwartet.",
                );
            }
        };
        let name = if self.aktuell().ist_schluessel(Schluessel::Als) {
            self.weiter();
            Some(self.erwarte_bezeichner("Importname")?.0)
        } else {
            None
        };
        self.optional_semikolon();
        Ok(Import { pfad, name, stelle })
    }

    fn struktur(&mut self) -> Ergebnis<Struktur> {
        let stelle = self.weiter().stelle;
        let (name, _) = self.erwarte_bezeichner("Strukturname")?;
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        let mut felder = Vec::new();
        let mut bedingungen = Vec::new();
        while !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
            if self.aktuell().ist_schluessel(Schluessel::Bedingung) {
                self.weiter();
                bedingungen.push(self.ausdruck()?);
                self.optional_semikolon();
                continue;
            }
            let fstelle = self.stelle();
            let (fname, _) = self.erwarte_bezeichner("Feldname")?;
            self.erwarte(Tokenart::Doppelpunkt, "„::“")?;
            let typ = self.typ()?;
            self.optional_semikolon();
            felder.push(Feld {
                name: fname,
                typ,
                stelle: fstelle,
            });
        }
        self.weiter();
        Ok(Struktur {
            name,
            felder,
            bedingungen,
            stelle,
        })
    }

    fn tabelle(&mut self) -> Ergebnis<Tabelle> {
        let stelle = self.weiter().stelle;
        let (name, _) = self.erwarte_bezeichner("Tabellenname")?;
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        let mut felder = Vec::new();
        while !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
            let fstelle = self.stelle();
            let (fname, _) = self.erwarte_bezeichner("Spaltenname")?;
            self.erwarte(Tokenart::Doppelpunkt, "„::“")?;
            let typ = self.typ_basis()?;
            let mut schluessel = false;
            let mut eindeutig = false;
            let mut optional = false;
            while self.aktuell().ist_art(&Tokenart::At) {
                self.weiter();
                if self.aktuell().ist_schluessel(Schluessel::Schluesselwort) {
                    schluessel = true;
                } else if self.aktuell().ist_schluessel(Schluessel::Eindeutig) {
                    eindeutig = true;
                } else if self.aktuell().ist_schluessel(Schluessel::Optional) {
                    optional = true;
                } else {
                    return self.fehler(
                        "satz.tabellenattribut",
                        "Erwartet wird @schlüssel, @eindeutig oder @optional.",
                    );
                }
                self.weiter();
            }
            self.optional_semikolon();
            felder.push(Tabellenfeld {
                name: fname,
                typ,
                schluessel,
                eindeutig,
                optional,
                stelle: fstelle,
            });
        }
        self.weiter();
        Ok(Tabelle {
            name,
            felder,
            stelle,
        })
    }

    fn typ_basis(&mut self) -> Ergebnis<Typ> {
        let stelle = self.stelle();
        let (name, _) = self.erwarte_bezeichner("Typname")?;
        let typ = match name.as_str() {
            "Ganzzahl" => Typ::Ganzzahl,
            "Dezimalzahl" => Typ::Dezimalzahl,
            "Schrift" => Typ::Schrift,
            "Wahrheitswert" => Typ::Wahrheitswert,
            "Nichts" => Typ::Nichts,
            "Zeitpunkt" => Typ::Zeitpunkt,
            "Datenbank" => Typ::Datenbank,
            "Folge" => {
                self.erwarte(Tokenart::LinkeEck, "„[“")?;
                let innen = self.typ()?;
                self.erwarte(Tokenart::RechteEck, "„]“")?;
                Typ::Folge(Box::new(innen))
            }
            "Paar" => {
                self.erwarte(Tokenart::LinkeEck, "„[“")?;
                let a = self.typ()?;
                self.erwarte(Tokenart::Komma, "„,“")?;
                let b = self.typ()?;
                self.erwarte(Tokenart::RechteEck, "„]“")?;
                Typ::Paar(Box::new(a), Box::new(b))
            }
            "Vielleicht" => {
                self.erwarte(Tokenart::LinkeEck, "„[“")?;
                let innen = self.typ()?;
                self.erwarte(Tokenart::RechteEck, "„]“")?;
                Typ::Vielleicht(Box::new(innen))
            }
            _ => Typ::Benannt(name),
        };
        let _ = stelle;
        Ok(typ)
    }

    fn typ(&mut self) -> Ergebnis<Typ> {
        let stelle = self.stelle();
        let (name, _) = self.erwarte_bezeichner("Typname")?;
        let mut typ = match name.as_str() {
            "Ganzzahl" => Typ::Ganzzahl,
            "Dezimalzahl" => Typ::Dezimalzahl,
            "Schrift" => Typ::Schrift,
            "Wahrheitswert" => Typ::Wahrheitswert,
            "Nichts" => Typ::Nichts,
            "Zeitpunkt" => Typ::Zeitpunkt,
            "Datenbank" => Typ::Datenbank,
            "Folge" => {
                self.erwarte(Tokenart::LinkeEck, "„[“")?;
                let innen = self.typ()?;
                self.erwarte(Tokenart::RechteEck, "„]“")?;
                Typ::Folge(Box::new(innen))
            }
            "Paar" => {
                self.erwarte(Tokenart::LinkeEck, "„[“")?;
                let a = self.typ()?;
                self.erwarte(Tokenart::Komma, "„,“")?;
                let b = self.typ()?;
                self.erwarte(Tokenart::RechteEck, "„]“")?;
                Typ::Paar(Box::new(a), Box::new(b))
            }
            "Vielleicht" => {
                self.erwarte(Tokenart::LinkeEck, "„[“")?;
                let innen = self.typ()?;
                self.erwarte(Tokenart::RechteEck, "„]“")?;
                Typ::Vielleicht(Box::new(innen))
            }
            _ => Typ::Benannt(name),
        };
        let ist_attribut = self.voraus(1).art.clone().eq_bezeichner_attribut();
        if self.aktuell().ist_art(&Tokenart::At) && !ist_attribut {
            self.weiter();
            let (zustand, _) = self.erwarte_bezeichner("Zustandsname")?;
            let werk = match typ {
                Typ::Benannt(w) => w,
                _ => {
                    return fehler(
                        &self.datei,
                        stelle,
                        "satz.zustandstyp",
                        "Ein Zustandstyp muss die Form Werk@Zustand haben.",
                    );
                }
            };
            typ = Typ::Zustandlich(werk, zustand);
        }
        Ok(typ)
    }

    fn prozedur(&mut self) -> Ergebnis<Prozedur> {
        let stelle = self.weiter().stelle;
        let (name, _) = self.erwarte_bezeichner("Prozedurname")?;
        self.erwarte(Tokenart::LinkeEck, "„[“")?;
        let mut parameter = Vec::new();
        if !self.aktuell().ist_art(&Tokenart::RechteEck) {
            loop {
                parameter.push(self.parameter()?);
                if self.aktuell().ist_art(&Tokenart::Semikolon) {
                    self.weiter();
                    if self.aktuell().ist_art(&Tokenart::RechteEck) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.erwarte(Tokenart::RechteEck, "„]“")?;
        let ergebnis = if self.aktuell().ist_schluessel(Schluessel::Ergibt) {
            self.weiter();
            Some(self.typ()?)
        } else {
            None
        };
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        let mut vertrag = Vec::new();
        loop {
            if self.aktuell().ist_schluessel(Schluessel::Benoetigt) {
                self.weiter();
                vertrag.push(Vertragsregel {
                    art: Vertragsart::Vorbedingung,
                    ausdruck: self.ausdruck()?,
                });
                self.optional_semikolon();
            } else if self.aktuell().ist_schluessel(Schluessel::Speichert) {
                self.weiter();
                vertrag.push(Vertragsregel {
                    art: Vertragsart::Nachbedingung,
                    ausdruck: self.ausdruck()?,
                });
                self.optional_semikolon();
            } else if self.aktuell().ist_schluessel(Schluessel::Gilt) {
                self.weiter();
                vertrag.push(Vertragsregel {
                    art: Vertragsart::Invariante,
                    ausdruck: self.ausdruck()?,
                });
                self.optional_semikolon();
            } else {
                break;
            }
        }
        let rumpf = self.block_weiter()?;
        Ok(Prozedur {
            name,
            parameter,
            ergebnis,
            vertrag,
            rumpf,
            stelle,
        })
    }

    fn parameter(&mut self) -> Ergebnis<Parameter> {
        let (name, stelle) = self.erwarte_bezeichner("Parametername")?;
        self.erwarte(Tokenart::Doppelpunkt, "„::“")?;
        let typ = self.typ()?;
        Ok(Parameter { name, typ, stelle })
    }

    fn werk(&mut self) -> Ergebnis<Werk> {
        let stelle = self.weiter().stelle;
        let (name, _) = self.erwarte_bezeichner("Werkname")?;
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        self.erwarte_schluessel(Schluessel::Beginn, "„beginn“")?;
        let rumpf = self.block()?;
        self.erwarte(Tokenart::RechtsGeschweift, "„}“")?;
        Ok(Werk {
            name,
            rumpf,
            stelle,
        })
    }

    fn zustandswerk(&mut self) -> Ergebnis<Zustandswerk> {
        let stelle = self.weiter().stelle;
        let (name, _) = self.erwarte_bezeichner("Name des Zustandswerks")?;
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        let mut zustaende = Vec::new();
        let mut zustandsdaten = std::collections::BTreeMap::new();
        let mut anfang = String::new();
        let mut ende = String::new();
        let mut wechsel = Vec::new();
        let mut anfang_gesehen = false;
        let mut ende_gesehen = false;
        while !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
            if self.aktuell().ist_schluessel(Schluessel::Zustand) {
                self.weiter();
                let (z, zstelle) = self.erwarte_bezeichner("Zustandsname")?;
                if zustaende.contains(&z) {
                    return fehler(
                        &self.datei,
                        zstelle,
                        "zustand.doppelt",
                        format!("Der Zustand „{z}“ ist bereits deklariert."),
                    );
                }
                let mut felder = Vec::new();
                if self.aktuell().ist_art(&Tokenart::LinksGeschweift) {
                    self.weiter();
                    while !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
                        let fstelle = self.stelle();
                        let (fname, _) = self.erwarte_bezeichner("Zustandsfeld")?;
                        self.erwarte(Tokenart::Doppelpunkt, "„::“")?;
                        let typ = self.typ_basis()?;
                        self.optional_semikolon();
                        if felder.iter().any(|f: &Feld| f.name == fname) {
                            return fehler(
                                &self.datei,
                                fstelle,
                                "zustand.feld_doppelt",
                                format!("Das Zustandsfeld „{fname}“ ist doppelt deklariert."),
                            );
                        }
                        felder.push(Feld {
                            name: fname,
                            typ,
                            stelle: fstelle,
                        });
                    }
                    self.weiter();
                }
                zustandsdaten.insert(z.clone(), felder);
                zustaende.push(z);
            } else if self.aktuell().ist_schluessel(Schluessel::Anfang) {
                self.weiter();
                anfang = self.erwarte_bezeichner("Anfangszustand")?.0;
                anfang_gesehen = true;
            } else if self.aktuell().ist_schluessel(Schluessel::Ende) {
                self.weiter();
                ende = self.erwarte_bezeichner("Endzustand")?.0;
                ende_gesehen = true;
            } else if self.aktuell().ist_schluessel(Schluessel::Wechsel) {
                wechsel.push(self.wechsel()?);
            } else {
                return self.fehler(
                    "satz.zustandswerk",
                    format!(
                        "Im Zustandswerk wird zustand, anfang, ende oder wechsel erwartet, gefunden wurde {}.",
                        self.aktuell().beschreibung()
                    ),
                );
            }
        }
        self.weiter();
        if !anfang_gesehen {
            return fehler(
                &self.datei,
                stelle,
                "zustand.anfang_fehlt",
                "Das Zustandswerk deklariert keinen Anfangszustand.",
            );
        }
        if !ende_gesehen {
            return fehler(
                &self.datei,
                stelle,
                "zustand.ende_fehlt",
                "Das Zustandswerk deklariert keinen Endzustand.",
            );
        }
        Ok(Zustandswerk {
            name,
            zustaende,
            zustandsdaten,
            anfang,
            ende,
            wechsel,
            stelle,
        })
    }

    fn wechsel(&mut self) -> Ergebnis<Wechsel> {
        let stelle = self.weiter().stelle;
        let (von, _) = self.erwarte_bezeichner("Ausgangszustand")?;
        self.erwarte(Tokenart::Pfeil, "„->“")?;
        let (nach, _) = self.erwarte_bezeichner("Zielzustand")?;
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        let mut voraussetzung = None;
        let mut ausfuehren = None;
        let mut eintritt = None;
        let mut austritt = None;
        while !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
            if self.aktuell().ist_schluessel(Schluessel::Voraussetzung) {
                self.weiter();
                voraussetzung = Some(self.erwarte_bezeichner("Voraussetzungsprozedur")?.0);
                self.optional_semikolon();
            } else if self.aktuell().ist_schluessel(Schluessel::Ausfuehren) {
                self.weiter();
                ausfuehren = Some(self.erwarte_bezeichner("Aktionsprozedur")?.0);
                self.optional_semikolon();
            } else if self.aktuell().ist_schluessel(Schluessel::Eintritt) {
                self.weiter();
                eintritt = Some(self.block()?);
            } else if self.aktuell().ist_schluessel(Schluessel::Austritt) {
                self.weiter();
                austritt = Some(self.block()?);
            } else {
                return self.fehler(
                    "satz.wechsel",
                    "Im Wechsel wird voraussetzung, ausführen, eintritt oder austritt erwartet.",
                );
            }
        }
        self.weiter();
        Ok(Wechsel {
            von,
            nach,
            voraussetzung,
            ausfuehren,
            eintritt,
            austritt,
            stelle,
        })
    }

    fn schnittstelle(&mut self) -> Ergebnis<Schnittstelle> {
        let stelle = self.weiter().stelle;
        let (name, _) = self.erwarte_bezeichner("Schnittstellenname")?;
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        let mut zugaenge = Vec::new();
        while !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
            zugaenge.push(self.zugang(false)?);
        }
        self.weiter();
        Ok(Schnittstelle {
            name,
            zugaenge,
            stelle,
        })
    }

    fn dienst(&mut self) -> Ergebnis<Dienst> {
        let stelle = self.weiter().stelle;
        let (name, _) = self.erwarte_bezeichner("Dienstname")?;
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        let mut zugaenge = Vec::new();
        while !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
            zugaenge.push(self.zugang(true)?);
        }
        self.weiter();
        Ok(Dienst {
            name,
            zugaenge,
            stelle,
        })
    }

    fn zugang(&mut self, mit_rumpf: bool) -> Ergebnis<Zugang> {
        let stelle = self
            .erwarte_schluessel(Schluessel::Zugang, "„zugang“")?
            .stelle;
        let (name, _) = self.erwarte_bezeichner("Zugangsname")?;
        self.erwarte(Tokenart::LinkeEck, "„[“")?;
        let mut parameter = Vec::new();
        if !self.aktuell().ist_art(&Tokenart::RechteEck) {
            loop {
                parameter.push(self.parameter()?);
                if self.aktuell().ist_art(&Tokenart::Semikolon) {
                    self.weiter();
                    if self.aktuell().ist_art(&Tokenart::RechteEck) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.erwarte(Tokenart::RechteEck, "„]“")?;
        self.erwarte_schluessel(Schluessel::Ergibt, "„ergibt“")?;
        let ergebnis = self.typ()?;
        let mut anmeldung = false;
        let mut rollen = Vec::new();
        let mut zeitlimit_ms = 30_000u64;
        while self.aktuell().ist_art(&Tokenart::At) {
            self.weiter();
            if self.aktuell().ist_schluessel(Schluessel::Anfang) {
                // wird nicht verwendet; absichtlich nicht als Attribut akzeptiert
            }
            let (attr, _) = self.erwarte_bezeichner("Zugangsattribut")?;
            match attr.as_str() {
                "anmeldung" => anmeldung = true,
                "rolle" => {
                    self.erwarte(Tokenart::DoppelpunktEinfach, "„:“")?;
                    rollen.push(self.erwarte_bezeichner("Rollenname")?.0);
                }
                "zeitlimit" => {
                    self.erwarte(Tokenart::DoppelpunktEinfach, "„:“")?;
                    match self.weiter().art {
                        Tokenart::Ganzzahl(n) if n > 0 => zeitlimit_ms = n as u64,
                        _ => {
                            return self.fehler(
                                "satz.zeitlimit",
                                "Nach @zeitlimit: wird eine positive Ganzzahl erwartet.",
                            );
                        }
                    }
                }
                "protokoll" => {
                    self.erwarte(Tokenart::DoppelpunktEinfach, "„:“")?;
                    match self.weiter().art {
                        Tokenart::Ganzzahl(n) if n == 1 => {}
                        _ => {
                            return self.fehler(
                                "satz.protokoll",
                                "Dieser Compiler unterstützt nur Protokollversion 1.",
                            );
                        }
                    }
                }
                _ => {
                    return self.fehler(
                        "satz.zugangsattribut",
                        format!("Unbekanntes Zugangsattribut „@{attr}“."),
                    );
                }
            }
        }
        let rumpf = if mit_rumpf {
            Some(self.block()?)
        } else {
            self.optional_semikolon();
            None
        };
        Ok(Zugang {
            name,
            parameter,
            ergebnis,
            anmeldung,
            rollen,
            zeitlimit_ms,
            rumpf,
            stelle,
        })
    }

    fn block(&mut self) -> Ergebnis<Block> {
        self.erwarte(Tokenart::LinksGeschweift, "„{“")?;
        self.block_weiter()
    }

    fn block_weiter(&mut self) -> Ergebnis<Block> {
        let stelle = self.stelle();
        let mut anweisungen = Vec::new();
        while !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
            if self.aktuell().ist_art(&Tokenart::Ende) {
                return self.fehler(
                    "satz.block_offen",
                    "Der Block wurde nicht mit „}“ geschlossen.",
                );
            }
            anweisungen.push(self.anweisung()?);
        }
        self.weiter();
        Ok(Block::neu(anweisungen, stelle))
    }

    fn anweisung(&mut self) -> Ergebnis<Anweisung> {
        let stelle = self.stelle();
        if self.aktuell().ist_schluessel(Schluessel::Wert)
            || self.aktuell().ist_schluessel(Schluessel::Fest)
        {
            let fest = self.weiter().ist_schluessel(Schluessel::Fest);
            let (name, _) = self.erwarte_bezeichner("Variablenname")?;
            let typ = if self.aktuell().ist_art(&Tokenart::Doppelpunkt) {
                self.weiter();
                Some(self.typ()?)
            } else {
                None
            };
            self.erwarte(Tokenart::DoppelpunktGleich, "„:=“")?;
            let wert = self.ausdruck()?;
            self.optional_semikolon();
            return Ok(Anweisung::neu(
                Anweisungsart::Deklaration {
                    name,
                    typ,
                    wert,
                    fest,
                },
                stelle,
            ));
        }
        if self.aktuell().ist_schluessel(Schluessel::Setze) {
            self.weiter();
            let (name, _) = self.erwarte_bezeichner("Zielvariable")?;
            self.erwarte(Tokenart::DoppelpunktGleich, "„:=“")?;
            let wert = self.ausdruck()?;
            self.optional_semikolon();
            return Ok(Anweisung::neu(
                Anweisungsart::Zuweisung { name, wert },
                stelle,
            ));
        }
        if self.aktuell().ist_schluessel(Schluessel::Ausgeben) {
            self.weiter();
            let wert = self.ausdruck()?;
            self.optional_semikolon();
            return Ok(Anweisung::neu(Anweisungsart::Ausgabe(wert), stelle));
        }
        if self.aktuell().ist_schluessel(Schluessel::Ergebnis) {
            self.weiter();
            let wert = if self.aktuell().ist_art(&Tokenart::RechtsGeschweift)
                || self.aktuell().ist_art(&Tokenart::Semikolon)
            {
                None
            } else {
                Some(self.ausdruck()?)
            };
            self.optional_semikolon();
            return Ok(Anweisung::neu(Anweisungsart::Ergebnis(wert), stelle));
        }
        if self.aktuell().ist_schluessel(Schluessel::Wenn) {
            return self.wenn_anweisung();
        }
        if self.aktuell().ist_schluessel(Schluessel::Solange) {
            self.weiter();
            let bedingung = self.ausdruck()?;
            let rumpf = self.block()?;
            return Ok(Anweisung::neu(
                Anweisungsart::Solange { bedingung, rumpf },
                stelle,
            ));
        }
        if self.aktuell().ist_schluessel(Schluessel::Fuer) {
            self.weiter();
            let (name, _) = self.erwarte_bezeichner("Laufvariable")?;
            self.erwarte_schluessel(Schluessel::In, "„in“")?;
            let quelle = self.ausdruck()?;
            let rumpf = self.block()?;
            return Ok(Anweisung::neu(
                Anweisungsart::Fuer {
                    name,
                    quelle,
                    rumpf,
                },
                stelle,
            ));
        }
        if self.aktuell().ist_schluessel(Schluessel::Versuche) {
            self.weiter();
            let rumpf = self.block()?;
            self.erwarte_schluessel(Schluessel::Fange, "„fange“")?;
            let (fehlername, _) = self.erwarte_bezeichner("Fehlername")?;
            let fang = self.block()?;
            return Ok(Anweisung::neu(
                Anweisungsart::Versuch {
                    rumpf,
                    fehlername,
                    fang,
                },
                stelle,
            ));
        }
        if self.aktuell().ist_schluessel(Schluessel::Wirf) {
            self.weiter();
            let wert = self.ausdruck()?;
            self.optional_semikolon();
            return Ok(Anweisung::neu(Anweisungsart::Wirf(wert), stelle));
        }
        if self.aktuell().ist_schluessel(Schluessel::Ueberfuehren) {
            self.weiter();
            let (name, _) = self.erwarte_bezeichner("Zustandsvariable")?;
            self.erwarte_schluessel(Schluessel::Nach, "„nach“")?;
            let (nach, _) = self.erwarte_bezeichner("Zielzustand")?;
            self.optional_semikolon();
            return Ok(Anweisung::neu(
                Anweisungsart::Uebergang { name, nach },
                stelle,
            ));
        }
        let wert = self.ausdruck()?;
        self.optional_semikolon();
        Ok(Anweisung::neu(Anweisungsart::Ausdruck(wert), stelle))
    }

    fn wenn_anweisung(&mut self) -> Ergebnis<Anweisung> {
        let stelle = self.weiter().stelle;
        let mut zweige = Vec::new();
        let bedingung = self.ausdruck()?;
        let rumpf = self.block()?;
        zweige.push((bedingung, rumpf));
        let mut sonst = None;
        while self.aktuell().ist_schluessel(Schluessel::Sonst) {
            self.weiter();
            if self.aktuell().ist_schluessel(Schluessel::Wenn) {
                self.weiter();
                let b = self.ausdruck()?;
                let r = self.block()?;
                zweige.push((b, r));
            } else {
                sonst = Some(self.block()?);
                break;
            }
        }
        Ok(Anweisung::neu(
            Anweisungsart::Wenn { zweige, sonst },
            stelle,
        ))
    }

    pub fn ausdruck(&mut self) -> Ergebnis<Ausdruck> {
        self.oder_ausdruck()
    }

    fn oder_ausdruck(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.und_ausdruck()?;
        while self.aktuell().ist_schluessel(Schluessel::Oder) {
            let stelle = self.weiter().stelle;
            let rechts = self.und_ausdruck()?;
            links = Ausdruck::neu(
                Ausdruckart::Rechnung {
                    art: Rechenart::Oder,
                    links: Box::new(links),
                    rechts: Box::new(rechts),
                },
                stelle,
            );
        }
        Ok(links)
    }

    fn und_ausdruck(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.nicht_ausdruck()?;
        while self.aktuell().ist_schluessel(Schluessel::Und) {
            let stelle = self.weiter().stelle;
            let rechts = self.nicht_ausdruck()?;
            links = Ausdruck::neu(
                Ausdruckart::Rechnung {
                    art: Rechenart::Und,
                    links: Box::new(links),
                    rechts: Box::new(rechts),
                },
                stelle,
            );
        }
        Ok(links)
    }

    fn nicht_ausdruck(&mut self) -> Ergebnis<Ausdruck> {
        if self.aktuell().ist_schluessel(Schluessel::Nicht) {
            let stelle = self.weiter().stelle;
            let innen = self.vergleich()?;
            return Ok(Ausdruck::neu(Ausdruckart::Nicht(Box::new(innen)), stelle));
        }
        self.vergleich()
    }

    fn vergleich(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.summe()?;
        loop {
            let art = match &self.aktuell().art {
                Tokenart::Gleich => Rechenart::Gleich,
                Tokenart::Ungleich => Rechenart::Ungleich,
                Tokenart::Kleiner => Rechenart::Kleiner,
                Tokenart::KleinerGleich => Rechenart::KleinerGleich,
                Tokenart::Groesser => Rechenart::Groesser,
                Tokenart::GroesserGleich => Rechenart::GroesserGleich,
                _ => break,
            };
            let stelle = self.weiter().stelle;
            let rechts = self.summe()?;
            links = Ausdruck::neu(
                Ausdruckart::Rechnung {
                    art,
                    links: Box::new(links),
                    rechts: Box::new(rechts),
                },
                stelle,
            );
        }
        Ok(links)
    }

    fn summe(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.produkt()?;
        loop {
            let art = match &self.aktuell().art {
                Tokenart::Plus => Rechenart::Plus,
                Tokenart::Minus => Rechenart::Minus,
                _ => break,
            };
            let stelle = self.weiter().stelle;
            let rechts = self.produkt()?;
            links = Ausdruck::neu(
                Ausdruckart::Rechnung {
                    art,
                    links: Box::new(links),
                    rechts: Box::new(rechts),
                },
                stelle,
            );
        }
        Ok(links)
    }

    fn produkt(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.einheit()?;
        loop {
            let art = match &self.aktuell().art {
                Tokenart::Stern => Rechenart::Mal,
                Tokenart::Schraegstrich => Rechenart::Geteilt,
                Tokenart::Prozent => Rechenart::Rest,
                _ => break,
            };
            let stelle = self.weiter().stelle;
            let rechts = self.einheit()?;
            links = Ausdruck::neu(
                Ausdruckart::Rechnung {
                    art,
                    links: Box::new(links),
                    rechts: Box::new(rechts),
                },
                stelle,
            );
        }
        Ok(links)
    }

    fn einheit(&mut self) -> Ergebnis<Ausdruck> {
        if self.aktuell().ist_art(&Tokenart::Minus) {
            let stelle = self.weiter().stelle;
            let innen = self.einheit()?;
            return Ok(Ausdruck::neu(
                Ausdruckart::Negation(Box::new(innen)),
                stelle,
            ));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Ergebnis<Ausdruck> {
        let mut a = self.primitiv()?;
        loop {
            if self.aktuell().ist_art(&Tokenart::Punkt) {
                let stelle = self.weiter().stelle;
                let (name, _) = self.erwarte_bezeichner("Feldname")?;
                a = Ausdruck::neu(
                    Ausdruckart::Feld {
                        basis: Box::new(a),
                        name,
                    },
                    stelle,
                );
            } else if self.aktuell().ist_art(&Tokenart::LinkeEck) {
                let stelle = self.weiter().stelle;
                let index = self.ausdruck()?;
                self.erwarte(Tokenart::RechteEck, "„]“")?;
                a = Ausdruck::neu(
                    Ausdruckart::Index {
                        basis: Box::new(a),
                        index: Box::new(index),
                    },
                    stelle,
                );
            } else {
                break;
            }
        }
        Ok(a)
    }

    fn primitiv(&mut self) -> Ergebnis<Ausdruck> {
        let stelle = self.stelle();
        match self.aktuell().art.clone() {
            Tokenart::Ganzzahl(n) => {
                self.weiter();
                Ok(Ausdruck::neu(Ausdruckart::Ganzzahl(n), stelle))
            }
            Tokenart::Dezimalzahl(s) => {
                self.weiter();
                Ok(Ausdruck::neu(Ausdruckart::Dezimalzahl(s), stelle))
            }
            Tokenart::Schrift(s) => {
                self.weiter();
                Ok(Ausdruck::neu(Ausdruckart::Schrift(s), stelle))
            }
            Tokenart::Schluessel(Schluessel::Wahr) => {
                self.weiter();
                Ok(Ausdruck::neu(Ausdruckart::Wahrheit(true), stelle))
            }
            Tokenart::Schluessel(Schluessel::Falsch) => {
                self.weiter();
                Ok(Ausdruck::neu(Ausdruckart::Wahrheit(false), stelle))
            }
            Tokenart::LinkeEck => {
                self.weiter();
                let mut werte = Vec::new();
                if !self.aktuell().ist_art(&Tokenart::RechteEck) {
                    loop {
                        werte.push(self.ausdruck()?);
                        if self.aktuell().ist_art(&Tokenart::Semikolon) {
                            self.weiter();
                            if self.aktuell().ist_art(&Tokenart::RechteEck) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.erwarte(Tokenart::RechteEck, "„]“")?;
                Ok(Ausdruck::neu(Ausdruckart::Folge(werte), stelle))
            }
            Tokenart::LinkeKlammer => {
                self.weiter();
                let a = self.ausdruck()?;
                self.erwarte(Tokenart::RechteKlammer, "„)“")?;
                Ok(a)
            }
            Tokenart::Bezeichner(name) => {
                self.weiter();
                if self.aktuell().ist_art(&Tokenart::At) {
                    self.weiter();
                    let (zustand, zstelle) = self.erwarte_bezeichner("Zustandsname")?;
                    let mut felder = Vec::new();
                    if self.aktuell().ist_art(&Tokenart::LinksGeschweift) {
                        self.weiter();
                        if !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
                            loop {
                                let (fname, _) = self.erwarte_bezeichner("Feldname")?;
                                self.erwarte(Tokenart::DoppelpunktEinfach, "„:“")?;
                                let wert = self.ausdruck()?;
                                felder.push((fname, wert));
                                if self.aktuell().ist_art(&Tokenart::Komma)
                                    || self.aktuell().ist_art(&Tokenart::Semikolon)
                                {
                                    self.weiter();
                                    if self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
                                        break;
                                    }
                                    continue;
                                }
                                break;
                            }
                        }
                        self.erwarte(Tokenart::RechtsGeschweift, "„}“")?;
                    }
                    let _ = zstelle;
                    return Ok(Ausdruck::neu(
                        Ausdruckart::Zustandsbau {
                            werk: name,
                            zustand,
                            felder,
                        },
                        stelle,
                    ));
                }
                if name == "nichts" {
                    return Ok(Ausdruck::neu(Ausdruckart::Nichts, stelle));
                }
                if self.aktuell().ist_art(&Tokenart::LinkeEck) {
                    self.weiter();
                    let mut argumente = Vec::new();
                    if !self.aktuell().ist_art(&Tokenart::RechteEck) {
                        loop {
                            argumente.push(self.ausdruck()?);
                            if self.aktuell().ist_art(&Tokenart::Semikolon) {
                                self.weiter();
                                if self.aktuell().ist_art(&Tokenart::RechteEck) {
                                    break;
                                }
                                continue;
                            }
                            break;
                        }
                    }
                    self.erwarte(Tokenart::RechteEck, "„]“")?;
                    return Ok(Ausdruck::neu(
                        Ausdruckart::Aufruf { name, argumente },
                        stelle,
                    ));
                }
                if self.aktuell().ist_art(&Tokenart::LinksGeschweift)
                    && name.chars().next().is_some_and(|c| c.is_uppercase())
                {
                    self.weiter();
                    let mut felder = Vec::new();
                    if !self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
                        loop {
                            let (fname, _) = self.erwarte_bezeichner("Feldname")?;
                            self.erwarte(Tokenart::DoppelpunktEinfach, "„:“")?;
                            let wert = self.ausdruck()?;
                            felder.push((fname, wert));
                            if self.aktuell().ist_art(&Tokenart::Komma)
                                || self.aktuell().ist_art(&Tokenart::Semikolon)
                            {
                                self.weiter();
                                if self.aktuell().ist_art(&Tokenart::RechtsGeschweift) {
                                    break;
                                }
                                continue;
                            }
                            break;
                        }
                    }
                    self.erwarte(Tokenart::RechtsGeschweift, "„}“")?;
                    return Ok(Ausdruck::neu(
                        Ausdruckart::Struktur { name, felder },
                        stelle,
                    ));
                }
                Ok(Ausdruck::neu(Ausdruckart::Name(name), stelle))
            }
            _ => self.fehler(
                "satz.ausdruck_erwartet",
                format!(
                    "Ausdruck erwartet, gefunden wurde {}.",
                    self.aktuell().beschreibung()
                ),
            ),
        }
    }
}

trait AttributPruefung {
    fn eq_bezeichner_attribut(self) -> bool;
}

impl AttributPruefung for Tokenart {
    fn eq_bezeichner_attribut(self) -> bool {
        matches!(self, Tokenart::Bezeichner(ref n) if matches!(n.as_str(), "anmeldung" | "rolle" | "zeitlimit" | "protokoll"))
    }
}

pub fn analysiere(tokens: Vec<Token>, datei: impl Into<String>) -> Ergebnis<Programm> {
    let mut s = Satzbau::neu(tokens, datei);
    s.programm()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wortanalyse::Wortanalyse;

    fn parse(q: &str) -> Programm {
        let mut a = Wortanalyse::neu(q, "test.gef");
        let t = a.analysieren().unwrap();
        analysiere(t, "test.gef").unwrap()
    }

    #[test]
    fn parst_werk_und_ausdruck() {
        let p = parse(
            "werk Berechnung { beginn { wert menge :: Ganzzahl := 120\n ausgeben menge * 2 } }",
        );
        assert_eq!(p.werke.len(), 1);
        assert_eq!(p.werke[0].rumpf.anweisungen.len(), 2);
    }

    #[test]
    fn parst_gefuege_und_bedingung() {
        let p =
            parse("gefüge Ware { nummer :: Schrift bestand :: Ganzzahl bedingung bestand >= 0 }");
        assert_eq!(p.strukturen[0].felder.len(), 2);
        assert_eq!(p.strukturen[0].bedingungen.len(), 1);
    }

    #[test]
    fn parst_zustandswerk() {
        let q = "zustandswerk Bestellung { zustand Erstellt zustand Bezahlt anfang Erstellt ende Bezahlt wechsel Erstellt -> Bezahlt { voraussetzung ok } }";
        let p = parse(q);
        assert_eq!(p.zustandswerke[0].zustaende.len(), 2);
        assert_eq!(p.zustandswerke[0].wechsel.len(), 1);
    }

    #[test]
    fn parst_dienst() {
        let q = "dienst Lagerdienst { zugang Warenliste [suchwort :: Schrift] ergibt Folge[Schrift] { ergebnis [suchwort] } }";
        let p = parse(q);
        assert_eq!(p.dienste[0].zugaenge.len(), 1);
    }
}
