use crate::satz::*;
use crate::stelle::{Diagnose, Ergebnis, Stelle, fehler};
use crate::wort::{self, Token, Tokenart, Zeile};

pub struct Satzbau {
    zeilen: Vec<Zeile>,
    pos: usize,
    datei: String,
}

impl Satzbau {
    pub fn neu(zeilen: Vec<Zeile>, datei: impl Into<String>) -> Self {
        Self {
            zeilen,
            pos: 0,
            datei: datei.into(),
        }
    }

    fn fehler<T>(&self, stelle: Stelle, code: &str, text: impl Into<String>) -> Ergebnis<T> {
        fehler(&self.datei, stelle, code, text)
    }

    fn aktuell(&self) -> Option<&Zeile> {
        self.zeilen.get(self.pos)
    }

    fn stelle(&self, zeile: &Zeile) -> Stelle {
        zeile
            .tokens
            .first()
            .map(|t| t.stelle)
            .unwrap_or(Stelle::neu(zeile.nummer, zeile.einzug + 1))
    }

    pub fn dokument(&mut self) -> Ergebnis<Dokument> {
        let mut doc = Dokument::default();
        while let Some(z) = self.aktuell() {
            if z.einzug != 0 {
                return self.fehler(
                    self.stelle(z),
                    "gestalt.einzug",
                    "Auf oberster Ebene darf es keinen Einzug geben.",
                );
            }
            let wort = z.erstes_wort().unwrap_or("");
            match wort {
                "ansicht" => {
                    let a = self.ansicht()?;
                    doc.ansichten.push(a);
                }
                "gestaltung" => {
                    let g = self.gestaltung()?;
                    doc.gestaltungen.push(g);
                }
                "baustein" => {
                    return self.fehler(
                        self.stelle(z),
                        "gestalt.baustein_nicht_unterstuetzt",
                        "Bausteine werden vom Gestalt-Bootstrap der Stufe 1 noch nicht unterstützt.",
                    );
                }
                _ => {
                    return self.fehler(
                        self.stelle(z),
                        "gestalt.deklaration",
                        format!("Auf oberster Ebene wird „ansicht“ oder „gestaltung“ erwartet, gefunden wurde „{wort}“."),
                    );
                }
            }
        }
        Ok(doc)
    }

    fn kopf(&mut self, schluessel: &str) -> Ergebnis<(String, usize, Stelle)> {
        let z = self.aktuell().cloned().ok_or_else(|| {
            Diagnose::neu(
                &self.datei,
                Stelle::neu(1, 1),
                "gestalt.dateiende",
                "Unerwartetes Dateiende.",
            )
        })?;
        let stelle = self.stelle(&z);
        if z.tokens.len() != 3
            || !matches!(&z.tokens[0].art, Tokenart::Wort(w) if w == schluessel)
            || !matches!(z.tokens[1].art, Tokenart::Wort(_))
            || !matches!(z.tokens[2].art, Tokenart::Doppelpunkt)
        {
            return self.fehler(
                stelle,
                "gestalt.kopf",
                format!("Erwartet wird „{schluessel} Name:“."),
            );
        }
        let name = match &z.tokens[1].art {
            Tokenart::Wort(w) => w.clone(),
            _ => unreachable!(),
        };
        self.pos += 1;
        Ok((name, z.einzug, stelle))
    }

    fn ansicht(&mut self) -> Ergebnis<Ansicht> {
        let (name, einzug, stelle) = self.kopf("ansicht")?;
        let mut a = Ansicht {
            name,
            eigenschaften: Vec::new(),
            zustaende: Vec::new(),
            ereignisse: Vec::new(),
            kinder: Vec::new(),
            stelle,
        };
        let block = self.block_einzug(einzug)?;
        while let Some(z) = self.aktuell().cloned() {
            if z.einzug < block {
                break;
            }
            if z.einzug > block {
                return self.fehler(self.stelle(&z), "gestalt.einzug", "Unerwarteter Einzug.");
            }
            let wort = z.erstes_wort().unwrap_or("").to_string();
            if wort == "zustand" {
                a.zustaende.push(self.zustand()?);
            } else if wort == "bei" {
                a.ereignisse.push(self.ereignis()?);
            } else if ist_knotenkopf(&wort) {
                a.kinder.push(self.knoten()?);
            } else if ist_eigenschaftenzeile(&z) {
                a.eigenschaften.push(self.eigenschaft()?);
            } else {
                return self.fehler(
                    self.stelle(&z),
                    "gestalt.ansicht_zeile",
                    format!("„{wort}“ ist in einer Ansicht nicht zulässig."),
                );
            }
        }
        Ok(a)
    }

    fn block_einzug(&self, eltern: usize) -> Ergebnis<usize> {
        match self.aktuell() {
            Some(z) if z.einzug > eltern => Ok(z.einzug),
            _ => Ok(eltern + 4),
        }
    }

