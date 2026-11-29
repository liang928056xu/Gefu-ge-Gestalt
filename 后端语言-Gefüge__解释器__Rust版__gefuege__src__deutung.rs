use std::collections::HashMap;
use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::datenbank::{Datenbank, Datenbankfehler};
use crate::dezimal::Dezimal;
use crate::satz::*;
use crate::wert::{Strukturwert, Wert, Zustandswert};

#[derive(Debug, Clone)]
pub struct Laufzeitfehler {
    pub art: String,
    pub text: String,
}

impl Laufzeitfehler {
    pub fn neu(art: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            art: art.into(),
            text: text.into(),
        }
    }

    pub fn intern(text: impl Into<String>) -> Self {
        Self::neu("intern.fehler", text)
    }

    pub fn eingabe(text: impl Into<String>) -> Self {
        Self::neu("eingabe.ungueltig", text)
    }

    pub fn berechtigung(text: impl Into<String>) -> Self {
        Self::neu("berechtigung.verweigert", text)
    }
}

impl std::fmt::Display for Laufzeitfehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "fehler[{}]: {}", self.art, self.text)
    }
}

impl std::error::Error for Laufzeitfehler {}

pub type DeutErgebnis<T> = Result<T, Laufzeitfehler>;

#[derive(Debug, Clone)]
pub struct Sitzung {
    pub benutzer: String,
    pub rolle: String,
}

#[derive(Debug, Clone)]
struct Bindung {
    wert: Wert,
    typ: Typ,
    fest: bool,
}

#[derive(Debug, Clone, Default)]
struct Umgebung {
    ebenen: Vec<HashMap<String, Bindung>>,
}

impl Umgebung {
    fn neu() -> Self {
        Self {
            ebenen: vec![HashMap::new()],
        }
    }

    fn oeffne(&mut self) {
        self.ebenen.push(HashMap::new());
    }

    fn schliesse(&mut self) {
        if self.ebenen.len() > 1 {
            self.ebenen.pop();
        }
    }

    fn binde(&mut self, name: &str, wert: Wert, typ: Typ, fest: bool) -> DeutErgebnis<()> {
        if let Some(ebene) = self.ebenen.last_mut() {
            if ebene.contains_key(name) {
                return Err(Laufzeitfehler::neu(
                    "namen.doppelt",
                    format!("Die Variable „{name}“ ist bereits deklariert."),
                ));
            }
            ebene.insert(name.to_string(), Bindung { wert, typ, fest });
        }
        Ok(())
    }

    fn lies(&self, name: &str) -> DeutErgebnis<&Bindung> {
        self.ebenen
            .iter()
            .rev()
            .find_map(|e| e.get(name))
            .ok_or_else(|| {
                Laufzeitfehler::neu(
                    "namen.unbekannt",
                    format!("Die Variable „{name}“ ist nicht deklariert."),
                )
            })
    }

    fn lies_mut(&mut self, name: &str) -> DeutErgebnis<&mut Bindung> {
        for ebene in self.ebenen.iter_mut().rev() {
            if let Some(b) = ebene.get_mut(name) {
                return Ok(b);
            }
        }
        Err(Laufzeitfehler::neu(
            "namen.unbekannt",
            format!("Die Variable „{name}“ ist nicht deklariert."),
        ))
    }

    fn typ(&self, name: &str) -> Option<Typ> {
        self.lies(name).ok().map(|b| b.typ.clone())
    }
}

enum Fluss {
    Weiter,
    Ergebnis(Wert),
}

pub struct Deuter {
    pub programm: Programm,
    pub datenbank: Option<Datenbank>,
    pub sitzungen: HashMap<String, Sitzung>,
    umgebung: Umgebung,
    pub ausgaben: Vec<String>,
    zufallszustand: u64,
    pub still: bool,
}

