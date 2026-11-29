use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use crate::satz::*;
use crate::stelle::{Diagnose, Ergebnis, Stelle, fehler};
use crate::vertrag::Vertragsregister;

#[derive(Default)]
struct Namensraum {
    ebenen: Vec<HashMap<String, Typ>>,
}

impl Namensraum {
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

    fn definiere(&mut self, name: &str, typ: Typ) -> bool {
        let ebene = self.ebenen.last_mut().unwrap();
        if ebene.contains_key(name) {
            false
        } else {
            ebene.insert(name.to_string(), typ);
            true
        }
    }

    fn setze(&mut self, name: &str, typ: Typ) {
        for ebene in self.ebenen.iter_mut().rev() {
            if ebene.contains_key(name) {
                ebene.insert(name.to_string(), typ);
                return;
            }
        }
    }

    fn suche(&self, name: &str) -> Option<&Typ> {
        self.ebenen.iter().rev().find_map(|e| e.get(name))
    }
}

pub struct Pruefung<'a> {
    doc: &'a Dokument,
    vertraege: &'a Vertragsregister,
    datei: String,
    namen: RefCell<HashSet<String>>,
}

impl<'a> Pruefung<'a> {
    pub fn neu(doc: &'a Dokument, vertraege: &'a Vertragsregister, datei: &str) -> Self {
        Self {
            doc,
            vertraege,
            datei: datei.to_string(),
            namen: RefCell::new(HashSet::new()),
        }
    }

    fn fehler<T>(&self, stelle: Stelle, code: &str, text: impl Into<String>) -> Ergebnis<T> {
        fehler(&self.datei, stelle, code, text)
    }

    pub fn pruefen(&self) -> Ergebnis<()> {
        let mut seitennamen = HashSet::new();
        for a in &self.doc.ansichten {
            if !seitennamen.insert(a.name.clone()) {
                return self.fehler(
                    a.stelle,
                    "gestalt.seite_doppelt",
                    format!("Die Seite „{}“ ist doppelt deklariert.", a.name),
                );
            }
        }
        if self.doc.ansichten.is_empty() {
            return self.fehler(
                Stelle::neu(1, 1),
                "gestalt.ansicht_fehlt",
                "Die Datei enthält keine Ansicht.",
            );
        }
        for a in &self.doc.ansichten {
            self.pruefe_ansicht(a)?;
        }
        for g in &self.doc.gestaltungen {
            self.pruefe_gestaltung(g)?;
        }
        Ok(())
    }

    fn pruefe_ansicht(&self, a: &Ansicht) -> Ergebnis<()> {
        self.namen.borrow_mut().clear();
        let mut ns = Namensraum::neu();
        for z in &a.zustaende {
            if !self.namen.borrow_mut().insert(z.name.clone()) {
                return self.fehler(
                    z.stelle,
                    "gestalt.name_doppelt",
                    format!("Der Zustand „{}“ ist doppelt deklariert.", z.name),
                );
            }
            let t = self.typ_ausdruck(&z.wert, &ns)?;
            let typ = z.typ.clone().unwrap_or(t.clone());
            if let Some(decl) = &z.typ {
                if *decl != t && !leerer_folgentyp(&t, decl) {
                    return self.fehler(
                        z.stelle,
                        "gestalt.zustandstyp",
                        format!(
                            "Der Zustand „{}“ wurde als {} deklariert, der Anfangswert hat den Typ {}.",
                            z.name,
                            decl.anzeige(),
                            t.anzeige()
                        ),
                    );
                }
            }
            ns.definiere(&z.name, typ);
        }
        for e in &a.eigenschaften {
            self.pruefe_eigenschaft(e, &ns, None)?;
        }
        for ev in &a.ereignisse {
            self.pruefe_ereignis(ev, &mut ns, None)?;
        }
        for k in &a.kinder {
            self.pruefe_knoten(k, &mut ns, None)?;
        }
        Ok(())
    }