    fn zustand(&mut self) -> Ergebnis<Zustand> {
        let z = self.aktuell().cloned().unwrap();
        let stelle = self.stelle(&z);
        let mut i = 1;
        let name = match z.tokens.get(i).map(|t| &t.art) {
            Some(Tokenart::Wort(w)) => w.clone(),
            _ => {
                return self.fehler(
                    stelle,
                    "gestalt.zustand",
                    "Es wird ein Zustandsname erwartet.",
                );
            }
        };
        i += 1;
        let mut typ = None;
        if matches!(z.tokens.get(i).map(|t| &t.art), Some(Tokenart::Doppelpunkt)) {
            if !matches!(
                z.tokens.get(i + 1).map(|t| &t.art),
                Some(Tokenart::Doppelpunkt)
            ) {
                return self.fehler(
                    stelle,
                    "gestalt.zustand",
                    "Nach dem Zustandsnamen wird „::“ erwartet.",
                );
            }
            i += 2;
            let (t, neu_i) = parse_typ(&z.tokens, i, &self.datei)?;
            typ = Some(t);
            i = neu_i;
        }
        match z.tokens.get(i).map(|t| &t.art) {
            Some(Tokenart::PfeilLinks) => i += 1,
            _ => {
                return self.fehler(
                    stelle,
                    "gestalt.zustand",
                    "Nach dem Zustand wird „←“ erwartet.",
                );
            }
        }
        let wert = parse_ausdruck(&z.tokens[i..], &self.datei)?;
        self.pos += 1;
        Ok(Zustand {
            name,
            typ,
            wert,
            stelle,
        })
    }

    fn eigenschaft(&mut self) -> Ergebnis<Eigenschaft> {
        let z = self.aktuell().cloned().unwrap();
        let stelle = self.stelle(&z);
        let name = match &z.tokens[0].art {
            Tokenart::Wort(w) => w.clone(),
            _ => unreachable!(),
        };
        let art = match &z.tokens[1].art {
            Tokenart::PfeilLinks => Bindungsart::Einweg,
            Tokenart::PfeilBeides => Bindungsart::Zweiweg,
            _ => {
                return self.fehler(
                    stelle,
                    "gestalt.bindung",
                    "Nach dem Eigenschaftsnamen wird „←“ oder „↔“ erwartet.",
                );
            }
        };
        let wert = parse_ausdruck(&z.tokens[2..], &self.datei)?;
        self.pos += 1;
        Ok(Eigenschaft {
            name,
            art,
            wert,
            stelle,
        })
    }

    fn ereignis(&mut self) -> Ergebnis<Ereignis> {
        let z = self.aktuell().cloned().unwrap();
        let stelle = self.stelle(&z);
        if z.tokens.len() != 3
            || !matches!(&z.tokens[0].art, Tokenart::Wort(w) if w == "bei")
            || !matches!(z.tokens[2].art, Tokenart::Doppelpunkt)
        {
            return self.fehler(stelle, "gestalt.ereignis", "Erwartet wird „bei ereignis:“.");
        }
        let name = match &z.tokens[1].art {
            Tokenart::Wort(w) => w.clone(),
            _ => return self.fehler(stelle, "gestalt.ereignis", "Ereignisname erwartet."),
        };
        if !matches!(
            name.as_str(),
            "start"
                | "drücken"
                | "ändern"
                | "eingabe"
                | "absenden"
                | "fokus"
                | "verlassen"
                | "schließen"
                | "tick"
                | "netzwerkantwort"
                | "tastendruck"
        ) {
            return self.fehler(
                stelle,
                "gestalt.ereignis_unbekannt",
                format!("Das Ereignis „{name}“ ist nicht bekannt."),
            );
        }
        self.pos += 1;
        let aktionen = self.aktionen(z.einzug)?;
        Ok(Ereignis {
            name,
            aktionen,
            stelle,
        })
    }

    fn aktionen(&mut self, eltern: usize) -> Ergebnis<Vec<Aktion>> {
        let block = self.block_einzug(eltern)?;
        let mut out = Vec::new();
        while let Some(z) = self.aktuell().cloned() {
            if z.einzug < block {
                break;
            }
            if z.einzug > block {
                return self.fehler(self.stelle(&z), "gestalt.einzug", "Unerwarteter Einzug.");
            }
            out.push(self.aktion()?);
        }
        Ok(out)
    }

