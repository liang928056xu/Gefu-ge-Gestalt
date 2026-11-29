use std::collections::BTreeMap;
use std::time::Duration;

use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use tiny_skia::Pixmap;

use crate::laufzeit::{Laufzeit, zeichne};
use crate::raster::Rechteck;
use crate::satz::IrDokument;
use crate::wert::Farbe;

/// Höhe der festen Adressleiste oberhalb des Seiteninhalts.
const LEISTE_HOEHE: f32 = 46.0;

pub struct Optionen {
    pub adresse: String,
    pub stilpfad: Option<std::path::PathBuf>,
    pub breite: Option<usize>,
    pub hoehe: Option<usize>,
}

/// Zustand der Adressleiste.
pub struct Leiste {
    eingabe: String,
    bearbeiten: bool,
    seite: String,
    liste_offen: bool,
    hinweis: String,
}

impl Leiste {
    pub fn neu(seite: &str) -> Self {
        Self {
            eingabe: seite.to_string(),
            bearbeiten: false,
            seite: seite.to_string(),
            liste_offen: false,
            hinweis: String::new(),
        }
    }

    fn adresse(&self) -> String {
        if self.bearbeiten {
            format!("zhukong://{}|", self.eingabe)
        } else {
            format!("zhukong://{}", self.seite)
        }
    }
}

fn seiten_namen(laufzeit: &Laufzeit) -> Vec<String> {
    laufzeit
        .ir
        .ansichten
        .iter()
        .map(|a| a.name.clone())
        .collect()
}

/// Wandelt Mauskoordinaten in Seitenkoordinaten; Klicks auf die Leiste liefern None.
fn seiten_zeiger(x: f32, y: f32) -> Option<(f32, f32)> {
    if y < LEISTE_HOEHE {
        None
    } else {
        Some((x, y - LEISTE_HOEHE))
    }
}

fn leiste_zeichnen(laufzeit: &mut Laufzeit, pixmap: &mut Pixmap, breite: u32, leiste: &Leiste) {
    let b = breite as f32;
    crate::raster::rechteck(
        pixmap,
        Rechteck::neu(0.0, 0.0, b, LEISTE_HOEHE),
        Farbe::neu(20.0, 38.0, 66.0, 255.0),
    );
    let mut x = 12.0;
    for (beschriftung, breite_knopf) in [("后退", 58.0), ("前进", 58.0), ("刷新", 58.0)] {
        let r = Rechteck::neu(x, 9.0, breite_knopf, 28.0);
        crate::raster::rundrechteck(pixmap, r, 6.0, Farbe::neu(42.0, 70.0, 112.0, 255.0));
        let tw = laufzeit.schrift.breite(beschriftung, 13.0);
        laufzeit.schrift.schreibe(
            pixmap,
            beschriftung,
            r.x + (r.breite - tw) / 2.0,
            r.y + 6.0,
            13.0,
            Farbe::neu(232.0, 240.0, 250.0, 255.0),
            r,
        );
        x += breite_knopf + 8.0;
    }
    // 地址输入框
    let feld = Rechteck::neu(x, 9.0, (b - x - 96.0).max(120.0), 28.0);
    crate::raster::rundrechteck(pixmap, feld, 6.0, Farbe::neu(255.0, 255.0, 255.0, 255.0));
    if leiste.bearbeiten {
        crate::raster::umrandung(pixmap, feld, 6.0, 2.0, Farbe::neu(96.0, 165.0, 250.0, 255.0));
    }
    laufzeit.schrift.schreibe(
        pixmap,
        &leiste.adresse(),
        feld.x + 10.0,
        feld.y + 6.0,
        13.0,
        Farbe::neu(32.0, 48.0, 78.0, 255.0),
        feld,
    );
    // Seitenliste-Schaltfläche
    let knopf = Rechteck::neu(b - 88.0, 9.0, 76.0, 28.0);
    crate::raster::rundrechteck(pixmap, knopf, 6.0, Farbe::neu(42.0, 70.0, 112.0, 255.0));
    let tw = laufzeit.schrift.breite("页面", 13.0);
    laufzeit.schrift.schreibe(
        pixmap,
        "页面",
        knopf.x + (knopf.breite - tw) / 2.0,
        knopf.y + 6.0,
        13.0,
        Farbe::neu(232.0, 240.0, 250.0, 255.0),
        knopf,
    );
    if !leiste.hinweis.is_empty() {
        let hinweis = leiste.hinweis.clone();
        let tw = laufzeit.schrift.breite(&hinweis, 12.0);
        laufzeit.schrift.schreibe(
            pixmap,
            &hinweis,
            (feld.rechts() - tw - 10.0).max(feld.x + 10.0),
            feld.y + 7.0,
            12.0,
            Farbe::neu(96.0, 128.0, 170.0, 255.0),
            feld,
        );
    }
    // Seitenliste
    if leiste.liste_offen {
        let namen = seiten_namen(laufzeit);
        let hoehe = (namen.len() as f32 * 26.0 + 12.0).min(340.0);
        let panel = Rechteck::neu(b - 320.0, LEISTE_HOEHE + 4.0, 300.0, hoehe);
        crate::raster::rundrechteck(pixmap, panel, 8.0, Farbe::neu(255.0, 255.0, 255.0, 255.0));
        crate::raster::umrandung(
            pixmap,
            panel,
            8.0,
            1.0,
            Farbe::neu(206.0, 214.0, 226.0, 255.0),
        );
        let mut y = panel.y + 6.0;
        for name in namen.iter().take(12) {
            let zeile = Rechteck::neu(panel.x + 6.0, y, panel.breite - 12.0, 24.0);
            laufzeit.schrift.schreibe(
                pixmap,
                name,
                zeile.x + 8.0,
                zeile.y + 4.0,
                13.0,
                Farbe::neu(32.0, 48.0, 78.0, 255.0),
                zeile,
            );
            y += 26.0;
        }
    }
}

