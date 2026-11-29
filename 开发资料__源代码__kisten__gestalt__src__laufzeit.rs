use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use gemeinsam::Aufruf;

use crate::fernaufruf::{Ferndienst, leite_fehlertext};
use crate::raster::{Rechteck, Schrift};
use crate::satz::*;
use crate::wert::Farbe;
use crate::wert::{Umgebung, Wert, werte};
use tiny_skia::Pixmap;

#[derive(Debug, Clone)]
struct Antwortnachricht {
    empfangen: Option<String>,
    fehler: Option<String>,
    danach: Vec<Aktion>,
    umgebung: BTreeMap<String, Wert>,
    ergebnis: Result<serde_json::Value, String>,
    generation: u64,
}

#[derive(Debug, Clone)]
pub struct AngeordnetesElement {
    pub id: String,
    pub art: Knotenart,
    pub name: Option<String>,
    pub rect: Rechteck,
    pub eigenschaften: BTreeMap<String, Wert>,
    pub ereignisse: Vec<Ereignis>,
    pub kinder: Vec<AngeordnetesElement>,
    pub umgebung: BTreeMap<String, Wert>,
    pub wert_zustand: Option<String>,
    pub stil: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Treffer {
    pub id: String,
    pub name: Option<String>,
    pub eigenschaften: BTreeMap<String, Wert>,
    pub rect: Rechteck,
    pub art: Knotenart,
    pub wert_zustand: Option<String>,
    pub ereignisse: Vec<Ereignis>,
    pub umgebung: BTreeMap<String, Wert>,
}

pub struct Laufzeit {
    pub ir: IrDokument,
    pub zustand: BTreeMap<String, Wert>,
    pub fern: Ferndienst,
    pub schrift: Schrift,
    pub gestaltungen: Vec<Gestaltung>,
    sender: Sender<Antwortnachricht>,
    empfaenger: Receiver<Antwortnachricht>,
    pub schliessen: bool,
    pub fokus: Option<String>,
    pub zeiger: (f32, f32),
    pub maus_gedrueckt: bool,
    pub treffer: Vec<Treffer>,
    pub scroll: HashMap<String, f32>,
    pub sortierung: HashMap<String, (String, bool)>,
    pub fehler: Option<String>,
    aktuelle: usize,
    zustand_cache: HashMap<String, BTreeMap<String, Wert>>,
    verlauf: Vec<usize>,
    verlauf_pos: usize,
    generation: u64,
    letzter_tick: Instant,
    tick_intervall: Duration,
}

impl Laufzeit {
    pub fn neu(
        ir: IrDokument,
        adresse: &str,
        stildatei: Option<std::path::PathBuf>,
    ) -> Result<Self, String> {
        let mut laufzeit = Self::ohne_start(ir, adresse, stildatei)?;
        laufzeit.starte_ereignis("start")?;
        Ok(laufzeit)
    }

    /// Baut die Laufzeit auf, ohne das Start-Ereignis auszuführen. Damit können
    /// Werkzeuge und Prüfungen Zustände vorbelegen, bevor die Seite startet.
    pub fn ohne_start(
        ir: IrDokument,
        adresse: &str,
        stildatei: Option<std::path::PathBuf>,
    ) -> Result<Self, String> {
        let fern = Ferndienst::aus_adresse(adresse)?;
        let schrift = Schrift::laden()?;
        let mut gestaltungen = ir.gestaltungen.clone();
        if let Some(pfad) = stildatei {
            let text = std::fs::read_to_string(&pfad)
                .map_err(|e| format!("Stildatei „{}“: {e}", pfad.display()))?;
            let mut p = crate::satzbau::Satzbau::neu(
                crate::wort::analysiere(&text, &pfad.display().to_string())
                    .map_err(|e| e.to_string())?,
                pfad.display().to_string(),
            );
            let doc = p.dokument().map_err(|e| e.to_string())?;
            gestaltungen.extend(doc.gestaltungen);
        }
        let (sender, empfaenger) = mpsc::channel();
        let aktuelle = ir.start.clone();
        let mut laufzeit = Self {
            ir,
            zustand: BTreeMap::new(),
            fern,
            schrift,
            gestaltungen,
            sender,
            empfaenger,
            schliessen: false,
            fokus: None,
            zeiger: (0.0, 0.0),
            maus_gedrueckt: false,
            treffer: Vec::new(),
            scroll: HashMap::new(),
            sortierung: HashMap::new(),
            fehler: None,
            aktuelle: 0,
            zustand_cache: HashMap::new(),
            verlauf: Vec::new(),
            verlauf_pos: 0,
            generation: 0,
            letzter_tick: Instant::now(),
            tick_intervall: Duration::from_secs(1),
        };
        laufzeit.aktuelle = laufzeit
            .ir
            .ansichten
            .iter()
            .position(|a| a.name == aktuelle)
            .ok_or_else(|| format!("Die Startseite „{aktuelle}“ ist nicht enthalten."))?;
        laufzeit.initialisiere_zustand()?;
        laufzeit.verlauf.push(laufzeit.aktuelle);
        Ok(laufzeit)
    }

    fn initialisiere_zustand(&mut self) -> Result<(), String> {
        let zustaende = self.ansicht().zustaende.clone();
        for z in zustaende {
            if self.zustand.contains_key(&z.name) {
                continue;
            }
            let umgebung = Umgebung::neu(&self.zustand);
            let wert =
                werte(&z.wert, &umgebung).map_err(|e| format!("Zustand „{}“: {e}", z.name))?;
            self.zustand.insert(z.name, wert);
        }
        Ok(())
    }

    pub fn ansicht(&self) -> &Ansicht {
        &self.ir.ansichten[self.aktuelle]
    }

    pub fn seitenname(&self) -> &str {
        &self.ansicht().name
    }

    pub fn fenstertitel(&self) -> String {
        self.eigenschaft_seite("titel")
            .map(|w| w.als_text())
            .or_else(|| self.eigenschaft_seite("fenster").map(|w| w.als_text()))
            .unwrap_or_else(|| self.ansicht().name.clone())
    }

    pub fn fenstergroesse(&self) -> (usize, usize) {
        if let Some(w) = self.eigenschaft_seite("größe") {
            if let Wert::Paar(b, h) = w {
                return (b.max(480.0) as usize, h.max(360.0) as usize);
            }
        }
        (1100, 720)
    }

    fn eigenschaft_seite(&self, name: &str) -> Option<Wert> {
        let umgebung = Umgebung::neu(&self.zustand);
        self.ansicht()
            .eigenschaften
            .iter()
            .find(|e| e.name == name)
            .and_then(|e| werte(&e.wert, &umgebung).ok())
    }

    pub fn stilpfad(&self) -> Option<std::path::PathBuf> {
        self.eigenschaft_seite("gestaltung")
            .filter(|w| !w.als_text().is_empty())
            .map(|w| std::path::PathBuf::from(w.als_text()))
    }

    pub fn starte_ereignis(&mut self, name: &str) -> Result<(), String> {
        let ereignisse = self.ansicht().ereignisse.clone();
        for e in ereignisse.iter().filter(|e| e.name == name) {
            let umgebung = self.zustand.clone();
            self.fuehre_aktionen(&e.aktionen, &umgebung)?;
        }
        Ok(())
    }

    pub fn tick_pruefen(&mut self) {
        if self.letzter_tick.elapsed() < self.tick_intervall {
            return;
        }
        self.letzter_tick = Instant::now();
        let hat_tick = self.ansicht().ereignisse.iter().any(|e| e.name == "tick");
        if hat_tick {
            if let Err(e) = self.starte_ereignis("tick") {
                self.fehler = Some(e);
            }
        }
    }

    pub fn wechsle_seite(
        &mut self,
        name: &str,
        parameter: Vec<(String, Wert)>,
    ) -> Result<(), String> {
        let ziel = self
            .ir
            .ansichten
            .iter()
            .position(|a| a.name == name)
            .ok_or_else(|| {
                let namen: Vec<&str> = self
                    .ir
                    .ansichten
                    .iter()
                    .map(|a| a.name.as_str())
                    .collect();
                format!(
                    "Seite „{name}“ nicht gefunden. Verfügbare Seiten: {}",
                    namen.join("、")
                )
            })?;
        if ziel == self.aktuelle {
            for (n, w) in parameter {
                self.zustand.insert(n, w);
            }
            return Ok(());
        }
        let alt_name = self.ansicht().name.clone();
        self.zustand_cache
            .insert(alt_name, std::mem::take(&mut self.zustand));
        self.aktuelle = ziel;
        self.generation = self.generation.wrapping_add(1);
        self.fokus = None;
        self.treffer.clear();
        self.scroll.clear();
        self.sortierung.clear();
        self.fehler = None;
        self.letzter_tick = Instant::now();
        let zwischengespeichert = self.zustand_cache.remove(name);
        let neu = zwischengespeichert.is_none();
        self.zustand = zwischengespeichert.unwrap_or_default();
        for (n, w) in parameter {
            self.zustand.insert(n, w);
        }
        self.initialisiere_zustand()?;
        self.verlauf.truncate(self.verlauf_pos + 1);
        if self.verlauf.last().copied() != Some(ziel) {
            self.verlauf.push(ziel);
        }
        self.verlauf_pos = self.verlauf.len() - 1;
        if neu {
            self.starte_ereignis("start")?;
        }
        Ok(())
    }

    pub fn zurueck(&mut self) -> Result<(), String> {
        if self.verlauf_pos == 0 {
            return Ok(());
        }
        self.navigiere_verlauf(self.verlauf[self.verlauf_pos - 1], self.verlauf_pos - 1)
    }

    pub fn vor(&mut self) -> Result<(), String> {
        if self.verlauf_pos + 1 >= self.verlauf.len() {
            return Ok(());
        }
        self.navigiere_verlauf(self.verlauf[self.verlauf_pos + 1], self.verlauf_pos + 1)
    }

    fn navigiere_verlauf(&mut self, ziel: usize, position: usize) -> Result<(), String> {
        let alt_name = self.ansicht().name.clone();
        let alt_zustand = std::mem::take(&mut self.zustand);
        self.zustand_cache.insert(alt_name, alt_zustand);
        self.aktuelle = ziel;
        self.verlauf_pos = position;
        self.generation = self.generation.wrapping_add(1);
        self.fokus = None;
        self.treffer.clear();
        self.scroll.clear();
        self.sortierung.clear();
        self.fehler = None;
        let name = self.ansicht().name.clone();
        let zwischengespeichert = self.zustand_cache.remove(&name);
        let neu = zwischengespeichert.is_none();
        self.zustand = zwischengespeichert.unwrap_or_default();
        self.initialisiere_zustand()?;
        if neu {
            self.starte_ereignis("start")?;
        }
        Ok(())
    }