impl Deuter {
    pub fn neu(programm: Programm) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);
        Self {
            programm,

            datenbank: None,
            sitzungen: HashMap::new(),
            umgebung: Umgebung::neu(),
            ausgaben: Vec::new(),
            zufallszustand: seed ^ (std::process::id() as u64),
            still: false,
        }
    }

    pub fn mit_datenbank(mut self, db: Datenbank) -> Self {
        self.datenbank = Some(db);
        self
    }

        pub fn transaktion_starten(&self) -> Result<(), String> {
        if let Some(db) = &self.datenbank {
            db.transaktion_starten()
                .map_err(|e| format!("Transaktion konnte nicht gestartet werden: {}", e.text))
        } else {
            Ok(())
        }
    }

    pub fn transaktion_bestaetigen(&self) -> Result<(), String> {
        if let Some(db) = &self.datenbank {
            db.transaktion_bestaetigen()
                .map_err(|e| format!("Transaktion konnte nicht bestätigt werden: {}", e.text))
        } else {
            Ok(())
        }
    }

    pub fn transaktion_zurueckrollen(&self) -> Result<(), String> {
        if let Some(db) = &self.datenbank {
            db.transaktion_zurueckrollen()
                .map_err(|e| format!("Rückrollen fehlgeschlagen: {}", e.text))
        } else {
            Ok(())
        }
    }

    pub fn deute_werk(&mut self, name: &str) -> DeutErgebnis<()> {
        let werk = self.programm.werk(name).cloned().ok_or_else(|| {
            Laufzeitfehler::neu(
                "werk.unbekannt",
                format!("Das Werk „{name}“ ist nicht deklariert."),
            )
        })?;
        self.umgebung = Umgebung::neu();
        self.fuehre_block(&werk.rumpf)?;
        Ok(())
    }

    pub fn deute_erstes_werk(&mut self) -> DeutErgebnis<()> {
        let name = self
            .programm
            .werke
            .first()
            .map(|w| w.name.clone())
            .ok_or_else(|| {
                Laufzeitfehler::neu(
                    "werk.fehlt",
                    "Das Programm enthält kein Werk mit beginn-Block.",
                )
            })?;
        self.deute_werk(&name)
    }

    fn neue_sitzung(&mut self, benutzer: &str, rolle: &str) -> String {
        let token = zufaellig_hex(32);
        self.sitzungen.insert(
            token.clone(),
            Sitzung {
                benutzer: benutzer.to_string(),
                rolle: rolle.to_string(),
            },
        );
        token
    }

    fn sitzung_lesen(&self, token: &str) -> Option<&Sitzung> {
        self.sitzungen.get(token)
    }

    fn fuehre_block(&mut self, block: &Block) -> DeutErgebnis<Fluss> {
        self.umgebung.oeffne();
        let ergebnis = self.fuehre_anweisungen(&block.anweisungen);
        self.umgebung.schliesse();
        ergebnis
    }

    fn fuehre_anweisungen(&mut self, anweisungen: &[Anweisung]) -> DeutErgebnis<Fluss> {
        for a in anweisungen {
            match self.fuehre_anweisung(a)? {
                Fluss::Weiter => {}
                f @ Fluss::Ergebnis(_) => return Ok(f),
            }
        }
        Ok(Fluss::Weiter)
    }

    fn fuehre_anweisung(&mut self, a: &Anweisung) -> DeutErgebnis<Fluss> {
        match &a.art {
            Anweisungsart::Deklaration {
                name,
                typ,
                wert,
                fest,
            } => {
                let w = self.werte(wert)?;
                let t = typ.clone().unwrap_or_else(|| Typ::Unbekannt);
                self.umgebung.binde(name, w, t, *fest)?;
            }
            Anweisungsart::Zuweisung { name, wert } => {
                let w = self.werte(wert)?;
                let b = self.umgebung.lies_mut(name)?;
                if b.fest {
                    return Err(Laufzeitfehler::neu(
                        "typ.konstante",
                        format!("Die Konstante „{name}“ kann nicht verändert werden."),
                    ));
                }
                if let Typ::Zustandlich(_, _) = b.typ {
                    // Ein Zustandswechsel erfolgt ausschließlich über überführen.
                    return Err(Laufzeitfehler::neu(
                        "zustand.direktzuweisung",
                        "Zustandswerte dürfen nicht direkt zugewiesen werden; verwende überführen.",
                    ));
                }
                b.wert = w;
            }
            Anweisungsart::Ausgabe(e) => {
                let w = self.werte(e)?;
                let text = w.als_text();
                if !self.still {
                    println!("{text}");
                }
                self.ausgaben.push(text);
            }
            Anweisungsart::Ergebnis(e) => {
                let w = match e {
                    Some(e) => self.werte(e)?,
                    None => Wert::Nichts,
                };
                return Ok(Fluss::Ergebnis(w));
            }
            Anweisungsart::Wenn { zweige, sonst } => {
                for (b, block) in zweige {
                    if self.werte(b)?.als_wahrheit().unwrap_or(false) {
                        if let Fluss::Ergebnis(w) = self.fuehre_block(block)? {
                            return Ok(Fluss::Ergebnis(w));
                        }
                        return Ok(Fluss::Weiter);
                    }
                }
                if let Some(block) = sonst {
                    if let Fluss::Ergebnis(w) = self.fuehre_block(block)? {
                        return Ok(Fluss::Ergebnis(w));
                    }
                }
            }
            Anweisungsart::Solange { bedingung, rumpf } => {
                let mut schutz = 0usize;
                while self.werte(bedingung)?.als_wahrheit().unwrap_or(false) {
                    schutz += 1;
                    if schutz > 10_000_000 {
                        return Err(Laufzeitfehler::neu(
                            "laufzeit.schleife",
                            "Die Schleife wurde nach zehn Millionen Durchläufen abgebrochen.",
                        ));
                    }
                    if let Fluss::Ergebnis(w) = self.fuehre_block(rumpf)? {
                        return Ok(Fluss::Ergebnis(w));
                    }
                }
            }
            Anweisungsart::Fuer {
                name,
                quelle,
                rumpf,
            } => {
                let quelle = self.werte(quelle)?;
                let werte = match quelle {
                    Wert::Folge(w) => w,
                    _ => {
                        return Err(Laufzeitfehler::intern(
                            "Für-Schleife über einen Nicht-Folge-Wert.",
                        ));
                    }
                };
                for w in werte {
                    self.umgebung.oeffne();
                    self.umgebung.binde(name, w, Typ::Unbekannt, true)?;
                    let ergebnis = self.fuehre_block(rumpf);
                    self.umgebung.schliesse();
                    if let Fluss::Ergebnis(w) = ergebnis? {
                        return Ok(Fluss::Ergebnis(w));
                    }
                }
            }
            Anweisungsart::Versuch {
                rumpf,
                fehlername,
                fang,
            } => match self.fuehre_block(rumpf) {
                Ok(f) => return Ok(f),
                Err(e) => {
                    self.umgebung.oeffne();
                    self.umgebung
                        .binde(fehlername, Wert::Schrift(e.text), Typ::Schrift, true)?;
                    let ergebnis = self.fuehre_block(fang);
                    self.umgebung.schliesse();
                    if let Fluss::Ergebnis(w) = ergebnis? {
                        return Ok(Fluss::Ergebnis(w));
                    }
                }
            },
            Anweisungsart::Wirf(e) => {
                let w = self.werte(e)?;
                return Err(Laufzeitfehler::neu("anwendung.fehler", w.als_text()));
            }
            Anweisungsart::Uebergang { name, nach } => {
                self.ueberfuehre(name, nach)?;
            }
            Anweisungsart::Ausdruck(e) => {
                self.werte(e)?;
            }
        }
        Ok(Fluss::Weiter)
    }

    fn ueberfuehre(&mut self, name: &str, nach: &str) -> DeutErgebnis<()> {
        let startwert = self.umgebung.lies(name)?.wert.clone();
        let zustandswert = match startwert {
            Wert::Zustand(z) => z,
            _ => {
                return Err(Laufzeitfehler::neu(
                    "zustand.typ",
                    format!("„{name}“ ist kein Zustandswert."),
                ));
            }
        };
        let werk = zustandswert.werk.clone();
        let von = zustandswert.zustand.clone();
        let definition = self
            .programm
            .zustandswerk(&werk)
            .cloned()
            .ok_or_else(|| Laufzeitfehler::intern(format!("Zustandswerk {werk} fehlt.")))?;
        let wechsel = definition
            .wechsel
            .iter()
            .find(|w| w.von == von && w.nach == nach)
            .cloned()
            .ok_or_else(|| {
                Laufzeitfehler::neu(
                    "zustand.uebergang_abgelehnt",
                    format!("Der Wechsel von {werk}@{von} nach {werk}@{nach} ist nicht erlaubt."),
                )
            })?;
        if let Some(guard) = &wechsel.voraussetzung {
            let args = self.argumente_fuer_zustand(guard, &zustandswert);
            let wert = self.rufe_prozedur(guard, args)?;
            if !wert.als_wahrheit().unwrap_or(false) {
                return Err(Laufzeitfehler::neu(
                    "zustand.uebergang_abgelehnt",
                    format!("Die Voraussetzung „{guard}“ ist nicht erfüllt."),
                ));
            }
        }
        if let Some(block) = &wechsel.austritt {
            if let Fluss::Ergebnis(_) = self.fuehre_block(block)? {
                return Err(Laufzeitfehler::intern("Ergebnis in einem Austrittsblock."));
            }
        }
        if let Some(aktion) = &wechsel.ausfuehren {
            let args = self.argumente_fuer_zustand(aktion, &zustandswert);
            self.rufe_prozedur(aktion, args)?;
        }
        if let Some(block) = &wechsel.eintritt {
            if let Fluss::Ergebnis(_) = self.fuehre_block(block)? {
                return Err(Laufzeitfehler::intern("Ergebnis in einem Eintrittsblock."));
            }
        }
        let b = self.umgebung.lies_mut(name)?;
        if let Wert::Zustand(z) = &mut b.wert {
            z.zustand = nach.to_string();
        }
        if let Typ::Zustandlich(w, _) = &b.typ {
            b.typ = Typ::Zustandlich(w.clone(), nach.to_string());
        }
        Ok(())
    }

    fn argumente_fuer_zustand(&self, prozedur: &str, wert: &Zustandswert) -> Vec<Wert> {
        let braucht_wert = self
            .programm
            .prozedur(prozedur)
            .map(|p| p.parameter.len() == 1)
            .unwrap_or(false);
        if braucht_wert {
            vec![Wert::Zustand(wert.clone())]
        } else {
            Vec::new()
        }
    }

    fn werte(&mut self, a: &Ausdruck) -> DeutErgebnis<Wert> {
        match &a.art {
            Ausdruckart::Ganzzahl(n) => Ok(Wert::Ganz(*n)),
            Ausdruckart::Dezimalzahl(text) => Ok(Wert::Dezimal(
                Dezimal::aus_text(text, &self.programm.datei, a.stelle)
                    .map_err(|e| Laufzeitfehler::neu(e.code, e.text))?,
            )),
            Ausdruckart::Schrift(s) => Ok(Wert::Schrift(s.clone())),
            Ausdruckart::Wahrheit(b) => Ok(Wert::Wahrheit(*b)),
            Ausdruckart::Nichts => Ok(Wert::Nichts),
            Ausdruckart::Folge(ausdruecke) => {
                let mut werte = Vec::with_capacity(ausdruecke.len());
                for x in ausdruecke {
                    werte.push(self.werte(x)?);
                }
                Ok(Wert::Folge(werte))
            }
            Ausdruckart::Name(name) => Ok(self.umgebung.lies(name)?.wert.clone()),
            Ausdruckart::Aufruf { name, argumente } => {
                if self.umgebung.lies(name).is_ok() {
                    let basis = self.umgebung.lies(name)?.wert.clone();
                    if argumente.len() != 1 {
                        return Err(Laufzeitfehler::intern("Index mit falscher Argumentzahl."));
                    }
                    let idx = self.werte(&argumente[0])?.als_ganz().unwrap_or(0);
                    return match basis {
                        Wert::Folge(w) => {
                            if idx < 0 || idx as usize >= w.len() {
                                Err(Laufzeitfehler::neu(
                                    "laufzeit.index",
                                    format!("Der Index {idx} liegt außerhalb der Folge."),
                                ))
                            } else {
                                Ok(w[idx as usize].clone())
                            }
                        }
                        Wert::Schrift(s) => Ok(Wert::Schrift(
                            s.chars()
                                .nth(idx.max(0) as usize)
                                .map(|c| c.to_string())
                                .unwrap_or_default(),
                        )),
                        _ => Err(Laufzeitfehler::intern("Nicht indexierbarer Wert.")),
                    };
                }
                if matches!(
                    name.as_str(),
                    "speicher_alle"
                        | "speicher_suchen"
                        | "speicher_anlegen"
                        | "speicher_aktualisieren"
                        | "speicher_aktualisieren_versioniert"
                        | "speicher_version"
                        | "speicher_löschen"
                ) {
                    let mut args = Vec::with_capacity(argumente.len());
                    if let Some(Ausdruck {
                        art: Ausdruckart::Name(t),
                        ..
                    }) = argumente.first()
                    {
                        args.push(Wert::Schrift(t.clone()));
                    }
                    for x in argumente.iter().skip(1) {
                        args.push(self.werte(x)?);
                    }
                    return self.rufe_builtin(name, args);
                }
                let mut args = Vec::with_capacity(argumente.len());
                for x in argumente {
                    args.push(self.werte(x)?);
                }
                if self.programm.prozedur(name).is_some() {
                    self.rufe_prozedur(name, args)
                } else {
                    self.rufe_builtin(name, args)
                }
            }
            Ausdruckart::Feld { basis, name } => {
                let b = self.werte(basis)?;
                match b {
                    Wert::Struktur(s) => s
                        .felder
                        .get(name)
                        .cloned()
                        .ok_or_else(|| Laufzeitfehler::intern(format!("Feld „{name}“ fehlt."))),
                    Wert::Zustand(z) => z.daten.get(name).cloned().ok_or_else(|| {
                        Laufzeitfehler::intern(format!("Zustandsfeld „{name}“ fehlt."))
                    }),
                    _ => Err(Laufzeitfehler::intern("Feldzugriff auf Nicht-Struktur.")),
                }
            }
            Ausdruckart::Index { basis, index } => {
                let b = self.werte(basis)?;
                let i = self.werte(index)?.als_ganz().unwrap_or(0);
                match b {
                    Wert::Folge(w) => w.get(i.max(0) as usize).cloned().ok_or_else(|| {
                        Laufzeitfehler::neu(
                            "laufzeit.index",
                            "Der Index liegt außerhalb der Folge.",
                        )
                    }),
                    Wert::Schrift(s) => Ok(Wert::Schrift(
                        s.chars()
                            .nth(i.max(0) as usize)
                            .map(|c| c.to_string())
                            .unwrap_or_default(),
                    )),
                    _ => Err(Laufzeitfehler::intern("Nicht indexierbarer Wert.")),
                }
            }
            Ausdruckart::Struktur { name, felder } => {
                let definition = self
                    .programm
                    .struktur(name)
                    .cloned()
                    .or_else(|| {
                        self.programm.tabelle(name).map(|t| Struktur {
                            name: t.name.clone(),
                            felder: t
                                .felder
                                .iter()
                                .map(|f| Feld {
                                    name: f.name.clone(),
                                    typ: f.typ.clone(),
                                    stelle: f.stelle,
                                })
                                .collect(),
                            bedingungen: Vec::new(),
                            stelle: t.stelle,
                        })
                    })
                    .ok_or_else(|| Laufzeitfehler::intern(format!("Struktur „{name}“ fehlt.")))?;
                let mut werte = std::collections::BTreeMap::new();
                for (fname, fa) in felder {
                    werte.insert(fname.clone(), self.werte(fa)?);
                }
                let struktur = Strukturwert {
                    typ: name.clone(),
                    felder: werte,
                };
                self.pruefe_invarianten(&definition, &struktur)?;
                Ok(Wert::Struktur(struktur))
            }
            Ausdruckart::Zustandsbau {
                werk,
                zustand,
                felder,
            } => {
                let definition = self.programm.zustandswerk(werk).cloned().ok_or_else(|| {
                    Laufzeitfehler::neu(
                        "zustand.unbekannt",
                        format!("Das Zustandswerk „{werk}“ ist nicht deklariert."),
                    )
                })?;
                if !definition.zustaende.iter().any(|z| z == zustand) {
                    return Err(Laufzeitfehler::neu(
                        "zustand.ziel_unbekannt",
                        format!("Der Zustand „{zustand}“ ist nicht deklariert."),
                    ));
                }
                let mut daten = std::collections::BTreeMap::new();
                for (name, ausdruck) in felder {
                    daten.insert(name.clone(), self.werte(ausdruck)?);
                }
                for feld in definition
                    .zustandsdaten
                    .get(zustand)
                    .cloned()
                    .unwrap_or_default()
                {
                    if !daten.contains_key(&feld.name) {
                        return Err(Laufzeitfehler::neu(
                            "zustand.feld_fehlt",
                            format!(
                                "Beim Aufbau von {werk}@{zustand} fehlt das Feld „{}“.",
                                feld.name
                            ),
                        ));
                    }
                }
                Ok(Wert::Zustand(Zustandswert {
                    werk: werk.clone(),
                    zustand: zustand.clone(),
                    daten,
                }))
            }
            Ausdruckart::Negation(inner) => match self.werte(inner)? {
                Wert::Ganz(n) => Ok(Wert::Ganz(-n)),
                Wert::Dezimal(d) => Ok(Wert::Dezimal(-d)),
                _ => Err(Laufzeitfehler::intern("Negation eines Nicht-Zahlenwerts.")),
            },
            Ausdruckart::Nicht(inner) => Ok(Wert::Wahrheit(
                !self.werte(inner)?.als_wahrheit().unwrap_or(false),
            )),
            Ausdruckart::Rechnung { art, links, rechts } => {
                if *art == Rechenart::Und {
                    if !self.werte(links)?.als_wahrheit().unwrap_or(false) {
                        return Ok(Wert::Wahrheit(false));
                    }
                    return Ok(Wert::Wahrheit(
                        self.werte(rechts)?.als_wahrheit().unwrap_or(false),
                    ));
                }
                if *art == Rechenart::Oder {
                    if self.werte(links)?.als_wahrheit().unwrap_or(false) {
                        return Ok(Wert::Wahrheit(true));
                    }
                    return Ok(Wert::Wahrheit(
                        self.werte(rechts)?.als_wahrheit().unwrap_or(false),
                    ));
                }
                let l = self.werte(links)?;
                let r = self.werte(rechts)?;
                self.rechne(*art, l, r)
            }
        }
    }

    fn rechne(&self, art: Rechenart, l: Wert, r: Wert) -> DeutErgebnis<Wert> {
        use Rechenart::*;
        let als_d = |w: &Wert| -> Option<Dezimal> {
            match w {
                Wert::Ganz(n) => Some(Dezimal::aus_ganzzahl(*n)),
                Wert::Dezimal(d) => Some(*d),
                _ => None,
            }
        };
        let gemischt = matches!(
            (&l, &r),
            (Wert::Ganz(_), Wert::Dezimal(_)) | (Wert::Dezimal(_), Wert::Ganz(_))
        );
        if gemischt && matches!(art, Plus | Minus | Mal | Geteilt) {
            let a = als_d(&l).unwrap();
            let b = als_d(&r).unwrap();
            let ergebnis = match art {
                Plus => a.addiert(b),
                Minus => a.subtrahiert(b),
                Mal => a.multipliziert(b),
                Geteilt => a.dividiert(b),
                _ => unreachable!(),
            };
            return ergebnis.map(Wert::Dezimal).ok_or_else(|| {
                Laufzeitfehler::neu(
                    "laufzeit.ueberlauf",
                    "Dezimalüberlauf oder Division durch null.",
                )
            });
        }
        if gemischt
            && matches!(
                art,
                Gleich | Ungleich | Kleiner | KleinerGleich | Groesser | GroesserGleich
            )
        {
            let a = als_d(&l).unwrap();
            let b = als_d(&r).unwrap();
            let ord = a.cmp(&b);
            let wert = match art {
                Gleich => ord == std::cmp::Ordering::Equal,
                Ungleich => ord != std::cmp::Ordering::Equal,
                Kleiner => ord == std::cmp::Ordering::Less,
                KleinerGleich => ord != std::cmp::Ordering::Greater,
                Groesser => ord == std::cmp::Ordering::Greater,
                GroesserGleich => ord != std::cmp::Ordering::Less,
                _ => unreachable!(),
            };
            return Ok(Wert::Wahrheit(wert));
        }
        match art {
            Plus => match (l, r) {
                (Wert::Ganz(a), Wert::Ganz(b)) => a
                    .checked_add(b)
                    .map(Wert::Ganz)
                    .ok_or_else(|| Laufzeitfehler::neu("laufzeit.ueberlauf", "Ganzzahlüberlauf.")),
                (Wert::Dezimal(a), Wert::Dezimal(b)) => a
                    .addiert(b)
                    .map(Wert::Dezimal)
                    .ok_or_else(|| Laufzeitfehler::neu("laufzeit.ueberlauf", "Dezimalüberlauf.")),
                (Wert::Schrift(a), Wert::Schrift(b)) => Ok(Wert::Schrift(a + &b)),
                (Wert::Folge(mut a), Wert::Folge(b)) => {
                    a.extend(b);
                    Ok(Wert::Folge(a))
                }
                _ => Err(Laufzeitfehler::intern("Ungültige Addition.")),
            },
            Minus => match (l, r) {
                (Wert::Ganz(a), Wert::Ganz(b)) => a
                    .checked_sub(b)
                    .map(Wert::Ganz)
                    .ok_or_else(|| Laufzeitfehler::neu("laufzeit.ueberlauf", "Ganzzahlüberlauf.")),
                (Wert::Dezimal(a), Wert::Dezimal(b)) => a
                    .subtrahiert(b)
                    .map(Wert::Dezimal)
                    .ok_or_else(|| Laufzeitfehler::neu("laufzeit.ueberlauf", "Dezimalüberlauf.")),
                _ => Err(Laufzeitfehler::intern("Ungültige Subtraktion.")),
            },
            Mal => match (l, r) {
                (Wert::Ganz(a), Wert::Ganz(b)) => a
                    .checked_mul(b)
                    .map(Wert::Ganz)
                    .ok_or_else(|| Laufzeitfehler::neu("laufzeit.ueberlauf", "Ganzzahlüberlauf.")),
                (Wert::Dezimal(a), Wert::Dezimal(b)) => a
                    .multipliziert(b)
                    .map(Wert::Dezimal)
                    .ok_or_else(|| Laufzeitfehler::neu("laufzeit.ueberlauf", "Dezimalüberlauf.")),
                _ => Err(Laufzeitfehler::intern("Ungültige Multiplikation.")),
            },
            Geteilt => match (l, r) {
                (Wert::Ganz(_), Wert::Ganz(0)) => Err(Laufzeitfehler::neu(
                    "laufzeit.division_durch_null",
                    "Division durch null.",
                )),
                (Wert::Ganz(a), Wert::Ganz(b)) => Ok(Wert::Ganz(a / b)),
                (Wert::Dezimal(a), Wert::Dezimal(b)) => {
                    a.dividiert(b).map(Wert::Dezimal).ok_or_else(|| {
                        Laufzeitfehler::neu("laufzeit.division_durch_null", "Division durch null.")
                    })
                }
                _ => Err(Laufzeitfehler::intern("Ungültige Division.")),
            },
            Rest => match (l, r) {
                (Wert::Ganz(_), Wert::Ganz(0)) => Err(Laufzeitfehler::neu(
                    "laufzeit.division_durch_null",
                    "Rest durch null.",
                )),
                (Wert::Ganz(a), Wert::Ganz(b)) => Ok(Wert::Ganz(a % b)),
                _ => Err(Laufzeitfehler::intern("Ungültiger Rest.")),
            },
            Gleich | Ungleich | Kleiner | KleinerGleich | Groesser | GroesserGleich => {
                let ord = match (&l, &r) {
                    (Wert::Ganz(a), Wert::Ganz(b)) => a.cmp(b),
                    (Wert::Dezimal(a), Wert::Dezimal(b)) => a.cmp(b),
                    (Wert::Schrift(a), Wert::Schrift(b)) => a.cmp(b),
                    (Wert::Wahrheit(a), Wert::Wahrheit(b)) => a.cmp(b),
                    (Wert::Nichts, Wert::Nichts) => std::cmp::Ordering::Equal,
                    _ => {
                        return Err(Laufzeitfehler::intern("Ungültiger Vergleich."));
                    }
                };
                let wert = match art {
                    Gleich => l == r,
                    Ungleich => l != r,
                    Kleiner => ord == std::cmp::Ordering::Less,
                    KleinerGleich => ord != std::cmp::Ordering::Greater,
                    Groesser => ord == std::cmp::Ordering::Greater,
                    GroesserGleich => ord != std::cmp::Ordering::Less,
                    _ => unreachable!(),
                };
                Ok(Wert::Wahrheit(wert))
            }
            Und | Oder => unreachable!("Kurzschluss behandelt"),
        }
    }

    fn pruefe_invarianten(
        &mut self,
        definition: &Struktur,
        struktur: &Strukturwert,
    ) -> DeutErgebnis<()> {
        if definition.bedingungen.is_empty() {
            return Ok(());
        }
        self.umgebung.oeffne();
        for (name, wert) in &struktur.felder {
            self.umgebung
                .binde(name, wert.clone(), Typ::Unbekannt, true)?;
        }
        let mut fehler = None;
        for bedingung in &definition.bedingungen {
            match self.werte(bedingung) {
                Ok(Wert::Wahrheit(true)) => {}
                Ok(_) => {
                    fehler = Some(Laufzeitfehler::neu(
                        "vertrag.invariante",
                        format!("Die Invariante von „{}“ ist verletzt.", definition.name),
                    ));
                    break;
                }
                Err(e) => {
                    fehler = Some(e);
                    break;
                }
            }
        }
        self.umgebung.schliesse();
        if let Some(e) = fehler {
            return Err(e);
        }
        Ok(())
    }

    fn rufe_prozedur(&mut self, name: &str, argumente: Vec<Wert>) -> DeutErgebnis<Wert> {
        let prozedur = self
            .programm
            .prozedur(name)
            .cloned()
            .ok_or_else(|| Laufzeitfehler::intern(format!("Prozedur „{name}“ fehlt.")))?;
        if prozedur.parameter.len() != argumente.len() {
            return Err(Laufzeitfehler::intern(format!(
                "Prozedur „{name}“: falsche Argumentzahl."
            )));
        }
        let alte = std::mem::replace(&mut self.umgebung, Umgebung::neu());
        for (param, wert) in prozedur.parameter.iter().zip(argumente) {
            self.umgebung
                .binde(&param.name, wert, param.typ.clone(), false)?;
        }
        let mut vertragsfehler = None;
        for regel in &prozedur.vertrag {
            if regel.art == Vertragsart::Vorbedingung {
                match self.werte(&regel.ausdruck) {
                    Ok(Wert::Wahrheit(true)) => {}
                    Ok(_) => {
                        vertragsfehler = Some(Laufzeitfehler::neu(
                            "vertrag.vorbedingung",
                            format!("Die Vorbedingung von „{name}“ ist verletzt."),
                        ));
                        break;
                    }
                    Err(e) => {
                        vertragsfehler = Some(e);
                        break;
                    }
                }
            }
        }
        let mut ergebnis = None;
        if vertragsfehler.is_none() {
            match self.fuehre_block(&prozedur.rumpf) {
                Ok(Fluss::Ergebnis(w)) => ergebnis = Some(w),
                Ok(Fluss::Weiter) => {
                    if prozedur.ergebnis.is_some() {
                        vertragsfehler = Some(Laufzeitfehler::neu(
                            "laufzeit.ergebnis_fehlt",
                            format!("Die Prozedur „{name}“ hat kein Ergebnis geliefert."),
                        ));
                    } else {
                        ergebnis = Some(Wert::Nichts);
                    }
                }
                Err(e) => vertragsfehler = Some(e),
            }
        }
        if vertragsfehler.is_none() {
            for regel in &prozedur.vertrag {
                if regel.art == Vertragsart::Nachbedingung {
                    match self.werte(&regel.ausdruck) {
                        Ok(Wert::Wahrheit(true)) => {}
                        Ok(_) => {
                            vertragsfehler = Some(Laufzeitfehler::neu(
                                "vertrag.nachbedingung",
                                format!("Die Nachbedingung von „{name}“ ist verletzt."),
                            ));
                            break;
                        }
                        Err(e) => {
                            vertragsfehler = Some(e);
                            break;
                        }
                    }
                }
            }
        }
        self.umgebung = alte;
        if let Some(e) = vertragsfehler {
            return Err(e);
        }
        Ok(ergebnis.unwrap_or(Wert::Nichts))
    }

    fn rufe_builtin(&mut self, name: &str, argumente: Vec<Wert>) -> DeutErgebnis<Wert> {
        match name {
            "länge" => match argumente.first() {
                Some(Wert::Folge(f)) => Ok(Wert::Ganz(f.len() as i64)),
                Some(Wert::Schrift(s)) => Ok(Wert::Ganz(s.chars().count() as i64)),
                _ => Err(Laufzeitfehler::intern("länge: falscher Typ.")),
            },
            "text" => Ok(Wert::Schrift(
                argumente.first().map(Wert::als_text).unwrap_or_default(),
            )),
            "ganzzahl" => match argumente.first() {
                Some(Wert::Ganz(n)) => Ok(Wert::Ganz(*n)),
                Some(Wert::Dezimal(d)) => Ok(Wert::Ganz(d.ganzzahl_teil())),
                Some(Wert::Schrift(s)) => s
                    .trim()
                    .parse::<i64>()
                    .map(Wert::Ganz)
                    .map_err(|_| Laufzeitfehler::eingabe(format!("„{s}“ ist keine Ganzzahl."))),
                _ => Err(Laufzeitfehler::intern("ganzzahl: falscher Typ.")),
            },
            "dezimal" => {
                let text = match argumente.first() {
                    Some(Wert::Dezimal(d)) => return Ok(Wert::Dezimal(*d)),
                    Some(Wert::Ganz(n)) => return Ok(Wert::Dezimal(Dezimal::aus_ganzzahl(*n))),
                    Some(Wert::Schrift(s)) => s.replace('.', ","),
                    _ => return Err(Laufzeitfehler::intern("dezimal: falscher Typ.")),
                };
                let d = Dezimal::aus_text(&text, "laufzeit", crate::stelle::Stelle::default())
                    .map_err(|e| Laufzeitfehler::neu(e.code, e.text))?;
                Ok(Wert::Dezimal(d))
            }
            "abs" => match argumente.first() {
                Some(Wert::Ganz(n)) => Ok(Wert::Ganz(n.checked_abs().ok_or_else(|| {
                    Laufzeitfehler::neu("laufzeit.ueberlauf", "Überlauf bei abs.")
                })?)),
                Some(Wert::Dezimal(d)) => Ok(Wert::Dezimal(Dezimal(d.0.abs()))),
                _ => Err(Laufzeitfehler::intern("abs: falscher Typ.")),
            },
            "runde" | "aufrunden" | "abrunden" => match argumente.first() {
                Some(Wert::Dezimal(d)) => {
                    let negativ = d.0 < 0;
                    let abs = d.0.abs();
                    let ganz = abs / Dezimal::SKALA;
                    let rest = abs % Dezimal::SKALA;
                    let wert = match name {
                        "aufrunden" => {
                            if rest > 0 {
                                ganz + 1
                            } else {
                                ganz
                            }
                        }
                        "abrunden" => ganz,
                        _ => {
                            if rest * 2 >= Dezimal::SKALA {
                                ganz + 1
                            } else {
                                ganz
                            }
                        }
                    };
                    Ok(Wert::Ganz(if negativ { -wert } else { wert } as i64))
                }
                _ => Err(Laufzeitfehler::intern("Runden: Dezimalzahl erwartet.")),
            },
            "wurzel" => {
                let x = zahl_als_f64(argumente.first())?;
                Ok(Wert::Dezimal(Dezimal::aus_f64(x.max(0.0).sqrt())))
            }
            "sinus" => Ok(Wert::Dezimal(Dezimal::aus_f64(
                zahl_als_f64(argumente.first())?.sin(),
            ))),
            "kosinus" => Ok(Wert::Dezimal(Dezimal::aus_f64(
                zahl_als_f64(argumente.first())?.cos(),
            ))),
            "zufall" => {
                if argumente.is_empty() {
                    let n = self.zufall();
                    return Ok(Wert::Ganz((n & i64::MAX as u64) as i64));
                }
                let a = argumente.first().and_then(Wert::als_ganz).unwrap_or(0);
                let b = argumente.get(1).and_then(Wert::als_ganz).unwrap_or(1);
                if b <= a {
                    return Err(Laufzeitfehler::eingabe(
                        "zufall: die Obergrenze muss größer als die Untergrenze sein.",
                    ));
                }
                let spanne = (b - a) as u64;
                Ok(Wert::Ganz(a + (self.zufall() % spanne) as i64))
            }
            "jetzt" => {
                let micros = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_micros() as i64)
                    .unwrap_or(0);
                Ok(Wert::Zeitpunkt(micros))
            }
            "groß" => Ok(Wert::Schrift(text_argument(&argumente, 0)?.to_uppercase())),
            "klein" => Ok(Wert::Schrift(text_argument(&argumente, 0)?.to_lowercase())),
            "enthält" => Ok(Wert::Wahrheit(
                text_argument(&argumente, 0)?.contains(text_argument(&argumente, 1)?),
            )),
            "ersetzt" => Ok(Wert::Schrift(
                text_argument(&argumente, 0)?
                    .replace(text_argument(&argumente, 1)?, text_argument(&argumente, 2)?),
            )),
            "teile" => {
                let teile: Vec<Wert> = text_argument(&argumente, 0)?
                    .split(text_argument(&argumente, 1)?)
                    .map(|s| Wert::Schrift(s.to_string()))
                    .collect();
                Ok(Wert::Folge(teile))
            }
            "teil" => {
                let s = text_argument(&argumente, 0)?;
                let start = argumente
                    .get(1)
                    .and_then(Wert::als_ganz)
                    .unwrap_or(0)
                    .max(0) as usize;
                let len = argumente
                    .get(2)
                    .and_then(Wert::als_ganz)
                    .unwrap_or(0)
                    .max(0) as usize;
                Ok(Wert::Schrift(s.chars().skip(start).take(len).collect()))
            }
            "verbinde" => {
                let teile = match argumente.first() {
                    Some(Wert::Folge(f)) => f,
                    _ => return Err(Laufzeitfehler::intern("verbinde: Folge erwartet.")),
                };
                let sep = text_argument(&argumente, 1)?;
                let text = teile
                    .iter()
                    .map(Wert::als_text)
                    .collect::<Vec<_>>()
                    .join(sep);
                Ok(Wert::Schrift(text))
            }
            "anfügen" => {
                let mut folge = match argumente.first() {
                    Some(Wert::Folge(f)) => f.clone(),
                    _ => return Err(Laufzeitfehler::intern("anfügen: Folge erwartet.")),
                };
                if let Some(w) = argumente.get(1) {
                    folge.push(w.clone());
                }
                Ok(Wert::Folge(folge))
            }
            "sortiert" => {
                let mut folge = match argumente.first() {
                    Some(Wert::Folge(f)) => f.clone(),
                    _ => return Err(Laufzeitfehler::intern("sortiert: Folge erwartet.")),
                };
                folge.sort_by(|a, b| a.als_text().cmp(&b.als_text()));
                Ok(Wert::Folge(folge))
            }
            "summe" | "mittelwert" | "minimum" | "maximum" => {
                let folge = match argumente.first() {
                    Some(Wert::Folge(f)) => f.clone(),
                    _ => return Err(Laufzeitfehler::intern("Statistik: Folge erwartet.")),
                };
                if folge.is_empty() {
                    return Err(Laufzeitfehler::eingabe("Die Folge ist leer."));
                }
                let ist_dezimal = folge.iter().any(|w| matches!(w, Wert::Dezimal(_)));
                if ist_dezimal {
                    let zahlen: Vec<Dezimal> = folge
                        .iter()
                        .map(|w| match w {
                            Wert::Dezimal(d) => Ok(*d),
                            Wert::Ganz(n) => Ok(Dezimal::aus_ganzzahl(*n)),
                            _ => Err(Laufzeitfehler::intern("Statistik: Zahlen erwartet.")),
                        })
                        .collect::<DeutErgebnis<_>>()?;
                    let summe = zahlen
                        .iter()
                        .try_fold(Dezimal::NULL, |acc, d| acc.addiert(*d))
                        .ok_or_else(|| Laufzeitfehler::neu("laufzeit.ueberlauf", "Überlauf."))?;
                    Ok(match name {
                        "summe" => Wert::Dezimal(summe),
                        "mittelwert" => {
                            let n = Dezimal::aus_ganzzahl(zahlen.len() as i64);
                            Wert::Dezimal(summe.dividiert(n).unwrap_or(Dezimal::NULL))
                        }
                        "minimum" => Wert::Dezimal(*zahlen.iter().min().unwrap()),
                        _ => Wert::Dezimal(*zahlen.iter().max().unwrap()),
                    })
                } else {
                    let zahlen: Vec<i64> = folge
                        .iter()
                        .map(|w| match w {
                            Wert::Ganz(n) => Ok(*n),
                            _ => Err(Laufzeitfehler::intern("Statistik: Zahlen erwartet.")),
                        })
                        .collect::<DeutErgebnis<_>>()?;
                    Ok(match name {
                        "summe" => Wert::Ganz(zahlen.iter().sum()),
                        "mittelwert" => Wert::Dezimal(Dezimal::aus_f64(
                            zahlen.iter().sum::<i64>() as f64 / zahlen.len() as f64,
                        )),
                        "minimum" => Wert::Ganz(*zahlen.iter().min().unwrap()),
                        _ => Wert::Ganz(*zahlen.iter().max().unwrap()),
                    })
                }
            }
            "kennwort_hash" => {
                let klar = text_argument(&argumente, 0)?;
                Ok(Wert::Schrift(kennwort_hashen(klar)))
            }
            "kennwort_prüfen" => {
                let klar = text_argument(&argumente, 0)?;
                let hash = text_argument(&argumente, 1)?;
                Ok(Wert::Wahrheit(kennwort_pruefen(klar, hash)))
            }
            "sitzung_erzeugen" => {
                let benutzer = text_argument(&argumente, 0)?.to_string();
                let rolle = text_argument(&argumente, 1)?.to_string();
                Ok(Wert::Schrift(self.neue_sitzung(&benutzer, &rolle)))
            }
            "sitzung_prüfen" => {
                let token = text_argument(&argumente, 0)?;
                match self.sitzung_lesen(token) {
                    Some(s) => Ok(Wert::Schrift(s.benutzer.clone())),
                    None => Err(Laufzeitfehler::neu(
                        "berechtigung.sitzung",
                        "Die Sitzung ist ungültig oder abgelaufen.",
                    )),
                }
            }
            "sitzung_rolle" => {
                let token = text_argument(&argumente, 0)?;
                match self.sitzung_lesen(token) {
                    Some(s) => Ok(Wert::Schrift(s.rolle.clone())),
                    None => Err(Laufzeitfehler::neu(
                        "berechtigung.sitzung",
                        "Die Sitzung ist ungültig oder abgelaufen.",
                    )),
                }
            }
            "sitzung_abmelden" => {
                let token = text_argument(&argumente, 0)?.to_string();
                self.sitzungen.remove(&token);
                Ok(Wert::Nichts)
            }
            "datei_lesen" => {
                let pfad = text_argument(&argumente, 0)?;
                std::fs::read_to_string(pfad)
                    .map(Wert::Schrift)
                    .map_err(|e| Laufzeitfehler::neu("datei.fehler", format!("„{pfad}“: {e}")))
            }
            "datei_schreiben" | "datei_anfügen" => {
                let pfad = text_argument(&argumente, 0)?.to_string();
                let text = text_argument(&argumente, 1)?;
                let ergebnis = if name == "datei_anfügen" {
                    use std::io::Write;
                    std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&pfad)
                        .and_then(|mut f| f.write_all(text.as_bytes()))
                } else {
                    if let Some(eltern) = std::path::Path::new(&pfad).parent() {
                        if !eltern.as_os_str().is_empty() {
                            let _ = std::fs::create_dir_all(eltern);
                        }
                    }
                    std::fs::write(&pfad, text)
                };
                ergebnis
                    .map(|_| Wert::Nichts)
                    .map_err(|e| Laufzeitfehler::neu("datei.fehler", format!("„{pfad}“: {e}")))
            }
            "datei_existiert" => {
                let pfad = text_argument(&argumente, 0)?;
                Ok(Wert::Wahrheit(std::path::Path::new(pfad).exists()))
            }
            "datei_löschen" => {
                let pfad = text_argument(&argumente, 0)?;
                std::fs::remove_file(pfad)
                    .map(|_| Wert::Wahrheit(true))
                    .map_err(|e| Laufzeitfehler::neu("datei.fehler", format!("„{pfad}“: {e}")))
            }
            "verzeichnis_anlegen" => {
                let pfad = text_argument(&argumente, 0)?;
                std::fs::create_dir_all(pfad)
                    .map(|_| Wert::Nichts)
                    .map_err(|e| Laufzeitfehler::neu("datei.fehler", format!("„{pfad}“: {e}")))
            }
            "verzeichnis_liste" => {
                let pfad = text_argument(&argumente, 0)?;
                let mut eintraege = Vec::new();
                let lesen = std::fs::read_dir(pfad)
                    .map_err(|e| Laufzeitfehler::neu("datei.fehler", format!("„{pfad}“: {e}")))?;
                for e in lesen {
                    let e = e.map_err(|e| Laufzeitfehler::neu("datei.fehler", e.to_string()))?;
                    eintraege.push(Wert::Schrift(e.file_name().to_string_lossy().to_string()));
                }
                eintraege.sort_by(|a, b| a.als_text().cmp(&b.als_text()));
                Ok(Wert::Folge(eintraege))
            }
            "pfad_verbinden" => {
                let a = text_argument(&argumente, 0)?;
                let b = text_argument(&argumente, 1)?;
                Ok(Wert::Schrift(
                    std::path::Path::new(a)
                        .join(b)
                        .to_string_lossy()
                        .to_string(),
                ))
            }
            "zustand_name" => match argumente.first() {
                Some(Wert::Zustand(z)) => Ok(Wert::Schrift(z.zustand.clone())),
                _ => Err(Laufzeitfehler::intern("zustand_name: Zustand erwartet.")),
            },
            "zustand_werk" => match argumente.first() {
                Some(Wert::Zustand(z)) => Ok(Wert::Schrift(z.werk.clone())),
                _ => Err(Laufzeitfehler::intern("zustand_werk: Zustand erwartet.")),
            },
                        "konflikt" => {
                let text = text_argument(&argumente, 0)?;
                Err(Laufzeitfehler::neu("datenbank.konflikt", text))
            }
                        "http_anfrage" => {
                let url = text_argument(&argumente, 0)?;
                let rumpf = text_argument(&argumente, 1)?;
                let antwort = crate::netzwerk::http_post(url, rumpf, std::time::Duration::from_secs(10))
                    .map_err(|e| Laufzeitfehler::neu("netzwerk.fehler", e))?;
                Ok(Wert::Schrift(antwort))
            }
            "warte" => {
                let ms = argumente.first().and_then(Wert::als_ganz).unwrap_or(0).max(0) as u64;
                std::thread::sleep(std::time::Duration::from_millis(ms));
                Ok(Wert::Nichts)
            }
                        "median" | "standardabweichung" | "korrelation" | "lineare_regression" => {
                let zahlen = |w: &Wert| -> DeutErgebnis<Vec<f64>> {
                    match w {
                        Wert::Folge(werte) => werte
                            .iter()
                            .map(|x| {
                                x.als_zahl().ok_or_else(|| {
                                    Laufzeitfehler::intern("Statistik erwartet Zahlen.")
                                })
                            })
                            .collect(),
                        _ => Err(Laufzeitfehler::intern("Statistik erwartet eine Folge.")),
                    }
                };
                let x = zahlen(argumente.first().unwrap_or(&Wert::Nichts))?;
                let y = if matches!(name, "korrelation" | "lineare_regression") {
                    Some(zahlen(argumente.get(1).unwrap_or(&Wert::Nichts))?)
                } else {
                    None
                };
                let karte = |e: crate::statistik::Statistikfehler| {
                    Laufzeitfehler::neu("statistik.fehler", e.0)
                };
                match name {
                    "median" => Ok(Wert::Dezimal(crate::dezimal::Dezimal::aus_f64(
                        crate::statistik::median(&x).map_err(karte)?,
                    ))),
                    "standardabweichung" => Ok(Wert::Dezimal(crate::dezimal::Dezimal::aus_f64(
                        crate::statistik::standardabweichung(&x).map_err(karte)?,
                    ))),
                    "korrelation" => Ok(Wert::Dezimal(crate::dezimal::Dezimal::aus_f64(
                        crate::statistik::korrelation(&x, y.as_ref().unwrap()).map_err(karte)?,
                    ))),
                    _ => {
                        let (m, b) = crate::statistik::lineare_regression(&x, y.as_ref().unwrap())
                            .map_err(karte)?;
                        Ok(Wert::Folge(vec![
                            Wert::Dezimal(crate::dezimal::Dezimal::aus_f64(m)),
                            Wert::Dezimal(crate::dezimal::Dezimal::aus_f64(b)),
                        ]))
                    }
                }
            }
                        "modbus_lesen" => {
                let adresse = text_argument(&argumente, 0)?;
                let einheit = argumente.get(1).and_then(Wert::als_ganz).unwrap_or(1) as u8;
                let start = argumente.get(2).and_then(Wert::als_ganz).unwrap_or(0) as u16;
                let anzahl = argumente.get(3).and_then(Wert::als_ganz).unwrap_or(0) as u16;
                let werte = crate::modbus::lesen(adresse, einheit, start, anzahl, std::time::Duration::from_secs(5))
                    .map_err(|e| Laufzeitfehler::neu("modbus.fehler", e))?;
                Ok(Wert::Folge(werte.into_iter().map(Wert::Ganz).collect()))
            }
            "modbus_schreiben" => {
                let adresse = text_argument(&argumente, 0)?;
                let einheit = argumente.get(1).and_then(Wert::als_ganz).unwrap_or(1) as u8;
                let start = argumente.get(2).and_then(Wert::als_ganz).unwrap_or(0) as u16;
                let werte = match argumente.get(3) {
                    Some(Wert::Folge(f)) => f.iter().filter_map(Wert::als_ganz).collect::<Vec<_>>(),
                    _ => Vec::new(),
                };
                crate::modbus::schreiben(adresse, einheit, start, &werte, std::time::Duration::from_secs(5))
                    .map_err(|e| Laufzeitfehler::neu("modbus.fehler", e))?;
                Ok(Wert::Nichts)
            }
                        "mqtt_veröffentlichen" | "mqtt_veroeffentlichen" => {
                let adresse = text_argument(&argumente, 0)?;
                let thema = text_argument(&argumente, 1)?;
                let nutzlast = text_argument(&argumente, 2)?;
                let client = text_argument(&argumente, 3)?;
                crate::mqtt::veroeffentlichen(adresse, thema, nutzlast, client, std::time::Duration::from_secs(10))
                    .map_err(|e| Laufzeitfehler::neu("mqtt.fehler", e))?;
                Ok(Wert::Nichts)
            }
            "mqtt_abonnieren" => {
                let adresse = text_argument(&argumente, 0)?;
                let thema = text_argument(&argumente, 1)?;
                let client = text_argument(&argumente, 2)?;
                let anzahl = argumente.get(3).and_then(Wert::als_ganz).unwrap_or(0).max(1) as usize;
                let ms = argumente.get(4).and_then(Wert::als_ganz).unwrap_or(10000).max(1) as u64;
                let nachrichten = crate::mqtt::abonnieren(adresse, thema, client, anzahl, std::time::Duration::from_millis(ms))
                    .map_err(|e| Laufzeitfehler::neu("mqtt.fehler", e))?;
                Ok(Wert::Folge(nachrichten.into_iter().map(Wert::Schrift).collect()))
            }
                        "seriell_öffnen" | "seriell_oeffnen" => {
                let pfad = text_argument(&argumente, 0)?;
                let baud = argumente.get(1).and_then(Wert::als_ganz).unwrap_or(9600);
                let fd = crate::seriell::oeffnen(pfad, baud)
                    .map_err(|e| Laufzeitfehler::neu("seriell.fehler", e.0))?;
                Ok(Wert::Ganz(fd))
            }
            "seriell_lesen" => {
                let fd = argumente.first().and_then(Wert::als_ganz).unwrap_or(-1);
                let max = argumente.get(1).and_then(Wert::als_ganz).unwrap_or(256).max(1) as usize;
                let ms = argumente.get(2).and_then(Wert::als_ganz).unwrap_or(1000);
                let text = crate::seriell::lesen(fd, max, ms)
                    .map_err(|e| Laufzeitfehler::neu("seriell.fehler", e.0))?;
                Ok(Wert::Schrift(text))
            }
            "seriell_schreiben" => {
                let fd = argumente.first().and_then(Wert::als_ganz).unwrap_or(-1);
                let text = text_argument(&argumente, 1)?;
                crate::seriell::schreiben(fd, text)
                    .map_err(|e| Laufzeitfehler::neu("seriell.fehler", e.0))?;
                Ok(Wert::Nichts)
            }
            "seriell_schließen" | "seriell_schliessen" => {
                let fd = argumente.first().and_then(Wert::als_ganz).unwrap_or(-1);
                crate::seriell::schliessen(fd)
                    .map_err(|e| Laufzeitfehler::neu("seriell.fehler", e.0))?;
                Ok(Wert::Nichts)
            }
            "speicher_alle"
            | "speicher_suchen"
            | "speicher_anlegen"
            | "speicher_aktualisieren"
            | "speicher_aktualisieren_versioniert"
            | "speicher_version"
            | "speicher_löschen" => self.rufe_speicher(name, argumente),
            _ => Err(Laufzeitfehler::neu(
                "namen.unbekannt",
                format!("Die eingebaute Funktion „{name}“ ist nicht bekannt."),
            )),
        }
    }

    fn rufe_speicher(&mut self, name: &str, argumente: Vec<Wert>) -> DeutErgebnis<Wert> {
        let tabelle = match argumente.first() {
            Some(Wert::Schrift(t)) => self.programm.tabelle(t).cloned(),
            _ => None,
        }
        .or_else(|| {
            // Der Compiler reicht Tabellennamen als Schrift „Tabelle“ weiter.
            argumente.first().and_then(|w| {
                let n = w.als_text();
                self.programm.tabelle(&n).cloned()
            })
        })
        .ok_or_else(|| Laufzeitfehler::intern("Tabellenname fehlt."))?;
        let def = self.programm.struktur(&tabelle.name).cloned();
        if let Some(def) = def.as_ref() {
            if matches!(name, "speicher_anlegen" | "speicher_aktualisieren") {
                if let Some(Wert::Struktur(s)) = argumente.get(1) {
                    self.pruefe_invarianten(def, s)?;
                }
            }
        }
        let db = self.datenbank.as_ref().ok_or_else(|| {
            Laufzeitfehler::neu("datenbank.nicht_geoeffnet", "Keine Datenbank geöffnet.")
        })?;
        let db_fehler = |e: Datenbankfehler| Laufzeitfehler::neu(e.art, e.text);
        match name {
            "speicher_alle" => Ok(Wert::Folge(db.alle(&tabelle).map_err(db_fehler)?)),
            "speicher_suchen" => {
                let begriff = argumente.get(1).map(Wert::als_text).unwrap_or_default();
                Ok(Wert::Folge(
                    db.suchen(&tabelle, &begriff).map_err(db_fehler)?,
                ))
            }
            "speicher_anlegen" => {
                let struktur = match argumente.get(1) {
                    Some(Wert::Struktur(s)) => s.clone(),
                    _ => {
                        return Err(Laufzeitfehler::intern(
                            "speicher_anlegen: Struktur erwartet.",
                        ));
                    }
                };
                let wert = db.anlegen(&tabelle, &struktur).map_err(db_fehler)?;
                Ok(wert)
            }
            "speicher_aktualisieren" => {
                let struktur = match argumente.get(1) {
                    Some(Wert::Struktur(s)) => s.clone(),
                    _ => {
                        return Err(Laufzeitfehler::intern(
                            "speicher_aktualisieren: Struktur erwartet.",
                        ));
                    }
                };
                let wert = db.aktualisieren(&tabelle, &struktur).map_err(db_fehler)?;
                Ok(wert)
            }
                        "speicher_aktualisieren_versioniert" => {
                let struktur = match argumente.get(1) {
                    Some(Wert::Struktur(s)) => s.clone(),
                    _ => {
                        return Err(Laufzeitfehler::intern(
                            "speicher_aktualisieren_versioniert: Struktur erwartet.",
                        ));
                    }
                };
                let version = argumente.get(2).and_then(Wert::als_ganz).ok_or_else(|| {
                    Laufzeitfehler::intern("speicher_aktualisieren_versioniert: Version erwartet.")
                })?;
                let wert = db
                    .aktualisieren_versioniert(&tabelle, &struktur, version)
                    .map_err(db_fehler)?;
                Ok(wert)
            }
            "speicher_version" => {
                let key = argumente.get(1).cloned().unwrap_or(Wert::Nichts);
                let version = db.version(&tabelle, &key).map_err(db_fehler)?;
                Ok(Wert::Ganz(version))
            }
            "zustand_name" => match argumente.first() {
                Some(Wert::Zustand(z)) => Ok(Wert::Schrift(z.zustand.clone())),
                _ => Err(Laufzeitfehler::intern("zustand_name: Zustand erwartet.")),
            },
            "zustand_werk" => match argumente.first() {
                Some(Wert::Zustand(z)) => Ok(Wert::Schrift(z.werk.clone())),
                _ => Err(Laufzeitfehler::intern("zustand_werk: Zustand erwartet.")),
            },
            "speicher_löschen" => {
                let key = argumente.get(1).cloned().unwrap_or(Wert::Nichts);
                let ok = db.loeschen(&tabelle, &key).map_err(db_fehler)?;
                Ok(Wert::Wahrheit(ok))
            }
            _ => unreachable!(),
        }
    }

    fn zufall(&mut self) -> u64 {
        let mut x = self.zufallszustand;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.zufallszustand = x;
        x
    }

    pub fn rufe_zugang(
        &mut self,
        dienst: &str,
        zugang: &str,
        parameter: serde_json::Value,
        sitzung: Option<&str>,
    ) -> DeutErgebnis<Wert> {
        let dienstdef = self.programm.dienst(dienst).cloned().ok_or_else(|| {
            Laufzeitfehler::neu(
                "dienst.unbekannt",
                format!("Der Dienst „{dienst}“ ist nicht deklariert."),
            )
        })?;
        let zugangdef = dienstdef
            .zugaenge
            .iter()
            .find(|z| z.name == zugang)
            .cloned()
            .ok_or_else(|| {
                Laufzeitfehler::neu(
                    "zugang.unbekannt",
                    format!("Der Zugang „{zugang}“ ist im Dienst „{dienst}“ nicht deklariert."),
                )
            })?;
        let (sitzungs_token, sitzungsbenutzer, sitzungsrolle) =
            if zugangdef.anmeldung || !zugangdef.rollen.is_empty() {
                let token = sitzung.ok_or_else(|| {
                    Laufzeitfehler::neu(
                        "berechtigung.anmeldung",
                        "Für diesen Zugang ist eine Anmeldung erforderlich.",
                    )
                })?;
                let s = self.sitzung_lesen(token).cloned().ok_or_else(|| {
                    Laufzeitfehler::neu(
                        "berechtigung.sitzung",
                        "Die Sitzung ist ungültig oder abgelaufen.",
                    )
                })?;
                if !zugangdef.rollen.is_empty() && !zugangdef.rollen.contains(&s.rolle) {
                    return Err(Laufzeitfehler::berechtigung(
                        "Die Sitzung besitzt nicht die erforderliche Rolle.",
                    ));
                }
                (Some(token.to_string()), Some(s.benutzer), Some(s.rolle))
            } else {
                (None, None, None)
            };
        let mut werte = Vec::new();
        for p in &zugangdef.parameter {
            let roh = parameter.get(&p.name).cloned().ok_or_else(|| {
                Laufzeitfehler::eingabe(format!("Der Parameter „{}“ fehlt.", p.name))
            })?;
            let wert = json_nach_wert(&roh, &p.typ, &self.programm)
                .map_err(|e| Laufzeitfehler::eingabe(format!("Parameter „{}“: {}", p.name, e)))?;
            werte.push(wert);
        }
        let rumpf = zugangdef.rumpf.clone().ok_or_else(|| {
            Laufzeitfehler::intern(format!("Zugang „{zugang}“ hat keinen Rumpf."))
        })?;
        let alte = std::mem::replace(&mut self.umgebung, Umgebung::neu());
        for (p, w) in zugangdef.parameter.iter().zip(werte) {
            self.umgebung.binde(&p.name, w, p.typ.clone(), true)?;
        }
        if let Some(token) = &sitzungs_token {
            self.umgebung
                .binde("sitzung", Wert::Schrift(token.clone()), Typ::Schrift, true)?;
        }
        let _ = (sitzungsbenutzer, sitzungsrolle);
        let ergebnis = match self.fuehre_block(&rumpf) {
            Ok(Fluss::Ergebnis(w)) => Ok(w),
            Ok(Fluss::Weiter) => Err(Laufzeitfehler::intern(
                "Der Zugang hat kein Ergebnis geliefert.",
            )),
            Err(e) => Err(e),
        };
        self.umgebung = alte;
        ergebnis
    }

    pub fn json_ergebnis(&self, wert: &Wert, typ: &Typ) -> serde_json::Value {
        wert_nach_json(wert, typ, &self.programm)
    }
}