fn seite_einsetzen(pixmap: &mut Pixmap, seite: &Pixmap, y_offset: usize) {
    let breite = pixmap.width() as usize;
    let hoehe = pixmap.height() as usize;
    let sb = seite.width() as usize;
    let sh = seite.height() as usize;
    let quelle = seite.data().to_vec();
    let ziel = pixmap.data_mut();
    for zeile in 0..sh {
        let ziel_start = (zeile + y_offset) * breite * 4;
        if ziel_start + sb * 4 > ziel.len() {
            break;
        }
        let quelle_start = zeile * sb * 4;
        ziel[ziel_start..ziel_start + sb * 4]
            .copy_from_slice(&quelle[quelle_start..quelle_start + sb * 4]);
    }
    let _ = hoehe;
}

pub fn oeffne(ir: IrDokument, optionen: Optionen) -> Result<(), String> {
    let mut laufzeit = Laufzeit::neu(ir, &optionen.adresse, optionen.stilpfad)?;
    let titel = laufzeit.fenstertitel();
    let (b, h) = laufzeit.fenstergroesse();
    let breite = optionen.breite.unwrap_or(b);
    let hoehe = optionen.hoehe.unwrap_or(h) + LEISTE_HOEHE as usize;
    let mut window = Window::new(
        &titel,
        breite,
        hoehe,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )
    .map_err(|e| format!("Das native Fenster konnte nicht geöffnet werden: {e}"))?;
    window.set_target_fps(60);
    let mut vorherige_maus = false;
    let mut letzter_titel = String::new();
    let mut leiste = Leiste::neu(laufzeit.seitenname());
    while window.is_open() && !laufzeit.schliessen {
        if laufzeit.fenstertitel() != letzter_titel {
            letzter_titel = laufzeit.fenstertitel();
            window.set_title(&letzter_titel);
        }
        let (b, h) = window.get_size();
        let (b, h) = (b.max(400), h.max(300));
        laufzeit.verarbeite_netz();
        laufzeit.tick_pruefen();
        let mut zeiger = (0.0f32, 0.0f32);
        if let Some((x, y)) = window.get_mouse_pos(MouseMode::Discard) {
            zeiger = (x, y);
            laufzeit.zeiger = seiten_zeiger(x, y).unwrap_or((x, y));
        }
        let gedrueckt = window.get_mouse_down(MouseButton::Left);
        if gedrueckt && !vorherige_maus {
            if zeiger.1 < LEISTE_HOEHE {
                leiste_klick(&mut laufzeit, &mut leiste, zeiger.0, zeiger.1, b as f32);
            } else {
                laufzeit.maus_gedrueckt = true;
                laufzeit.verarbeite_maus();
                laufzeit.maus_gedrueckt = false;
            }
        }
        vorherige_maus = gedrueckt;
        if let Some((_, dy)) = window.get_scroll_wheel() {
            if zeiger.1 >= LEISTE_HOEHE {
                laufzeit.scrollen(dy * 40.0);
            }
        }
        let gedrueckte = window.get_keys_pressed(KeyRepeat::No);
        let shift = window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift);
        let verlaufstaste = window.is_key_down(Key::LeftSuper)
            || window.is_key_down(Key::RightSuper)
            || window.is_key_down(Key::LeftAlt)
            || window.is_key_down(Key::RightAlt);
        if verlaufstaste && gedrueckte.contains(&Key::Left) {
            if let Err(e) = laufzeit.zurueck() {
                laufzeit.fehler = Some(e);
            }
            continue;
        }
        if verlaufstaste && gedrueckte.contains(&Key::Right) {
            if let Err(e) = laufzeit.vor() {
                laufzeit.fehler = Some(e);
            }
            continue;
        }
        if verlaufstaste && gedrueckte.contains(&Key::R) {
            if let Err(e) = laufzeit.neu_laden() {
                laufzeit.fehler = Some(e);
            }
            continue;
        }
        if gedrueckte.contains(&Key::Tab) && !leiste.bearbeiten {
            laufzeit.fokus_weiter();
        }
        let mut text = String::new();
        let mut enter = false;
        let mut backspace = false;
        if leiste.bearbeiten {
            for k in &gedrueckte {
                if *k == Key::Backspace {
                    leiste.eingabe.pop();
                } else if *k == Key::Enter {
                    let ziel = leiste.eingabe.trim().to_string();
                    leiste.bearbeiten = false;
                    leiste.liste_offen = false;
                    if ziel.is_empty() {
                        leiste.hinweis = String::new();
                    } else if laufzeit.wechsle_seite(&ziel, Vec::new()).is_err() {
                        leiste.hinweis = format!("没有名为「{ziel}」的页面，请点右侧「页面」选择");
                        leiste.eingabe = laufzeit.seitenname().to_string();
                    } else {
                        leiste.seite = laufzeit.seitenname().to_string();
                        leiste.hinweis = format!("已打开 {}", leiste.seite);
                    }
                } else if *k == Key::Escape {
                    leiste.bearbeiten = false;
                    leiste.eingabe = laufzeit.seitenname().to_string();
                } else if *k == Key::Tab {
                    leiste.bearbeiten = false;
                    laufzeit.fokus_weiter();
                } else if let Some(c) = taste_zeichen(*k, shift) {
                    leiste.eingabe.push(c);
                }
            }
            let pixmap = zeichne_mit_leiste(&mut laufzeit, b as u32, h as u32, &leiste);
            let puffer = crate::raster::nach_u32(&pixmap);
            window
                .update_with_buffer(&puffer, b, h)
                .map_err(|e| format!("Fensterzeichnung fehlgeschlagen: {e}"))?;
            continue;
        }
        for k in gedrueckte {
            match k {
                Key::Backspace => backspace = true,
                Key::Enter => enter = true,
                Key::Space => text.push(' '),
                Key::A => text.push(if shift { 'A' } else { 'a' }),
                Key::B => text.push(if shift { 'B' } else { 'b' }),
                Key::C => text.push(if shift { 'C' } else { 'c' }),
                Key::D => text.push(if shift { 'D' } else { 'd' }),
                Key::E => text.push(if shift { 'E' } else { 'e' }),
                Key::F => text.push(if shift { 'F' } else { 'f' }),
                Key::G => text.push(if shift { 'G' } else { 'g' }),
                Key::H => text.push(if shift { 'H' } else { 'h' }),
                Key::I => text.push(if shift { 'I' } else { 'i' }),
                Key::J => text.push(if shift { 'J' } else { 'j' }),
                Key::K => text.push(if shift { 'K' } else { 'k' }),
                Key::L => text.push(if shift { 'L' } else { 'l' }),
                Key::M => text.push(if shift { 'M' } else { 'm' }),
                Key::N => text.push(if shift { 'N' } else { 'n' }),
                Key::O => text.push(if shift { 'O' } else { 'o' }),
                Key::P => text.push(if shift { 'P' } else { 'p' }),
                Key::Q => text.push(if shift { 'Q' } else { 'q' }),
                Key::R => text.push(if shift { 'R' } else { 'r' }),
                Key::S => text.push(if shift { 'S' } else { 's' }),
                Key::T => text.push(if shift { 'T' } else { 't' }),
                Key::U => text.push(if shift { 'U' } else { 'u' }),
                Key::V => text.push(if shift { 'V' } else { 'v' }),
                Key::W => text.push(if shift { 'W' } else { 'w' }),
                Key::X => text.push(if shift { 'X' } else { 'x' }),
                Key::Y => text.push(if shift { 'Y' } else { 'y' }),
                Key::Z => text.push(if shift { 'Z' } else { 'z' }),
                Key::Key0 => text.push(if shift { '=' } else { '0' }),
                Key::Key1 => text.push(if shift { '!' } else { '1' }),
                Key::Key2 => text.push(if shift { '"' } else { '2' }),
                Key::Key3 => text.push(if shift { '§' } else { '3' }),
                Key::Key4 => text.push(if shift { '$' } else { '4' }),
                Key::Key5 => text.push(if shift { '%' } else { '5' }),
                Key::Key6 => text.push(if shift { '&' } else { '6' }),
                Key::Key7 => text.push(if shift { '/' } else { '7' }),
                Key::Key8 => text.push(if shift { '(' } else { '8' }),
                Key::Key9 => text.push(if shift { ')' } else { '9' }),
                Key::Period => text.push(if shift { ':' } else { '.' }),
                Key::Comma => text.push(if shift { ';' } else { ',' }),
                Key::Minus => text.push(if shift { '_' } else { '-' }),
                Key::Slash => text.push(if shift { '?' } else { '/' }),
                Key::Equal => text.push(if shift { '+' } else { '=' }),
                Key::Semicolon => text.push(if shift { ':' } else { ';' }),
                Key::Apostrophe => text.push(if shift { '\'' } else { '\'' }),
                Key::Escape => {
                    laufzeit.fokus = None;
                }
                _ => {}
            }
        }
        if !text.is_empty() || backspace || enter {
            laufzeit.leite_tastatur(&text, enter, backspace);
        }
        leiste.seite = laufzeit.seitenname().to_string();
        if !leiste.bearbeiten {
            leiste.eingabe = leiste.seite.clone();
        }
        let pixmap = zeichne_mit_leiste(&mut laufzeit, b as u32, h as u32, &leiste);
        let puffer = crate::raster::nach_u32(&pixmap);
        window
            .update_with_buffer(&puffer, b, h)
            .map_err(|e| format!("Das Fenster konnte nicht gezeichnet werden: {e}"))?;
        std::thread::sleep(Duration::from_millis(4));
    }
    Ok(())
}