    fn pruefe_gestaltung(&self, g: &Gestaltung) -> Ergebnis<()> {
        let ns = Namensraum::neu();
        let erlaubt = [
            "hintergrund",
            "vordergrund",
            "rahmen",
            "rundung",
            "schatten",
            "schriftart",
            "schriftgröße",
            "gewicht",
            "innenraum",
            "außenraum",
            "abstand",
            "ausrichtung",
            "deckkraft",
            "übergang",
            "thema",
        ];
        for regel in &g.regeln {
            if !matches!(
                regel.name.as_str(),
                "normal"
                    | "bei zeigerkontakt"
                    | "bei gesperrt"
                    | "bei fokus"
                    | "bei gedrückt"
                    | "bei ausgewählt"
                    | "bei fehler"
                    | "bei warnung"
                    | "bei erfolg"
            ) {
                return self.fehler(
                    regel.stelle,
                    "gestalt.stilzustand",
                    format!("Der Stilzustand „{}“ ist nicht bekannt.", regel.name),
                );
            }
            for e in &regel.eigenschaften {
                if !erlaubt.contains(&e.name.as_str()) {
                    return self.fehler(
                        e.stelle,
                        "gestalt.stileigenschaft",
                        format!("„{}“ ist keine Stileigenschaft.", e.name),
                    );
                }
                self.pruefe_eigenschaft(e, &ns, None)?;
            }
        }
        Ok(())
    }

    fn pruefe_knoten(
        &self,
        k: &Knoten,
        ns: &mut Namensraum,
        eltern: Option<Steuertyp>,
    ) -> Ergebnis<()> {
        if let Some(name) = &k.name {
            if !self.namen.borrow_mut().insert(format!("knoten:{name}")) {
                return self.fehler(
                    k.stelle,
                    "gestalt.name_doppelt",
                    format!("Der Steuerelementname „{name}“ ist doppelt vergeben."),
                );
            }
        }
        let steuertyp = match &k.art {
            Knotenart::Steuer(s) => Some(*s),
            _ => None,
        };
        for e in &k.eigenschaften {
            self.pruefe_eigenschaft(e, ns, steuertyp)?;
        }
        for ev in &k.ereignisse {
            self.pruefe_ereignis(ev, ns, steuertyp)?;
        }
        match &k.art {
            Knotenart::Wenn { bedingung } => {
                let t = self.typ_ausdruck(bedingung, ns)?;
                if t != Typ::Wahrheitswert {
                    return self.fehler(
                        bedingung.stelle,
                        "gestalt.wenn_typ",
                        "Eine Wenn-Bedingung muss Wahrheitswert sein.",
                    );
                }
            }
            Knotenart::Wiederhole { name, quelle } => {
                let t = self.typ_ausdruck(quelle, ns)?;
                let element = match t {
                    Typ::Folge(inner) => *inner,
                    other => {
                        return self.fehler(
                            quelle.stelle,
                            "gestalt.wiederhole_typ",
                            format!("Wiederhole erwartet eine Folge, nicht {}.", other.anzeige()),
                        );
                    }
                };
                ns.oeffne();
                ns.definiere(name, element);
                for kind in &k.kinder {
                    self.pruefe_knoten(kind, ns, steuertyp)?;
                }
                ns.schliesse();
            }
            _ => {
                for kind in &k.kinder {
                    self.pruefe_knoten(kind, ns, steuertyp)?;
                }
                for kind in &k.sonst {
                    self.pruefe_knoten(kind, ns, steuertyp)?;
                }
            }
        }
        let _ = eltern;
        Ok(())
    }