    pub fn neu_laden(&mut self) -> Result<(), String> {
        self.generation = self.generation.wrapping_add(1);
        self.zustand.clear();
        self.fokus = None;
        self.treffer.clear();
        self.scroll.clear();
        self.sortierung.clear();
        self.fehler = None;
        self.initialisiere_zustand()?;
        self.starte_ereignis("start")?;
        Ok(())
    }

    pub fn verarbeite_netz(&mut self) {
        while let Ok(n) = self.empfaenger.try_recv() {
            if n.generation != self.generation {
                continue;
            }
            match n.ergebnis {
                Ok(daten) => {
                    if let Some(ziel) = n.empfangen {
                        self.zustand.insert(ziel, Wert::aus_json(&daten));
                    }
                    if let Err(e) = self.fuehre_aktionen(&n.danach, &n.umgebung) {
                        self.fehler = Some(e);
                    }
                }
                Err(e) => {
                    // 失败时只把错误交给页面绑定的错误字段，不执行 danach（成功后续），
                    // 也不弹全局错误条，避免与页面内提示重复。
                    if let Some(ziel) = n.fehler.clone() {
                        self.zustand.insert(ziel, Wert::Schrift(e));
                    } else {
                        self.fehler = Some(e);
                    }
                }
            }
        }
    }

    fn parameter_json(
        &self,
        dienst: &str,
        zugang: &str,
        name: &str,
        wert: Wert,
    ) -> Result<serde_json::Value, String> {
        let typ = self
            .ir
            .vertraege
            .iter()
            .find(|v| v.name == dienst)
            .and_then(|v| v.zugang(zugang))
            .and_then(|z| z.parameter.iter().find(|p| p.name == name))
            .map(|p| gemeinsam::Vertragstyp::clone(&p.typ));
        let Some(typ) = typ else {
            return Ok(wert.nach_json());
        };
        use gemeinsam::Vertragstyp;
        match typ {
            Vertragstyp::Ganzzahl => {
                let n = wert
                    .als_ganz()
                    .ok_or_else(|| format!("Parameter „{name}“: Ganzzahl erwartet."))?;
                Ok(serde_json::json!(n))
            }
            Vertragstyp::Dezimalzahl => {
                let d = wert
                    .als_zahl()
                    .ok_or_else(|| format!("Parameter „{name}“: Dezimalzahl erwartet."))?;
                Ok(serde_json::json!(d))
            }
            Vertragstyp::Wahrheitswert => {
                let b = wert
                    .als_bool()
                    .ok_or_else(|| format!("Parameter „{name}“: Wahrheitswert erwartet."))?;
                Ok(serde_json::json!(b))
            }
            Vertragstyp::Folge { element } => {
                let folge = wert
                    .als_folge()
                    .ok_or_else(|| format!("Parameter „{name}“: Folge erwartet."))?;
                let mut out = Vec::new();
                for w in folge {
                    out.push(match *element {
                        Vertragstyp::Ganzzahl => serde_json::json!(w.als_ganz().unwrap_or(0)),
                        _ => w.nach_json(),
                    });
                }
                Ok(serde_json::Value::Array(out))
            }
            _ => Ok(wert.nach_json()),
        }
    }

    fn fuehre_aktionen(
        &mut self,
        aktionen: &[Aktion],
        umgebung: &BTreeMap<String, Wert>,
    ) -> Result<(), String> {
        for a in aktionen {
            match a {
                Aktion::Setze { name, wert, .. } => {
                    let mut env = umgebung.clone();
                    for (k, v) in &self.zustand {
                        env.entry(k.clone()).or_insert_with(|| v.clone());
                    }
                    let u = Umgebung::neu(&env);
                    self.zustand.insert(name.clone(), werte(wert, &u)?);
                }
                Aktion::Anfordern {
                    dienst,
                    zugang,
                    parameter,
                    empfangen,
                    fehler,
                    danach,
                    stelle: _,
                } => {
                    let mut env = umgebung.clone();
                    for (k, v) in &self.zustand {
                        env.insert(k.clone(), v.clone());
                    }
                    let u = Umgebung::neu(&env);
                    let mut params = serde_json::Map::new();
                    for (name, ausdruck) in parameter {
                        let wert = werte(ausdruck, &u)?;
                        params.insert(
                            name.clone(),
                            self.parameter_json(dienst, zugang, name, wert)?,
                        );
                    }
                    let sitzung = self
                        .zustand
                        .get("sitzung")
                        .map(|w| w.als_text())
                        .filter(|s| !s.is_empty());
                    let aufruf = Aufruf::neu(
                        dienst.clone(),
                        zugang.clone(),
                        serde_json::Value::Object(params),
                        sitzung,
                    );
                    let sender = self.sender.clone();
                    let fern = self.fern.clone();
                    let empfangen = empfangen.clone();
                    let fehler = fehler.clone();
                    let danach = danach.clone();
                    let umgebung = env;
                    let generation = self.generation;
                    std::thread::spawn(move || {
                        let ergebnis =
                            fern.aufrufen(&aufruf, Duration::from_secs(15))
                                .and_then(|a| {
                                    if a.ok {
                                        Ok(a.daten.unwrap_or(serde_json::Value::Null))
                                    } else {
                                        Err(leite_fehlertext(&a))
                                    }
                                });
                        let _ = sender.send(Antwortnachricht {
                            empfangen,
                            fehler,
                            danach,
                            umgebung,
                            ergebnis,
                            generation,
                        });
                    });
                }
                Aktion::Wechseln {
                    seite, parameter, ..
                } => {
                    let mut werte_parameter = Vec::new();
                    for (name, a) in parameter {
                        let u = Umgebung::neu(&self.zustand);
                        werte_parameter.push((name.clone(), werte(a, &u)?));
                    }
                    self.wechsle_seite(seite, werte_parameter)?;
                }
                Aktion::FensterSchliessen { .. } => {
                    self.schliessen = true;
                }
                Aktion::Ergebnis { .. } => {}
            }
        }
        Ok(())
    }

    fn stilgruppe(&self, name: &str) -> Option<&Gestaltung> {
        self.gestaltungen.iter().find(|g| g.name == name)
    }

    fn style_wert(&self, element: &AngeordnetesElement, key: &str, hover: bool) -> Option<Wert> {
        if let Some(v) = element.eigenschaften.get(key) {
            return Some(v.clone());
        }
        let stil = element.stil.as_ref()?;
        let gruppe = self.stilgruppe(stil)?;
        let umgebung = Umgebung::neu(&element.umgebung);
        for regel in &gruppe.regeln {
            let passt = if hover {
                regel.name == "bei zeigerkontakt" || regel.name == "bei fokus"
            } else {
                regel.name == "normal"
            };
            if passt {
                if let Some(e) = regel.eigenschaften.iter().find(|e| e.name == key) {
                    return werte(&e.wert, &umgebung).ok();
                }
            }
        }
        for regel in &gruppe.regeln {
            if regel.name == "normal" {
                if let Some(e) = regel.eigenschaften.iter().find(|e| e.name == key) {
                    return werte(&e.wert, &umgebung).ok();
                }
            }
        }
        None
    }

    fn farbe_wert(
        &self,
        el: &AngeordnetesElement,
        key: &str,
        standard: Farbe,
        hover: bool,
    ) -> Farbe {
        match self.style_wert(el, key, hover) {
            Some(Wert::Farbe(f)) => f,
            _ => standard,
        }
    }

    fn text_wert(&self, el: &AngeordnetesElement, key: &str, standard: &str) -> String {
        match self.style_wert(el, key, false) {
            Some(w) => w.als_text(),
            None => standard.to_string(),
        }
    }

    fn zahl_wert(&self, el: &AngeordnetesElement, key: &str, standard: f32) -> f32 {
        match self.style_wert(el, key, false) {
            Some(w) => w.als_zahl().unwrap_or(standard as f64) as f32,
            None => standard,
        }
    }

    pub fn layout(&mut self, breite: f32, hoehe: f32) -> Vec<AngeordnetesElement> {
        let umgebung = self.zustand.clone();
        let seite = self.ansicht().clone();
        let innenraum = seite
            .eigenschaften
            .iter()
            .find(|e| e.name == "innenraum")
            .and_then(|e| werte(&e.wert, &Umgebung::neu(&self.zustand)).ok())
            .and_then(|w| w.als_zahl())
            .unwrap_or(0.0) as f32;
        let rect = Rechteck::neu(0.0, 0.0, breite, hoehe);
        let mut kinder = Vec::new();
        let mut eig = BTreeMap::new();
        for e in &seite.eigenschaften {
            if let Ok(w) = werte(&e.wert, &Umgebung::neu(&self.zustand)) {
                eig.insert(e.name.clone(), w);
            }
        }
        let page = AngeordnetesElement {
            id: "seite".into(),
            art: Knotenart::Behaelter(Behaelterart::Senkrecht),
            name: Some(seite.name.clone()),
            rect,
            eigenschaften: eig,
            ereignisse: seite.ereignisse.clone(),
            kinder: Vec::new(),
            umgebung,
            wert_zustand: None,
            stil: None,
        };
        let mut alle = seite.kinder.clone();
        kinder = self.lege_kinder(&mut alle, rect.innen(innenraum), &page.umgebung, "0");
        let _ = &mut self.treffer;
        let mut page = page;
        page.kinder = kinder;
        vec![page]
    }