pub fn abbilden(
    ir: IrDokument,
    optionen: Optionen,
    ziel: &std::path::Path,
    warten: Duration,
    struktur: bool,
    vorbelegung: &[(String, String)],
    mit_leiste: bool,
    klicks: &[String],
) -> Result<(), String> {
    let mut laufzeit = if vorbelegung.is_empty() {
        Laufzeit::neu(ir, &optionen.adresse, optionen.stilpfad)?
    } else {
        let mut l = Laufzeit::ohne_start(ir, &optionen.adresse, optionen.stilpfad)?;
        for (name, wert) in vorbelegung {
            l.setze_zustand(name, crate::wert::Wert::Schrift(wert.clone()));
        }
        l.starte_ereignis("start")?;
        l
    };
    let (b, h) = laufzeit.fenstergroesse();
    let breite = optionen.breite.unwrap_or(b) as u32;
    let hoehe = optionen.hoehe.unwrap_or(h) as u32;
    if !warten.is_zero() {
        laufzeit.warte_auf_netz(warten);
    }
    if !klicks.is_empty() {
        // 先渲染一次，填充可点击区域，再按名称触发点击。
        let _ = zeichne(&mut laufzeit, breite, hoehe);
        for name in klicks {
            // 优先选择带“drücken”事件的可点击控件，避免命中同名的页面根节点。
            let treffer = laufzeit
                .treffer
                .iter()
                .find(|t| {
                    (t.name.as_deref() == Some(name.as_str()) || t.id == *name)
                        && t.ereignisse.iter().any(|e| e.name == "drücken")
                })
                .or_else(|| {
                    laufzeit
                        .treffer
                        .iter()
                        .find(|t| t.name.as_deref() == Some(name.as_str()) || t.id == *name)
                })
                .cloned();
            if let Some(t) = treffer {
                laufzeit.klicke(&t.id)?;
                laufzeit.warte_auf_netz(Duration::from_millis(4000));
                let _ = zeichne(&mut laufzeit, breite, hoehe);
                eprintln!("[abbilden] 点击 {} -> 页面 {}", name, laufzeit.seitenname());
            } else {
                return Err(format!("找不到可点击控件：{name}"));
            }
        }
    }
    let pixmap = if mit_leiste {
        let leiste = Leiste::neu(laufzeit.seitenname());
        zeichne_mit_leiste(&mut laufzeit, breite, hoehe + LEISTE_HOEHE as u32, &leiste)
    } else {
        zeichne(&mut laufzeit, breite, hoehe)
    };
    crate::raster::exportiere_png(&pixmap, ziel)?;
    if struktur {
        let mut eintraege = Vec::new();
        for t in &laufzeit.treffer {
            if true {
                eintraege.push(serde_json::json!({
                    "id": t.id,
                    "art": artname(&t.art),
                    "name": t.name,
                    "x": t.rect.x,
                    "y": t.rect.y,
                    "breite": t.rect.breite,
                    "hoehe": t.rect.hoehe,
                    "zustand": t.wert_zustand,
                    "ereignisse": t.ereignisse.iter().map(|e| e.name.clone()).collect::<Vec<_>>(),
                }));
            }
        }
        let mut karte = BTreeMap::new();
        karte.insert("breite", serde_json::json!(breite));
        karte.insert("hoehe", serde_json::json!(hoehe));
        karte.insert("seite", serde_json::json!(laufzeit.seitenname()));
        karte.insert("elemente", serde_json::json!(eintraege));
        let text = serde_json::to_string_pretty(&karte).map_err(|e| e.to_string())?;
        let mut p = ziel.to_path_buf();
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("abbildung")
            .to_string();
        p.set_file_name(format!("{name}.struktur.json"));
        std::fs::write(&p, text).map_err(|e| e.to_string())?;
    }
    println!("Abbildung gespeichert: {}", ziel.display());
    Ok(())
}

