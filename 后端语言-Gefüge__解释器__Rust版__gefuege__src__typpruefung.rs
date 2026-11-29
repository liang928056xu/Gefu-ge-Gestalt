use std::collections::{BTreeMap, HashMap, HashSet};

use crate::satz::*;
use crate::stelle::{Diagnose, Ergebnis, Stelle, fehler};

#[derive(Debug, Clone)]
pub struct Variableninfo {
    pub typ: Typ,
    pub fest: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Namensraum {
    ebenen: Vec<HashMap<String, Variableninfo>>,
}

impl Namensraum {
    pub fn neu() -> Self {
        Self {
            ebenen: vec![HashMap::new()],
        }
    }

    pub fn oeffne(&mut self) {
        self.ebenen.push(HashMap::new());
    }

    pub fn schliesse(&mut self) {
        if self.ebenen.len() > 1 {
            self.ebenen.pop();
        }
    }

    pub fn definiere(&mut self, name: &str, info: Variableninfo) -> bool {
        let ebene = self.ebenen.last_mut().expect("Ebene");
        if ebene.contains_key(name) {
            false
        } else {
            ebene.insert(name.to_string(), info);
            true
        }
    }

    pub fn setze_typ(&mut self, name: &str, typ: Typ) -> bool {
        for ebene in self.ebenen.iter_mut().rev() {
            if let Some(info) = ebene.get_mut(name) {
                info.typ = typ;
                return true;
            }
        }
        false
    }

    pub fn suche(&self, name: &str) -> Option<&Variableninfo> {
        self.ebenen.iter().rev().find_map(|e| e.get(name))
    }
}

pub struct Typpruefung<'a> {
    pub program: &'a Programm,
    strukturen: HashMap<String, BTreeMap<String, Typ>>,
    tabellen: HashMap<String, BTreeMap<String, Typ>>,
    prozeduren: HashMap<String, (Vec<Typ>, Option<Typ>)>,
    zustaende: HashMap<String, Zustandswerk>,
}

impl<'a> Typpruefung<'a> {
    pub fn neu(program: &'a Programm) -> Self {
        let mut strukturen = HashMap::new();
        for s in &program.strukturen {
            strukturen.insert(
                s.name.clone(),
                s.felder
                    .iter()
                    .map(|f| (f.name.clone(), f.typ.clone()))
                    .collect(),
            );
        }
        let mut tabellen = HashMap::new();
        for t in &program.tabellen {
            tabellen.insert(
                t.name.clone(),
                t.felder
                    .iter()
                    .map(|f| (f.name.clone(), f.typ.clone()))
                    .collect(),
            );
        }
        let mut prozeduren = HashMap::new();
        for p in &program.prozeduren {
            prozeduren.insert(
                p.name.clone(),
                (
                    p.parameter.iter().map(|x| x.typ.clone()).collect(),
                    p.ergebnis.clone(),
                ),
            );
        }
        let zustaende = program
            .zustandswerke
            .iter()
            .map(|z| (z.name.clone(), z.clone()))
            .collect();
        Self {
            program,
            strukturen,
            tabellen,
            prozeduren,
            zustaende,
        }
    }

    pub fn pruefen(&self) -> Ergebnis<()> {
        self.pruefe_duplikate()?;
        self.pruefe_typen()?;
        self.pruefe_strukturen()?;
        self.pruefe_zustandswerke()?;
        self.pruefe_prozeduren()?;
        self.pruefe_werke()?;
        self.pruefe_dienste()?;
        Ok(())
    }

    fn fehler<T>(&self, stelle: Stelle, code: &str, text: impl Into<String>) -> Ergebnis<T> {
        fehler(&self.program.datei, stelle, code, text)
    }

    fn pruefe_duplikate(&self) -> Ergebnis<()> {
        let mut namen = HashSet::new();
        for s in &self.program.strukturen {
            if !namen.insert(s.name.clone()) {
                return self.fehler(
                    s.stelle,
                    "namen.doppelt",
                    format!("Der Name „{}“ ist bereits deklariert.", s.name),
                );
            }
        }
        for t in &self.program.tabellen {
            if !namen.insert(t.name.clone()) {
                return self.fehler(
                    t.stelle,
                    "namen.doppelt",
                    format!("Der Name „{}“ ist bereits deklariert.", t.name),
                );
            }
        }
        for z in &self.program.zustandswerke {
            if !namen.insert(z.name.clone()) {
                return self.fehler(
                    z.stelle,
                    "namen.doppelt",
                    format!("Der Name „{}“ ist bereits deklariert.", z.name),
                );
            }
        }
        let mut procs = HashSet::new();
        for p in &self.program.prozeduren {
            if !procs.insert(p.name.clone()) {
                return self.fehler(
                    p.stelle,
                    "namen.doppelt",
                    format!("Die Prozedur „{}“ ist doppelt deklariert.", p.name),
                );
            }
        }
        let mut dienste = HashSet::new();
        for d in &self.program.dienste {
            if !dienste.insert(d.name.clone()) {
                return self.fehler(
                    d.stelle,
                    "namen.doppelt",
                    format!("Der Dienst „{}“ ist doppelt deklariert.", d.name),
                );
            }
        }
        for w in &self.program.werke {
            if !procs.insert(w.name.clone()) {
                return self.fehler(
                    w.stelle,
                    "namen.doppelt",
                    format!("Der Name „{}“ ist bereits vergeben.", w.name),
                );
            }
        }
        Ok(())
    }

    fn typ_existiert(&self, typ: &Typ) -> bool {
        match typ {
            Typ::Benannt(n) => self.strukturen.contains_key(n) || self.tabellen.contains_key(n),
            Typ::Zustandlich(w, z) => self
                .zustaende
                .get(w)
                .is_some_and(|werk| werk.zustaende.iter().any(|x| x == z)),
            Typ::Folge(t) | Typ::Vielleicht(t) => self.typ_existiert(t),
            Typ::Paar(a, b) => self.typ_existiert(a) && self.typ_existiert(b),
            _ => true,
        }
    }

    fn pruefe_typen(&self) -> Ergebnis<()> {
        for s in &self.program.strukturen {
            for f in &s.felder {
                if !self.typ_existiert(&f.typ) {
                    return self.fehler(
                        f.stelle,
                        "typ.unbekannt",
                        format!("Der Typ „{}“ ist nicht deklariert.", f.typ.anzeige()),
                    );
                }
            }
        }
        for t in &self.program.tabellen {
            let mut schluessel = 0usize;
            for f in &t.felder {
                if !self.typ_existiert(&f.typ) {
                    return self.fehler(
                        f.stelle,
                        "typ.unbekannt",
                        format!("Der Typ „{}“ ist nicht deklariert.", f.typ.anzeige()),
                    );
                }
                if f.schluessel {
                    schluessel += 1;
                }
                if matches!(f.typ, Typ::Folge(_) | Typ::Paar(_, _) | Typ::Datenbank) {
                    return self.fehler(
                        f.stelle,
                        "datenbank.spaltentyp",
                        format!(
                            "Der Typ „{}“ kann nicht als SQLite-Spalte gespeichert werden.",
                            f.typ.anzeige()
                        ),
                    );
                }
            }
            if schluessel == 0 {
                return self.fehler(
                    t.stelle,
                    "datenbank.schluessel_fehlt",
                    format!(
                        "Die Tabelle „{}“ benötigt mindestens eine Spalte mit @schlüssel.",
                        t.name
                    ),
                );
            }
        }
        for p in &self.program.prozeduren {
            for param in &p.parameter {
                if !self.typ_existiert(&param.typ) {
                    return self.fehler(
                        param.stelle,
                        "typ.unbekannt",
                        format!("Der Typ „{}“ ist nicht deklariert.", param.typ.anzeige()),
                    );
                }
            }
            if let Some(t) = &p.ergebnis {
                if !self.typ_existiert(t) {
                    return self.fehler(
                        p.stelle,
                        "typ.unbekannt",
                        format!("Der Rückgabetyp „{}“ ist nicht deklariert.", t.anzeige()),
                    );
                }
            }
        }
        Ok(())
    }