    fn pruefe_eigenschaft(
        &self,
        e: &Eigenschaft,
        ns: &Namensraum,
        steuertyp: Option<Steuertyp>,
    ) -> Ergebnis<()> {
        let erlaubt: &[&str] = match steuertyp {
            Some(Steuertyp::Schrift) => &[
                "inhalt",
                "schriftgröße",
                "gewicht",
                "ausrichtung",
                "vordergrund",
                "sichtbar",
                "breite",
                "höhe",
                "stil",
                "abstand",
                "innenraum",
                "außenraum",
            ],
            Some(Steuertyp::Taste) => &[
                "inhalt",
                "aktiv",
                "sichtbar",
                "breite",
                "höhe",
                "stil",
                "hintergrund",
                "vordergrund",
                "rundung",
                "schriftgröße",
                "abstand",
                "innenraum",
                "außenraum",
            ],
            Some(Steuertyp::Eingabe)
            | Some(Steuertyp::Kennwort)
            | Some(Steuertyp::Suche)
            | Some(Steuertyp::Zahl)
            | Some(Steuertyp::Mehrzeilig) => &[
                "wert",
                "platzhalter",
                "aktiv",
                "sichtbar",
                "breite",
                "höhe",
                "stil",
                "art",
                "hintergrund",
                "vordergrund",
                "rundung",
                "schriftgröße",
                "mehrzeilig",
            ],
            Some(Steuertyp::Auswahl) => &[
                "wert",
                "optionen",
                "aktiv",
                "sichtbar",
                "breite",
                "höhe",
                "stil",
                "hintergrund",
                "vordergrund",
                "rundung",
                "schriftgröße",
            ],
            Some(Steuertyp::Tabelle) => &[
                "spalten",
                "felder",
                "breiten",
                "zeilen",
                "höhe",
                "breite",
                "stil",
                "hintergrund",
                "vordergrund",
                "zeilenhöhe",
                "aktiv",
                "sichtbar",
            ],
            Some(Steuertyp::Diagramm) => &[
                "art",
                "daten",
                "kategorie",
                "wertfeld",
                "titel",
                "höhe",
                "breite",
                "stil",
                "hintergrund",
                "vordergrund",
                "legende",
                "sichtbar",
            ],
            Some(Steuertyp::Karte) => &[
                "titel",
                "breite",
                "höhe",
                "innenraum",
                "außenraum",
                "hintergrund",
                "rundung",
                "schatten",
                "stil",
                "sichtbar",
                "abstand",
                "ausrichtung",
                "gewicht",
            ],
            Some(Steuertyp::Fortschritt) => &[
                "wert",
                "maximum",
                "breite",
                "höhe",
                "hintergrund",
                "vordergrund",
                "rundung",
                "sichtbar",
                "stil",
            ],
            Some(Steuertyp::Trennlinie) => &["breite", "höhe", "hintergrund", "abstand"],
            Some(Steuertyp::Bild) => &["quelle", "breite", "höhe", "sichtbar", "stil"],
            Some(Steuertyp::Leerzustand) => &["inhalt", "schriftgröße", "vordergrund", "sichtbar"],
            Some(Steuertyp::Ladeanzeige) => &["inhalt", "vordergrund", "sichtbar"],
            Some(_) => &[
                "wert",
                "inhalt",
                "titel",
                "breite",
                "höhe",
                "sichtbar",
                "aktiv",
                "stil",
                "hintergrund",
                "vordergrund",
                "rundung",
            ],
            None => &[
                "titel",
                "größe",
                "breite",
                "höhe",
                "abstand",
                "innenraum",
                "außenraum",
                "hintergrund",
                "vordergrund",
                "thema",
                "gestaltung",
                "fenster",
                "stil",
                "schriftart",
                "schriftgröße",
                "spalten",
                "abstand",
                "gewicht",
                "sichtbar",
                "rand",
                "rahmen",
                "rundung",
                "schatten",
            ],
        };
        if !erlaubt.contains(&e.name.as_str()) {
            return self.fehler(
                e.stelle,
                "gestalt.attribut",
                format!(
                    "Das Attribut „{}“ ist für dieses Element nicht zulässig.",
                    e.name
                ),
            );
        }
        let typ = self.typ_ausdruck(&e.wert, ns)?;
        if e.art == Bindungsart::Zweiweg {
            let ziel = match &e.wert.art {
                Ausdruckart::Name(n) => n,
                _ => {
                    return self.fehler(
                        e.stelle,
                        "gestalt.bindung_ziel",
                        "Eine Zweiweg-Bindung benötigt einen Zustandsnamen.",
                    );
                }
            };
            if ns.suche(ziel).is_none() {
                return self.fehler(
                    e.stelle,
                    "gestalt.zustand_unbekannt",
                    format!("Der Zustand „{ziel}“ ist nicht deklariert."),
                );
            }
            if !matches!(
                steuertyp,
                Some(
                    Steuertyp::Eingabe
                        | Steuertyp::Kennwort
                        | Steuertyp::Suche
                        | Steuertyp::Zahl
                        | Steuertyp::Mehrzeilig
                        | Steuertyp::Kaestchen
                        | Steuertyp::Schalter
                        | Steuertyp::Schieber
                        | Steuertyp::Auswahl
                )
            ) {
                return self.fehler(
                    e.stelle,
                    "gestalt.bindung",
                    "Zweiweg-Bindungen sind nur für Eingabesteuerelemente zulässig.",
                );
            }
        }
        self.pruefe_attributtyp(e, &typ, steuertyp)
    }