    fn lege_knoten(
        &mut self,
        knoten: &Knoten,
        rect: Rechteck,
        _index: usize,
        umgebung: &BTreeMap<String, Wert>,
        pfad: &str,
    ) -> Vec<AngeordnetesElement> {
        match &knoten.art {
            Knotenart::Wenn { bedingung } => {
                let u = Umgebung::neu(umgebung);
                if werte(bedingung, &u)
                    .and_then(|w| {
                        w.als_bool()
                            .ok_or_else(|| "wenn erwartet Wahrheitswert".to_string())
                    })
                    .unwrap_or(false)
                {
                    self.lege_kinder(&knoten.kinder, rect, umgebung, pfad)
                } else {
                    self.lege_kinder(&knoten.sonst, rect, umgebung, pfad)
                }
            }
            Knotenart::Wiederhole { name, quelle } => {
                let u = Umgebung::neu(umgebung);
                let quelle = werte(quelle, &u).ok();
                let werte_liste = quelle.as_ref().and_then(|w| w.als_folge()).unwrap_or(&[]);
                let mut out = Vec::new();
                let mut y = rect.y;
                for (i, w) in werte_liste.iter().enumerate() {
                    let mut env = umgebung.clone();
                    env.insert(name.clone(), w.clone());
                    let kind_rect = Rechteck::neu(rect.x, y, rect.breite, 0.0);
                    let mut elemente =
                        self.lege_kinder(&knoten.kinder, kind_rect, &env, &format!("{pfad}w{i}"));
                    // Höhe aus den erzeugten Elementen übernehmen.
                    let h = elemente
                        .iter()
                        .map(|e| e.rect.hoehe)
                        .fold(0.0f32, f32::max)
                        .max(40.0);
                    for e in &mut elemente {
                        e.rect.y = y;
                        e.rect.hoehe = h;
                    }
                    y += h + 8.0;
                    out.extend(elemente);
                }
                out
            }
            _ => {
                let mut eig = BTreeMap::new();
                let u = Umgebung::neu(umgebung);
                for e in &knoten.eigenschaften {
                    if let Ok(w) = werte(&e.wert, &u) {
                        eig.insert(e.name.clone(), w);
                    }
                }
                let stil = eig.get("stil").map(|w| w.als_text());
                let wert_zustand = knoten
                    .eigenschaften
                    .iter()
                    .find(|e| e.name == "wert" && e.art == Bindungsart::Zweiweg)
                    .and_then(|e| match &e.wert.art {
                        Ausdruckart::Name(n) => Some(n.clone()),
                        _ => None,
                    });
                let art = knoten.art.clone();
                let hat_titel = eig.contains_key("titel");
                let mut element = AngeordnetesElement {
                    id: pfad.to_string(),
                    art: art.clone(),
                    name: knoten.name.clone(),
                    rect,
                    eigenschaften: eig,
                    ereignisse: knoten.ereignisse.clone(),
                    kinder: Vec::new(),
                    umgebung: umgebung.clone(),
                    wert_zustand,
                    stil,
                };
                if matches!(art, Knotenart::Behaelter(_)) {
                    let innen = self.zahl_wert(&element, "innenraum", 0.0);
                    let abstand = self.zahl_wert(&element, "abstand", 12.0);
                    let kind_rect = rect.innen(innen);
                    let mut kinder = Vec::new();
                    match &art {
                        Knotenart::Behaelter(Behaelterart::Senkrecht) => {
                            let gewichte = self.verteile_hoehen(knoten, kind_rect, umgebung);
                            let mut y = kind_rect.y;
                            for (i, (kind, h)) in knoten.kinder.iter().zip(gewichte).enumerate() {
                                let b = self.kind_breite(kind, umgebung, kind_rect.breite);
                                let x = self.kind_x(kind, umgebung, kind_rect, b);
                                let r = Rechteck::neu(x, y, b, h);
                                kinder.extend(self.lege_knoten(
                                    kind,
                                    r,
                                    i,
                                    umgebung,
                                    &format!("{pfad}/{i}"),
                                ));
                                y += h + abstand;
                            }
                        }
                        Knotenart::Behaelter(Behaelterart::Waagerecht) => {
                            let breiten = self.verteile_breiten(knoten, kind_rect, umgebung);
                            let mut x = kind_rect.x;
                            for (i, (kind, w)) in knoten.kinder.iter().zip(breiten).enumerate() {
                                let r = Rechteck::neu(x, kind_rect.y, w, kind_rect.hoehe);
                                kinder.extend(self.lege_knoten(
                                    kind,
                                    r,
                                    i,
                                    umgebung,
                                    &format!("{pfad}/{i}"),
                                ));
                                x += w + abstand;
                            }
                        }
                        Knotenart::Behaelter(Behaelterart::Raster) => {
                            let spalten =
                                self.zahl_wert(&element, "spalten", 2.0).max(1.0) as usize;
                            let anzahl = knoten.kinder.len().max(1);
                            let reihen = anzahl.div_ceil(spalten);
                            let zell_w = (kind_rect.breite - abstand * (spalten as f32 - 1.0))
                                / spalten as f32;
                            let zell_h =
                                (kind_rect.hoehe - abstand * (reihen as f32 - 1.0)) / reihen as f32;
                            for (i, kind) in knoten.kinder.iter().enumerate() {
                                let s = i % spalten;
                                let r_i = i / spalten;
                                let r = Rechteck::neu(
                                    kind_rect.x + s as f32 * (zell_w + abstand),
                                    kind_rect.y + r_i as f32 * (zell_h + abstand),
                                    zell_w,
                                    zell_h,
                                );
                                kinder.extend(self.lege_knoten(
                                    kind,
                                    r,
                                    i,
                                    umgebung,
                                    &format!("{pfad}/{i}"),
                                ));
                            }
                        }
                        Knotenart::Behaelter(Behaelterart::Ueberlagerung) => {
                            for (i, kind) in knoten.kinder.iter().enumerate() {
                                kinder.extend(self.lege_knoten(
                                    kind,
                                    kind_rect,
                                    i,
                                    umgebung,
                                    &format!("{pfad}/{i}"),
                                ));
                            }
                        }
                        _ => {}
                    }
                    element.kinder = kinder;
                } else if matches!(art, Knotenart::Steuer(Steuertyp::Karte)) {
                    let innen = self.zahl_wert(&element, "innenraum", 16.0);
                    let mut y = rect.y + innen + if hat_titel { 34.0 } else { 0.0 };
                    for (i, kind) in knoten.kinder.iter().enumerate() {
                        let h = self.natuerliche_hoehe(kind, rect.breite - innen * 2.0, umgebung);
                        let r = Rechteck::neu(rect.x + innen, y, rect.breite - innen * 2.0, h);
                        element.kinder.extend(self.lege_knoten(
                            kind,
                            r,
                            i,
                            umgebung,
                            &format!("{pfad}/{i}"),
                        ));
                        y += h + 10.0;
                    }
                }
                vec![element]
            }
        }
    }

    fn kind_breite(
        &mut self,
        knoten: &Knoten,
        umgebung: &BTreeMap<String, Wert>,
        maximum: f32,
    ) -> f32 {
        knoten
            .eigenschaften
            .iter()
            .find(|e| e.name == "breite")
            .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
            .and_then(|w| w.als_zahl())
            .map(|b| (b as f32).min(maximum).max(0.0))
            .unwrap_or(maximum)
    }

    fn kind_x(
        &self,
        knoten: &Knoten,
        umgebung: &BTreeMap<String, Wert>,
        rect: Rechteck,
        breite: f32,
    ) -> f32 {
        let ausrichtung = knoten
            .eigenschaften
            .iter()
            .find(|e| e.name == "ausrichtung")
            .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
            .map(|w| w.als_text())
            .unwrap_or_default();
        match ausrichtung.as_str() {
            "mitte" => rect.x + (rect.breite - breite) / 2.0,
            "rechts" => rect.rechts() - breite,
            _ => rect.x,
        }
    }

    fn lege_kinder(
        &mut self,
        kinder: &[Knoten],
        rect: Rechteck,
        umgebung: &BTreeMap<String, Wert>,
        pfad: &str,
    ) -> Vec<AngeordnetesElement> {
        let mut out = Vec::new();
        let mut y = rect.y;
        for (i, kind) in kinder.iter().enumerate() {
            let b = self.kind_breite(kind, umgebung, rect.breite);
            let x = self.kind_x(kind, umgebung, rect, b);
            let h = self.natuerliche_hoehe(kind, b, umgebung).max(36.0);
            let r = Rechteck::neu(x, y, b, h);
            out.extend(self.lege_knoten(kind, r, i, umgebung, &format!("{pfad}/{i}")));
            y += h + 8.0;
        }
        out
    }