    fn pruefe_strukturen(&self) -> Ergebnis<()> {
        for s in &self.program.strukturen {
            for b in &s.bedingungen {
                let mut ns = Namensraum::neu();
                for f in &s.felder {
                    ns.definiere(
                        &f.name,
                        Variableninfo {
                            typ: f.typ.clone(),
                            fest: false,
                        },
                    );
                }
                let t = self.typ_ausdruck(b, &ns)?;
                if t != Typ::Wahrheitswert {
                    return self.fehler(
                        b.stelle,
                        "vertrag.bedingung_typ",
                        format!(
                            "Eine Strukturinvariante muss Wahrheitswert sein, nicht {}.",
                            t.anzeige()
                        ),
                    );
                }
            }
        }
        Ok(())
    }

    fn pruefe_zustandswerke(&self) -> Ergebnis<()> {
        for z in &self.program.zustandswerke {
            let menge: HashSet<&str> = z.zustaende.iter().map(String::as_str).collect();
            if !menge.contains(z.anfang.as_str()) {
                return self.fehler(
                    z.stelle,
                    "zustand.anfang_unbekannt",
                    format!("Der Anfangszustand „{}“ ist nicht deklariert.", z.anfang),
                );
            }
            if !menge.contains(z.ende.as_str()) {
                return self.fehler(
                    z.stelle,
                    "zustand.ende_unbekannt",
                    format!("Der Endzustand „{}“ ist nicht deklariert.", z.ende),
                );
            }
            let mut referenz: Option<Vec<(String, Typ)>> = None;
            for zustand in &z.zustaende {
                let felder = z.zustandsdaten.get(zustand).cloned().unwrap_or_default();
                for feld in &felder {
                    if !self.typ_existiert(&feld.typ) {
                        return self.fehler(
                            feld.stelle,
                            "typ.unbekannt",
                            format!(
                                "Der Typ „{}“ des Zustandsfelds „{}“ ist nicht deklariert.",
                                feld.typ.anzeige(),
                                feld.name
                            ),
                        );
                    }
                }
                let schema: Vec<(String, Typ)> = felder
                    .iter()
                    .map(|f| (f.name.clone(), f.typ.clone()))
                    .collect();
                match &referenz {
                    None => referenz = Some(schema),
                    Some(r) if *r != schema => {
                        return self.fehler(
                            z.stelle,
                            "zustand.daten_ungleich",
                            format!(
                                "Der Zustand „{zustand}“ hat ein anderes Datenfeld-Schema als die übrigen Zustände."
                            ),
                        );
                    }
                    _ => {}
                }
            }
            let mut kanten: HashMap<&str, Vec<&str>> = HashMap::new();
            for w in &z.wechsel {
                if !menge.contains(w.von.as_str()) {
                    return self.fehler(
                        w.stelle,
                        "zustand.quelle_unbekannt",
                        format!("Der Quellzustand „{}“ ist nicht deklariert.", w.von),
                    );
                }
                if !menge.contains(w.nach.as_str()) {
                    return self.fehler(
                        w.stelle,
                        "zustand.ziel_unbekannt",
                        format!("Der Zielzustand „{}“ ist nicht deklariert.", w.nach),
                    );
                }
                if w.von == z.ende {
                    return self.fehler(
                        w.stelle,
                        "zustand.ende_hat_ausgang",
                        format!("Aus dem Endzustand „{}“ darf kein Wechsel führen.", w.von),
                    );
                }
                if let Some(guard) = &w.voraussetzung {
                    match self.prozeduren.get(guard) {
                        Some((parameter, Some(Typ::Wahrheitswert))) => {
                            if parameter.len() > 1
                                || parameter.first().is_some_and(|t| {
                                    *t != Typ::Zustandlich(z.name.clone(), w.von.clone())
                                })
                            {
                                return self.fehler(
                                    w.stelle,
                                    "zustand.guard_parameter",
                                    format!(
                                        "Die Voraussetzung „{guard}“ darf höchstens einen Parameter vom Typ {}@{} haben.",
                                        z.name, w.von
                                    ),
                                );
                            }
                        }
                        Some(_) => {
                            return self.fehler(
                                w.stelle,
                                "zustand.guard_typ",
                                format!("Die Voraussetzung „{guard}“ muss Wahrheitswert liefern."),
                            );
                        }
                        None => {
                            return self.fehler(
                                w.stelle,
                                "zustand.guard_unbekannt",
                                format!("Die Voraussetzung „{guard}“ ist nicht deklariert."),
                            );
                        }
                    }
                }
                if let Some(aktion) = &w.ausfuehren {
                    match self.prozeduren.get(aktion) {
                        Some((parameter, None)) => {
                            if parameter.len() > 1
                                || parameter.first().is_some_and(|t| {
                                    *t != Typ::Zustandlich(z.name.clone(), w.von.clone())
                                })
                            {
                                return self.fehler(
                                    w.stelle,
                                    "zustand.aktion_parameter",
                                    format!(
                                        "Die Aktion „{aktion}“ darf höchstens einen Parameter vom Typ {}@{} haben.",
                                        z.name, w.von
                                    ),
                                );
                            }
                        }
                        Some(_) => {
                            return self.fehler(
                                w.stelle,
                                "zustand.aktion_typ",
                                format!("Die Aktion „{aktion}“ darf keinen Wert liefern."),
                            );
                        }
                        None => {
                            return self.fehler(
                                w.stelle,
                                "zustand.aktion_unbekannt",
                                format!("Die Aktion „{aktion}“ ist nicht deklariert."),
                            );
                        }
                    }
                }

                kanten
                    .entry(w.von.as_str())
                    .or_default()
                    .push(w.nach.as_str());
            }
            let mut erreichbar = HashSet::new();
            let mut stosz = vec![z.anfang.as_str()];
            while let Some(s) = stosz.pop() {
                if erreichbar.insert(s) {
                    if let Some(nach) = kanten.get(s) {
                        for n in nach {
                            stosz.push(n);
                        }
                    }
                }
            }
            for s in &z.zustaende {
                if !erreichbar.contains(s.as_str()) {
                    return self.fehler(
                        z.stelle,
                        "zustand.unerreichbar",
                        format!("Der Zustand „{s}“ ist vom Anfangszustand nicht erreichbar."),
                    );
                }
            }
        }
        Ok(())
    }

    fn pruefe_prozeduren(&self) -> Ergebnis<()> {
        for p in &self.program.prozeduren {
            let mut ns = Namensraum::neu();
            for param in &p.parameter {
                if !ns.definiere(
                    &param.name,
                    Variableninfo {
                        typ: param.typ.clone(),
                        fest: false,
                    },
                ) {
                    return self.fehler(
                        param.stelle,
                        "namen.parameter_doppelt",
                        format!("Der Parameter „{}“ ist doppelt deklariert.", param.name),
                    );
                }
            }
            for regel in &p.vertrag {
                let t = self.typ_ausdruck(&regel.ausdruck, &ns)?;
                if t != Typ::Wahrheitswert {
                    return self.fehler(
                        regel.ausdruck.stelle,
                        "vertrag.regel_typ",
                        "Vertragsregeln müssen Wahrheitswert liefern.",
                    );
                }
            }
            self.pruefe_block(&p.rumpf, &mut ns, p.ergebnis.as_ref())?;
        }
        Ok(())
    }