    fn aktion(&mut self) -> Ergebnis<Aktion> {
        let z = self.aktuell().cloned().unwrap();
        let stelle = self.stelle(&z);
        let wort = z.erstes_wort().unwrap_or("").to_string();
        match wort.as_str() {
            "setze" => {
                if z.tokens.len() < 4
                    || !matches!(z.tokens[1].art, Tokenart::Wort(_))
                    || !matches!(z.tokens[2].art, Tokenart::PfeilLinks)
                {
                    return self.fehler(
                        stelle,
                        "gestalt.setze",
                        "Erwartet wird „setze name ← ausdruck“.",
                    );
                }
                let name = match &z.tokens[1].art {
                    Tokenart::Wort(w) => w.clone(),
                    _ => unreachable!(),
                };
                let wert = parse_ausdruck(&z.tokens[3..], &self.datei)?;
                self.pos += 1;
                Ok(Aktion::Setze { name, wert, stelle })
            }
            "anfordern" => self.anfordern(),
            "fensterschließen" | "fensterschliessen" => {
                self.pos += 1;
                Ok(Aktion::FensterSchliessen { stelle })
            }
            "wechseln" => {
                let seite = match z.tokens.get(1).map(|t| &t.art) {
                    Some(Tokenart::Wort(w)) => w.clone(),
                    _ => return self.fehler(stelle, "gestalt.wechseln", "Seitenname erwartet."),
                };
                let mut parameter = Vec::new();
                let mut i = 2;
                while i < z.tokens.len() {
                    match &z.tokens[i].art {
                        Tokenart::Wort(w) if w == "mit" => {
                            i += 1;
                            let name = match z.tokens.get(i).map(|t| &t.art) {
                                Some(Tokenart::Wort(n)) => n.clone(),
                                _ => {
                                    return self.fehler(
                                        stelle,
                                        "gestalt.wechseln",
                                        "Parametername erwartet.",
                                    );
                                }
                            };
                            i += 1;
                            if !matches!(
                                z.tokens.get(i).map(|t| &t.art),
                                Some(Tokenart::PfeilLinks)
                            ) {
                                return self.fehler(stelle, "gestalt.wechseln", "„←“ erwartet.");
                            }
                            i += 1;
                            let a = parse_ausdruck(&z.tokens[i..], &self.datei)?;
                            parameter.push((name, a));
                            break;
                        }
                        _ => {
                            return self.fehler(stelle, "gestalt.wechseln", "Unerwarteter Zusatz.");
                        }
                    }
                }
                self.pos += 1;
                Ok(Aktion::Wechseln {
                    seite,
                    parameter,
                    stelle,
                })
            }
            "ergebnis" => {
                let wert = parse_ausdruck(&z.tokens[1..], &self.datei)?;
                self.pos += 1;
                Ok(Aktion::Ergebnis { wert, stelle })
            }
            _ => self.fehler(
                stelle,
                "gestalt.aktion_unbekannt",
                format!("Die Aktion „{wort}“ ist nicht bekannt."),
            ),
        }
    }

    fn anfordern(&mut self) -> Ergebnis<Aktion> {
        let z = self.aktuell().cloned().unwrap();
        let stelle = self.stelle(&z);
        if z.tokens.len() < 4
            || !matches!(&z.tokens[1].art, Tokenart::Wort(_))
            || !matches!(z.tokens[2].art, Tokenart::Punkt)
            || !matches!(&z.tokens[3].art, Tokenart::Wort(_))
        {
            return self.fehler(
                stelle,
                "gestalt.anfordern",
                "Erwartet wird „anfordern Dienst.Zugang“.",
            );
        }
        let dienst = match &z.tokens[1].art {
            Tokenart::Wort(w) => w.clone(),
            _ => unreachable!(),
        };
        let zugang = match &z.tokens[3].art {
            Tokenart::Wort(w) => w.clone(),
            _ => unreachable!(),
        };
        if z.tokens.len() != 4 {
            return self.fehler(
                stelle,
                "gestalt.anfordern",
                "Nach dem Zugang wird ein eingerückter Block erwartet.",
            );
        }
        let eltern = z.einzug;
        self.pos += 1;
        let block = self.block_einzug(eltern)?;
        let mut parameter = Vec::new();
        let mut empfangen = None;
        let mut fehler = None;
        let mut danach = Vec::new();
        while let Some(k) = self.aktuell().cloned() {
            if k.einzug < block {
                break;
            }
            if k.einzug > block {
                return self.fehler(self.stelle(&k), "gestalt.einzug", "Unerwarteter Einzug.");
            }
            let w = k.erstes_wort().unwrap_or("").to_string();
            if w == "mit" {
                if k.tokens.len() < 4
                    || !matches!(k.tokens[1].art, Tokenart::Wort(_))
                    || !matches!(k.tokens[2].art, Tokenart::PfeilLinks)
                {
                    return self.fehler(
                        self.stelle(&k),
                        "gestalt.anfordern",
                        "Erwartet wird „mit name ← ausdruck“.",
                    );
                }
                let name = match &k.tokens[1].art {
                    Tokenart::Wort(w) => w.clone(),
                    _ => unreachable!(),
                };
                let a = parse_ausdruck(&k.tokens[3..], &self.datei)?;
                parameter.push((name, a));
                self.pos += 1;
            } else if w == "empfangen" {
                if k.tokens.len() != 3
                    || !matches!(k.tokens[1].art, Tokenart::PfeilRechts)
                    || !matches!(k.tokens[2].art, Tokenart::Wort(_))
                {
                    return self.fehler(
                        self.stelle(&k),
                        "gestalt.anfordern",
                        "Erwartet wird „empfangen → name“.",
                    );
                }
                empfangen = match &k.tokens[2].art {
                    Tokenart::Wort(w) => Some(w.clone()),
                    _ => None,
                };
                self.pos += 1;
            } else if w == "bei" {
                if k.tokens.len() != 4
                    || !matches!(&k.tokens[1].art, Tokenart::Wort(w) if w == "fehler")
                    || !matches!(k.tokens[2].art, Tokenart::PfeilRechts)
                    || !matches!(k.tokens[3].art, Tokenart::Wort(_))
                {
                    return self.fehler(
                        self.stelle(&k),
                        "gestalt.anfordern",
                        "Erwartet wird „bei fehler → name“.",
                    );
                }
                fehler = match &k.tokens[3].art {
                    Tokenart::Wort(w) => Some(w.clone()),
                    _ => None,
                };
                self.pos += 1;
            } else if w == "danach" {
                if k.tokens.len() != 2 || !matches!(k.tokens[1].art, Tokenart::Doppelpunkt) {
                    return self.fehler(
                        self.stelle(&k),
                        "gestalt.anfordern",
                        "Erwartet wird „danach:“.",
                    );
                }
                let einzug = k.einzug;
                self.pos += 1;
                danach = self.aktionen(einzug)?;
            } else {
                return self.fehler(
                    self.stelle(&k),
                    "gestalt.anfordern_zeile",
                    "Im Anforderungsblock wird „mit“, „empfangen“, „bei fehler“ oder „danach“ erwartet.",
                );
            }
        }
        Ok(Aktion::Anfordern {
            dienst,
            zugang,
            parameter,
            empfangen,
            fehler,
            danach,
            stelle,
        })
    }