    fn natuerliche_hoehe(
        &mut self,
        knoten: &Knoten,
        breite: f32,
        umgebung: &BTreeMap<String, Wert>,
    ) -> f32 {
        if let Some(h) = knoten
            .eigenschaften
            .iter()
            .find(|e| e.name == "höhe")
            .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
            .and_then(|w| w.als_zahl())
        {
            return h as f32;
        }
        match &knoten.art {
            Knotenart::Steuer(Steuertyp::Schrift) => {
                let g = knoten
                    .eigenschaften
                    .iter()
                    .find(|e| e.name == "schriftgröße")
                    .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
                    .and_then(|w| w.als_zahl())
                    .unwrap_or(16.0) as f32;
                self.schrift.zeilenhoehe(g) + 10.0
            }
            Knotenart::Steuer(Steuertyp::Taste) => 42.0,
            Knotenart::Steuer(Steuertyp::Kaestchen | Steuertyp::Schalter) => 32.0,
            Knotenart::Steuer(Steuertyp::Schieber) => 40.0,
            Knotenart::Steuer(Steuertyp::Auswahl) => 44.0,
            Knotenart::Steuer(
                Steuertyp::Eingabe
                | Steuertyp::Kennwort
                | Steuertyp::Suche
                | Steuertyp::Zahl
                | Steuertyp::Mehrzeilig,
            ) => 44.0,
            Knotenart::Steuer(Steuertyp::Tabelle) => 300.0,
            Knotenart::Steuer(Steuertyp::Diagramm) => 280.0,
            Knotenart::Steuer(Steuertyp::Fortschritt) => 28.0,
            Knotenart::Steuer(Steuertyp::Trennlinie) => 1.0,
            Knotenart::Steuer(Steuertyp::Ladeanzeige) => 90.0,
            Knotenart::Steuer(Steuertyp::Leerzustand) => 140.0,
            Knotenart::Steuer(Steuertyp::Bild) => 200.0,
            Knotenart::Steuer(Steuertyp::Karte) => {
                let innen = 16.0;
                let kinder: f32 = knoten
                    .kinder
                    .iter()
                    .map(|k| self.natuerliche_hoehe(k, breite - innen * 2.0, umgebung) + 10.0)
                    .sum();
                kinder
                    + innen * 2.0
                    + if knoten.eigenschaften.iter().any(|e| e.name == "titel") {
                        34.0
                    } else {
                        0.0
                    }
            }
            Knotenart::Behaelter(Behaelterart::Senkrecht) => {
                let abstand = knoten
                    .eigenschaften
                    .iter()
                    .find(|e| e.name == "abstand")
                    .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
                    .and_then(|w| w.als_zahl())
                    .unwrap_or(12.0) as f32;
                let innen = knoten
                    .eigenschaften
                    .iter()
                    .find(|e| e.name == "innenraum")
                    .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
                    .and_then(|w| w.als_zahl())
                    .unwrap_or(0.0) as f32;
                innen * 2.0
                    + knoten
                        .kinder
                        .iter()
                        .map(|k| self.natuerliche_hoehe(k, breite, umgebung))
                        .sum::<f32>()
                    + abstand * knoten.kinder.len().saturating_sub(1) as f32
            }
            Knotenart::Behaelter(Behaelterart::Waagerecht) => knoten
                .kinder
                .iter()
                .map(|k| self.natuerliche_hoehe(k, breite, umgebung))
                .fold(0.0, f32::max),
            Knotenart::Behaelter(Behaelterart::Raster) => {
                let spalten = 2.0;
                let reihen = (knoten.kinder.len() as f32 / spalten).ceil().max(1.0);
                knoten
                    .kinder
                    .iter()
                    .map(|k| self.natuerliche_hoehe(k, breite / spalten, umgebung))
                    .fold(0.0, f32::max)
                    * reihen
            }
            Knotenart::Behaelter(Behaelterart::Ueberlagerung) => knoten
                .kinder
                .iter()
                .map(|k| self.natuerliche_hoehe(k, breite, umgebung))
                .fold(0.0, f32::max),
            Knotenart::Wenn { bedingung } => {
                let u = Umgebung::neu(umgebung);
                let wahr = werte(bedingung, &u)
                    .ok()
                    .and_then(|w| w.als_bool())
                    .unwrap_or(false);
                let zweig = if wahr { &knoten.kinder } else { &knoten.sonst };
                let summe: f32 = zweig
                    .iter()
                    .map(|k| self.natuerliche_hoehe(k, breite, umgebung))
                    .sum();
                summe + 8.0 * zweig.len().saturating_sub(1) as f32
            }
            Knotenart::Wiederhole { .. } => 40.0,
            _ => 40.0,
        }
    }

    fn verteile_hoehen(
        &mut self,
        knoten: &Knoten,
        rect: Rechteck,
        umgebung: &BTreeMap<String, Wert>,
    ) -> Vec<f32> {
        let abstand = knoten
            .eigenschaften
            .iter()
            .find(|e| e.name == "abstand")
            .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
            .and_then(|w| w.als_zahl())
            .unwrap_or(12.0) as f32;
        let n = knoten.kinder.len();
        let verfuegbar = rect.hoehe - abstand * n.saturating_sub(1) as f32;
        let mut hoehen = Vec::with_capacity(n);
        let mut gewichte = Vec::new();
        for k in &knoten.kinder {
            let gewicht = k
                .eigenschaften
                .iter()
                .find(|e| e.name == "anteil")
                .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
                .and_then(|w| w.als_zahl())
                .unwrap_or(0.0) as f32;
            let h = if gewicht > 0.0 {
                0.0
            } else {
                self.natuerliche_hoehe(k, rect.breite, umgebung)
            };
            hoehen.push(h);
            gewichte.push(gewicht);
        }
        let summe: f32 = hoehen.iter().sum();
        let rest = (verfuegbar - summe).max(0.0);
        let gewicht_summe: f32 = gewichte.iter().sum();
        if rest > 0.0 && gewicht_summe > 0.0 {
            for (h, g) in hoehen.iter_mut().zip(&gewichte) {
                if *g > 0.0 {
                    *h = rest * g / gewicht_summe;
                }
            }
        } else if rest > 0.0 && n > 0 {
            // Ohne Gewichte bleibt der Rest ungenutzt; Inhalte oben ausrichten.
        }
        hoehen
    }

    fn verteile_breiten(
        &mut self,
        knoten: &Knoten,
        rect: Rechteck,
        umgebung: &BTreeMap<String, Wert>,
    ) -> Vec<f32> {
        let abstand = knoten
            .eigenschaften
            .iter()
            .find(|e| e.name == "abstand")
            .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
            .and_then(|w| w.als_zahl())
            .unwrap_or(12.0) as f32;
        let n = knoten.kinder.len();
        let verfuegbar = rect.breite - abstand * n.saturating_sub(1) as f32;
        let mut breiten = Vec::with_capacity(n);
        let mut gewichte = Vec::new();
        for k in &knoten.kinder {
            let explizit = k
                .eigenschaften
                .iter()
                .find(|e| e.name == "breite")
                .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
                .and_then(|w| w.als_zahl());
            let gewicht = k
                .eigenschaften
                .iter()
                .find(|e| e.name == "anteil")
                .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
                .and_then(|w| w.als_zahl())
                .unwrap_or(0.0) as f32;
            let b = explizit.map(|z| z as f32).unwrap_or_else(|| {
                if gewicht > 0.0 {
                    0.0
                } else {
                    self.natuerliche_breite(k, umgebung)
                }
            }) as f32;
            breiten.push(b);
            gewichte.push(gewicht);
        }
        let summe: f32 = breiten.iter().sum();
        let mut rest = (verfuegbar - summe).max(0.0);
        let gewicht_summe: f32 = gewichte.iter().sum();
        if rest > 0.0 && gewicht_summe > 0.0 {
            for (b, g) in breiten.iter_mut().zip(&gewichte) {
                if *g > 0.0 {
                    *b = rest * g / gewicht_summe;
                }
            }
        } else if rest > 0.0 {
            let ohne = breiten.iter().filter(|b| **b <= 0.0).count();
            if ohne > 0 {
                let anteil = rest / ohne as f32;
                for b in &mut breiten {
                    if *b <= 0.0 {
                        *b = anteil;
                    }
                }
            } else {
                let _ = &mut rest;
            }
        }
        breiten
    }

    fn natuerliche_breite(&mut self, knoten: &Knoten, umgebung: &BTreeMap<String, Wert>) -> f32 {
        if let Some(b) = knoten
            .eigenschaften
            .iter()
            .find(|e| e.name == "breite")
            .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
            .and_then(|w| w.als_zahl())
        {
            return b as f32;
        }
        match &knoten.art {
            Knotenart::Steuer(Steuertyp::Schrift) => {
                let text = knoten
                    .eigenschaften
                    .iter()
                    .find(|e| e.name == "inhalt")
                    .and_then(|e| werte(&e.wert, &Umgebung::neu(umgebung)).ok())
                    .map(|w| w.als_text())
                    .unwrap_or_default();
                self.schrift.breite(&text, 16.0) + 4.0
            }
            Knotenart::Steuer(Steuertyp::Taste) => 120.0,
            Knotenart::Steuer(Steuertyp::Kaestchen | Steuertyp::Schalter) => 180.0,
            Knotenart::Steuer(Steuertyp::Schieber) => 240.0,
            Knotenart::Steuer(Steuertyp::Auswahl) => 240.0,
            Knotenart::Steuer(
                Steuertyp::Eingabe | Steuertyp::Kennwort | Steuertyp::Suche | Steuertyp::Zahl,
            ) => 240.0,
            Knotenart::Steuer(Steuertyp::Tabelle) => 640.0,
            Knotenart::Steuer(Steuertyp::Diagramm) => 520.0,
            _ => 200.0,
        }
    }

    pub fn treffer_erfassen(&mut self, element: &AngeordnetesElement) {
        self.treffer.push(Treffer {
            id: element.id.clone(),
            name: element.name.clone(),
            eigenschaften: element.eigenschaften.clone(),
            rect: element.rect,
            art: element.art.clone(),
            wert_zustand: element.wert_zustand.clone(),
            ereignisse: element.ereignisse.clone(),
            umgebung: element.umgebung.clone(),
        });
        for k in &element.kinder {
            self.treffer_erfassen(k);
        }
    }

    pub fn setze_zustand(&mut self, name: &str, wert: Wert) {
        self.zustand.insert(name.to_string(), wert);
    }

    pub fn klicke(&mut self, id: &str) -> Result<(), String> {
        let treffer = self.treffer.iter().find(|t| t.id == id).cloned();
        if let Some(t) = treffer {
            self.fuehre_ereignis(&t, "drücken")
        } else {
            Err(format!(
                "Kein Steuerelement mit der Kennung „{id}“ gefunden."
            ))
        }
    }

    pub fn verarbeite_maus(&mut self) {
        self.treffer.reverse();
        let (x, y) = self.zeiger;
        let treffer = self.treffer.iter().find(|t| t.rect.enthaelt(x, y)).cloned();
        self.treffer.reverse();
        if let Some(t) = treffer {
            if self.maus_gedrueckt
                && matches!(
                    t.art,
                    Knotenart::Steuer(
                        Steuertyp::Eingabe
                            | Steuertyp::Kennwort
                            | Steuertyp::Suche
                            | Steuertyp::Zahl
                            | Steuertyp::Mehrzeilig
                    )
                )
            {
                self.fokus = Some(t.id.clone());
            } else if self.maus_gedrueckt {
                self.fokus = None;
            }
            if self.maus_gedrueckt
                && matches!(
                    t.art,
                    Knotenart::Steuer(
                        Steuertyp::Taste
                            | Steuertyp::Kaestchen
                            | Steuertyp::Schalter
                            | Steuertyp::Schieber
                            | Steuertyp::Auswahl
                    )
                )
            {
                self.schalte_steuerelement(&t);
                if let Err(e) = self.fuehre_ereignis(&t, "drücken") {
                    self.fehler = Some(e);
                }
            }
            if self.maus_gedrueckt && matches!(t.art, Knotenart::Steuer(Steuertyp::Tabelle)) {
                self.tabelle_klick(&t);
            }
        }
    }

