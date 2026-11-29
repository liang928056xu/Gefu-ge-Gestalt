use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const HILFE: &str = "\
Gefüge-Werkstatt 0.1.0 — Projektwerkzeug für Gefüge und Gestalt

Aufruf:
  werkstatt neu <Name> [--verzeichnis <pfad>]   Projekt erzeugen
  werkstatt prüfen [verzeichnis]                 Verträge erzeugen und beide Sprachen prüfen
  werkstatt entwickeln [verzeichnis]             Dienst starten und Gestalt-Fenster öffnen
  werkstatt starten [verzeichnis]                Wie „entwickeln“
  werkstatt testen [verzeichnis]                 Prüfprogramme beider Sprachen ausführen
  werkstatt bauen [verzeichnis]                  startbare Deuter-Auslieferung erzeugen
  werkstatt verpacken [verzeichnis]              Auslieferung als .tar.gz verpacken
  werkstatt reinheit [verzeichnis]               Quell- und Sprachreinheit prüfen
  werkstatt hilfe
  werkstatt version

Umgebungsvariablen:
  GEFUEGE_BIN, GESTALT_BIN   Pfade zu den Werkzeugen
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print!("{HILFE}");
        return ExitCode::SUCCESS;
    }
    let befehl = args[0].as_str();
    let rest = &args[1..];
    let ergebnis = match befehl {
        "hilfe" | "--help" | "-h" => {
            print!("{HILFE}");
            Ok(())
        }
        "version" | "--version" | "-V" => {
            println!("werkstatt 0.1.0 (Gefüge 0.1, Gestalt 0.1)");
            Ok(())
        }
        "neu" => cmd_neu(rest),
        "prüfen" | "pruefen" => cmd_pruefen(rest),
        "entwickeln" | "starten" => cmd_entwickeln(rest),
        "testen" => cmd_testen(rest),
        "bauen" => cmd_bauen(rest),
        "verpacken" => cmd_verpacken(rest),
        "reinheit" | "prüfen-reinheit" => cmd_reinheit(rest),
        other => Err(format!(
            "Unbekannter Befehl „{other}“. Nutze „werkstatt hilfe“."
        )),
    };
    match ergebnis {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fehler[werkstatt]: {e}");
            ExitCode::FAILURE
        }
    }
}

fn projekt_argument(args: &[String]) -> PathBuf {
    args.iter()
        .find(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn option(args: &[String], name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).cloned()
}

fn werkzeug(name: &str) -> PathBuf {
    let env_name = if name == "gefuege" {
        "GEFUEGE_BIN"
    } else {
        "GESTALT_BIN"
    };
    if let Ok(p) = std::env::var(env_name) {
        return PathBuf::from(p);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let kandidat = dir.join(name);
            if kandidat.exists() {
                return kandidat;
            }
        }
    }
    PathBuf::from(name)
}

fn ausfuehren(programm: &Path, args: &[&str]) -> Result<std::process::Output, String> {
    Command::new(programm).args(args).output().map_err(|e| {
        format!(
            "„{}“ konnte nicht gestartet werden: {e}",
            programm.display()
        )
    })
}