    fn pruefe_werke(&self) -> Ergebnis<()> {
        for w in &self.program.werke {
            let mut ns = Namensraum::neu();
            self.pruefe_block(&w.rumpf, &mut ns, None)?;
        }
        Ok(())
    }

    fn pruefe_dienste(&self) -> Ergebnis<()> {
        for d in &self.program.dienste {
            let schnittstelle = self
                .program
                .schnittstellen
                .iter()
                .find(|s| s.name == d.name);
            for z in &d.zugaenge {
                let mut ns = Namensraum::neu();
                let mut namen = HashSet::new();
                for p in &z.parameter {
                    if !namen.insert(p.name.clone()) {
                        return self.fehler(
                            p.stelle,
                            "namen.parameter_doppelt",
                            format!("Der Parameter „{}“ ist doppelt deklariert.", p.name),
                        );
                    }
                    ns.definiere(
                        &p.name,
                        Variableninfo {
                            typ: p.typ.clone(),
                            fest: true,
                        },
                    );
                }
                if z.anmeldung || !z.rollen.is_empty() {
                    ns.definiere(
                        "sitzung",
                        Variableninfo {
                            typ: Typ::Schrift,
                            fest: true,
                        },
                    );
                }
                if let Some(sig) = schnittstelle {
                    if let Some(v) = sig.zugaenge.iter().find(|x| x.name == z.name) {
                        if v.parameter.len() != z.parameter.len()
                            || v.parameter
                                .iter()
                                .zip(&z.parameter)
                                .any(|(a, b)| a.typ != b.typ)
                            || v.ergebnis != z.ergebnis
                        {
                            return self.fehler(
                                z.stelle,
                                "vertrag.signatur",
                                format!(
                                    "Der Zugang „{}“ stimmt nicht mit der Schnittstelle „{}“ überein.",
                                    z.name, d.name
                                ),
                            );
                        }
                    }
                }
                if let Some(rumpf) = &z.rumpf {
                    self.pruefe_block(rumpf, &mut ns, Some(&z.ergebnis))?;
                }
            }
        }
        Ok(())
    }

    fn pruefe_block(
        &self,
        block: &Block,
        ns: &mut Namensraum,
        ergebnis: Option<&Typ>,
    ) -> Ergebnis<()> {
        ns.oeffne();
        for a in &block.anweisungen {
            self.pruefe_anweisung(a, ns, ergebnis)?;
        }
        ns.schliesse();
        Ok(())
    }

    fn pruefe_anweisung(
        &self,
        a: &Anweisung,
        ns: &mut Namensraum,
        ergebnis: Option<&Typ>,
    ) -> Ergebnis<()> {
        match &a.art {
            Anweisungsart::Deklaration {
                name,
                typ,
                wert,
                fest,
            } => {
                let inferred = self.typ_ausdruck(wert, ns)?;
                let t = if let Some(t) = typ {
                    if *t != inferred && !matches!((&inferred, t), (Typ::Folge(inner), Typ::Folge(_)) if matches!(**inner, Typ::Nichts | Typ::Unbekannt)) {
                        return self.fehler(
                            a.stelle,
                            "typ.zuweisung",
                            format!(
                                "„{name}“ wurde als {} deklariert, der Ausdruck hat aber den Typ {}.",
                                t.anzeige(),
                                inferred.anzeige()
                            ),
                        );
                    }
                    t.clone()
                } else {
                    inferred
                };
                if t == Typ::Nichts {
                    return self.fehler(
                        a.stelle,
                        "typ.nichts",
                        "Eine Variable kann nicht den Typ Nichts haben.",
                    );
                }
                if !ns.definiere(
                    name,
                    Variableninfo {
                        typ: t,
                        fest: *fest,
                    },
                ) {
                    return self.fehler(
                        a.stelle,
                        "namen.doppelt",
                        format!("Die Variable „{name}“ ist in diesem Block bereits deklariert."),
                    );
                }
            }
            Anweisungsart::Zuweisung { name, wert } => {
                let info = ns.suche(name).cloned().ok_or_else(|| {
                    Diagnose::neu(
                        &self.program.datei,
                        a.stelle,
                        "namen.unbekannt",
                        format!("Die Variable „{name}“ ist nicht deklariert."),
                    )
                })?;
                if info.fest {
                    return self.fehler(
                        a.stelle,
                        "typ.konstante",
                        format!("Die Konstante „{name}“ kann nicht verändert werden."),
                    );
                }
                let t = self.typ_ausdruck(wert, ns)?;
                if t != info.typ {
                    return self.fehler(
                        a.stelle,
                        "typ.zuweisung",
                        format!(
                            "„{name}“ hat den Typ {}, der Ausdruck hat den Typ {}.",
                            info.typ.anzeige(),
                            t.anzeige()
                        ),
                    );
                }
            }
            Anweisungsart::Ausgabe(e) => {
                self.typ_ausdruck(e, ns)?;
            }
            Anweisungsart::Ergebnis(e) => match (ergebnis, e) {
                (None, Some(_)) => {
                    return self.fehler(
                        a.stelle,
                        "typ.ergebnis_unerwartet",
                        "Diese Prozedur liefert keinen Wert.",
                    );
                }
                (Some(t), None) => {
                    if *t != Typ::Nichts {
                        return self.fehler(
                            a.stelle,
                            "typ.ergebnis_fehlt",
                            format!("Es wird ein Ergebnis vom Typ {} erwartet.", t.anzeige()),
                        );
                    }
                }
                (Some(t), Some(e)) => {
                    let et = self.typ_ausdruck(e, ns)?;
                    if et != *t {
                        return self.fehler(
                            a.stelle,
                            "typ.ergebnis",
                            format!(
                                "Der Rückgabetyp ist {}, der Ausdruck hat den Typ {}.",
                                t.anzeige(),
                                et.anzeige()
                            ),
                        );
                    }
                }
                (None, None) => {}
            },
            Anweisungsart::Wenn { zweige, sonst } => {
                for (b, block) in zweige {
                    let t = self.typ_ausdruck(b, ns)?;
                    if t != Typ::Wahrheitswert {
                        return self.fehler(
                            b.stelle,
                            "typ.bedingung",
                            "Eine Wenn-Bedingung muss Wahrheitswert sein.",
                        );
                    }
                    self.pruefe_block(block, ns, ergebnis)?;
                }
                if let Some(block) = sonst {
                    self.pruefe_block(block, ns, ergebnis)?;
                }
            }
            Anweisungsart::Solange { bedingung, rumpf } => {
                let t = self.typ_ausdruck(bedingung, ns)?;
                if t != Typ::Wahrheitswert {
                    return self.fehler(
                        bedingung.stelle,
                        "typ.bedingung",
                        "Eine Solange-Bedingung muss Wahrheitswert sein.",
                    );
                }
                self.pruefe_block(rumpf, ns, ergebnis)?;
            }
            Anweisungsart::Fuer {
                name,
                quelle,
                rumpf,
            } => {
                let t = self.typ_ausdruck(quelle, ns)?;
                let element = match t {
                    Typ::Folge(inner) => *inner,
                    _ => {
                        return self.fehler(
                            quelle.stelle,
                            "typ.folge_erwartet",
                            format!("Für erwartet eine Folge, nicht {}.", t.anzeige()),
                        );
                    }
                };
                ns.oeffne();
                ns.definiere(
                    name,
                    Variableninfo {
                        typ: element,
                        fest: true,
                    },
                );
                self.pruefe_block(rumpf, ns, ergebnis)?;
                ns.schliesse();
            }
            Anweisungsart::Versuch {
                rumpf,
                fehlername,
                fang,
            } => {
                self.pruefe_block(rumpf, ns, ergebnis)?;
                ns.oeffne();
                ns.definiere(
                    fehlername,
                    Variableninfo {
                        typ: Typ::Schrift,
                        fest: true,
                    },
                );
                for a in &fang.anweisungen {
                    self.pruefe_anweisung(a, ns, ergebnis)?;
                }
                ns.schliesse();
            }
            Anweisungsart::Wirf(e) => {
                let t = self.typ_ausdruck(e, ns)?;
                if t != Typ::Schrift {
                    return self.fehler(
                        e.stelle,
                        "typ.wurf",
                        "„wirf“ erwartet einen Text vom Typ Schrift.",
                    );
                }
            }
            Anweisungsart::Uebergang { name, nach } => {
                let info = ns.suche(name).cloned().ok_or_else(|| {
                    Diagnose::neu(
                        &self.program.datei,
                        a.stelle,
                        "namen.unbekannt",
                        format!("Der Zustandswert „{name}“ ist nicht deklariert."),
                    )
                })?;
                let (werk, von) = match &info.typ {
                    Typ::Zustandlich(w, z) => (w.clone(), z.clone()),
                    _ => {
                        return self.fehler(
                            a.stelle,
                            "zustand.typ",
                            format!(
                                "„{name}“ ist kein Zustandswert, sondern {}.",
                                info.typ.anzeige()
                            ),
                        );
                    }
                };
                let z = self.zustaende.get(&werk).ok_or_else(|| {
                    Diagnose::neu(
                        &self.program.datei,
                        a.stelle,
                        "zustand.unbekannt",
                        format!("Das Zustandswerk „{werk}“ ist nicht deklariert."),
                    )
                })?;
                if !z.wechsel.iter().any(|w| &w.von == &von && &w.nach == nach) {
                    return self.fehler(
                        a.stelle,
                        "zustand.wechsel_unerlaubt",
                        format!("Es gibt keinen Wechsel von {werk}@{von} nach {werk}@{nach}."),
                    );
                }
                if !z.zustaende.iter().any(|s| s == nach) {
                    return self.fehler(
                        a.stelle,
                        "zustand.ziel_unbekannt",
                        format!("Der Zustand „{nach}“ ist nicht deklariert."),
                    );
                }
                ns.setze_typ(name, Typ::Zustandlich(werk, nach.clone()));
            }
            Anweisungsart::Ausdruck(e) => {
                self.typ_ausdruck(e, ns)?;
            }
        }
        Ok(())
    }