    fn schalte_steuerelement(&mut self, t: &Treffer) {
        let Some(ziel) = t.wert_zustand.clone() else {
            return;
        };
        match t.art {
            Knotenart::Steuer(Steuertyp::Kaestchen | Steuertyp::Schalter) => {
                let alt = self
                    .zustand
                    .get(&ziel)
                    .and_then(Wert::als_bool)
                    .unwrap_or(false);
                self.zustand.insert(ziel, Wert::Wahrheit(!alt));
                let _ = self.fuehre_ereignis(t, "ändern");
            }
            Knotenart::Steuer(Steuertyp::Auswahl) => {
                let optionen: Vec<String> = t
                    .eigenschaften
                    .get("optionen")
                    .and_then(|w| {
                        w.als_folge()
                            .map(|f| f.iter().map(Wert::als_text).collect())
                    })
                    .unwrap_or_default();
                if !optionen.is_empty() {
                    let alt = self
                        .zustand
                        .get(&ziel)
                        .map(Wert::als_text)
                        .unwrap_or_default();
                    let index = optionen.iter().position(|o| o == &alt).unwrap_or(0);
                    let neu = optionen[(index + 1) % optionen.len()].clone();
                    self.zustand.insert(ziel, Wert::Schrift(neu));
                    let _ = self.fuehre_ereignis(t, "ändern");
                }
            }
            Knotenart::Steuer(Steuertyp::Schieber) => {
                let anteil = ((self.zeiger.0 - t.rect.x) / t.rect.breite.max(1.0)).clamp(0.0, 1.0);
                let wert = (anteil * 100.0).round() as i64;
                self.zustand.insert(ziel, Wert::Ganz(wert));
                let _ = self.fuehre_ereignis(t, "ändern");
            }
            _ => {}
        }
    }

    fn tabelle_klick(&mut self, t: &Treffer) {
        if !t.rect.enthaelt(self.zeiger.0, self.zeiger.1) {
            return;
        }
        if self.zeiger.1 > t.rect.y + 38.0 {
            return;
        }
        let felder: Vec<String> = t
            .eigenschaften
            .get("felder")
            .and_then(|w| {
                w.als_folge()
                    .map(|f| f.iter().map(Wert::als_text).collect())
            })
            .unwrap_or_default();
        let anzahl = felder.len().max(1);
        let breiten: Vec<f32> = t
            .eigenschaften
            .get("breiten")
            .and_then(|w| {
                w.als_folge().map(|f| {
                    f.iter()
                        .map(|x| x.als_zahl().unwrap_or(0.0) as f32)
                        .collect::<Vec<_>>()
                })
            })
            .filter(|b| b.len() == anzahl)
            .unwrap_or_else(|| vec![t.rect.breite / anzahl as f32; anzahl]);
        let mut x = t.rect.x;
        for (i, feld) in felder.iter().enumerate() {
            let breite = breiten.get(i).copied().unwrap_or(0.0);
            if self.zeiger.0 >= x && self.zeiger.0 <= x + breite {
                let eintrag = self
                    .sortierung
                    .entry(t.id.clone())
                    .or_insert((feld.clone(), true));
                if eintrag.0 == *feld {
                    eintrag.1 = !eintrag.1;
                } else {
                    *eintrag = (feld.clone(), true);
                }
                break;
            }
            x += breite;
        }
    }

    fn fuehre_ereignis(&mut self, t: &Treffer, name: &str) -> Result<(), String> {
        let ereignisse: Vec<Ereignis> = t
            .ereignisse
            .iter()
            .filter(|e| e.name == name)
            .cloned()
            .collect();
        for e in ereignisse {
            self.fuehre_aktionen(&e.aktionen, &t.umgebung)?;
        }
        Ok(())
    }

    pub fn leite_tastatur(&mut self, eingabe: &str, enter: bool, backspace: bool) {
        if self.fokus.is_none() && (!eingabe.is_empty() || backspace) {
            self.fokus_weiter();
        }
        let Some(fokus) = self.fokus.clone() else {
            return;
        };
        let treffer = self.treffer.iter().find(|t| t.id == fokus).cloned();
        let Some(t) = treffer else {
            return;
        };
        if matches!(t.art, Knotenart::Steuer(Steuertyp::Taste)) {
            if enter {
                self.schalte_steuerelement(&t);
                if let Err(e) = self.fuehre_ereignis(&t, "drücken") {
                    self.fehler = Some(e);
                }
            }
            return;
        }
        let Some(ziel) = t.wert_zustand.clone() else {
            return;
        };
        let mut text = self
            .zustand
            .get(&ziel)
            .map(|w| w.als_text())
            .unwrap_or_default();
        if backspace {
            text.pop();
        }
        text.push_str(eingabe);
        self.zustand.insert(ziel, Wert::Schrift(text));
        if !eingabe.is_empty() || backspace {
            if let Err(e) = self.fuehre_ereignis(&t, "ändern") {
                self.fehler = Some(e);
            }
        }
        if enter {
            if let Err(e) = self.fuehre_ereignis(&t, "absenden") {
                self.fehler = Some(e);
            }
            let _ = self.starte_ereignis("tastendruck");
        }
    }

    pub fn seite_hintergrund(&self) -> Farbe {
        self.eigenschaft_seite("hintergrund")
            .and_then(|w| match w {
                Wert::Farbe(f) => Some(f),
                _ => None,
            })
            .unwrap_or(Farbe::neu(246.0, 247.0, 250.0, 255.0))
    }

    pub fn scrollen(&mut self, dy: f32) {
        let (x, y) = self.zeiger;
        let ziel = self
            .treffer
            .iter()
            .rev()
            .find(|t| {
                t.rect.enthaelt(x, y) && matches!(t.art, Knotenart::Steuer(Steuertyp::Tabelle))
            })
            .map(|t| t.id.clone());
        if let Some(id) = ziel {
            let eintrag = self.scroll.entry(id).or_insert(0.0);
            *eintrag = (*eintrag + dy).max(0.0);
        }
    }

    /// Tab bewegt den Fokus zwischen editierbaren Eingabefeldern.
    pub fn fokus_weiter(&mut self) {
        let ziele: Vec<String> = self
            .treffer
            .iter()
            .filter(|t| {
                matches!(
                    t.art,
                    Knotenart::Steuer(
                        Steuertyp::Eingabe
                            | Steuertyp::Kennwort
                            | Steuertyp::Suche
                            | Steuertyp::Zahl
                            | Steuertyp::Mehrzeilig
                            | Steuertyp::Taste
                    )
                )
            })
            .map(|t| t.id.clone())
            .collect();
        if ziele.is_empty() {
            return;
        }
        let naechster = match self.fokus.as_ref().and_then(|f| ziele.iter().position(|z| z == f)) {
            Some(i) => ziele[(i + 1) % ziele.len()].clone(),
            None => ziele[0].clone(),
        };
        self.fokus = Some(naechster);
    }

    /// Schreibt Adressleisteneingaben in das erste editierbare Feld.
    pub fn inaktive_eingabe(&mut self, text: &str) -> Result<(), String> {
        let ziel = self
            .treffer
            .iter()
            .find(|t| {
                matches!(
                    t.art,
                    Knotenart::Steuer(Steuertyp::Eingabe | Steuertyp::Suche)
                ) && t.wert_zustand.is_some()
            })
            .and_then(|t| t.wert_zustand.clone());
        if let Some(name) = ziel {
            self.zustand.insert(name, Wert::Schrift(text.to_string()));
        }
        Ok(())
    }