fn text_argument<'a>(argumente: &'a [Wert], i: usize) -> DeutErgebnis<&'a str> {
    match argumente.get(i) {
        Some(Wert::Schrift(s)) => Ok(s),
        _ => Err(Laufzeitfehler::intern("Textargument erwartet.")),
    }
}

fn zahl_als_f64(wert: Option<&Wert>) -> DeutErgebnis<f64> {
    match wert {
        Some(Wert::Ganz(n)) => Ok(*n as f64),
        Some(Wert::Dezimal(d)) => Ok(d.als_f64()),
        _ => Err(Laufzeitfehler::intern("Zahl erwartet.")),
    }
}

pub fn zufaellig_hex(bytes: usize) -> String {
    let mut puffer = vec![0u8; bytes];
    let gelesen = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut puffer))
        .is_ok();
    if !gelesen {
        let mut x = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678_9ABC_DEF0)
            ^ (std::process::id() as u64).rotate_left(17);
        for b in &mut puffer {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = (x & 0xff) as u8;
        }
    }
    puffer.iter().map(|b| format!("{b:02x}")).collect()
}

fn kennwort_hashen(klar: &str) -> String {
    let salz = zufaellig_hex(16);
    let mut h = Sha256::new();
    h.update(salz.as_bytes());
    h.update(klar.as_bytes());
    format!("{salz}${}", hex(&h.finalize()))
}