    fn pruefe_attributtyp(
        &self,
        e: &Eigenschaft,
        typ: &Typ,
        steuertyp: Option<Steuertyp>,
    ) -> Ergebnis<()> {
        let passt = match e.name.as_str() {
            "inhalt" | "titel" | "platzhalter" | "art" | "ausrichtung" | "thema" | "gestaltung"
            | "fenster" | "schriftart" | "quelle" => *typ == Typ::Schrift,
            "größe" => *typ == Typ::Paar,
            "breite" | "höhe" | "abstand" | "innenraum" | "außenraum" | "schriftgröße"
            | "gewicht" | "rundung" | "zeilenhöhe" | "maximum" | "wert"
                if steuertyp == Some(Steuertyp::Fortschritt) =>
            {
                *typ == Typ::Ganzzahl
            }
            "breite" | "höhe" | "abstand" | "innenraum" | "außenraum" | "schriftgröße"
            | "gewicht" | "rundung" | "zeilenhöhe" | "maximum" => *typ == Typ::Ganzzahl,
            "hintergrund" | "vordergrund" => *typ == Typ::Farbe,
            "sichtbar" | "aktiv" | "legende" => *typ == Typ::Wahrheitswert,
            "stil" => matches!(typ, Typ::Schrift | Typ::Struktur(_)),
            "rahmen" | "schatten" => matches!(typ, Typ::Paar),
            "wert" => match steuertyp {
                Some(Steuertyp::Kaestchen | Steuertyp::Schalter) => *typ == Typ::Wahrheitswert,
                Some(Steuertyp::Schieber) => *typ == Typ::Ganzzahl,
                _ => matches!(
                    typ,
                    Typ::Schrift | Typ::Ganzzahl | Typ::Dezimalzahl | Typ::Wahrheitswert
                ),
            },
            "spalten" if steuertyp == Some(Steuertyp::Tabelle) => match typ {
                Typ::Folge(inner) => **inner == Typ::Schrift,
                _ => false,
            },
            "spalten" => *typ == Typ::Ganzzahl,
            "optionen" => match typ {
                Typ::Folge(inner) => **inner == Typ::Schrift,
                _ => false,
            },
            "spalten" | "felder" => match typ {
                Typ::Folge(inner) => **inner == Typ::Schrift,
                _ => false,
            },
            "breiten" => match typ {
                Typ::Folge(inner) => **inner == Typ::Ganzzahl,
                _ => false,
            },
            "zeilen" => match typ {
                Typ::Folge(inner) => matches!(**inner, Typ::Struktur(_)),
                _ => false,
            },
            "daten" => match typ {
                Typ::Folge(inner) => matches!(**inner, Typ::Struktur(_)),
                _ => false,
            },
            "kategorie" | "wertfeld" => *typ == Typ::Schrift,
            _ => true,
        };
        if !passt {
            return self.fehler(
                e.stelle,
                "gestalt.attributtyp",
                format!(
                    "Das Attribut „{}“ kann den Typ {} nicht aufnehmen.",
                    e.name,
                    typ.anzeige()
                ),
            );
        }
        Ok(())
    }

    fn pruefe_ereignis(
        &self,
        ev: &Ereignis,
        ns: &mut Namensraum,
        steuertyp: Option<Steuertyp>,
    ) -> Ergebnis<()> {
        let erlaubt = match steuertyp {
            None => matches!(
                ev.name.as_str(),
                "start" | "tick" | "schließen" | "netzwerkantwort" | "tastendruck"
            ),
            Some(Steuertyp::Taste) => matches!(ev.name.as_str(), "drücken" | "fokus" | "verlassen"),
            Some(
                Steuertyp::Eingabe
                | Steuertyp::Kennwort
                | Steuertyp::Suche
                | Steuertyp::Zahl
                | Steuertyp::Mehrzeilig,
            ) => {
                matches!(
                    ev.name.as_str(),
                    "ändern" | "eingabe" | "absenden" | "fokus" | "verlassen"
                )
            }
            Some(Steuertyp::Tabelle) => matches!(ev.name.as_str(), "auswahl" | "drücken"),
            Some(_) => matches!(ev.name.as_str(), "drücken" | "ändern"),
        };
        if !erlaubt {
            return self.fehler(
                ev.stelle,
                "gestalt.ereignis",
                format!(
                    "Das Ereignis „{}“ ist für dieses Element nicht zulässig.",
                    ev.name
                ),
            );
        }
        for a in &ev.aktionen {
            self.pruefe_aktion(a, ns)?;
        }
        Ok(())
    }