    pub fn typ_ausdruck(&self, a: &Ausdruck, ns: &Namensraum) -> Ergebnis<Typ> {
        match &a.art {
            Ausdruckart::Ganzzahl(_) => Ok(Typ::Ganzzahl),
            Ausdruckart::Dezimalzahl(text) => {
                crate::dezimal::Dezimal::aus_text(text, &self.program.datei, a.stelle)?;
                Ok(Typ::Dezimalzahl)
            }
            Ausdruckart::Schrift(_) => Ok(Typ::Schrift),
            Ausdruckart::Wahrheit(_) => Ok(Typ::Wahrheitswert),
            Ausdruckart::Nichts => Ok(Typ::Nichts),
            Ausdruckart::Folge(werte) => {
                if werte.is_empty() {
                    return Ok(Typ::Folge(Box::new(Typ::Unbekannt)));
                }
                let mut element = self.typ_ausdruck(&werte[0], ns)?;
                if element == Typ::Nichts {
                    return self.fehler(
                        a.stelle,
                        "typ.folge_nichts",
                        "Eine Folge darf nicht aus Nichts-Werten bestehen.",
                    );
                }
                for w in &werte[1..] {
                    let t = self.typ_ausdruck(w, ns)?;
                    if t != element {
                        if matches!(element, Typ::Unbekannt) {
                            element = t;
                        } else if matches!(t, Typ::Unbekannt) {
                        } else {
                            return self.fehler(
                                w.stelle,
                                "typ.folge_gemischt",
                                format!(
                                    "Eine Folge muss homogen sein: erwartet {}, gefunden {}.",
                                    element.anzeige(),
                                    t.anzeige()
                                ),
                            );
                        }
                    }
                }
                Ok(Typ::Folge(Box::new(element)))
            }
            Ausdruckart::Name(name) => ns.suche(name).map(|i| i.typ.clone()).ok_or_else(|| {
                Diagnose::neu(
                    &self.program.datei,
                    a.stelle,
                    "namen.unbekannt",
                    format!("Der Name „{name}“ ist nicht deklariert."),
                )
            }),
            Ausdruckart::Aufruf { name, argumente } => {
                if let Some(info) = ns.suche(name) {
                    if argumente.len() != 1 {
                        return self.fehler(
                            a.stelle,
                            "typ.index",
                            "Ein Indexzugriff benötigt genau einen Index.",
                        );
                    }
                    let idx = self.typ_ausdruck(&argumente[0], ns)?;
                    if idx != Typ::Ganzzahl {
                        return self.fehler(
                            argumente[0].stelle,
                            "typ.index",
                            "Der Index muss Ganzzahl sein.",
                        );
                    }
                    return match &info.typ {
                        Typ::Folge(inner) => Ok(*inner.clone()),
                        Typ::Schrift => Ok(Typ::Schrift),
                        Typ::Paar(a, b) => {
                            let i = match &argumente[0].art {
                                Ausdruckart::Ganzzahl(0) => a,
                                Ausdruckart::Ganzzahl(1) => b,
                                _ => {
                                    return self.fehler(
                                        argumente[0].stelle,
                                        "typ.index",
                                        "Paar-Indizes müssen statisch 0 oder 1 sein.",
                                    );
                                }
                            };
                            Ok(*i.clone())
                        }
                        other => self.fehler(
                            a.stelle,
                            "typ.nicht_indexierbar",
                            format!("Der Typ {} ist nicht indexierbar.", other.anzeige()),
                        ),
                    };
                }
                if self.prozeduren.contains_key(name) {
                    let (param, ret) = self.prozeduren.get(name).unwrap();
                    if param.len() != argumente.len() {
                        return self.fehler(
                            a.stelle,
                            "typ.argumentzahl",
                            format!(
                                "„{name}“ erwartet {} Argument(e), übergeben wurden {}.",
                                param.len(),
                                argumente.len()
                            ),
                        );
                    }
                    for (i, (erwartet, arg)) in param.iter().zip(argumente).enumerate() {
                        let t = self.typ_ausdruck(arg, ns)?;
                        if t != *erwartet {
                            return self.fehler(
                                arg.stelle,
                                "typ.argument",
                                format!(
                                    "Argument {} von „{name}“: erwartet {}, gefunden {}.",
                                    i + 1,
                                    erwartet.anzeige(),
                                    t.anzeige()
                                ),
                            );
                        }
                    }
                    return ret.clone().ok_or_else(|| {
                        Diagnose::neu(
                            &self.program.datei,
                            a.stelle,
                            "typ.kein_wert",
                            format!("Die Prozedur „{name}“ liefert keinen Wert."),
                        )
                    });
                }
                self.typ_builtin(name, argumente, ns, a.stelle)
            }
            Ausdruckart::Feld { basis, name } => {
                let bt = self.typ_ausdruck(basis, ns)?;
                match &bt {
                    Typ::Benannt(n) => {
                        let felder = self
                            .strukturen
                            .get(n)
                            .or_else(|| self.tabellen.get(n))
                            .ok_or_else(|| {
                                Diagnose::neu(
                                    &self.program.datei,
                                    basis.stelle,
                                    "typ.unbekannt",
                                    format!("Der Strukturtyp „{n}“ ist nicht deklariert."),
                                )
                            })?;
                        felder.get(name).cloned().ok_or_else(|| {
                            Diagnose::neu(
                                &self.program.datei,
                                a.stelle,
                                "typ.feld_unbekannt",
                                format!("Die Struktur „{n}“ hat kein Feld „{name}“."),
                            )
                        })
                    }
                    Typ::Zustandlich(werk, zustand) => {
                        let definition = self.zustaende.get(werk).ok_or_else(|| {
                            Diagnose::neu(
                                &self.program.datei,
                                a.stelle,
                                "zustand.unbekannt",
                                format!("Das Zustandswerk „{werk}“ ist nicht deklariert."),
                            )
                        })?;
                        definition
                            .zustandsdaten
                            .get(zustand)
                            .and_then(|felder| felder.iter().find(|f| &f.name == name))
                            .map(|f| f.typ.clone())
                            .ok_or_else(|| {
                                Diagnose::neu(
                                    &self.program.datei,
                                    a.stelle,
                                    "zustand.feld_unbekannt",
                                    format!("{werk} hat kein Feld „{name}“."),
                                )
                            })
                    }
                    other => self.fehler(
                        a.stelle,
                        "typ.feld",
                        format!("Der Typ {} hat keine Felder.", other.anzeige()),
                    ),
                }
            }
            Ausdruckart::Index { basis, index } => {
                let bt = self.typ_ausdruck(basis, ns)?;
                let it = self.typ_ausdruck(index, ns)?;
                if it != Typ::Ganzzahl {
                    return self.fehler(index.stelle, "typ.index", "Der Index muss Ganzzahl sein.");
                }
                match bt {
                    Typ::Folge(inner) => Ok(*inner),
                    Typ::Schrift => Ok(Typ::Schrift),
                    other => self.fehler(
                        a.stelle,
                        "typ.nicht_indexierbar",
                        format!("Der Typ {} ist nicht indexierbar.", other.anzeige()),
                    ),
                }
            }
            Ausdruckart::Zustandsbau {
                werk,
                zustand,
                felder,
            } => {
                let definition = self.zustaende.get(werk).ok_or_else(|| {
                    Diagnose::neu(
                        &self.program.datei,
                        a.stelle,
                        "zustand.unbekannt",
                        format!("Das Zustandswerk „{werk}“ ist nicht deklariert."),
                    )
                })?;
                if !definition.zustaende.iter().any(|z| z == zustand) {
                    return self.fehler(
                        a.stelle,
                        "zustand.ziel_unbekannt",
                        format!("Der Zustand „{zustand}“ ist nicht deklariert."),
                    );
                }
                let daten = definition
                    .zustandsdaten
                    .get(zustand)
                    .cloned()
                    .unwrap_or_default();
                for (name, wert) in felder {
                    let feld = daten.iter().find(|f| &f.name == name).ok_or_else(|| {
                        Diagnose::neu(
                            &self.program.datei,
                            wert.stelle,
                            "zustand.feld_unbekannt",
                            format!("Der Zustand „{zustand}“ hat kein Feld „{name}“."),
                        )
                    })?;
                    let t = self.typ_ausdruck(wert, ns)?;
                    if t != feld.typ {
                        return self.fehler(
                            wert.stelle,
                            "zustand.feldtyp",
                            format!(
                                "Feld „{name}“ erwartet {}, gefunden {}.",
                                feld.typ.anzeige(),
                                t.anzeige()
                            ),
                        );
                    }
                }
                for feld in &daten {
                    if !felder.iter().any(|(n, _)| n == &feld.name) {
                        return self.fehler(
                            a.stelle,
                            "zustand.feld_fehlt",
                            format!(
                                "Beim Aufbau von {werk}@{zustand} fehlt das Feld „{}“.",
                                feld.name
                            ),
                        );
                    }
                }
                Ok(Typ::Zustandlich(werk.clone(), zustand.clone()))
            }
            Ausdruckart::Struktur { name, felder } => {
                let def = self
                    .strukturen
                    .get(name)
                    .or_else(|| self.tabellen.get(name))
                    .ok_or_else(|| {
                        Diagnose::neu(
                            &self.program.datei,
                            a.stelle,
                            "typ.struktur_unbekannt",
                            format!("Die Struktur „{name}“ ist nicht deklariert."),
                        )
                    })?;
                for (fname, fwert) in felder {
                    let erwartet = def.get(fname).ok_or_else(|| {
                        Diagnose::neu(
                            &self.program.datei,
                            fwert.stelle,
                            "typ.feld_unbekannt",
                            format!("Die Struktur „{name}“ hat kein Feld „{fname}“."),
                        )
                    })?;
                    let t = self.typ_ausdruck(fwert, ns)?;
                    if t != *erwartet {
                        return self.fehler(
                            fwert.stelle,
                            "typ.feldwert",
                            format!(
                                "Feld „{fname}“ erwartet {}, gefunden {}.",
                                erwartet.anzeige(),
                                t.anzeige()
                            ),
                        );
                    }
                }
                for fname in def.keys() {
                    if !felder.iter().any(|(n, _)| n == fname) {
                        return self.fehler(
                            a.stelle,
                            "typ.feld_fehlt",
                            format!("Beim Aufbau von „{name}“ fehlt das Feld „{fname}“."),
                        );
                    }
                }
                Ok(Typ::Benannt(name.clone()))
            }
            Ausdruckart::Negation(inner) => {
                let t = self.typ_ausdruck(inner, ns)?;
                match t {
                    Typ::Ganzzahl | Typ::Dezimalzahl => Ok(t),
                    other => self.fehler(
                        a.stelle,
                        "typ.negation",
                        format!(
                            "Das Minuszeichen ist für {} nicht definiert.",
                            other.anzeige()
                        ),
                    ),
                }
            }
            Ausdruckart::Nicht(inner) => {
                let t = self.typ_ausdruck(inner, ns)?;
                if t != Typ::Wahrheitswert {
                    return self.fehler(a.stelle, "typ.nicht", "„nicht“ erwartet Wahrheitswert.");
                }
                Ok(Typ::Wahrheitswert)
            }
            Ausdruckart::Rechnung { art, links, rechts } => {
                let l = self.typ_ausdruck(links, ns)?;
                let r = self.typ_ausdruck(rechts, ns)?;
                self.typ_rechnung(*art, &l, &r, a.stelle)
            }
        }
    }