fn kennwort_pruefen(klar: &str, gespeichert: &str) -> bool {
    let Some((salz, hash)) = gespeichert.split_once('$') else {
        return false;
    };
    let mut h = Sha256::new();
    h.update(salz.as_bytes());
    h.update(klar.as_bytes());
    let berechnet = hex(&h.finalize());
    konstante_gleich(&berechnet, hash)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn konstante_gleich(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn wert_nach_json(wert: &Wert, typ: &Typ, programm: &Programm) -> serde_json::Value {
    use serde_json::Value as J;
    match (wert, typ) {
        (Wert::Nichts, _) => J::Null,
        (Wert::Ganz(n), _) => J::from(*n),
        (Wert::Dezimal(d), _) => J::String(d.kanonisch()),
        (Wert::Wahrheit(b), _) => J::Bool(*b),
        (Wert::Zeitpunkt(t), _) => J::from(*t),
        (Wert::Schrift(s), _) => J::String(s.clone()),
        (Wert::Folge(werte), Typ::Folge(inner)) => J::Array(
            werte
                .iter()
                .map(|w| wert_nach_json(w, inner, programm))
                .collect(),
        ),
        (Wert::Struktur(s), Typ::Benannt(name)) => {
            let typdefinition = programm
                .struktur(name)
                .map(|x| x.felder.clone())
                .or_else(|| {
                    programm.tabelle(name).map(|t| {
                        t.felder
                            .iter()
                            .map(|f| Feld {
                                name: f.name.clone(),
                                typ: f.typ.clone(),
                                stelle: f.stelle,
                            })
                            .collect()
                    })
                });
            let mut obj = serde_json::Map::new();
            if let Some(felder) = typdefinition {
                for f in felder {
                    let w = s.felder.get(&f.name).unwrap_or(&Wert::Nichts);
                    obj.insert(f.name, wert_nach_json(w, &f.typ, programm));
                }
            } else {
                for (k, v) in &s.felder {
                    obj.insert(k.clone(), J::String(v.als_text()));
                }
            }
            J::Object(obj)
        }
        (Wert::Zustand(z), _) => {
            let mut obj = serde_json::Map::new();
            obj.insert("zustand".into(), J::String(z.zustand.clone()));
            for (k, v) in &z.daten {
                obj.insert(k.clone(), J::String(v.als_text()));
            }
            J::Object(obj)
        }
        _ => J::String(wert.als_text()),
    }
}

pub fn json_nach_wert(
    roh: &serde_json::Value,
    typ: &Typ,
    programm: &Programm,
) -> Result<Wert, String> {
    use serde_json::Value as J;
    if roh.is_null() {
        return match typ {
            Typ::Vielleicht(_) | Typ::Nichts => Ok(Wert::Nichts),
            _ => Err("null ist für diesen Typ nicht zulässig".into()),
        };
    }
    match typ {
        Typ::Ganzzahl => roh
            .as_i64()
            .map(Wert::Ganz)
            .ok_or_else(|| "Ganzzahl erwartet".into()),
        Typ::Dezimalzahl => {
            if let Some(s) = roh.as_str() {
                Dezimal::aus_text(
                    &s.replace('.', ","),
                    "vertrag",
                    crate::stelle::Stelle::default(),
                )
                .map(Wert::Dezimal)
                .map_err(|e| e.text)
            } else if let Some(f) = roh.as_f64() {
                Ok(Wert::Dezimal(Dezimal::aus_f64(f)))
            } else {
                Err("Dezimalzahl erwartet".into())
            }
        }
        Typ::Schrift => roh
            .as_str()
            .map(|s| Wert::Schrift(s.to_string()))
            .ok_or_else(|| "Schrift erwartet".into()),
        Typ::Wahrheitswert => roh
            .as_bool()
            .map(Wert::Wahrheit)
            .ok_or_else(|| "Wahrheitswert erwartet".into()),
        Typ::Zeitpunkt => roh
            .as_i64()
            .map(Wert::Zeitpunkt)
            .ok_or_else(|| "Zeitpunkt erwartet".into()),
        Typ::Folge(inner) => {
            let array = roh.as_array().ok_or_else(|| "Folge erwartet".to_string())?;
            array
                .iter()
                .map(|x| json_nach_wert(x, inner, programm))
                .collect::<Result<Vec<_>, _>>()
                .map(Wert::Folge)
        }
        Typ::Paar(a, b) => {
            let array = roh.as_array().ok_or_else(|| "Paar erwartet".to_string())?;
            if array.len() != 2 {
                return Err("Paar benötigt zwei Werte".into());
            }
            let erstes = json_nach_wert(&array[0], a, programm)?;
            let zweites = json_nach_wert(&array[1], b, programm)?;
            Ok(Wert::Folge(vec![erstes, zweites]))
        }
        Typ::Vielleicht(inner) => json_nach_wert(roh, inner, programm),
        Typ::Benannt(name) => {
            let felder = programm
                .struktur(name)
                .map(|s| s.felder.clone())
                .or_else(|| {
                    programm.tabelle(name).map(|t| {
                        t.felder
                            .iter()
                            .map(|f| Feld {
                                name: f.name.clone(),
                                typ: f.typ.clone(),
                                stelle: f.stelle,
                            })
                            .collect()
                    })
                })
                .ok_or_else(|| format!("Struktur „{name}“ ist unbekannt"))?;
            let obj = roh
                .as_object()
                .ok_or_else(|| format!("Objekt für „{name}“ erwartet"))?;
            let mut werte = std::collections::BTreeMap::new();
            for f in felder {
                let w = match obj.get(&f.name) {
                    Some(x) => json_nach_wert(x, &f.typ, programm)?,
                    None => {
                        if matches!(f.typ, Typ::Vielleicht(_)) {
                            Wert::Nichts
                        } else {
                            return Err(format!("Feld „{}“ fehlt", f.name));
                        }
                    }
                };
                werte.insert(f.name, w);
            }
            Ok(Wert::Struktur(Strukturwert {
                typ: name.clone(),
                felder: werte,
            }))
        }
        Typ::Zustandlich(_, _) => {
            Err("Zustandswerte können nicht über JSON empfangen werden".into())
        }
        Typ::Nichts => Ok(Wert::Nichts),
        Typ::Datenbank => Err("Datenbankwerte können nicht übertragen werden".into()),
        Typ::Unbekannt => Err("Unbekannter Typ".into()),
    }
}

pub fn json_als_text(wert: &serde_json::Value) -> String {
    match wert {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub fn zustaende_aus_programm(programm: &Programm) -> Vec<Zustandswerk> {
    programm.zustandswerke.clone()
}