    fn pruefe_aktion(&self, a: &Aktion, ns: &mut Namensraum) -> Ergebnis<()> {
        match a {
            Aktion::Setze { name, wert, stelle } => {
                if ns.suche(name).is_none() {
                    return self.fehler(
                        *stelle,
                        "gestalt.zustand_unbekannt",
                        format!("Der Zustand „{name}“ ist nicht deklariert."),
                    );
                }
                let t = self.typ_ausdruck(wert, ns)?;
                let ziel = ns.suche(name).cloned().unwrap();
                if t != ziel {
                    return self.fehler(
                        *stelle,
                        "gestalt.setze_typ",
                        format!(
                            "„{name}“ hat den Typ {}, der Ausdruck hat {}.",
                            ziel.anzeige(),
                            t.anzeige()
                        ),
                    );
                }
            }
            Aktion::Anfordern {
                dienst,
                zugang,
                parameter,
                empfangen,
                fehler,
                danach,
                stelle,
            } => {
                let vertrag = self.vertraege.zugang(dienst, zugang).ok_or_else(|| {
                    Diagnose::neu(
                        &self.datei,
                        *stelle,
                        "gestalt.vertrag_fehlt",
                        format!("Der Zugang „{dienst}.{zugang}“ ist im geladenen Vertrag nicht vorhanden."),
                    )
                })?.clone();
                if vertrag.anmeldung && ns.suche("sitzung").is_none() {
                    return self.fehler(
                        *stelle,
                        "gestalt.anmeldung_fehlt",
                        "Der Zugang verlangt eine Anmeldung; die Ansicht deklariert keinen Zustand „sitzung“.",
                    );
                }
                for (name, ausdruck) in parameter {
                    let p = vertrag
                        .parameter
                        .iter()
                        .find(|p| &p.name == name)
                        .ok_or_else(|| {
                            Diagnose::neu(
                                &self.datei,
                                *stelle,
                                "gestalt.parameter_unbekannt",
                                format!("Der Zugang „{zugang}“ hat keinen Parameter „{name}“."),
                            )
                        })?;
                    let t = self.typ_ausdruck(ausdruck, ns)?;
                    let erwartet = crate::vertrag::typ_aus_vertrag(&p.typ);
                    if t != erwartet {
                        return self.fehler(
                            ausdruck.stelle,
                            "gestalt.parameter_typ",
                            format!(
                                "Parameter „{name}“: erwartet {}, gefunden {}.",
                                erwartet.anzeige(),
                                t.anzeige()
                            ),
                        );
                    }
                }
                for p in &vertrag.parameter {
                    if !p.optional && !parameter.iter().any(|(n, _)| n == &p.name) {
                        return self.fehler(
                            *stelle,
                            "gestalt.parameter_fehlt",
                            format!("Der Pflichtparameter „{}“ fehlt.", p.name),
                        );
                    }
                }
                if let Some(ziel) = empfangen {
                    let zielt = ns.suche(ziel).cloned().ok_or_else(|| {
                        Diagnose::neu(
                            &self.datei,
                            *stelle,
                            "gestalt.zustand_unbekannt",
                            format!("Der Empfangszustand „{ziel}“ ist nicht deklariert."),
                        )
                    })?;
                    let erwartet = crate::vertrag::typ_aus_vertrag(&vertrag.ergebnis);
                    if zielt != erwartet {
                        return self.fehler(
                            *stelle,
                            "gestalt.empfang_typ",
                            format!(
                                "„{ziel}“ hat den Typ {}, der Zugang liefert {}.",
                                zielt.anzeige(),
                                erwartet.anzeige()
                            ),
                        );
                    }
                }
                if let Some(ziel) = fehler {
                    match ns.suche(ziel) {
                        Some(Typ::Schrift) => {}
                        Some(t) => {
                            return self.fehler(
                                *stelle,
                                "gestalt.fehler_typ",
                                format!(
                                    "Der Fehlerzustand muss Schrift sein, ist aber {}.",
                                    t.anzeige()
                                ),
                            );
                        }
                        None => {
                            return self.fehler(
                                *stelle,
                                "gestalt.zustand_unbekannt",
                                format!("Der Fehlerzustand „{ziel}“ ist nicht deklariert."),
                            );
                        }
                    }
                }
                for a in danach {
                    self.pruefe_aktion(a, ns)?;
                }
            }
            Aktion::Wechseln {
                seite,
                parameter,
                stelle,
            } => {
                let ziel = self
                    .doc
                    .ansichten
                    .iter()
                    .find(|a| &a.name == seite)
                    .ok_or_else(|| {
                        Diagnose::neu(
                            &self.datei,
                            *stelle,
                            "gestalt.seite_unbekannt",
                            format!("Die Seite „{seite}“ ist nicht deklariert."),
                        )
                    })?;
                for (name, ausdruck) in parameter {
                    let zustand =
                        ziel.zustaende
                            .iter()
                            .find(|z| &z.name == name)
                            .ok_or_else(|| {
                                Diagnose::neu(
                                    &self.datei,
                                    *stelle,
                                    "gestalt.seitenparameter",
                                    format!("Die Seite „{seite}“ hat keinen Parameter „{name}“."),
                                )
                            })?;
                    let t = self.typ_ausdruck(ausdruck, ns)?;
                    if let Some(typ) = &zustand.typ {
                        if *typ != t {
                            return self.fehler(
                                *stelle,
                                "gestalt.seitenparameter_typ",
                                format!(
                                    "Parameter „{name}“: erwartet {}, gefunden {}.",
                                    typ.anzeige(),
                                    t.anzeige()
                                ),
                            );
                        }
                    }
                }
            }
            Aktion::FensterSchliessen { .. } => {}
            Aktion::Ergebnis { wert, .. } => {
                self.typ_ausdruck(wert, ns)?;
            }
        }
        Ok(())
    }