fn artname(art: &crate::satz::Knotenart) -> String {
    match art {
        crate::satz::Knotenart::Behaelter(b) => format!("behaelter:{b:?}"),
        crate::satz::Knotenart::Steuer(s) => format!("steuer:{}", s.name()),
        crate::satz::Knotenart::Wenn { .. } => "wenn".into(),
        crate::satz::Knotenart::Wiederhole { .. } => "wiederhole".into(),
    }
}

pub fn scrollbereich(_r: Rechteck) {}

fn taste_zeichen(k: Key, shift: bool) -> Option<char> {
    let gross = |c: char| {
        if shift {
            c.to_ascii_uppercase()
        } else {
            c
        }
    };
    Some(match k {
        Key::A => gross('a'),
        Key::B => gross('b'),
        Key::C => gross('c'),
        Key::D => gross('d'),
        Key::E => gross('e'),
        Key::F => gross('f'),
        Key::G => gross('g'),
        Key::H => gross('h'),
        Key::I => gross('i'),
        Key::J => gross('j'),
        Key::K => gross('k'),
        Key::L => gross('l'),
        Key::M => gross('m'),
        Key::N => gross('n'),
        Key::O => gross('o'),
        Key::P => gross('p'),
        Key::Q => gross('q'),
        Key::R => gross('r'),
        Key::S => gross('s'),
        Key::T => gross('t'),
        Key::U => gross('u'),
        Key::V => gross('v'),
        Key::W => gross('w'),
        Key::X => gross('x'),
        Key::Y => gross('y'),
        Key::Z => gross('z'),
        Key::Key0 => '0',
        Key::Key1 => '1',
        Key::Key2 => '2',
        Key::Key3 => '3',
        Key::Key4 => '4',
        Key::Key5 => '5',
        Key::Key6 => '6',
        Key::Key7 => '7',
        Key::Key8 => '8',
        Key::Key9 => '9',
        Key::Minus => '-',
        Key::Slash => '/',
        Key::Period => '.',
        _ => return None,
    })
}