fn pruefe_status(out: &std::process::Output, was: &str) -> Result<(), String> {
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{was} ist fehlgeschlagen:\n{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

fn cmd_neu(args: &[String]) -> Result<(), String> {
    let name = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .ok_or_else(|| "Es wird ein Projektname erwartet: werkstatt neu <Name>".to_string())?;
    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    {
        return Err("Der Projektname darf nur Buchstaben, Ziffern, „_“ und „-“ enthalten.".into());
    }
    let basis = option(args, "--verzeichnis")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let wurzel = basis.join(name);
    if wurzel.exists() {
        return Err(format!(
            "Das Verzeichnis „{}“ existiert bereits.",
            wurzel.display()
        ));
    }
    for d in [
        "hintergrund",
        "oberflaeche",
        "gestaltung",
        "vertraege",
        "pruefungen",
        "auslieferung",
        "daten",
    ] {
        fs::create_dir_all(wurzel.join(d)).map_err(|e| e.to_string())?;
    }
    let manifest = format!(
        "// Werkstatt-Manifest für {name}.\nwerk Vorhaben {{\n    beginn {{\n        wert name :: Schrift := „{name}“\n        wert version :: Schrift := „0.1.0“\n        wert dienst :: Schrift := „Hauptdienst“\n        wert datenbank :: Schrift := „daten/{name}.db“\n        wert adresse :: Schrift := „127.0.0.1:7878“\n        wert startseite :: Schrift := „oberflaeche/hauptseite.gest“\n    }}\n}}\n"
    );
    fs::write(wurzel.join("vorhaben.gef"), manifest).map_err(|e| e.to_string())?;
    fs::write(
        wurzel.join("hintergrund/hauptwerk.gef"),
        format!(
            "schnittstelle Hauptdienst {{\n    zugang Begrüßung [name :: Schrift] ergibt Schrift\n}}\n\ndienst Hauptdienst {{\n    zugang Begrüßung [name :: Schrift] ergibt Schrift {{\n        ergebnis „Hallo, “ + name + „!“\n    }}\n}}\n"
        ),
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        wurzel.join("oberflaeche/hauptseite.gest"),
        "ansicht Hauptseite:\n    titel ← „Neues Projekt“\n    größe ← 900 × 600\n    hintergrund ← farbe(244; 246; 250)\n\n    zustand name :: Schrift ← „Welt“\n    zustand antwort :: Schrift ← „“\n    zustand fehler :: Schrift ← „“\n\n    senkrecht:\n        innenraum ← 32\n        abstand ← 12\n        schrift:\n            inhalt ← „Ein echtes Gefüge-Gestalt-Projekt“\n            schriftgröße ← 26\n        eingabe Name:\n            platzhalter ← „Name“\n            wert ↔ name\n        taste Begrüßen:\n            inhalt ← „Begrüßen“\n            bei drücken:\n                anfordern Hauptdienst.Begrüßung\n                    mit name ← name\n                    empfangen → antwort\n                    bei fehler → fehler\n        schrift:\n            inhalt ← antwort\n            schriftgröße ← 20\n        schrift:\n            inhalt ← fehler\n            vordergrund ← farbe(180; 40; 50)\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        wurzel.join("gestaltung/erscheinung.gest"),
        "gestaltung Haupttaste:\n    normal:\n        hintergrund ← farbe(35; 94; 170)\n        vordergrund ← farbe(255; 255; 255)\n        rundung ← 8\n    bei zeigerkontakt:\n        hintergrund ← farbe(28; 78; 145)\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        wurzel.join("pruefungen/gefuege_pruefung.gef"),
        "werk Prüfung {\n    beginn {\n        wert a :: Ganzzahl := 6\n        wert b :: Ganzzahl := 7\n        wenn a * b <> 42 {\n            wirf „Die Sprache rechnet falsch.“\n        }\n    }\n}\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        wurzel.join("pruefungen/gestalt_pruefung.gest"),
        "ansicht Prüfseite:\n    titel ← „Prüfseite“\n    größe ← 800 × 600\n    schrift:\n        inhalt ← „Gestalt zeichnet.“\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        wurzel.join("lese_mich.txt"),
        format!("# {name}\n\nErzeugt von der Gefüge-Werkstatt 0.1.0.\n\n  werkstatt prüfen\n  werkstatt entwickeln\n  werkstatt bauen\n"),
    )
    .map_err(|e| e.to_string())?;
    // Vertrag erzeugen und Projekt prüfen.
    cmd_pruefen(&[wurzel.display().to_string()])?;
    println!("Projekt erzeugt: {}", wurzel.display());
    Ok(())
}

fn quellen(wurzel: &Path, endung: &str) -> Result<Vec<PathBuf>, String> {
    fn besuche(d: &Path, endung: &str, out: &mut Vec<PathBuf>) -> Result<(), String> {
        for e in fs::read_dir(d).map_err(|e| e.to_string())? {
            let p = e.map_err(|e| e.to_string())?.path();
            if p.is_dir() {
                besuche(&p, endung, out)?;
            } else if p.extension().and_then(|s| s.to_str()) == Some(endung) {
                out.push(p);
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    for d in [
        "hintergrund",
        "vertraege",
        "oberflaeche",
        "gestaltung",
        "pruefungen",
    ] {
        let verzeichnis = wurzel.join(d);
        if verzeichnis.is_dir() {
            besuche(&verzeichnis, endung, &mut out)?;
        }
    }
    out.sort();
    Ok(out)
}

fn manifest_wert(wurzel: &Path, schluessel: &str) -> Option<String> {
    let text = fs::read_to_string(wurzel.join("vorhaben.gef")).ok()?;
    for zeile in text.lines() {
        let z = zeile.trim();
        if z.starts_with(&format!("wert {schluessel} ")) {
            if let Some(a) = z.find('„') {
                if let Some(b) = z[a + '„'.len_utf8()..].find('“') {
                    return Some(z[a + '„'.len_utf8()..a + '„'.len_utf8() + b].to_string());
                }
            }
        }
    }
    None
}

fn cmd_pruefen(args: &[String]) -> Result<(), String> {
    let wurzel = projekt_argument(args);
    if !wurzel.is_dir() {
        return Err(format!(
            "Das Projektverzeichnis „{}“ existiert nicht.",
            wurzel.display()
        ));
    }
    let gefuege = werkzeug("gefuege");
    let gestalt = werkzeug("gestalt");
    let vertraege = wurzel.join("vertraege");
    fs::create_dir_all(&vertraege).map_err(|e| e.to_string())?;
    let mut vertragsdateien = Vec::new();
    for q in quellen(&wurzel, "gef")? {
        let text = fs::read_to_string(&q).map_err(|e| e.to_string())?;
        if !text.contains("schnittstelle ") {
            continue;
        }
        let out = ausfuehren(
            &gefuege,
            &[
                "vertrag",
                &q.display().to_string(),
                "-o",
                &vertraege.display().to_string(),
            ],
        )?;
        pruefe_status(&out, "Vertragserzeugung")?;
        vertragsdateien.push(q);
    }
    if vertragsdateien.is_empty() {
        eprintln!("warnung: Das Projekt deklariert keine Schnittstelle.");
    }
    for q in quellen(&wurzel, "gef")? {
        if q.ends_with("vorhaben.gef") {
            continue;
        }
        let out = ausfuehren(&gefuege, &["prüfen", &q.display().to_string()])?;
        pruefe_status(&out, &format!("Gefüge-Prüfung von {}", q.display()))?;
        print!("{}", String::from_utf8_lossy(&out.stdout));
    }
    for q in quellen(&wurzel, "gest")? {
        let inhalt = fs::read_to_string(&q).unwrap_or_default();
        if !inhalt.contains("ansicht ") {
            continue;
        }
        let out = ausfuehren(
            &gestalt,
            &[
                "prüfen",
                &q.display().to_string(),
                "--vertraege",
                &vertraege.display().to_string(),
            ],
        )?;
        pruefe_status(&out, &format!("Gestalt-Prüfung von {}", q.display()))?;
        print!("{}", String::from_utf8_lossy(&out.stdout));
    }
    println!("Projektprüfung abgeschlossen: {}", wurzel.display());
    Ok(())
}

fn backenddatei(wurzel: &Path) -> Option<PathBuf> {
    let kandidat = wurzel.join("hintergrund/hauptwerk.gef");
    if kandidat.exists() {
        return Some(kandidat);
    }
    quellen(wurzel, "gef").ok().and_then(|q| {
        q.into_iter().find(|p| {
            fs::read_to_string(p)
                .map(|t| t.contains("dienst "))
                .unwrap_or(false)
        })
    })
}

fn seiten(wurzel: &Path) -> Result<Vec<PathBuf>, String> {
    quellen(wurzel, "gest")
}

fn cmd_entwickeln(args: &[String]) -> Result<(), String> {
    let wurzel = projekt_argument(args);
    cmd_pruefen(&[wurzel.display().to_string()])?;
    let backend = backenddatei(&wurzel)
        .ok_or_else(|| "Keine Gefüge-Datei mit Dienst gefunden.".to_string())?;
    let seite = seiten(&wurzel)?
        .into_iter()
        .find(|p| {
            !p.display().to_string().contains("gestaltung")
                && !p.display().to_string().contains("pruefungen")
        })
        .ok_or_else(|| "Keine Gestalt-Seite gefunden.".to_string())?;
    let datenbank =
        manifest_wert(&wurzel, "datenbank").unwrap_or_else(|| "daten/anwendung.db".into());
    let adresse = manifest_wert(&wurzel, "adresse").unwrap_or_else(|| "127.0.0.1:7878".into());
    let datenbankpfad = if Path::new(&datenbank).is_absolute() {
        PathBuf::from(&datenbank)
    } else {
        wurzel.join(&datenbank)
    };
    if let Some(eltern) = datenbankpfad.parent() {
        fs::create_dir_all(eltern).map_err(|e| e.to_string())?;
    }
    // Datenbank initialisieren, falls das Projekt ein Werk „Initialisieren“ enthält.
    let text = fs::read_to_string(&backend).map_err(|e| e.to_string())?;
    if text.contains("werk Initialisieren") {
        let _ = ausfuehren(
            &werkzeug("gefuege"),
            &[
                "ausführen",
                &backend.display().to_string(),
                "--werk",
                "Initialisieren",
                "--datenbank",
                &datenbankpfad.display().to_string(),
            ],
        );
    }
    let log = wurzel_join(&wurzel, "daten/dienst.log");
    let logdatei = fs::File::create(&log).map_err(|e| e.to_string())?;
    let mut dienst = Command::new(werkzeug("gefuege"))
        .arg("dienst")
        .arg(&backend)
        .arg("--datenbank")
        .arg(&datenbankpfad)
        .arg("--adresse")
        .arg(&adresse)
        .env("GEFUEGE_ADRESSE", &adresse)
        .stdout(Stdio::from(
            logdatei.try_clone().map_err(|e| e.to_string())?,
        ))
        .stderr(Stdio::from(logdatei))
        .spawn()
        .map_err(|e| format!("Der Dienst konnte nicht gestartet werden: {e}"))?;
    std::thread::sleep(std::time::Duration::from_millis(900));
    let status = Command::new(werkzeug("gestalt"))
        .arg("öffnen")
        .arg(&seite)
        .arg("--vertraege")
        .arg(wurzel.join("vertraege"))
        .arg("--adresse")
        .arg(format!("http://{adresse}"))
        .status();
    let _ = dienst.kill();
    let _ = dienst.wait();
    status.map_err(|e| format!("Gestalt konnte nicht gestartet werden: {e}"))?;
    Ok(())
}

fn wurzel_join(wurzel: &Path, teil: &str) -> PathBuf {
    wurzel.join(teil)
}

fn cmd_testen(args: &[String]) -> Result<(), String> {
    let wurzel = projekt_argument(args);
    cmd_pruefen(&[wurzel.display().to_string()])?;
    let out = ausfuehren(
        &werkzeug("gefuege"),
        &["testen", &wurzel.join("pruefungen").display().to_string()],
    )?;
    print!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    pruefe_status(&out, "Gefüge-Prüfungen")?;
    let out = ausfuehren(
        &werkzeug("gestalt"),
        &["testen", &wurzel.join("pruefungen").display().to_string()],
    )?;
    print!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    pruefe_status(&out, "Gestalt-Prüfungen")?;
    Ok(())
}

fn cmd_reinheit(args: &[String]) -> Result<(), String> {
    let wurzel = projekt_argument(args);
    if !wurzel.is_dir() {
        return Err(format!(
            "Das Projektverzeichnis „{}“ existiert nicht.",
            wurzel.display()
        ));
    }
    let verbotene_endungen = [
        "py", "pyc", "js", "mjs", "cjs", "ts", "tsx", "jsx", "html", "htm", "css", "vue", "svelte",
        "php", "rb", "rs", "c", "cc", "cpp", "h", "hpp", "java", "kt",
    ];
    let erlaubte_quellen = ["gef", "gest"];
    let mut verstoesse = Vec::new();
    let mut geprueft = 0usize;
    let mut stapel = vec![wurzel.clone()];
    while let Some(d) = stapel.pop() {
        for e in fs::read_dir(&d).map_err(|e| e.to_string())? {
            let p = e.map_err(|e| e.to_string())?.path();
            if p.is_dir() {
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if name == "ziel" || name == ".git" || name == "daten" {
                    continue;
                }
                stapel.push(p);
                continue;
            }
            let endung = p
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();
            if verbotene_endungen.contains(&endung.as_str()) {
                verstoesse.push(format!(
                    "{}: unzulässige Quelldatei (.{endung})",
                    p.display()
                ));
                continue;
            }
            if !erlaubte_quellen.contains(&endung.as_str()) {
                continue;
            }
            geprueft += 1;
            let text = fs::read_to_string(&p).map_err(|e| e.to_string())?;
            let unten = text.to_lowercase();
            for (marker, bezeichnung) in [
                ("<!doctype", "HTML-Dokument"),
                ("<html", "HTML-Element"),
                ("<script", "eingebettetes Skript"),
                ("javascript:", "JavaScript-URL"),
                ("document.", "DOM-Zugriff"),
                ("window.", "Browser-Fensterobjekt"),
                ("webview", "WebView-Aufruf"),
                ("import react", "React-Import"),
                ("vue.", "Vue-Zugriff"),
                ("<?php", "PHP-Block"),
            ] {
                if unten.contains(marker) {
                    let zeile = text
                        .lines()
                        .position(|z| z.to_lowercase().contains(marker))
                        .map(|i| i + 1)
                        .unwrap_or(1);
                    verstoesse.push(format!(
                        "{}:{zeile}: verbotener Marker „{marker}“ ({bezeichnung})",
                        p.display()
                    ));
                }
            }
        }
    }
    if !verstoesse.is_empty() {
        for v in &verstoesse {
            eprintln!("verstoss: {v}");
        }
        return Err(format!("{} Verstoß(e) gefunden.", verstoesse.len()));
    }
    println!(
        "Reinheit geprüft: {} Gefüge/Gestalt-Quelldateien, keine verbotenen Quelldateien im Geschäftsprojekt.",
        geprueft
    );
    Ok(())
}

fn cmd_bauen(args: &[String]) -> Result<(), String> {
    let wurzel = projekt_argument(args);
    cmd_pruefen(&[wurzel.display().to_string()])?;
    let name = manifest_wert(&wurzel, "name").unwrap_or_else(|| "Anwendung".into());
    let version = manifest_wert(&wurzel, "version").unwrap_or_else(|| "0.1.0".into());
    let ziel = wurzel.join("auslieferung");
    if ziel.exists() {
        fs::remove_dir_all(&ziel).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(ziel.join("oberflaeche")).map_err(|e| e.to_string())?;
    fs::create_dir_all(ziel.join("vertraege")).map_err(|e| e.to_string())?;
    fs::create_dir_all(ziel.join("gestaltung")).map_err(|e| e.to_string())?;
    fs::create_dir_all(ziel.join("werkzeuge")).map_err(|e| e.to_string())?;
    fs::create_dir_all(ziel.join("daten")).map_err(|e| e.to_string())?;

    let seiten: Vec<PathBuf> = quellen(&wurzel, "gest")?
        .into_iter()
        .filter(|p| {
            !p.components().any(|c| c.as_os_str() == "gestaltung")
                && !p.components().any(|c| c.as_os_str() == "pruefungen")
        })
        .collect();
    if seiten.is_empty() {
        return Err("Das Projekt enthält keine Gestalt-Seite für die Auslieferung.".into());
    }
    let startseite = manifest_wert(&wurzel, "startseite")
        .map(PathBuf::from)
        .filter(|p| seiten.iter().any(|s| s.ends_with(p) || s == p))
        .unwrap_or_else(|| seiten[0].clone());
    for p in quellen(&wurzel, "gest")? {
        if p.components().any(|c| c.as_os_str() == "gestaltung") {
            fs::copy(&p, ziel.join("gestaltung").join(p.file_name().unwrap()))
                .map_err(|e| e.to_string())?;
        }
    }
    for p in &seiten {
        let mut z = ziel.join("oberflaeche").join(p.file_name().unwrap());
        z.set_extension("gir");
        let out = ausfuehren(
            &werkzeug("gestalt"),
            &[
                "übersetzen",
                &p.display().to_string(),
                "--vertraege",
                &wurzel.join("vertraege").display().to_string(),
                "-o",
                &z.display().to_string(),
            ],
        )?;
        pruefe_status(&out, "Gestalt-Übersetzung")?;
    }
    for p in quellen(&wurzel, "json")? {
        if p.display().to_string().contains("vertraege") {
            fs::copy(&p, ziel.join("vertraege").join(p.file_name().unwrap()))
                .map_err(|e| e.to_string())?;
        }
    }
    let backend = backenddatei(&wurzel)
        .ok_or_else(|| "Keine Gefüge-Datei mit Dienst gefunden.".to_string())?;
    let backend_text = fs::read_to_string(&backend).unwrap_or_default();
    fs::create_dir_all(ziel.join("hintergrund")).map_err(|e| e.to_string())?;
    for p in quellen(&wurzel, "gef")? {
        if p.components().any(|c| c.as_os_str() == "pruefungen") {
            continue;
        }
        let rel = p.strip_prefix(&wurzel).unwrap_or(&p);
        let z = ziel.join(rel);
        if let Some(eltern) = z.parent() {
            fs::create_dir_all(eltern).map_err(|e| e.to_string())?;
        }
        fs::copy(&p, &z).map_err(|e| e.to_string())?;
    }

    // Die Werkzeuge werden mit ausgeliefert, damit Endbenutzer keine
    // Entwicklungsinstallation benötigen. Der Dienst läuft weiterhin im Deuter;
    // das ist in lese_mich.txt und STATUS.md ausdrücklich vermerkt.
    for (werkzeugname, zielname) in [
        ("gefuege", "gefuege"),
        ("gestalt", "gestalt"),
        ("gefuege-start", "gefuege-start"),
    ] {
        let quelle = werkzeug(werkzeugname);
        if !quelle.exists() {
            return Err(format!(
                "Das Werkzeug „{}“ fehlt. Baue zuerst den Arbeitsbereich mit ./werkzeuge/bauen.sh.",
                quelle.display()
            ));
        }
        let ziel_datei = if zielname == "gefuege-start" {
            ziel.join("start")
        } else {
            ziel.join("werkzeuge").join(zielname)
        };
        fs::copy(&quelle, &ziel_datei).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&ziel_datei, fs::Permissions::from_mode(0o755))
                .map_err(|e| e.to_string())?;
        }
    }

    let mut startseite_gir = ziel
        .join("oberflaeche")
        .join(startseite.file_name().unwrap());
    startseite_gir.set_extension("gir");
    let relativ_start = startseite_gir
        .strip_prefix(&ziel)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "oberflaeche/start.gir".into());
    let relativ_backend = backend
        .strip_prefix(&wurzel)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "hintergrund/hauptwerk.gef".into());
    let startmanifest = serde_json::json!({
        "name": name,
        "version": version,
        "hintergrund": relativ_backend,
        "seite": relativ_start,
        "vertraege": "vertraege",
        "datenbank": format!("daten/{}.db", name.to_lowercase()),
        "adresse": manifest_wert(&wurzel, "adresse").unwrap_or_else(|| "127.0.0.1:7878".into()),
        "initialisieren": backend_text.contains("werk Initialisieren")
    });
    fs::write(
        ziel.join("start.json"),
        serde_json::to_string_pretty(&startmanifest).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        ziel.join("vorhaben.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "name": name,
            "version": version,
            "art": "deuter-auslieferung",
            "hinweis": "Eigenständig startbare Auslieferung mit gebündelten Laufzeiten. Der Gefüge-Dienst läuft noch im Deuter, nicht als vollständig nativ kompilierter Diensthost."
        }))
        .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        ziel.join("lese_mich.txt"),
        format!(
            "{name} {version}\n\nDEUTER-AUSLIEFERUNG (Stufe 1).\n\nStart:\n  ./start\n\nEnthalten:\n- Gefüge- und Gestalt-Laufzeit (native Werkzeugbinaries)\n- typisiertes Gestalt-IR aller Seiten\n- Gefüge-Quelltext des Dienstes\n- Schnittstellenverträge\n- Gestaltungsdateien\n- SQLite-Datenverzeichnis\n\nDer Start öffnet den Dienst und die native Gestalt-Oberfläche. Es wird kein Browser,\nkein Python, kein Node.js und keine WebView benötigt.\n\nWICHTIG: Der Dienst wird derzeit noch vom Deuter ausgeführt. Das ist keine\nvollständig native Kompilierung des Geschäftsdienstes. Signatur und Notarisierung\nfehlen. Linux/Windows sind nicht verifiziert.\n"
        ),
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Eigenständig startbare Deuter-Auslieferung erzeugt: {}",
        ziel.display()
    );
    println!("Start: {}", ziel.join("start").display());
    Ok(())
}

fn cmd_verpacken(args: &[String]) -> Result<(), String> {
    let wurzel = projekt_argument(args);
    cmd_bauen(&[wurzel.display().to_string()])?;
    let name = manifest_wert(&wurzel, "name").unwrap_or_else(|| "Anwendung".into());
    let version = manifest_wert(&wurzel, "version").unwrap_or_else(|| "0.1.0".into());
    let paket = wurzel.join(format!("{name}-{version}.tar.gz"));
    let status = Command::new("tar")
        .arg("-czf")
        .arg(&paket)
        .arg("-C")
        .arg(wurzel.join("auslieferung"))
        .arg(".")
        .status()
        .map_err(|e| format!("tar konnte nicht gestartet werden: {e}"))?;
    if !status.success() {
        return Err("Das Verpacken mit tar ist fehlgeschlagen.".into());
    }
    println!("Paket erzeugt: {}", paket.display());
    Ok(())
}