    pub fn warte_auf_netz(&mut self, dauer: Duration) {
        let start = Instant::now();
        while start.elapsed() < dauer {
            self.verarbeite_netz();
            self.tick_pruefen();
            std::thread::sleep(Duration::from_millis(15));
        }
    }
}

pub fn zeichne(laufzeit: &mut Laufzeit, breite: u32, hoehe: u32) -> Pixmap {
    let mut pixmap = Pixmap::new(breite, hoehe).expect("Pixmap");
    crate::raster::rechteck(
        &mut pixmap,
        Rechteck::neu(0.0, 0.0, breite as f32, hoehe as f32),
        laufzeit.seite_hintergrund(),
    );
    laufzeit.treffer.clear();
    let elemente = laufzeit.layout(breite as f32, hoehe as f32);
    for seite in &elemente {
        laufzeit.treffer_erfassen(seite);
        zeichne_element(
            laufzeit,
            &mut pixmap,
            seite,
            Rechteck::neu(0.0, 0.0, breite as f32, hoehe as f32),
        );
    }
    if let Some(fehler) = &laufzeit.fehler {
        let box_ = Rechteck::neu(16.0, hoehe as f32 - 54.0, breite as f32 - 32.0, 38.0);
        crate::raster::rundrechteck(&mut pixmap, box_, 8.0, Farbe::neu(190.0, 42.0, 52.0, 245.0));
        laufzeit.schrift.schreibe(
            &mut pixmap,
            &format!("Fehler: {fehler}"),
            box_.x + 14.0,
            box_.y + 9.0,
            15.0,
            Farbe::neu(255.0, 255.0, 255.0, 255.0),
            box_,
        );
    }
    pixmap
}

fn zeichne_element(
    laufzeit: &mut Laufzeit,
    pixmap: &mut Pixmap,
    el: &AngeordnetesElement,
    clip: Rechteck,
) {
    let sichtbar = laufzeit
        .style_wert(el, "sichtbar", false)
        .and_then(|w| w.als_bool())
        .unwrap_or(true);
    if !sichtbar {
        return;
    }
    let hover = el.rect.enthaelt(laufzeit.zeiger.0, laufzeit.zeiger.1);
    let hintergrund = laufzeit.farbe_wert(
        el,
        "hintergrund",
        Farbe::neu(255.0, 255.0, 255.0, 0.0),
        hover,
    );
    let vordergrund = laufzeit.farbe_wert(
        el,
        "vordergrund",
        Farbe::neu(32.0, 38.0, 48.0, 255.0),
        false,
    );
    let rundung = laufzeit.zahl_wert(el, "rundung", 0.0);
    let innen = laufzeit.zahl_wert(el, "innenraum", 0.0);
    let clip = clip.schneiden(&el.rect);
    if clip.breite <= 0.0 || clip.hoehe <= 0.0 {
        return;
    }
    if hintergrund.alpha > 0 {
        if rundung > 0.0 {
            crate::raster::rundrechteck(pixmap, el.rect, rundung, hintergrund);
        } else {
            crate::raster::rechteck(pixmap, el.rect, hintergrund);
        }
    }
    match &el.art {
        Knotenart::Steuer(Steuertyp::Schrift) => {
            let text = laufzeit.text_wert(el, "inhalt", "");
            let g = laufzeit.zahl_wert(el, "schriftgröße", 16.0);
            laufzeit.schrift.schreibe(
                pixmap,
                &text,
                el.rect.x + innen + 2.0,
                el.rect.y + 4.0,
                g,
                vordergrund,
                clip,
            );
        }
        Knotenart::Steuer(Steuertyp::Taste) => {
            let hat_fokus = laufzeit.fokus.as_deref() == Some(el.id.as_str());
            let text = laufzeit.text_wert(el, "inhalt", "");
            let bg = if hover {
                laufzeit.farbe_wert(
                    el,
                    "hintergrund",
                    Farbe::neu(35.0, 94.0, 170.0, 255.0),
                    true,
                )
            } else {
                laufzeit.farbe_wert(
                    el,
                    "hintergrund",
                    Farbe::neu(35.0, 94.0, 170.0, 255.0),
                    false,
                )
            };
            let radius = rundung.max(7.0);
            crate::raster::rundrechteck(pixmap, el.rect, radius, bg);
            if hat_fokus {
                crate::raster::umrandung(
                    pixmap,
                    el.rect,
                    radius,
                    2.0,
                    Farbe::neu(255.0, 214.0, 102.0, 255.0),
                );
            }
            let fg = laufzeit.farbe_wert(
                el,
                "vordergrund",
                Farbe::neu(255.0, 255.0, 255.0, 255.0),
                false,
            );
            let b = laufzeit.schrift.breite(&text, 16.0);
            laufzeit.schrift.schreibe(
                pixmap,
                &text,
                el.rect.x + (el.rect.breite - b) / 2.0,
                el.rect.y + (el.rect.hoehe - laufzeit.schrift.zeilenhoehe(16.0)) / 2.0,
                16.0,
                fg,
                el.rect,
            );
        }
        Knotenart::Steuer(
            Steuertyp::Eingabe
            | Steuertyp::Kennwort
            | Steuertyp::Suche
            | Steuertyp::Zahl
            | Steuertyp::Mehrzeilig,
        ) => {
            let fokus = laufzeit.fokus.as_deref() == Some(el.id.as_str());
            let rahmen = if fokus {
                Farbe::neu(35.0, 94.0, 170.0, 255.0)
            } else {
                Farbe::neu(205.0, 210.0, 220.0, 255.0)
            };
            crate::raster::rundrechteck(
                pixmap,
                el.rect,
                rundung.max(6.0),
                Farbe::neu(255.0, 255.0, 255.0, 255.0),
            );
            crate::raster::umrandung(
                pixmap,
                el.rect,
                rundung.max(6.0),
                if fokus { 2.0 } else { 1.0 },
                rahmen,
            );
            let wert = laufzeit
                .style_wert(el, "wert", false)
                .map(|w| w.als_text())
                .unwrap_or_default();
            let geheim = matches!(el.art, Knotenart::Steuer(Steuertyp::Kennwort));
            let wert_leer = wert.is_empty();
            let anzeige = if wert_leer {
                laufzeit.text_wert(el, "platzhalter", "")
            } else if geheim {
                "•".repeat(wert.chars().count())
            } else {
                wert
            };
            let fg = if anzeige.is_empty() || (wert_leer && !geheim) {
                Farbe::neu(145.0, 150.0, 160.0, 255.0)
            } else {
                vordergrund
            };
            laufzeit.schrift.schreibe(
                pixmap,
                &anzeige,
                el.rect.x + 12.0,
                el.rect.y + (el.rect.hoehe - laufzeit.schrift.zeilenhoehe(16.0)) / 2.0,
                16.0,
                fg,
                el.rect,
            );
            if fokus {
                let cursor_x = el.rect.x + 12.0 + laufzeit.schrift.breite(&anzeige, 16.0) + 1.0;
                crate::raster::linie(
                    pixmap,
                    cursor_x,
                    el.rect.y + 10.0,
                    cursor_x,
                    el.rect.unten() - 10.0,
                    1.5,
                    Farbe::neu(35.0, 94.0, 170.0, 255.0),
                );
            }
        }
        Knotenart::Steuer(Steuertyp::Kaestchen) => {
            let aktiv = laufzeit
                .style_wert(el, "wert", false)
                .and_then(|w| w.als_bool())
                .unwrap_or(false);
            let box_ = Rechteck::neu(el.rect.x, el.rect.y + 4.0, 22.0, 22.0);
            crate::raster::rundrechteck(pixmap, box_, 4.0, Farbe::neu(255.0, 255.0, 255.0, 255.0));
            crate::raster::umrandung(
                pixmap,
                box_,
                4.0,
                1.5,
                Farbe::neu(150.0, 160.0, 178.0, 255.0),
            );
            if aktiv {
                crate::raster::rundrechteck(
                    pixmap,
                    box_.innen(4.0),
                    2.0,
                    Farbe::neu(35.0, 94.0, 170.0, 255.0),
                );
            }
            let text = laufzeit.text_wert(el, "inhalt", "");
            laufzeit.schrift.schreibe(
                pixmap,
                &text,
                el.rect.x + 32.0,
                el.rect.y + 4.0,
                15.0,
                vordergrund,
                clip,
            );
        }
        Knotenart::Steuer(Steuertyp::Schalter) => {
            let aktiv = laufzeit
                .style_wert(el, "wert", false)
                .and_then(|w| w.als_bool())
                .unwrap_or(false);
            let track = Rechteck::neu(el.rect.x, el.rect.y + 6.0, 46.0, 22.0);
            let bg = if aktiv {
                Farbe::neu(35.0, 94.0, 170.0, 255.0)
            } else {
                Farbe::neu(200.0, 205.0, 214.0, 255.0)
            };
            crate::raster::rundrechteck(pixmap, track, 11.0, bg);
            let kx = if aktiv {
                track.rechts() - 11.0
            } else {
                track.x + 11.0
            };
            crate::raster::kreis(
                pixmap,
                kx,
                track.y + 11.0,
                9.0,
                Farbe::neu(255.0, 255.0, 255.0, 255.0),
            );
            let text = laufzeit.text_wert(el, "inhalt", "");
            laufzeit.schrift.schreibe(
                pixmap,
                &text,
                el.rect.x + 56.0,
                el.rect.y + 7.0,
                15.0,
                vordergrund,
                clip,
            );
        }
        Knotenart::Steuer(Steuertyp::Schieber) => {
            let wert = laufzeit
                .style_wert(el, "wert", false)
                .and_then(|w| w.als_zahl())
                .unwrap_or(0.0)
                .clamp(0.0, 100.0) as f32;
            let track_y = el.rect.y + 18.0;
            crate::raster::rundrechteck(
                pixmap,
                Rechteck::neu(el.rect.x, track_y, el.rect.breite, 6.0),
                3.0,
                Farbe::neu(215.0, 220.0, 229.0, 255.0),
            );
            let x = el.rect.x + el.rect.breite * (wert / 100.0);
            crate::raster::kreis(
                pixmap,
                x,
                track_y + 3.0,
                9.0,
                Farbe::neu(35.0, 94.0, 170.0, 255.0),
            );
        }
        Knotenart::Steuer(Steuertyp::Auswahl) => {
            crate::raster::rundrechteck(
                pixmap,
                el.rect,
                rundung.max(6.0),
                Farbe::neu(255.0, 255.0, 255.0, 255.0),
            );
            crate::raster::umrandung(
                pixmap,
                el.rect,
                rundung.max(6.0),
                1.0,
                Farbe::neu(205.0, 210.0, 220.0, 255.0),
            );
            let text = laufzeit
                .style_wert(el, "wert", false)
                .map(|w| w.als_text())
                .unwrap_or_default();
            laufzeit.schrift.schreibe(
                pixmap,
                &text,
                el.rect.x + 12.0,
                el.rect.y + (el.rect.hoehe - laufzeit.schrift.zeilenhoehe(15.0)) / 2.0,
                15.0,
                vordergrund,
                el.rect,
            );
            laufzeit.schrift.schreibe(
                pixmap,
                "▾",
                el.rect.rechts() - 22.0,
                el.rect.y + (el.rect.hoehe - laufzeit.schrift.zeilenhoehe(15.0)) / 2.0,
                15.0,
                Farbe::neu(100.0, 108.0, 120.0, 255.0),
                el.rect,
            );
        }
        Knotenart::Steuer(Steuertyp::Tabelle) => {
            zeichne_tabelle(laufzeit, pixmap, el, vordergrund, hover)
        }
        Knotenart::Steuer(Steuertyp::Diagramm) => {
            zeichne_diagramm(laufzeit, pixmap, el, vordergrund)
        }
        Knotenart::Steuer(Steuertyp::Karte) => {
            if rundung <= 0.0 {
                crate::raster::rundrechteck(
                    pixmap,
                    el.rect,
                    12.0,
                    Farbe::neu(255.0, 255.0, 255.0, 255.0),
                );
            }
            if let Some(titel) = laufzeit.style_wert(el, "titel", false) {
                laufzeit.schrift.schreibe(
                    pixmap,
                    &titel.als_text(),
                    el.rect.x + innen + 2.0,
                    el.rect.y + 12.0,
                    18.0,
                    vordergrund,
                    clip,
                );
            }
            for kind in &el.kinder {
                zeichne_element(laufzeit, pixmap, kind, clip);
            }
        }
        Knotenart::Steuer(Steuertyp::Fortschritt) => {
            let wert = laufzeit
                .style_wert(el, "wert", false)
                .and_then(|w| w.als_zahl())
                .unwrap_or(0.0) as f32;
            let max = laufzeit
                .style_wert(el, "maximum", false)
                .and_then(|w| w.als_zahl())
                .unwrap_or(100.0) as f32;
            let anteil = (wert / max.max(1.0)).clamp(0.0, 1.0);
            crate::raster::rundrechteck(
                pixmap,
                el.rect,
                el.rect.hoehe / 2.0,
                Farbe::neu(225.0, 229.0, 236.0, 255.0),
            );
            let mut vordergrund = vordergrund;
            vordergrund = Farbe::neu(35.0, 94.0, 170.0, 255.0);
            crate::raster::rundrechteck(
                pixmap,
                Rechteck::neu(el.rect.x, el.rect.y, el.rect.breite * anteil, el.rect.hoehe),
                el.rect.hoehe / 2.0,
                vordergrund,
            );
        }
        Knotenart::Steuer(Steuertyp::Trennlinie) => {
            crate::raster::rechteck(pixmap, el.rect, Farbe::neu(220.0, 224.0, 230.0, 255.0));
        }
        Knotenart::Steuer(Steuertyp::Ladeanzeige) => {
            let text = laufzeit.text_wert(el, "inhalt", "加载中 …");
            laufzeit.schrift.schreibe(
                pixmap,
                &text,
                el.rect.x + 12.0,
                el.rect.y + 28.0,
                16.0,
                Farbe::neu(90.0, 100.0, 120.0, 255.0),
                clip,
            );
        }
        Knotenart::Steuer(Steuertyp::Leerzustand) => {
            let text = laufzeit.text_wert(el, "inhalt", "暂无数据");
            let b = laufzeit.schrift.breite(&text, 16.0);
            laufzeit.schrift.schreibe(
                pixmap,
                &text,
                el.rect.x + (el.rect.breite - b) / 2.0,
                el.rect.y + 36.0,
                16.0,
                Farbe::neu(130.0, 138.0, 150.0, 255.0),
                clip,
            );
        }
        Knotenart::Steuer(Steuertyp::Bild) => {
            crate::raster::rundrechteck(
                pixmap,
                el.rect,
                8.0,
                Farbe::neu(232.0, 235.0, 240.0, 255.0),
            );
            laufzeit.schrift.schreibe(
                pixmap,
                "[图片]",
                el.rect.x + 12.0,
                el.rect.y + 12.0,
                15.0,
                Farbe::neu(120.0, 128.0, 140.0, 255.0),
                clip,
            );
        }
        _ => {}
    }
    if !matches!(el.art, Knotenart::Steuer(Steuertyp::Karte)) {
        for kind in &el.kinder {
            zeichne_element(laufzeit, pixmap, kind, clip);
        }
    }
}

fn zeichne_tabelle(
    laufzeit: &mut Laufzeit,
    pixmap: &mut Pixmap,
    el: &AngeordnetesElement,
    vordergrund: Farbe,
    _hover: bool,
) {
    let spalten: Vec<String> = laufzeit
        .style_wert(el, "spalten", false)
        .and_then(|w| {
            w.als_folge()
                .map(|f| f.iter().map(Wert::als_text).collect())
        })
        .unwrap_or_default();
    let felder: Vec<String> = laufzeit
        .style_wert(el, "felder", false)
        .and_then(|w| {
            w.als_folge()
                .map(|f| f.iter().map(Wert::als_text).collect())
        })
        .unwrap_or_default();
    let mut zeilen: Vec<BTreeMap<String, Wert>> = laufzeit
        .style_wert(el, "zeilen", false)
        .and_then(|w| w.als_folge().map(|f| f.to_vec()))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|w| match w {
            Wert::Objekt(o) => Some(o),
            _ => None,
        })
        .collect();
    if let Some((feld, auf)) = laufzeit.sortierung.get(&el.id) {
        let feld = feld.clone();
        let auf = *auf;
        zeilen.sort_by(|a, b| {
            let x = a.get(&feld).map(Wert::als_text).unwrap_or_default();
            let y = b.get(&feld).map(Wert::als_text).unwrap_or_default();
            if auf { x.cmp(&y) } else { y.cmp(&x) }
        });
    }
    let spalten = if spalten.is_empty() {
        felder.clone()
    } else {
        spalten
    };
    let anzahl = spalten.len().max(1);
    let breiten: Vec<f32> = laufzeit
        .style_wert(el, "breiten", false)
        .and_then(|w| {
            w.als_folge().map(|f| {
                f.iter()
                    .map(|x| x.als_zahl().unwrap_or(0.0) as f32)
                    .collect::<Vec<_>>()
            })
        })
        .filter(|b| b.len() == anzahl)
        .unwrap_or_else(|| {
            let b = el.rect.breite / anzahl as f32;
            vec![b; anzahl]
        });
    let kopf_h = 38.0;
    let zeilen_h = 34.0;
    crate::raster::rundrechteck(
        pixmap,
        el.rect,
        10.0,
        Farbe::neu(255.0, 255.0, 255.0, 255.0),
    );
    crate::raster::umrandung(
        pixmap,
        el.rect,
        10.0,
        1.0,
        Farbe::neu(220.0, 224.0, 230.0, 255.0),
    );
    let kopf = Rechteck::neu(el.rect.x, el.rect.y, el.rect.breite, kopf_h);
    crate::raster::rundrechteck(
        pixmap,
        Rechteck::neu(kopf.x, kopf.y, kopf.breite, 12.0),
        10.0,
        Farbe::neu(242.0, 245.0, 249.0, 255.0),
    );
    crate::raster::rechteck(
        pixmap,
        Rechteck::neu(kopf.x, kopf.y + 6.0, kopf.breite, kopf.hoehe - 6.0),
        Farbe::neu(242.0, 245.0, 249.0, 255.0),
    );
    let mut x = el.rect.x;
    for (i, titel) in spalten.iter().enumerate() {
        let w = breiten
            .get(i)
            .copied()
            .unwrap_or(el.rect.breite / anzahl as f32);
        laufzeit.schrift.schreibe(
            pixmap,
            titel,
            x + 10.0,
            el.rect.y + 10.0,
            14.0,
            Farbe::neu(72.0, 82.0, 100.0, 255.0),
            Rechteck::neu(x, kopf.y, w, kopf.hoehe),
        );
        x += w;
    }
    let scroll = *laufzeit.scroll.get(&el.id).unwrap_or(&0.0);
    let sichtbar = ((el.rect.hoehe - kopf_h) / zeilen_h).floor().max(0.0) as usize;
    let start = (scroll / zeilen_h).floor().max(0.0) as usize;
    let mut y = el.rect.y + kopf_h;
    for (ri, zeile) in zeilen.iter().skip(start).take(sichtbar).enumerate() {
        if ri % 2 == 1 {
            crate::raster::rechteck(
                pixmap,
                Rechteck::neu(el.rect.x + 1.0, y, el.rect.breite - 2.0, zeilen_h),
                Farbe::neu(249.0, 250.0, 252.0, 255.0),
            );
        }
        let mut x = el.rect.x;
        for (i, feld) in felder.iter().enumerate() {
            let w = breiten
                .get(i)
                .copied()
                .unwrap_or(el.rect.breite / anzahl as f32);
            let text = zeile.get(feld).map(Wert::als_text).unwrap_or_default();
            laufzeit.schrift.schreibe(
                pixmap,
                &text,
                x + 10.0,
                y + 7.0,
                14.0,
                vordergrund,
                Rechteck::neu(x, y, w, zeilen_h),
            );
            x += w;
        }
        y += zeilen_h;
    }
    if zeilen.is_empty() {
        laufzeit.schrift.schreibe(
            pixmap,
            "暂无记录",
            el.rect.x + 16.0,
            el.rect.y + kopf_h + 18.0,
            15.0,
            Farbe::neu(140.0, 146.0, 158.0, 255.0),
            el.rect,
        );
    }
}