    pub fn typ_ausdruck(&self, a: &Ausdruck, ns: &Namensraum) -> Ergebnis<Typ> {
        match &a.art {
            Ausdruckart::Schrift(_) => Ok(Typ::Schrift),
            Ausdruckart::Zahl(_, text) => {
                if text.contains(',') || text.contains('.') {
                    Ok(Typ::Dezimalzahl)
                } else {
                    Ok(Typ::Ganzzahl)
                }
            }
            Ausdruckart::Wahrheit(_) => Ok(Typ::Wahrheitswert),
            Ausdruckart::Nichts => Ok(Typ::Nichts),
            Ausdruckart::Name(n) => ns.suche(n).cloned().ok_or_else(|| {
                Diagnose::neu(
                    &self.datei,
                    a.stelle,
                    "gestalt.name_unbekannt",
                    format!("Der Name „{n}“ ist nicht deklariert."),
                )
            }),
            Ausdruckart::Liste(werte) => {
                if werte.is_empty() {
                    return Ok(Typ::Folge(Box::new(Typ::Nichts)));
                }
                let mut t = self.typ_ausdruck(&werte[0], ns)?;
                for w in &werte[1..] {
                    let x = self.typ_ausdruck(w, ns)?;
                    if x != t {
                        if t == Typ::Nichts {
                            t = x;
                        } else if x != Typ::Nichts {
                            return self.fehler(
                                w.stelle,
                                "gestalt.folge_gemischt",
                                format!(
                                    "Eine Folge muss homogen sein: {} und {}.",
                                    t.anzeige(),
                                    x.anzeige()
                                ),
                            );
                        }
                    }
                }
                Ok(Typ::Folge(Box::new(t)))
            }
            Ausdruckart::Farbe(werte) => {
                for w in werte {
                    if self.typ_ausdruck(w, ns)? != Typ::Ganzzahl {
                        return self.fehler(
                            w.stelle,
                            "gestalt.farbe",
                            "Farbkanäle müssen Ganzzahlen sein.",
                        );
                    }
                }
                Ok(Typ::Farbe)
            }
            Ausdruckart::Paar(a, b) => {
                self.typ_ausdruck(a, ns)?;
                self.typ_ausdruck(b, ns)?;
                Ok(Typ::Paar)
            }
            Ausdruckart::Aufruf { name, argumente } => {
                let t = |i: usize| self.typ_ausdruck(&argumente[i], ns);
                match name.as_str() {
                    "länge" => {
                        if argumente.len() != 1 {
                            return self.fehler(
                                a.stelle,
                                "gestalt.argumentzahl",
                                "länge erwartet ein Argument.",
                            );
                        }
                        if !matches!(t(0)?, Typ::Schrift | Typ::Folge(_)) {
                            return self.fehler(
                                a.stelle,
                                "gestalt.laenge",
                                "länge erwartet Schrift oder Folge.",
                            );
                        }
                        Ok(Typ::Ganzzahl)
                    }
                    "text" => {
                        if argumente.len() != 1 {
                            return self.fehler(
                                a.stelle,
                                "gestalt.argumentzahl",
                                "text erwartet ein Argument.",
                            );
                        }
                        t(0)?;
                        Ok(Typ::Schrift)
                    }
                    "ganzzahl" => Ok(Typ::Ganzzahl),
                    "dezimal" => Ok(Typ::Dezimalzahl),
                    "runde" | "aufrunden" | "abrunden" => Ok(Typ::Ganzzahl),
                    "obergrenze" | "untergrenze" => Ok(Typ::Ganzzahl),
                    "jetzt" => Ok(Typ::Ganzzahl),
                    "groß" | "klein" | "verbinde" => Ok(Typ::Schrift),
                    "enthält" => Ok(Typ::Wahrheitswert),
                    "summe" | "mittelwert" | "minimum" | "maximum" => {
                        if argumente.len() != 1 {
                            return self.fehler(
                                a.stelle,
                                "gestalt.argumentzahl",
                                "Statistik erwartet eine Folge.",
                            );
                        }
                        match t(0)? {
                            Typ::Folge(inner)
                                if matches!(*inner, Typ::Ganzzahl | Typ::Dezimalzahl) =>
                            {
                                Ok(if name == "mittelwert" {
                                    Typ::Dezimalzahl
                                } else {
                                    *inner
                                })
                            }
                            _ => self.fehler(
                                a.stelle,
                                "gestalt.statistik",
                                "Statistik erwartet eine Zahlenfolge.",
                            ),
                        }
                    }
                    _ => self.fehler(
                        a.stelle,
                        "gestalt.aufruf_unbekannt",
                        format!("Die Funktion „{name}“ ist nicht bekannt."),
                    ),
                }
            }
            Ausdruckart::Feld { basis, name } => {
                let t = self.typ_ausdruck(basis, ns)?;
                match t {
                    Typ::Struktur(n) => {
                        let felder = self.vertraege.struktur(&n).ok_or_else(|| {
                            Diagnose::neu(
                                &self.datei,
                                basis.stelle,
                                "gestalt.struktur_unbekannt",
                                format!("Die Struktur „{n}“ ist nicht im Vertrag deklariert."),
                            )
                        })?;
                        felder.get(name).cloned().ok_or_else(|| {
                            Diagnose::neu(
                                &self.datei,
                                a.stelle,
                                "gestalt.feld_unbekannt",
                                format!("Die Struktur „{n}“ hat kein Feld „{name}“."),
                            )
                        })
                    }
                    Typ::Paar if name == "erstes" || name == "zweites" => Ok(Typ::Ganzzahl),
                    other => self.fehler(
                        a.stelle,
                        "gestalt.feld",
                        format!("Der Typ {} hat keine Felder.", other.anzeige()),
                    ),
                }
            }
            Ausdruckart::Index { basis, index } => {
                let t = self.typ_ausdruck(basis, ns)?;
                if self.typ_ausdruck(index, ns)? != Typ::Ganzzahl {
                    return self.fehler(
                        index.stelle,
                        "gestalt.index",
                        "Der Index muss Ganzzahl sein.",
                    );
                }
                match t {
                    Typ::Folge(inner) => Ok(*inner),
                    Typ::Schrift => Ok(Typ::Schrift),
                    other => self.fehler(
                        a.stelle,
                        "gestalt.index",
                        format!("Der Typ {} ist nicht indexierbar.", other.anzeige()),
                    ),
                }
            }
            Ausdruckart::Rechnung { art, links, rechts } => {
                let l = self.typ_ausdruck(links, ns)?;
                let r = self.typ_ausdruck(rechts, ns)?;
                self.rechnung(*art, &l, &r, a.stelle)
            }
            Ausdruckart::Negation(inner) => {
                let t = self.typ_ausdruck(inner, ns)?;
                if matches!(t, Typ::Ganzzahl | Typ::Dezimalzahl) {
                    Ok(t)
                } else {
                    self.fehler(a.stelle, "gestalt.negation", "Negation erwartet eine Zahl.")
                }
            }
            Ausdruckart::Nicht(inner) => {
                if self.typ_ausdruck(inner, ns)? != Typ::Wahrheitswert {
                    return self.fehler(a.stelle, "gestalt.nicht", "nicht erwartet Wahrheitswert.");
                }
                Ok(Typ::Wahrheitswert)
            }
        }
    }