    fn typ_rechnung(&self, art: Rechenart, l: &Typ, r: &Typ, stelle: Stelle) -> Ergebnis<Typ> {
        use Rechenart::*;
        let ist_zahl = |t: &Typ| matches!(t, Typ::Ganzzahl | Typ::Dezimalzahl);
        let ergebniszahl = |a: &Typ, b: &Typ| -> Option<Typ> {
            if a == b && ist_zahl(a) {
                Some(a.clone())
            } else if ist_zahl(a) && ist_zahl(b) {
                Some(Typ::Dezimalzahl)
            } else {
                None
            }
        };
        match art {
            Plus => {
                if let Some(t) = ergebniszahl(l, r) {
                    return Ok(t);
                }
                if l == r && *l == Typ::Schrift {
                    return Ok(l.clone());
                }
                if let (Typ::Folge(a), Typ::Folge(b)) = (l, r) {
                    if a == b {
                        return Ok(l.clone());
                    }
                    return self.fehler(
                        stelle,
                        "typ.addition",
                        "Folgen können nur mit gleichem Elementtyp verbunden werden.",
                    );
                }
                self.fehler(
                    stelle,
                    "typ.addition",
                    format!(
                        "„+“ ist für {} und {} nicht definiert.",
                        l.anzeige(),
                        r.anzeige()
                    ),
                )
            }
            Minus | Mal | Geteilt => {
                if let Some(t) = ergebniszahl(l, r) {
                    Ok(t)
                } else {
                    self.fehler(
                        stelle,
                        "typ.arithmetik",
                        format!(
                            "„{}“ ist für {} und {} nicht definiert.",
                            art.text(),
                            l.anzeige(),
                            r.anzeige()
                        ),
                    )
                }
            }
            Rest => {
                if l == r && ist_zahl(l) {
                    Ok(l.clone())
                } else {
                    self.fehler(
                        stelle,
                        "typ.arithmetik",
                        format!(
                            "„%“ ist für {} und {} nicht definiert.",
                            l.anzeige(),
                            r.anzeige()
                        ),
                    )
                }
            }
            Gleich | Ungleich => {
                if l == r
                    || (*l == Typ::Nichts || *r == Typ::Nichts)
                    || (ist_zahl(l) && ist_zahl(r))
                {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(
                        stelle,
                        "typ.vergleich",
                        format!(
                            "{} und {} sind nicht vergleichbar.",
                            l.anzeige(),
                            r.anzeige()
                        ),
                    )
                }
            }
            Kleiner | KleinerGleich | Groesser | GroesserGleich => {
                if (l == r && matches!(l, Typ::Ganzzahl | Typ::Dezimalzahl | Typ::Schrift))
                    || (ist_zahl(l) && ist_zahl(r))
                {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(
                        stelle,
                        "typ.vergleich",
                        format!(
                            "{} und {} sind nicht geordnet vergleichbar.",
                            l.anzeige(),
                            r.anzeige()
                        ),
                    )
                }
            }
            Und | Oder => {
                if *l == Typ::Wahrheitswert && *r == Typ::Wahrheitswert {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(stelle, "typ.logik", "„und“/„oder“ erwarten Wahrheitswerte.")
                }
            }
        }
    }