fn zeichne_gantt(
    laufzeit: &mut Laufzeit,
    pixmap: &mut Pixmap,
    el: &AngeordnetesElement,
    vordergrund: Farbe,
    daten: &[Wert],
    kategorie: &str,
    wertfeld: &str,
) {
    let titel = laufzeit.text_wert(el, "titel", "");
    if !titel.is_empty() {
        laufzeit.schrift.schreibe(
            pixmap,
            &titel,
            el.rect.x + 12.0,
            el.rect.y + 8.0,
            15.0,
            vordergrund,
            el.rect,
        );
    }
    let label_breite = 180.0f32;
    let plot = Rechteck::neu(
        el.rect.x + label_breite,
        el.rect.y + 36.0,
        el.rect.breite - label_breite - 20.0,
        el.rect.hoehe - 64.0,
    );
    let mut aufgaben = Vec::new();
    for d in daten {
        let Wert::Objekt(o) = d else { continue };
        let name = o.get(kategorie).map(Wert::als_text).unwrap_or_default();
        let start = o.get("start").and_then(|w| datum_tage(&w.als_text()));
        let ende = o
            .get("endet")
            .or_else(|| o.get("ende"))
            .and_then(|w| datum_tage(&w.als_text()));
        let fortschritt = o.get(wertfeld).and_then(|w| w.als_zahl()).unwrap_or(0.0).clamp(0.0, 100.0);
        if let (Some(s), Some(e)) = (start, ende) {
            aufgaben.push((name, s, e.max(s), fortschritt));
        }
    }
    if aufgaben.is_empty() {
        laufzeit.schrift.schreibe(
            pixmap,
            "暂无甘特数据（起止日期需为 YYYY-MM-DD）",
            plot.x + 10.0,
            plot.y + 10.0,
            14.0,
            Farbe::neu(140.0, 146.0, 158.0, 255.0),
            el.rect,
        );
        return;
    }
    let min = aufgaben.iter().map(|a| a.1).min().unwrap_or(0);
    let max = aufgaben.iter().map(|a| a.2).max().unwrap_or(min + 1);
    let spanne = (max - min).max(1) as f32;
    let zeilen_h = (plot.hoehe / aufgaben.len().max(1) as f32).clamp(24.0, 42.0);
    let palette = [
        Farbe::neu(35.0, 94.0, 170.0, 255.0),
        Farbe::neu(16.0, 148.0, 128.0, 255.0),
        Farbe::neu(232.0, 148.0, 28.0, 255.0),
        Farbe::neu(150.0, 84.0, 190.0, 255.0),
    ];
    for (i, (name, s, e, fortschritt)) in aufgaben.iter().enumerate() {
        let y = plot.y + i as f32 * zeilen_h + 4.0;
        laufzeit.schrift.schreibe(
            pixmap,
            name,
            el.rect.x + 6.0,
            y + 3.0,
            12.0,
            vordergrund,
            Rechteck::neu(el.rect.x, y, label_breite - 8.0, zeilen_h),
        );
        let x = plot.x + (*s - min) as f32 / spanne * plot.breite;
        let w = ((*e - *s).max(1) as f32 / spanne * plot.breite).max(4.0);
        let balken = Rechteck::neu(x, y + 4.0, w.min(plot.rechts() - x), (zeilen_h - 10.0).max(8.0));
        crate::raster::rundrechteck(pixmap, balken, 4.0, palette[i % palette.len()]);
        let fortschritt_w = balken.breite * (*fortschritt as f32 / 100.0);
        if fortschritt_w > 1.0 {
            crate::raster::rundrechteck(
                pixmap,
                Rechteck::neu(balken.x, balken.y, fortschritt_w, balken.hoehe),
                4.0,
                Farbe::neu(255.0, 255.0, 255.0, 110.0),
            );
        }
    }
    crate::raster::linie(
        pixmap,
        plot.x,
        plot.unten(),
        plot.rechts(),
        plot.unten(),
        1.0,
        Farbe::neu(200.0, 205.0, 214.0, 255.0),
    );
    for i in 0..=4 {
        let x = plot.x + plot.breite * i as f32 / 4.0;
        crate::raster::linie(pixmap, x, plot.y, x, plot.unten(), 1.0, Farbe::neu(232.0, 235.0, 240.0, 255.0));
        let tag = min + ((max - min) * i / 4);
        laufzeit.schrift.schreibe(
            pixmap,
            &datum_aus_tagen(tag),
            x - 12.0,
            plot.unten() + 6.0,
            10.0,
            vordergrund,
            el.rect,
        );
    }
}