    fn rechnung(&self, art: Rechenart, l: &Typ, r: &Typ, stelle: Stelle) -> Ergebnis<Typ> {
        use Rechenart::*;
        let zahl = |t: &Typ| matches!(t, Typ::Ganzzahl | Typ::Dezimalzahl);
        match art {
            Plus => {
                if zahl(l) && zahl(r) {
                    Ok(if l == r { l.clone() } else { Typ::Dezimalzahl })
                } else if *l == Typ::Schrift && *r == Typ::Schrift {
                    Ok(Typ::Schrift)
                } else {
                    self.fehler(
                        stelle,
                        "gestalt.plus",
                        "„+“ erwartet zwei Zahlen oder zwei Texte.",
                    )
                }
            }
            Minus | Mal | Geteilt | Rest => {
                if zahl(l) && zahl(r) {
                    Ok(if l == r { l.clone() } else { Typ::Dezimalzahl })
                } else {
                    self.fehler(stelle, "gestalt.arithmetik", "Arithmetik erwartet Zahlen.")
                }
            }
            Gleich | Ungleich | Kleiner | KleinerGleich | Groesser | GroesserGleich => {
                if (l == r && matches!(l, Typ::Schrift | Typ::Ganzzahl | Typ::Dezimalzahl))
                    || (zahl(l) && zahl(r))
                {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(
                        stelle,
                        "gestalt.vergleich",
                        "Werte sind nicht vergleichbar.",
                    )
                }
            }
            Und | Oder => {
                if *l == Typ::Wahrheitswert && *r == Typ::Wahrheitswert {
                    Ok(Typ::Wahrheitswert)
                } else {
                    self.fehler(
                        stelle,
                        "gestalt.logik",
                        "„und“/„oder“ erwartet Wahrheitswerte.",
                    )
                }
            }
        }
    }
}