    fn knoten(&mut self) -> Ergebnis<Knoten> {
        let z = self.aktuell().cloned().unwrap();
        let stelle = self.stelle(&z);
        let wort = z.erstes_wort().unwrap_or("").to_string();
        if wort == "wenn" {
            return self.wenn_knoten();
        }
        if wort == "wiederhole" {
            return self.wiederhole_knoten();
        }
        let art = if let Some(b) = match wort.as_str() {
            "senkrecht" => Some(Behaelterart::Senkrecht),
            "waagerecht" => Some(Behaelterart::Waagerecht),
            "raster" => Some(Behaelterart::Raster),
            "ueberlagerung" | "überlagerung" => Some(Behaelterart::Ueberlagerung),
            _ => None,
        } {
            Knotenart::Behaelter(b)
        } else if let Some(s) = Steuertyp::aus_wort(&wort) {
            Knotenart::Steuer(s)
        } else {
            return self.fehler(
                stelle,
                "gestalt.knoten",
                format!("„{wort}“ ist kein Steuerelement."),
            );
        };
        if !matches!(z.tokens.last().map(|t| &t.art), Some(Tokenart::Doppelpunkt)) {
            return self.fehler(
                stelle,
                "gestalt.knoten",
                "Nach dem Steuerelement wird „:“ erwartet.",
            );
        }
        let name = match z.tokens.len() {
            2 => None,
            3 => match &z.tokens[1].art {
                Tokenart::Wort(w) => Some(w.clone()),
                _ => return self.fehler(stelle, "gestalt.knoten", "Steuerelementname erwartet."),
            },
            _ => {
                return self.fehler(
                    stelle,
                    "gestalt.knoten",
                    "Zwischen Steuerelement und „:“ ist höchstens ein Name zulässig.",
                );
            }
        };
        self.pos += 1;
        let (eigenschaften, ereignisse, kinder) = self.knoten_rumpf(z.einzug)?;
        Ok(Knoten {
            art,
            name,
            eigenschaften,
            ereignisse,
            kinder,
            sonst: Vec::new(),
            stelle,
        })
    }

    fn wenn_knoten(&mut self) -> Ergebnis<Knoten> {
        let z = self.aktuell().cloned().unwrap();
        let stelle = self.stelle(&z);
        if !matches!(z.tokens.last().map(|t| &t.art), Some(Tokenart::Doppelpunkt)) {
            return self.fehler(
                stelle,
                "gestalt.wenn",
                "Nach der Bedingung wird „:“ erwartet.",
            );
        }
        let bedingung = parse_ausdruck(&z.tokens[1..z.tokens.len() - 1], &self.datei)?;
        let einzug = z.einzug;
        self.pos += 1;
        let (eigenschaften, ereignisse, kinder) = self.knoten_rumpf(einzug)?;
        let mut sonst = Vec::new();
        if let Some(k) = self.aktuell().cloned() {
            if k.einzug == einzug && k.erstes_wort() == Some("sonst") {
                if k.tokens.len() != 2 || !matches!(k.tokens[1].art, Tokenart::Doppelpunkt) {
                    return self.fehler(
                        self.stelle(&k),
                        "gestalt.sonst",
                        "Erwartet wird „sonst:“.",
                    );
                }
                self.pos += 1;
                let (_, _, s) = self.knoten_rumpf(einzug)?;
                sonst = s;
            }
        }
        Ok(Knoten {
            art: Knotenart::Wenn { bedingung },
            name: None,
            eigenschaften,
            ereignisse,
            kinder,
            sonst,
            stelle,
        })
    }