    fn typ_builtin(
        &self,
        name: &str,
        argumente: &[Ausdruck],
        ns: &Namensraum,
        stelle: Stelle,
    ) -> Ergebnis<Typ> {
        let arity = |n: usize| -> Ergebnis<()> {
            if argumente.len() == n {
                Ok(())
            } else {
                self.fehler(
                    stelle,
                    "typ.argumentzahl",
                    format!(
                        "„{name}“ erwartet {n} Argument(e), übergeben wurden {}.",
                        argumente.len()
                    ),
                )
            }
        };
        let arg = |i: usize| -> Ergebnis<Typ> { self.typ_ausdruck(&argumente[i], ns) };
        match name {
            "länge" => {
                arity(1)?;
                match arg(0)? {
                    Typ::Folge(_) | Typ::Schrift => Ok(Typ::Ganzzahl),
                    t => self.fehler(
                        stelle,
                        "typ.laenge",
                        format!("„länge“ ist für {} nicht definiert.", t.anzeige()),
                    ),
                }
            }
            "text" => {
                arity(1)?;
                arg(0)?;
                Ok(Typ::Schrift)
            }
            "ganzzahl" => {
                arity(1)?;
                match arg(0)? {
                    Typ::Ganzzahl => Ok(Typ::Ganzzahl),
                    Typ::Dezimalzahl | Typ::Schrift => Ok(Typ::Ganzzahl),
                    t => self.fehler(
                        stelle,
                        "typ.umwandlung",
                        format!("„ganzzahl“ ist für {} nicht definiert.", t.anzeige()),
                    ),
                }
            }
            "dezimal" => {
                arity(1)?;
                match arg(0)? {
                    Typ::Dezimalzahl => Ok(Typ::Dezimalzahl),
                    Typ::Ganzzahl | Typ::Schrift => Ok(Typ::Dezimalzahl),
                    t => self.fehler(
                        stelle,
                        "typ.umwandlung",
                        format!("„dezimal“ ist für {} nicht definiert.", t.anzeige()),
                    ),
                }
            }
            "abs" => {
                arity(1)?;
                let t = arg(0)?;
                if matches!(t, Typ::Ganzzahl | Typ::Dezimalzahl) {
                    Ok(t)
                } else {
                    self.fehler(stelle, "typ.abs", "„abs“ erwartet eine Zahl.")
                }
            }
            "runde" | "aufrunden" | "abrunden" => {
                arity(1)?;
                if arg(0)? != Typ::Dezimalzahl {
                    return self.fehler(stelle, "typ.runden", "Runden erwartet Dezimalzahl.");
                }
                Ok(Typ::Ganzzahl)
            }
            "wurzel" | "sinus" | "kosinus" => {
                arity(1)?;
                let t = arg(0)?;
                if matches!(t, Typ::Ganzzahl | Typ::Dezimalzahl) {
                    Ok(Typ::Dezimalzahl)
                } else {
                    self.fehler(
                        stelle,
                        "typ.mathematik",
                        format!("„{name}“ erwartet eine Zahl."),
                    )
                }
            }
            "zufall" => {
                if argumente.is_empty() {
                    Ok(Typ::Ganzzahl)
                } else {
                    arity(2)?;
                    if arg(0)? == Typ::Ganzzahl && arg(1)? == Typ::Ganzzahl {
                        Ok(Typ::Ganzzahl)
                    } else {
                        self.fehler(stelle, "typ.zufall", "„zufall“ erwartet Ganzzahlen.")
                    }
                }
            }
            "jetzt" => {
                arity(0)?;
                Ok(Typ::Zeitpunkt)
            }
            "groß" | "klein" => {
                arity(1)?;
                if arg(0)? != Typ::Schrift {
                    return self.fehler(stelle, "typ.schrift", "Erwartet wird Schrift.");
                }
                Ok(Typ::Schrift)
            }
            "enthält" => {
                arity(2)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(stelle, "typ.schrift", "„enthält“ erwartet zwei Texte.")
                }
            }
            "ersetzt" => {
                arity(3)?;
                for i in 0..3 {
                    if arg(i)? != Typ::Schrift {
                        return self.fehler(
                            stelle,
                            "typ.schrift",
                            "„ersetzt“ erwartet drei Texte.",
                        );
                    }
                }
                Ok(Typ::Schrift)
            }
            "teile" => {
                arity(2)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift {
                    Ok(Typ::Folge(Box::new(Typ::Schrift)))
                } else {
                    self.fehler(stelle, "typ.schrift", "„teile“ erwartet zwei Texte.")
                }
            }
            "teil" => {
                arity(3)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Ganzzahl && arg(2)? == Typ::Ganzzahl {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(
                        stelle,
                        "typ.schrift",
                        "„teil“ erwartet Schrift, Start und Länge.",
                    )
                }
            }
            "verbinde" => {
                arity(2)?;
                let t = arg(0)?;
                if let Typ::Folge(inner) = &t {
                    if **inner == Typ::Schrift && arg(1)? == Typ::Schrift {
                        return Ok(Typ::Schrift);
                    }
                }
                self.fehler(
                    stelle,
                    "typ.verbinde",
                    "„verbinde“ erwartet Folge[Schrift] und Schrift.",
                )
            }
            "anfügen" => {
                arity(2)?;
                let t = arg(0)?;
                if let Typ::Folge(inner) = &t {
                    let w = arg(1)?;
                    if **inner == w {
                        return Ok(t);
                    }
                }
                self.fehler(
                    stelle,
                    "typ.anfuegen",
                    "„anfügen“ erwartet Folge und passenden Wert.",
                )
            }
            "summe" | "mittelwert" | "minimum" | "maximum" => {
                arity(1)?;
                let t = arg(0)?;
                if let Typ::Folge(inner) = &t {
                    if matches!(**inner, Typ::Ganzzahl | Typ::Dezimalzahl) {
                        return if name == "summe" {
                            Ok(*inner.clone())
                        } else if name == "mittelwert" {
                            Ok(Typ::Dezimalzahl)
                        } else {
                            Ok(*inner.clone())
                        };
                    }
                }
                self.fehler(
                    stelle,
                    "typ.statistik",
                    format!("„{name}“ erwartet eine Zahlenfolge."),
                )
            }
            "kennwort_hash" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(stelle, "typ.anmeldung", "„kennwort_hash“ erwartet Schrift.")
                }
            }
            "kennwort_prüfen" => {
                arity(2)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(
                        stelle,
                        "typ.anmeldung",
                        "„kennwort_prüfen“ erwartet zwei Texte.",
                    )
                }
            }
            "sitzung_erzeugen" => {
                arity(2)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(
                        stelle,
                        "typ.anmeldung",
                        "„sitzung_erzeugen“ erwartet Benutzer und Rolle.",
                    )
                }
            }
            "sitzung_prüfen" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(
                        stelle,
                        "typ.anmeldung",
                        "„sitzung_prüfen“ erwartet eine Sitzung.",
                    )
                }
            }
            "sitzung_rolle" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(
                        stelle,
                        "typ.anmeldung",
                        "„sitzung_rolle“ erwartet eine Sitzung.",
                    )
                }
            }
            "sitzung_abmelden" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Nichts)
                } else {
                    self.fehler(
                        stelle,
                        "typ.anmeldung",
                        "„sitzung_abmelden“ erwartet eine Sitzung.",
                    )
                }
            }
            "datei_lesen" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(stelle, "typ.datei", "datei_lesen erwartet einen Pfad.")
                }
            }
            "datei_schreiben" | "datei_anfügen" => {
                arity(2)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift {
                    Ok(Typ::Nichts)
                } else {
                    self.fehler(
                        stelle,
                        "typ.datei",
                        "datei_schreiben erwartet Pfad und Text.",
                    )
                }
            }
            "datei_existiert" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(stelle, "typ.datei", "datei_existiert erwartet einen Pfad.")
                }
            }
            "datei_löschen" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(stelle, "typ.datei", "datei_löschen erwartet einen Pfad.")
                }
            }
            "verzeichnis_anlegen" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Nichts)
                } else {
                    self.fehler(
                        stelle,
                        "typ.datei",
                        "verzeichnis_anlegen erwartet einen Pfad.",
                    )
                }
            }
            "verzeichnis_liste" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Folge(Box::new(Typ::Schrift)))
                } else {
                    self.fehler(
                        stelle,
                        "typ.datei",
                        "verzeichnis_liste erwartet einen Pfad.",
                    )
                }
            }
            "pfad_verbinden" => {
                arity(2)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(stelle, "typ.datei", "pfad_verbinden erwartet zwei Pfade.")
                }
            }
                        "http_anfrage" => {
                arity(2)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(stelle, "typ.netzwerk", "http_anfrage erwartet URL und Rumpf.")
                }
            }
            "warte" => {
                arity(1)?;
                if arg(0)? == Typ::Ganzzahl {
                    Ok(Typ::Nichts)
                } else {
                    self.fehler(stelle, "typ.warte", "warte erwartet Millisekunden.")
                }
            }
                        "median" | "standardabweichung" => {
                arity(1)?;
                match arg(0)? {
                    Typ::Folge(inner) if matches!(*inner, Typ::Ganzzahl | Typ::Dezimalzahl) => {
                        Ok(Typ::Dezimalzahl)
                    }
                    _ => self.fehler(
                        stelle,
                        "typ.statistik",
                        format!("„{name}“ erwartet eine Zahlenfolge."),
                    ),
                }
            }
            "korrelation" | "lineare_regression" => {
                arity(2)?;
                let ok = |t: Typ| {
                    matches!(t, Typ::Folge(ref inner) if matches!(**inner, Typ::Ganzzahl | Typ::Dezimalzahl))
                };
                if ok(arg(0)?) && ok(arg(1)?) {
                    if name == "korrelation" {
                        Ok(Typ::Dezimalzahl)
                    } else {
                        Ok(Typ::Folge(Box::new(Typ::Dezimalzahl)))
                    }
                } else {
                    self.fehler(
                        stelle,
                        "typ.statistik",
                        format!("„{name}“ erwartet zwei Zahlenfolgen."),
                    )
                }
            }
                        "modbus_lesen" => {
                arity(4)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Ganzzahl && arg(2)? == Typ::Ganzzahl && arg(3)? == Typ::Ganzzahl {
                    Ok(Typ::Folge(Box::new(Typ::Ganzzahl)))
                } else {
                    self.fehler(stelle, "typ.modbus", "modbus_lesen erwartet Adresse, Einheit, Start und Anzahl.")
                }
            }
            "modbus_schreiben" => {
                arity(4)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Ganzzahl && arg(2)? == Typ::Ganzzahl {
                    match arg(3)? {
                        Typ::Folge(inner) if *inner == Typ::Ganzzahl => Ok(Typ::Nichts),
                        _ => self.fehler(stelle, "typ.modbus", "modbus_schreiben erwartet eine Ganzzahlfolge."),
                    }
                } else {
                    self.fehler(stelle, "typ.modbus", "modbus_schreiben erwartet Adresse, Einheit und Startregister.")
                }
            }
                        "mqtt_veröffentlichen" | "mqtt_veroeffentlichen" => {
                arity(4)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift && arg(2)? == Typ::Schrift && arg(3)? == Typ::Schrift {
                    Ok(Typ::Nichts)
                } else {
                    self.fehler(stelle, "typ.mqtt", "mqtt_veröffentlichen erwartet Adresse, Thema, Nutzlast und Clientkennung.")
                }
            }
            "mqtt_abonnieren" => {
                arity(5)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Schrift && arg(2)? == Typ::Schrift && arg(3)? == Typ::Ganzzahl && arg(4)? == Typ::Ganzzahl {
                    Ok(Typ::Folge(Box::new(Typ::Schrift)))
                } else {
                    self.fehler(stelle, "typ.mqtt", "mqtt_abonnieren erwartet Adresse, Thema, Client, Anzahl und Zeitlimit.")
                }
            }
                        "seriell_öffnen" | "seriell_oeffnen" => {
                arity(2)?;
                if arg(0)? == Typ::Schrift && arg(1)? == Typ::Ganzzahl {
                    Ok(Typ::Ganzzahl)
                } else {
                    self.fehler(stelle, "typ.seriell", "seriell_öffnen erwartet Pfad und Baudrate.")
                }
            }
            "seriell_lesen" => {
                arity(3)?;
                if arg(0)? == Typ::Ganzzahl && arg(1)? == Typ::Ganzzahl && arg(2)? == Typ::Ganzzahl {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(stelle, "typ.seriell", "seriell_lesen erwartet Handle, Maximalanzahl und Zeitlimit.")
                }
            }
            "seriell_schreiben" => {
                arity(2)?;
                if arg(0)? == Typ::Ganzzahl && arg(1)? == Typ::Schrift {
                    Ok(Typ::Nichts)
                } else {
                    self.fehler(stelle, "typ.seriell", "seriell_schreiben erwartet Handle und Text.")
                }
            }
            "seriell_schließen" | "seriell_schliessen" => {
                arity(1)?;
                if arg(0)? == Typ::Ganzzahl {
                    Ok(Typ::Nichts)
                } else {
                    self.fehler(stelle, "typ.seriell", "seriell_schließen erwartet ein Handle.")
                }
            }
            "speicher_alle" => {
                let table = self.tabellen_argument(name, argumente, 1, stelle)?;
                Ok(Typ::Folge(Box::new(Typ::Benannt(table))))
            }
            "speicher_suchen" => {
                let table = self.tabellen_argument(name, argumente, 2, stelle)?;
                let begriff = self.typ_ausdruck(&argumente[1], ns)?;
                if begriff != Typ::Schrift {
                    return self.fehler(
                        argumente[1].stelle,
                        "typ.tabelle",
                        "Der Suchbegriff muss Schrift sein.",
                    );
                }
                Ok(Typ::Folge(Box::new(Typ::Benannt(table))))
            }
            "speicher_anlegen" | "speicher_aktualisieren" => {
                let table = self.tabellen_argument(name, argumente, 2, stelle)?;
                let wert = self.typ_ausdruck(&argumente[1], ns)?;
                if wert != Typ::Benannt(table.clone()) {
                    return self.fehler(
                        argumente[1].stelle,
                        "typ.tabelle",
                        format!("Es wird ein {table} erwartet."),
                    );
                }
                Ok(Typ::Benannt(table))
            }
                                    "konflikt" => {
                arity(1)?;
                if arg(0)? == Typ::Schrift {
                    Ok(Typ::Nichts)
                } else {
                    self.fehler(stelle, "typ.konflikt", "konflikt erwartet einen Text.")
                }
            }
            "speicher_aktualisieren_versioniert" => {
                let table = self.tabellen_argument(name, argumente, 3, stelle)?;
                let wert = self.typ_ausdruck(&argumente[1], ns)?;
                if wert != Typ::Benannt(table.clone()) {
                    return self.fehler(
                        argumente[1].stelle,
                        "typ.tabelle",
                        format!("Es wird ein {table} erwartet."),
                    );
                }
                if self.typ_ausdruck(&argumente[2], ns)? != Typ::Ganzzahl {
                    return self.fehler(
                        argumente[2].stelle,
                        "typ.tabelle",
                        "Die erwartete Version muss Ganzzahl sein.",
                    );
                }
                Ok(Typ::Benannt(table))
            }
            "speicher_version" => {
                self.tabellen_argument(name, argumente, 2, stelle)?;
                let wert = self.typ_ausdruck(&argumente[1], ns)?;
                if !matches!(wert, Typ::Schrift | Typ::Ganzzahl) {
                    return self.fehler(
                        argumente[1].stelle,
                        "typ.tabelle",
                        "Der Schlüssel muss Schrift oder Ganzzahl sein.",
                    );
                }
                Ok(Typ::Ganzzahl)
            }
            "zustand_name" | "zustand_werk" => {
                arity(1)?;
                match arg(0)? {
                    Typ::Zustandlich(_, _) => Ok(Typ::Schrift),
                    t => self.fehler(
                        stelle,
                        "typ.zustand",
                        format!("„{name}“ erwartet einen Zustandswert, nicht {}.", t.anzeige()),
                    ),
                }
            }
            "speicher_löschen" => {
                self.tabellen_argument(name, argumente, 2, stelle)?;
                let wert = self.typ_ausdruck(&argumente[1], ns)?;
                if !matches!(wert, Typ::Schrift | Typ::Ganzzahl) {
                    return self.fehler(
                        argumente[1].stelle,
                        "typ.tabelle",
                        "Der Schlüssel muss Schrift oder Ganzzahl sein.",
                    );
                }
                Ok(Typ::Wahrheitswert)
            }
            _ => self.fehler(
                stelle,
                "namen.unbekannt",
                format!("Die Prozedur „{name}“ ist nicht deklariert."),
            ),
        }
    }

    fn tabellen_argument(
        &self,
        name: &str,
        argumente: &[Ausdruck],
        anzahl: usize,
        stelle: Stelle,
    ) -> Ergebnis<String> {
        if argumente.len() != anzahl {
            return self.fehler(
                stelle,
                "typ.argumentzahl",
                format!("„{name}“ erwartet {anzahl} Argument(e)."),
            );
        }
        let table = match &argumente[0].art {
            Ausdruckart::Name(n) => n.clone(),
            _ => {
                return self.fehler(
                    argumente[0].stelle,
                    "typ.tabelle",
                    "Das erste Argument muss ein Tabellenname sein.",
                );
            }
        };
        if !self.tabellen.contains_key(&table) {
            return self.fehler(
                argumente[0].stelle,
                "typ.tabelle_unbekannt",
                format!("Die Tabelle „{table}“ ist nicht deklariert."),
            );
        }
        Ok(table)
    }
}