fn leerer_folgentyp(ist: &Typ, soll: &Typ) -> bool {
    matches!((ist, soll), (Typ::Folge(inner), Typ::Folge(_)) if **inner == Typ::Nichts)
}

pub fn pruefe(doc: &Dokument, vertraege: &Vertragsregister, datei: &str) -> Ergebnis<()> {
    Pruefung::neu(doc, vertraege, datei).pruefen()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::satzbau;
    use crate::vertrag::Vertragsregister;

    fn p(q: &str) -> Ergebnis<()> {
        let doc = satzbau::analysiere(q, "t.gest")?;
        pruefe(&doc, &Vertragsregister::default(), "t.gest")
    }

    #[test]
    fn akzeptiert_einfache_ansicht_ohne_backend() {
        let q = "ansicht A:\n    titel ← „Hallo“\n    zustand x :: Schrift ← „a“\n    senkrecht:\n        schrift:\n            inhalt ← x\n        taste Weiter:\n            inhalt ← „Weiter“\n            bei drücken:\n                setze x ← „b“\n";
        assert!(p(q).is_ok(), "{:?}", p(q));
    }

    #[test]
    fn lehnt_unbekanntes_attribut_ab() {
        let q = "ansicht A:\n    titel ← „Hallo“\n    schrift:\n        farbe ← „rot“\n";
        let e = p(q).unwrap_err();
        assert_eq!(e.code, "gestalt.attribut");
    }

    #[test]
    fn lehnt_unbekannten_zustand_ab() {
        let q = "ansicht A:\n    titel ← „Hallo“\n    bei start:\n        setze fehlt ← „x“\n";
        let e = p(q).unwrap_err();
        assert_eq!(e.code, "gestalt.zustand_unbekannt");
    }
}

pub fn pruefe_stile(gestaltungen: &[Gestaltung], datei: &str) -> Ergebnis<()> {
    let leer = Dokument::default();
    let vertraege = Vertragsregister::default();
    let p = Pruefung::neu(&leer, &vertraege, datei);
    for g in gestaltungen {
        p.pruefe_gestaltung(g)?;
    }
    Ok(())
}