    fn wiederhole_knoten(&mut self) -> Ergebnis<Knoten> {
        let z = self.aktuell().cloned().unwrap();
        let stelle = self.stelle(&z);
        if !matches!(z.tokens.last().map(|t| &t.art), Some(Tokenart::Doppelpunkt)) {
            return self.fehler(
                stelle,
                "gestalt.wiederhole",
                "Nach der Wiederholung wird „:“ erwartet.",
            );
        }
        if z.tokens.len() < 5 || !matches!(z.tokens[2].art, Tokenart::Wort(_)) {
            return self.fehler(
                stelle,
                "gestalt.wiederhole",
                "Erwartet wird „wiederhole name in ausdruck:“.",
            );
        }
        if !matches!(&z.tokens[2].art, Tokenart::Wort(w) if w == "in") {
            return self.fehler(stelle, "gestalt.wiederhole", "„in“ erwartet.");
        }
        let name = match &z.tokens[1].art {
            Tokenart::Wort(w) => w.clone(),
            _ => unreachable!(),
        };
        let quelle = parse_ausdruck(&z.tokens[3..z.tokens.len() - 1], &self.datei)?;
        let einzug = z.einzug;
        self.pos += 1;
        let (eigenschaften, ereignisse, kinder) = self.knoten_rumpf(einzug)?;
        Ok(Knoten {
            art: Knotenart::Wiederhole { name, quelle },
            name: None,
            eigenschaften,
            ereignisse,
            kinder,
            sonst: Vec::new(),
            stelle,
        })
    }

    fn knoten_rumpf(
        &mut self,
        eltern: usize,
    ) -> Ergebnis<(Vec<Eigenschaft>, Vec<Ereignis>, Vec<Knoten>)> {
        let block = self.block_einzug(eltern)?;
        let mut eigenschaften = Vec::new();
        let mut ereignisse = Vec::new();
        let mut kinder = Vec::new();
        while let Some(z) = self.aktuell().cloned() {
            if z.einzug < block {
                break;
            }
            if z.einzug > block {
                return self.fehler(self.stelle(&z), "gestalt.einzug", "Unerwarteter Einzug.");
            }
            let wort = z.erstes_wort().unwrap_or("").to_string();
            if wort == "bei" {
                ereignisse.push(self.ereignis()?);
            } else if wort == "sonst" {
                break;
            } else if ist_knotenkopf(&wort) {
                kinder.push(self.knoten()?);
            } else if ist_eigenschaftenzeile(&z) {
                eigenschaften.push(self.eigenschaft()?);
            } else {
                return self.fehler(
                    self.stelle(&z),
                    "gestalt.knoten_zeile",
                    format!("„{wort}“ ist in diesem Steuerelement nicht zulässig."),
                );
            }
        }
        Ok((eigenschaften, ereignisse, kinder))
    }

    fn gestaltung(&mut self) -> Ergebnis<Gestaltung> {
        let (name, einzug, stelle) = self.kopf("gestaltung")?;
        let block = self.block_einzug(einzug)?;
        let mut regeln = Vec::new();
        while let Some(z) = self.aktuell().cloned() {
            if z.einzug < block {
                break;
            }
            if z.einzug > block {
                return self.fehler(self.stelle(&z), "gestalt.einzug", "Unerwarteter Einzug.");
            }
            let stelle = self.stelle(&z);
            let regelname = match z.erstes_wort() {
                Some("bei") => match z.tokens.get(1).map(|t| &t.art) {
                    Some(Tokenart::Wort(w)) => format!("bei {w}"),
                    _ => {
                        return self.fehler(
                            stelle,
                            "gestalt.stil",
                            "Stilzustand nach „bei“ erwartet.",
                        );
                    }
                },
                Some(w) => w.to_string(),
                None => return self.fehler(stelle, "gestalt.stil", "Stilregel erwartet."),
            };
            let erwartete_tokens = if regelname.starts_with("bei ") { 3 } else { 2 };
            if z.tokens.len() != erwartete_tokens
                || !matches!(z.tokens.last().map(|t| &t.art), Some(Tokenart::Doppelpunkt))
            {
                return self.fehler(
                    stelle,
                    "gestalt.stil",
                    "Nach der Stilregel wird „:“ erwartet.",
                );
            }
            self.pos += 1;
            let regelblock = self.block_einzug(z.einzug)?;
            let mut eigenschaften = Vec::new();
            while let Some(k) = self.aktuell().cloned() {
                if k.einzug < regelblock {
                    break;
                }
                if k.einzug > regelblock {
                    return self.fehler(self.stelle(&k), "gestalt.einzug", "Unerwarteter Einzug.");
                }
                if !ist_eigenschaftenzeile(&k) {
                    return self.fehler(
                        self.stelle(&k),
                        "gestalt.stil",
                        "In einer Stilregel werden Eigenschaften erwartet.",
                    );
                }
                eigenschaften.push(self.eigenschaft()?);
            }
            regeln.push(Stilregel {
                name: regelname,
                eigenschaften,
                stelle,
            });
        }
        Ok(Gestaltung {
            name,
            regeln,
            stelle,
        })
    }
}