fn leiste_klick(laufzeit: &mut Laufzeit, leiste: &mut Leiste, x: f32, y: f32, breite: f32) {
    if y >= LEISTE_HOEHE {
        return;
    }
    let mut kx = 12.0;
    let knopf = |kx: f32| Rechteck::neu(kx, 9.0, 58.0, 28.0);
    if knopf(kx).enthaelt(x, y) {
        if let Err(e) = laufzeit.zurueck() {
            laufzeit.fehler = Some(e);
        }
        leiste.hinweis = format!("后退到 {}", laufzeit.seitenname());
        leiste.seite = laufzeit.seitenname().to_string();
        leiste.eingabe = leiste.seite.clone();
        leiste.liste_offen = false;
        return;
    }
    kx += 66.0;
    if knopf(kx).enthaelt(x, y) {
        if let Err(e) = laufzeit.vor() {
            laufzeit.fehler = Some(e);
        }
        leiste.hinweis = format!("前进到 {}", laufzeit.seitenname());
        leiste.seite = laufzeit.seitenname().to_string();
        leiste.eingabe = leiste.seite.clone();
        leiste.liste_offen = false;
        return;
    }
    kx += 66.0;
    if knopf(kx).enthaelt(x, y) {
        if let Err(e) = laufzeit.neu_laden() {
            laufzeit.fehler = Some(e);
        }
        leiste.hinweis = format!("已刷新 {}", laufzeit.seitenname());
        leiste.liste_offen = false;
        return;
    }
    let feld_x = 12.0 + 3.0 * 66.0;
    let feld = Rechteck::neu(feld_x, 9.0, (breite - feld_x - 96.0).max(120.0), 28.0);
    if feld.enthaelt(x, y) {
        leiste.bearbeiten = true;
        leiste.liste_offen = false;
        leiste.eingabe = laufzeit.seitenname().to_string();
        leiste.hinweis = "输入页面名后回车；点页面里的输入框可直接填写".to_string();
        return;
    }
    let liste_knopf = Rechteck::neu(breite - 88.0, 9.0, 76.0, 28.0);
    if liste_knopf.enthaelt(x, y) {
        leiste.liste_offen = !leiste.liste_offen;
        return;
    }
    if leiste.liste_offen {
        let namen = seiten_namen(laufzeit);
        let hoehe = (namen.len() as f32 * 26.0 + 12.0).min(340.0);
        let panel = Rechteck::neu(breite - 320.0, LEISTE_HOEHE + 4.0, 300.0, hoehe);
        if panel.enthaelt(x, y) {
            let index = ((y - panel.y - 6.0) / 26.0).floor() as usize;
            if let Some(name) = namen.get(index).cloned() {
                if let Err(e) = laufzeit.wechsle_seite(&name, Vec::new()) {
                    laufzeit.fehler = Some(e);
                } else {
                    leiste.seite = name.clone();
                    leiste.eingabe = name.clone();
                    leiste.hinweis = format!("已打开 {name}");
                }
            }
            leiste.liste_offen = false;
        }
    }
}

pub fn zeichne_mit_leiste(
    laufzeit: &mut Laufzeit,
    breite: u32,
    hoehe: u32,
    leiste: &Leiste,
) -> Pixmap {
    let seitenhoehe = (hoehe as f32 - LEISTE_HOEHE).max(120.0) as u32;
    let seite = zeichne(laufzeit, breite, seitenhoehe);
    let mut pixmap = Pixmap::new(breite, hoehe).expect("Pixmap");
    crate::raster::rechteck(
        &mut pixmap,
        Rechteck::neu(0.0, 0.0, breite as f32, hoehe as f32),
        Farbe::neu(243.0, 246.0, 251.0, 255.0),
    );
    seite_einsetzen(&mut pixmap, &seite, LEISTE_HOEHE as usize);
    leiste_zeichnen(laufzeit, &mut pixmap, breite, leiste);
    pixmap
}