pub fn pruefe(program: &Programm) -> Ergebnis<()> {
    Typpruefung::neu(program).pruefen()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::satzbau;
    use crate::wortanalyse::Wortanalyse;

    fn pruefe_text(q: &str) -> Ergebnis<()> {
        let mut a = Wortanalyse::neu(q, "t.gef");
        let t = a.analysieren()?;
        let p = satzbau::analysiere(t, "t.gef")?;

        super::pruefe(&p)
    }

    #[test]
    fn akzeptiert_typisiertes_werk() {
        let q =
            "werk X { beginn { wert a :: Ganzzahl := 2 wert b :: Ganzzahl := a * 3 ausgeben b } }";
        assert!(pruefe_text(q).is_ok(), "{:?}", pruefe_text(q));
    }

    #[test]
    fn lehnt_typfehler_ab() {
        let q = "werk X { beginn { wert a :: Ganzzahl := „x“ } }";
        let f = pruefe_text(q).unwrap_err();
        assert_eq!(f.code, "typ.zuweisung");
    }

    #[test]
    fn lehnt_illegalen_wechsel_ab() {
        let q = "zustandswerk B { zustand A zustand C anfang A ende C } werk X { beginn { } }";
        let f = pruefe_text(q).unwrap_err();
        assert_eq!(f.code, "zustand.unerreichbar");
    }

    #[test]
    fn akzeptiert_gueltigen_wechsel() {
        let q = "zustandswerk B { zustand A zustand C anfang A ende C wechsel A -> C { } } werk X { beginn { } }";
        assert!(pruefe_text(q).is_ok(), "{:?}", pruefe_text(q));
    }
}

#[cfg(test)]
mod zustands_tests {
    use super::*;
    use crate::{satzbau, wortanalyse};

    fn pruefe_text(q: &str) -> Ergebnis<()> {
        let mut a = wortanalyse::Wortanalyse::neu(q, "z.gef");
        let t = a.analysieren()?;
        let p = satzbau::analysiere(t, "z.gef")?;

        super::pruefe(&p)
    }

    #[test]
    fn lehnt_ungleiche_zustandsdaten_ab() {
        let q = "zustandswerk Z { zustand A { x :: Ganzzahl } zustand B { y :: Ganzzahl } anfang A ende B wechsel A -> B { } } werk X { beginn { } }";
        let e = pruefe_text(q).unwrap_err();
        assert_eq!(e.code, "zustand.daten_ungleich");
    }

    #[test]
    fn lehnt_falschen_zustandsaufbau_ab() {
        let q = "zustandswerk Z { zustand A { x :: Ganzzahl } zustand B { x :: Ganzzahl } anfang A ende B wechsel A -> B { } } werk X { beginn { wert a :: Z@A := Z@A { x: „falsch“ } } }";
        let e = pruefe_text(q).unwrap_err();
        assert_eq!(e.code, "zustand.feldtyp");
    }
}