fn ist_knotenkopf(wort: &str) -> bool {
    matches!(
        wort,
        "senkrecht"
            | "waagerecht"
            | "raster"
            | "ueberlagerung"
            | "überlagerung"
            | "wenn"
            | "wiederhole"
    ) || Steuertyp::aus_wort(wort).is_some()
}

fn ist_eigenschaftenzeile(z: &Zeile) -> bool {
    matches!(z.tokens.first().map(|t| &t.art), Some(Tokenart::Wort(_)))
        && matches!(
            z.tokens.get(1).map(|t| &t.art),
            Some(Tokenart::PfeilLinks) | Some(Tokenart::PfeilBeides)
        )
}

fn parse_typ(tokens: &[Token], pos: usize, datei: &str) -> Ergebnis<(Typ, usize)> {
    let stelle = tokens.get(pos).map(|t| t.stelle).unwrap_or_default();
    let name = match tokens.get(pos).map(|t| &t.art) {
        Some(Tokenart::Wort(w)) => w.clone(),
        _ => return fehler(datei, stelle, "gestalt.typ", "Typname erwartet."),
    };
    let mut i = pos + 1;
    let typ = match name.as_str() {
        "Schrift" => Typ::Schrift,
        "Ganzzahl" => Typ::Ganzzahl,
        "Dezimalzahl" => Typ::Dezimalzahl,
        "Wahrheitswert" => Typ::Wahrheitswert,
        "Nichts" => Typ::Nichts,
        "Farbe" => Typ::Farbe,
        "Paar" => Typ::Paar,
        "Folge" => {
            if !matches!(tokens.get(i).map(|t| &t.art), Some(Tokenart::LinkeEck)) {
                return fehler(
                    datei,
                    stelle,
                    "gestalt.typ",
                    "Nach „Folge“ wird „[“ erwartet.",
                );
            }
            i += 1;
            let (innen, neu) = parse_typ(tokens, i, datei)?;
            i = neu;
            if !matches!(tokens.get(i).map(|t| &t.art), Some(Tokenart::RechteEck)) {
                return fehler(datei, stelle, "gestalt.typ", "„]“ erwartet.");
            }
            i += 1;
            Typ::Folge(Box::new(innen))
        }
        other => Typ::Struktur(other.to_string()),
    };
    Ok((typ, i))
}

fn parse_ausdruck(tokens: &[Token], datei: &str) -> Ergebnis<Ausdruck> {
    if tokens.is_empty() {
        return fehler(
            datei,
            Stelle::default(),
            "gestalt.ausdruck",
            "Ausdruck erwartet.",
        );
    }
    let mut p = Ausdruckssatz {
        tokens,
        pos: 0,
        datei,
    };
    let a = p.oder()?;
    if p.pos != tokens.len() {
        return fehler(
            datei,
            p.tokens[p.pos].stelle,
            "gestalt.ausdruck_ende",
            "Nach dem Ausdruck wurden unerwartete Zeichen gefunden.",
        );
    }
    Ok(a)
}

struct Ausdruckssatz<'a> {
    tokens: &'a [Token],
    pos: usize,
    datei: &'a str,
}