fn datum_tage(text: &str) -> Option<i64> {
    let tage: Vec<i64> = text.split('-').filter_map(|t| t.parse::<i64>().ok()).collect();
    if tage.len() != 3 {
        return None;
    }
    // Zivile Tagesnummer nach Howard Hinnant, ausreichend für Gantt-Abstände.
    let (mut y, m, d) = (tage[0], tage[1], tage[2]);
    if m <= 2 {
        y -= 1;
    }
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}


fn zeichne_diagramm(
    laufzeit: &mut Laufzeit,
    pixmap: &mut Pixmap,
    el: &AngeordnetesElement,
    vordergrund: Farbe,
) {
    let art = laufzeit.text_wert(el, "art", "saeule");
    let daten: Vec<Wert> = laufzeit
        .style_wert(el, "daten", false)
        .and_then(|w| w.als_folge().map(|f| f.to_vec()))
        .unwrap_or_default();
    let kategorie = laufzeit.text_wert(el, "kategorie", "bezeichnung");
    let wertfeld = laufzeit.text_wert(el, "wertfeld", "bestand");
    let titel = laufzeit.text_wert(el, "titel", "");
    if art == "gantt" {
        zeichne_gantt(laufzeit, pixmap, el, vordergrund, &daten, &kategorie, &wertfeld);
        return;
    }
    let label_breite = if art == "balken" { 130.0 } else { 36.0 };
    let plot = Rechteck::neu(
        el.rect.x + label_breite + 8.0,
        el.rect.y + 36.0,
        el.rect.breite - label_breite - 24.0,
        el.rect.hoehe - 64.0,
    );
    if !titel.is_empty() {
        laufzeit.schrift.schreibe(
            pixmap,
            &titel,
            el.rect.x + 12.0,
            el.rect.y + 8.0,
            15.0,
            vordergrund,
            el.rect,
        );
    }
    crate::raster::linie(
        pixmap,
        plot.x,
        plot.unten(),
        plot.rechts(),
        plot.unten(),
        1.0,
        Farbe::neu(200.0, 205.0, 214.0, 255.0),
    );
    crate::raster::linie(
        pixmap,
        plot.x,
        plot.y,
        plot.x,
        plot.unten(),
        1.0,
        Farbe::neu(200.0, 205.0, 214.0, 255.0),
    );
    let werte: Vec<(String, f64)> = daten
        .iter()
        .filter_map(|d| {
            let o = match d {
                Wert::Objekt(o) => o,
                _ => return None,
            };
            let k = o.get(&kategorie)?.als_text();
            let v = o.get(&wertfeld)?.als_zahl()?;
            Some((k, v))
        })
        .collect();
    if werte.is_empty() {
        laufzeit.schrift.schreibe(
            pixmap,
            "暂无图表数据",
            plot.x + 10.0,
            plot.y + 10.0,
            14.0,
            Farbe::neu(140.0, 146.0, 158.0, 255.0),
            el.rect,
        );
        return;
    }
    let max = werte
        .iter()
        .map(|(_, v)| *v)
        .fold(0.0f64, f64::max)
        .max(1.0);
    let palette = [
        Farbe::neu(35.0, 94.0, 170.0, 255.0),
        Farbe::neu(16.0, 148.0, 128.0, 255.0),
        Farbe::neu(232.0, 148.0, 28.0, 255.0),
        Farbe::neu(150.0, 84.0, 190.0, 255.0),
        Farbe::neu(220.0, 80.0, 90.0, 255.0),
        Farbe::neu(80.0, 160.0, 210.0, 255.0),
    ];
    match art.as_str() {
        "balken" => {
            let h = (plot.hoehe / werte.len() as f32).min(42.0);
            for (i, (name, v)) in werte.iter().enumerate() {
                let y = plot.y + i as f32 * (h + 8.0);
                let w = (v / max) as f32 * plot.breite;
                laufzeit.schrift.schreibe(
                    pixmap,
                    name,
                    el.rect.x + 4.0,
                    y + 2.0,
                    12.0,
                    vordergrund,
                    Rechteck::neu(el.rect.x, y, label_breite, h),
                );
                crate::raster::rundrechteck(
                    pixmap,
                    Rechteck::neu(plot.x, y + 2.0, w, h - 4.0),
                    3.0,
                    palette[i % palette.len()],
                );
            }
        }
        "linie" | "punkte" | "fläche" | "flaeche" => {
            let schritt = if werte.len() > 1 {
                plot.breite / (werte.len() - 1) as f32
            } else {
                0.0
            };
            let punkte: Vec<(f32, f32)> = werte
                .iter()
                .enumerate()
                .map(|(i, (_, v))| {
                    let x = plot.x + i as f32 * schritt;
                    let y = plot.unten() - (*v / max) as f32 * plot.hoehe;
                    (x, y)
                })
                .collect();
            if art == "fläche" || art == "flaeche" {
                for i in 1..punkte.len() {
                    let mut pfad = tiny_skia::PathBuilder::new();
                    pfad.move_to(punkte[i - 1].0, plot.unten());
                    pfad.line_to(punkte[i - 1].0, punkte[i - 1].1);
                    pfad.line_to(punkte[i].0, punkte[i].1);
                    pfad.line_to(punkte[i].0, plot.unten());
                    pfad.close();
                    if let Some(path) = pfad.finish() {
                        let mut paint = tiny_skia::Paint::default();
                        paint.set_color(crate::raster::farbe(Farbe::neu(35.0, 94.0, 170.0, 70.0)));
                        pixmap.fill_path(
                            &path,
                            &paint,
                            tiny_skia::FillRule::Winding,
                            tiny_skia::Transform::identity(),
                            None,
                        );
                    }
                }
            }
            for i in 1..punkte.len() {
                crate::raster::linie(
                    pixmap,
                    punkte[i - 1].0,
                    punkte[i - 1].1,
                    punkte[i].0,
                    punkte[i].1,
                    2.0,
                    palette[0],
                );
            }
            for (i, (x, y)) in punkte.iter().enumerate() {
                crate::raster::kreis(pixmap, *x, *y, 3.5, palette[0]);
                if i % ((werte.len() / 6).max(1)) == 0 {
                    laufzeit.schrift.schreibe(
                        pixmap,
                        &werte[i].0,
                        *x - 20.0,
                        plot.unten() + 4.0,
                        10.0,
                        vordergrund,
                        Rechteck::neu(*x - 40.0, plot.unten() + 2.0, 80.0, 16.0),
                    );
                }
            }
        }
        "kreis" => {
            let summe: f64 = werte.iter().map(|(_, v)| *v).sum();
            let cx = plot.x + plot.breite / 2.0;
            let cy = plot.y + plot.hoehe / 2.0;
            let radius = plot.hoehe.min(plot.breite) / 2.0 - 8.0;
            let mut winkel = -std::f32::consts::FRAC_PI_2;
            for (i, (name, v)) in werte.iter().enumerate() {
                let anteil = (*v / summe.max(1.0)) as f32 * std::f32::consts::TAU;
                let ende = winkel + anteil;
                let mut pfad = tiny_skia::PathBuilder::new();
                pfad.move_to(cx, cy);
                pfad.line_to(cx + radius * winkel.cos(), cy + radius * winkel.sin());
                let schritte = ((anteil / 0.1).ceil() as usize).max(2);
                for s in 1..=schritte {
                    let a = winkel + anteil * s as f32 / schritte as f32;
                    pfad.line_to(cx + radius * a.cos(), cy + radius * a.sin());
                }
                pfad.close();
                if let Some(path) = pfad.finish() {
                    let mut paint = tiny_skia::Paint::default();
                    paint.set_color(crate::raster::farbe(palette[i % palette.len()]));
                    pixmap.fill_path(
                        &path,
                        &paint,
                        tiny_skia::FillRule::Winding,
                        tiny_skia::Transform::identity(),
                        None,
                    );
                }
                if i < 6 {
                    crate::raster::rechteck(
                        pixmap,
                        Rechteck::neu(plot.rechts() - 120.0, plot.y + i as f32 * 18.0, 10.0, 10.0),
                        palette[i % palette.len()],
                    );
                    laufzeit.schrift.schreibe(
                        pixmap,
                        name,
                        plot.rechts() - 104.0,
                        plot.y + i as f32 * 18.0,
                        10.0,
                        vordergrund,
                        el.rect,
                    );
                }
                winkel = ende;
            }
        }
        _ => {
            let b = plot.breite / werte.len().max(1) as f32;
            for (i, (name, v)) in werte.iter().enumerate() {
                let h = (*v / max) as f32 * plot.hoehe;
                crate::raster::rundrechteck(
                    pixmap,
                    Rechteck::neu(
                        plot.x + i as f32 * b + 6.0,
                        plot.unten() - h,
                        (b - 12.0).max(2.0),
                        h,
                    ),
                    3.0,
                    palette[i % palette.len()],
                );
                laufzeit.schrift.schreibe(
                    pixmap,
                    name,
                    plot.x + i as f32 * b + 2.0,
                    plot.unten() + 4.0,
                    10.0,
                    vordergrund,
                    Rechteck::neu(plot.x + i as f32 * b, plot.unten() + 2.0, b, 16.0),
                );
            }
        }
    }
}

fn datum_aus_tagen(tage: i64) -> String {
    let z = tage + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}