impl<'a> Ausdruckssatz<'a> {
    fn aktuell(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn stelle(&self) -> Stelle {
        self.aktuell().map(|t| t.stelle).unwrap_or_default()
    }

    fn weiter(&mut self) -> Option<Token> {
        let t = self.aktuell().cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn fehler<T>(&self, code: &str, text: impl Into<String>) -> Ergebnis<T> {
        fehler(self.datei, self.stelle(), code, text)
    }

    fn oder(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.und()?;
        while matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::Wort(w)) if w == "oder") {
            let stelle = self.weiter().unwrap().stelle;
            let rechts = self.und()?;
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

    fn und(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.gleichheit()?;
        while matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::Wort(w)) if w == "und") {
            let stelle = self.weiter().unwrap().stelle;
            let rechts = self.gleichheit()?;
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

    fn gleichheit(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.vergleich()?;
        loop {
            let art = match self.aktuell().map(|t| &t.art) {
                Some(Tokenart::Gleich) => Rechenart::Gleich,
                Some(Tokenart::Ungleich) => Rechenart::Ungleich,
                _ => break,
            };
            let stelle = self.weiter().unwrap().stelle;
            let rechts = self.vergleich()?;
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

    fn vergleich(&mut self) -> Ergebnis<Ausdruck> {
        let mut links = self.summe()?;
        loop {
            let art = match self.aktuell().map(|t| &t.art) {
                Some(Tokenart::Kleiner) => Rechenart::Kleiner,
                Some(Tokenart::KleinerGleich) => Rechenart::KleinerGleich,
                Some(Tokenart::Groesser) => Rechenart::Groesser,
                Some(Tokenart::GroesserGleich) => Rechenart::GroesserGleich,
                _ => break,
            };
            let stelle = self.weiter().unwrap().stelle;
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
            let art = match self.aktuell().map(|t| &t.art) {
                Some(Tokenart::Plus) => Rechenart::Plus,
                Some(Tokenart::Minus) => Rechenart::Minus,
                _ => break,
            };
            let stelle = self.weiter().unwrap().stelle;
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
        let mut links = self.paar()?;
        loop {
            let art = match self.aktuell().map(|t| &t.art) {
                Some(Tokenart::Stern) => Rechenart::Mal,
                Some(Tokenart::Schraegstrich) => Rechenart::Geteilt,
                Some(Tokenart::Prozent) => Rechenart::Rest,
                _ => break,
            };
            let stelle = self.weiter().unwrap().stelle;
            let rechts = self.paar()?;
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

    fn paar(&mut self) -> Ergebnis<Ausdruck> {
        let links = self.einheit()?;
        if matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::Kreuz)) {
            let stelle = self.weiter().unwrap().stelle;
            let rechts = self.einheit()?;
            return Ok(Ausdruck::neu(
                Ausdruckart::Paar(Box::new(links), Box::new(rechts)),
                stelle,
            ));
        }
        Ok(links)
    }

    fn einheit(&mut self) -> Ergebnis<Ausdruck> {
        if matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::Minus)) {
            let stelle = self.weiter().unwrap().stelle;
            let innen = self.einheit()?;
            return Ok(Ausdruck::neu(
                Ausdruckart::Negation(Box::new(innen)),
                stelle,
            ));
        }
        if matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::Wort(w)) if w == "nicht") {
            let stelle = self.weiter().unwrap().stelle;
            let innen = self.einheit()?;
            return Ok(Ausdruck::neu(Ausdruckart::Nicht(Box::new(innen)), stelle));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Ergebnis<Ausdruck> {
        let mut a = self.primitiv()?;
        loop {
            match self.aktuell().map(|t| &t.art) {
                Some(Tokenart::Punkt) => {
                    let stelle = self.weiter().unwrap().stelle;
                    let name = match self.weiter().map(|t| t.art) {
                        Some(Tokenart::Wort(w)) => w,
                        _ => return self.fehler("gestalt.feld", "Feldname erwartet."),
                    };
                    a = Ausdruck::neu(
                        Ausdruckart::Feld {
                            basis: Box::new(a),
                            name,
                        },
                        stelle,
                    );
                }
                Some(Tokenart::LinkeEck) => {
                    let stelle = self.weiter().unwrap().stelle;
                    let index = self.oder()?;
                    if !matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::RechteEck)) {
                        return self.fehler("gestalt.index", "„]“ erwartet.");
                    }
                    self.weiter();
                    a = Ausdruck::neu(
                        Ausdruckart::Index {
                            basis: Box::new(a),
                            index: Box::new(index),
                        },
                        stelle,
                    );
                }
                _ => break,
            }
        }
        Ok(a)
    }

    fn primitiv(&mut self) -> Ergebnis<Ausdruck> {
        let Some(t) = self.weiter() else {
            return self.fehler("gestalt.ausdruck", "Ausdruck erwartet.");
        };
        let stelle = t.stelle;
        match t.art {
            Tokenart::Schrift(s) => Ok(Ausdruck::neu(Ausdruckart::Schrift(s), stelle)),
            Tokenart::Zahl(w, text) => Ok(Ausdruck::neu(Ausdruckart::Zahl(w, text), stelle)),
            Tokenart::Wort(w) => match w.as_str() {
                "wahr" => Ok(Ausdruck::neu(Ausdruckart::Wahrheit(true), stelle)),
                "falsch" => Ok(Ausdruck::neu(Ausdruckart::Wahrheit(false), stelle)),
                "nichts" => Ok(Ausdruck::neu(Ausdruckart::Nichts, stelle)),
                "farbe" => {
                    if !matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::LinkeKlammer)) {
                        return self.fehler("gestalt.farbe", "Nach „farbe“ wird „(“ erwartet.");
                    }
                    self.weiter();
                    let mut werte = Vec::new();
                    loop {
                        werte.push(self.oder()?);
                        match self.aktuell().map(|t| &t.art) {
                            Some(Tokenart::Semikolon) | Some(Tokenart::Komma) => {
                                self.weiter();
                                continue;
                            }
                            Some(Tokenart::RechteKlammer) => {
                                self.weiter();
                                break;
                            }
                            _ => return self.fehler("gestalt.farbe", "„)“ erwartet."),
                        }
                    }
                    if !(3..=4).contains(&werte.len()) {
                        return self
                            .fehler("gestalt.farbe", "farbe erwartet drei oder vier Kanäle.");
                    }
                    Ok(Ausdruck::neu(Ausdruckart::Farbe(werte), stelle))
                }
                _ => {
                    if matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::LinkeKlammer)) {
                        self.weiter();
                        let mut argumente = Vec::new();
                        if !matches!(
                            self.aktuell().map(|t| &t.art),
                            Some(Tokenart::RechteKlammer)
                        ) {
                            loop {
                                argumente.push(self.oder()?);
                                match self.aktuell().map(|t| &t.art) {
                                    Some(Tokenart::Semikolon) | Some(Tokenart::Komma) => {
                                        self.weiter();
                                        continue;
                                    }
                                    Some(Tokenart::RechteKlammer) => {
                                        self.weiter();
                                        break;
                                    }
                                    _ => return self.fehler("gestalt.aufruf", "„)“ erwartet."),
                                }
                            }
                        } else {
                            self.weiter();
                        }
                        Ok(Ausdruck::neu(
                            Ausdruckart::Aufruf { name: w, argumente },
                            stelle,
                        ))
                    } else {
                        Ok(Ausdruck::neu(Ausdruckart::Name(w), stelle))
                    }
                }
            },
            Tokenart::LinkeEck => {
                let mut werte = Vec::new();
                if matches!(self.aktuell().map(|t| &t.art), Some(Tokenart::RechteEck)) {
                    self.weiter();
                } else {
                    loop {
                        werte.push(self.oder()?);
                        match self.aktuell().map(|t| &t.art) {
                            Some(Tokenart::Semikolon) | Some(Tokenart::Komma) => {
                                self.weiter();
                                continue;
                            }
                            Some(Tokenart::RechteEck) => {
                                self.weiter();
                                break;
                            }
                            _ => return self.fehler("gestalt.liste", "„]“ erwartet."),
                        }
                    }
                }
                Ok(Ausdruck::neu(Ausdruckart::Liste(werte), stelle))
            }
            Tokenart::LinkeKlammer => {
                let a = self.oder()?;
                if !matches!(
                    self.aktuell().map(|t| &t.art),
                    Some(Tokenart::RechteKlammer)
                ) {
                    return self.fehler("gestalt.klammer", "„)“ erwartet.");
                }
                self.weiter();
                Ok(a)
            }
            _ => self.fehler("gestalt.ausdruck", "Ungültiger Ausdrucksbeginn."),
        }
    }
}

pub fn analysiere(quelle: &str, datei: &str) -> Ergebnis<Dokument> {
    let zeilen = wort::analysiere(quelle, datei)?;
    let mut s = Satzbau::neu(zeilen, datei);
    s.dokument()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parst_kleine_ansicht() {
        let q = "ansicht A:\n    titel ← „Hallo“\n    größe ← 800 × 600\n    zustand name :: Schrift ← „Welt“\n    senkrecht:\n        schrift:\n            inhalt ← „Grüße“\n        taste Los:\n            inhalt ← „Los“\n            bei drücken:\n                setze name ← „gedrückt“\n";
        let d = analysiere(q, "t.gest").unwrap();
        assert_eq!(d.ansichten[0].kinder.len(), 1);
        assert_eq!(d.ansichten[0].zustaende.len(), 1);
    }

    #[test]
    fn parst_anfordern() {
        let q = "ansicht A:\n    zustand waren :: Folge[Ware] ← []\n    bei start:\n        anfordern Lager.Warenliste\n            mit suchwort ← „x“\n            empfangen → waren\n            bei fehler → fehler\n";
        let d = analysiere(q, "t.gest").unwrap();
        match &d.ansichten[0].ereignisse[0].aktionen[0] {
            Aktion::Anfordern {
                parameter,
                empfangen,
                ..
            } => {
                assert_eq!(parameter.len(), 1);
                assert_eq!(empfangen.as_deref(), Some("waren"));
            }
            _ => panic!("Anfordern erwartet"),
        }
    }

    #[test]
    fn lehnt_falschen_einzug_ab() {
        let q = "ansicht A:\n    senkrecht:\n        schrift:\n      taste X:\n";
        assert!(analysiere(q, "t.gest").is_err());
    }
}
