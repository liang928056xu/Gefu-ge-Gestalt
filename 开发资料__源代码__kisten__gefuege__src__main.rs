use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gefuege_sprache::datenbank::Datenbank;
use gefuege_sprache::deutung::Deuter;
use gefuege_sprache::dienst::{Dienst, Dienstkonfiguration};
use gefuege_sprache::nativ;
use gefuege_sprache::satz::Programm;
use gefuege_sprache::satzbau;
use gefuege_sprache::stelle::Diagnose;
use gefuege_sprache::typpruefung;
use gefuege_sprache::vertrag;
use gefuege_sprache::wortanalyse;

const HILFE: &str = "\
Gefüge 0.1.0 — Sprache für Geschäftslogik, Dienste und Zustandsstrukturen

Aufruf:
  gefuege prüfen <datei.gef>              Syntax, Typen, Zustände und Verträge prüfen
  gefuege ausführen <datei.gef> [optionen]  Programm mit dem Deuter ausführen
  gefuege übersetzen <datei.gef> [optionen]  Werk nativ nach Maschinencode übersetzen
  gefuege vertrag <datei.gef> [optionen]     Typisierte Schnittstellenverträge erzeugen
  gefuege dienst <datei.gef> [optionen]      HTTP-Dienst starten
  gefuege nativ-dienst <datei.gef> --dienst <name> --port <port>
                                             nativen HTTP-Dienst (Ganzzahl-Subset) bauen
  gefuege testen [verzeichnis]               Prüfprogramme ausführen
  gefuege formatieren <datei.gef>            Quelle normalisieren
  gefuege bauen [verzeichnis]                Projekt über die Werkstatt bauen
  gefuege hilfe                              Diese Hilfe
  gefuege version                            Version ausgeben

Optionen:
  --werk <name>          Werk für ausführen/übersetzen auswählen
  --datenbank <pfad>     SQLite-Datei für ausführen/dienst
  --adresse <host:port>  Bindeadresse des Dienstes (Standard 127.0.0.1:7878)
  -o, --ausgabe <pfad>   Zieldatei oder Zielverzeichnis
  --stumm                Keine Programmausgaben im Deuter zeigen

Der Deuter ist ein Entwicklungsinterpreter. Nur „übersetzen“ erzeugt ein natives
Maschinenprogramm; der native Kern der Stufe 1 unterstützt Ganzzahlen,
Wahrheitswerte, Prozeduren, Rekursion, Wenn, Solange und ausgeben.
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
        "hilfe" | "--help" | "-h" | "Hilfe" => {
            print!("{HILFE}");
            Ok(())
        }
        "version" | "--version" | "-V" => {
            println!("gefuege 0.1.0 (Gefüge-Sprachversion 0.1, Protokoll 1)");
            Ok(())
        }
        "prüfen" | "pruefen" => cmd_pruefen(rest),
        "ausführen" | "ausfuehren" => cmd_ausfuehren(rest),
        "übersetzen" | "uebersetzen" => cmd_uebersetzen(rest),
        "nativ-dienst" => cmd_nativ_dienst(rest),
        "vertrag" => cmd_vertrag(rest),
        "dienst" => cmd_dienst(rest),
        "testen" => cmd_testen(rest),
        "formatieren" => cmd_formatieren(rest),
        "bauen" => cmd_bauen(rest),
        other => Err(Diagnose::neu(
            "cli",
            Default::default(),
            "cli.befehl",
            format!("Unbekannter Befehl „{other}“. Nutze „gefuege hilfe“."),
        )),
    };
    match ergebnis {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn datei_argument(args: &[String]) -> Result<&str, Diagnose> {
    args.iter()
        .find(|a| !a.starts_with('-'))
        .map(String::as_str)
        .ok_or_else(|| {
            Diagnose::neu(
                "cli",
                Default::default(),
                "cli.datei",
                "Es wird eine .gef-Datei erwartet.",
            )
        })
}

fn option(args: &[String], kurz: &str, lang: &str) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == kurz || args[i] == lang {
            return args.get(i + 1).cloned();
        }
        i += 1;
    }
    None
}

fn hat_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn lade(pfad: &str) -> Result<Programm, Diagnose> {
    let mut geladen = std::collections::HashSet::new();
    let mut stapel = Vec::new();
    let programm = lade_rekursiv(Path::new(pfad), &mut geladen, &mut stapel)?;
    typpruefung::pruefe(&programm)?;
    Ok(programm)
}

fn lade_rekursiv(
    pfad: &Path,
    geladen: &mut std::collections::HashSet<PathBuf>,
    stapel: &mut Vec<PathBuf>,
) -> Result<Programm, Diagnose> {
    let kanonisch = std::fs::canonicalize(pfad).unwrap_or_else(|_| pfad.to_path_buf());
    if stapel.contains(&kanonisch) {
        return Err(Diagnose::neu(
            pfad.display().to_string(),
            Default::default(),
            "modul.zyklus",
            format!(
                "Der Importzyklus über „{}“ ist nicht zulässig.",
                pfad.display()
            ),
        ));
    }
    if geladen.contains(&kanonisch) {
        return Ok(Programm::leer(pfad.display().to_string()));
    }
    let quelle = std::fs::read_to_string(pfad).map_err(|e| {
        Diagnose::neu(
            pfad.display().to_string(),
            Default::default(),
            "cli.datei_lesen",
            format!("Die Datei konnte nicht gelesen werden: {e}"),
        )
    })?;
    let datei = pfad.display().to_string();
    let mut analyse = wortanalyse::Wortanalyse::neu(&quelle, &datei);
    let tokens = analyse.analysieren()?;
    let mut programm = satzbau::analysiere(tokens, &datei)?;
    let importe = programm.importe.clone();
    programm.importe.clear();
    stapel.push(kanonisch.clone());
    for import in importe {
        let basis = pfad.parent().unwrap_or_else(|| Path::new("."));
        let ziel = basis.join(&import.pfad);
        if !ziel.exists() {
            return Err(Diagnose::neu(
                &datei,
                import.stelle,
                "modul.nicht_gefunden",
                format!(
                    "Die importierte Datei „{}“ existiert nicht.",
                    ziel.display()
                ),
            ));
        }
        let mut teil = lade_rekursiv(&ziel, geladen, stapel)?;
        programm.strukturen.append(&mut teil.strukturen);
        programm.tabellen.append(&mut teil.tabellen);
        programm.prozeduren.append(&mut teil.prozeduren);
        programm.werke.append(&mut teil.werke);
        programm.zustandswerke.append(&mut teil.zustandswerke);
        programm.schnittstellen.append(&mut teil.schnittstellen);
        programm.dienste.append(&mut teil.dienste);
    }
    stapel.pop();
    geladen.insert(kanonisch);
    Ok(programm)
}

fn cmd_pruefen(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let p = lade(pfad)?;
    println!(
        "prüfung erfolgreich: {pfad} ({} Strukturen, {} Tabellen, {} Prozeduren, {} Dienste)",
        p.strukturen.len(),
        p.tabellen.len(),
        p.prozeduren.len(),
        p.dienste.len()
    );
    Ok(())
}

fn cmd_ausfuehren(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let programm = lade(pfad)?;
    let mut deuter = Deuter::neu(programm.clone());
    if let Some(db) = option(args, "--datenbank", "--db") {
        let datenbank = Datenbank::oeffnen(&db)
            .map_err(|e| Diagnose::neu(pfad, Default::default(), "datenbank.oeffnen", e.text))?;
        datenbank
            .schema_anlegen(&programm)
            .map_err(|e| Diagnose::neu(pfad, Default::default(), "datenbank.schema", e.text))?;
        deuter = deuter.mit_datenbank(datenbank);
    }
    deuter.still = hat_flag(args, "--stumm");
    let werk = option(args, "--werk", "--werk");
    let ergebnis = if let Some(werk) = werk {
        deuter.deute_werk(&werk)
    } else {
        deuter.deute_erstes_werk()
    };
    ergebnis.map_err(|e| Diagnose::neu(pfad, Default::default(), e.art, e.text))
}

fn cmd_uebersetzen(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let programm = lade(pfad)?;
    let werk = option(args, "--werk", "--werk")
        .or_else(|| programm.werke.first().map(|w| w.name.clone()))
        .ok_or_else(|| {
            Diagnose::neu(
                pfad,
                Default::default(),
                "nativ.werk",
                "Das Programm enthält kein Werk.",
            )
        })?;
    let ausgabe = option(args, "-o", "--ausgabe")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let stem = Path::new(pfad)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("programm");
            Path::new("auslieferung").join(stem)
        });
    if let Some(eltern) = ausgabe.parent() {
        std::fs::create_dir_all(eltern).map_err(|e| {
            Diagnose::neu(pfad, Default::default(), "cli.verzeichnis", e.to_string())
        })?;
    }
    let ziel = nativ::uebersetze(&programm, &werk, &ausgabe)?;
    println!("nativ übersetzt: {}", ziel.display());
    Ok(())
}

fn cmd_nativ_dienst(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let programm = lade(pfad)?;
    let dienst = option(args, "--dienst", "--dienst").ok_or_else(|| {
        Diagnose::neu(pfad, Default::default(), "cli.dienst", "Es wird --dienst <name> erwartet.")
    })?;
    let port = option(args, "--port", "--port")
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(7890);
    let ausgabe = option(args, "-o", "--ausgabe")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("auslieferung/nativdienst"));
    if let Some(eltern) = ausgabe.parent() {
        std::fs::create_dir_all(eltern).map_err(|e| {
            Diagnose::neu(pfad, Default::default(), "cli.verzeichnis", e.to_string())
        })?;
    }
    let ziel = nativ::uebersetze_nativ_dienst(&programm, &dienst, port, &ausgabe)?;
    println!("nativer Dienst übersetzt: {}", ziel.display());
    Ok(())
}

fn cmd_vertrag(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let programm = lade(pfad)?;
    let vertraege = vertrag::vertraege(&programm);
    if vertraege.is_empty() {
        return Err(Diagnose::neu(
            pfad,
            Default::default(),
            "vertrag.fehlt",
            "Die Datei deklariert keine Schnittstelle.",
        ));
    }
    let ziel = option(args, "-o", "--ausgabe")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new("vertraege").to_path_buf());
    std::fs::create_dir_all(&ziel)
        .map_err(|e| Diagnose::neu(pfad, Default::default(), "cli.verzeichnis", e.to_string()))?;
    for v in &vertraege {
        let text = vertrag::vertrag_json(v)
            .map_err(|e| Diagnose::neu(pfad, Default::default(), "vertrag.json", e))?;
        let datei = ziel.join(format!("{}.schnittstellen.json", v.name));
        std::fs::write(&datei, text).map_err(|e| {
            Diagnose::neu(pfad, Default::default(), "vertrag.schreiben", e.to_string())
        })?;
        println!("Vertrag geschrieben: {}", datei.display());
    }
    Ok(())
}

fn cmd_dienst(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let programm = lade(pfad)?;
    if programm.dienste.is_empty() {
        return Err(Diagnose::neu(
            pfad,
            Default::default(),
            "dienst.fehlt",
            "Die Datei deklariert keinen Dienst.",
        ));
    }
    let adresse = option(args, "--adresse", "--adresse")
        .or_else(|| std::env::var("GEFUEGE_ADRESSE").ok())
        .unwrap_or_else(|| "127.0.0.1:7878".to_string());
    let datenbank = option(args, "--datenbank", "--db")
        .or_else(|| std::env::var("GEFUEGE_DATENBANK").ok())
        .unwrap_or_else(|| "daten/gefuege.db".to_string());
    Dienst::starten(
        programm,
        Dienstkonfiguration {
            adresse,
            datenbankpfad: datenbank,
        },
    )
    .map_err(|e| Diagnose::neu(pfad, Default::default(), "dienst.start", e))
}

fn cmd_testen(args: &[String]) -> Result<(), Diagnose> {
    let verzeichnis = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("prüfungen"));
    if !verzeichnis.is_dir() {
        return Err(Diagnose::neu(
            verzeichnis.display().to_string(),
            Default::default(),
            "test.verzeichnis",
            "Das Prüfverzeichnis existiert nicht.",
        ));
    }
    let mut dateien: Vec<PathBuf> = std::fs::read_dir(&verzeichnis)
        .map_err(|e| {
            Diagnose::neu(
                verzeichnis.display().to_string(),
                Default::default(),
                "test.verzeichnis",
                e.to_string(),
            )
        })?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("gef"))
        .collect();
    dateien.sort();
    let mut bestanden = 0usize;
    let mut fehlgeschlagen = 0usize;
    for datei in dateien {
        let pfad = datei.display().to_string();
        let ergebnis = (|| -> Result<(), Diagnose> {
            let programm = lade(&pfad)?;
            let mut deuter = Deuter::neu(programm);
            deuter.still = true;
            deuter
                .deute_erstes_werk()
                .map_err(|e| Diagnose::neu(&pfad, Default::default(), e.art, e.text))?;
            let erwartet = datei.with_extension("erwartet");
            if erwartet.exists() {
                let soll = std::fs::read_to_string(&erwartet).map_err(|e| {
                    Diagnose::neu(&pfad, Default::default(), "test.erwartet", e.to_string())
                })?;
                let ist = deuter.ausgaben.join("\n");
                if ist.trim_end() != soll.trim_end() {
                    return Err(Diagnose::neu(
                        &pfad,
                        Default::default(),
                        "test.ausgabe",
                        format!(
                            "Die Ausgabe weicht ab.\n  erwartet: {}\n  tatsächlich: {}",
                            soll.trim_end(),
                            ist
                        ),
                    ));
                }
            }
            Ok(())
        })();
        match ergebnis {
            Ok(()) => {
                bestanden += 1;
                println!("bestanden: {pfad}");
            }
            Err(e) => {
                fehlgeschlagen += 1;
                eprintln!("fehlgeschlagen: {pfad}\n  {e}");
            }
        }
    }
    println!("Prüfung: {bestanden} bestanden, {fehlgeschlagen} fehlgeschlagen");
    if fehlgeschlagen > 0 {
        Err(Diagnose::neu(
            "prüfungen",
            Default::default(),
            "test.fehlgeschlagen",
            format!("{fehlgeschlagen} Prüfprogramm(e) fehlgeschlagen."),
        ))
    } else {
        Ok(())
    }
}

fn cmd_formatieren(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let quelle = std::fs::read_to_string(pfad)
        .map_err(|e| Diagnose::neu(pfad, Default::default(), "cli.datei_lesen", e.to_string()))?;
    // Strukturelle Formatierung ist Aufgabe des späteren Formatters. Stufe 1
    // normalisiert Zeilenenden, entfernt nachlaufende Leerzeichen und erzwingt
    // genau einen abschließenden Zeilenumbruch.
    let mut zeilen: Vec<String> = quelle
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .map(|z| z.trim_end().to_string())
        .collect();
    while zeilen.last().is_some_and(|z| z.is_empty()) {
        zeilen.pop();
    }
    let mut neu = zeilen.join("\n");
    if !neu.is_empty() {
        neu.push('\n');
    }
    std::fs::write(pfad, neu)
        .map_err(|e| Diagnose::neu(pfad, Default::default(), "cli.schreiben", e.to_string()))?;
    println!("formatiert: {pfad}");
    Ok(())
}

fn cmd_bauen(args: &[String]) -> Result<(), Diagnose> {
    let verzeichnis = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut werkstatt = std::path::PathBuf::from("werkstatt");
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let kandidat = dir.join("werkstatt");
            if kandidat.exists() {
                werkstatt = kandidat;
            }
        }
    }
    let status = std::process::Command::new(werkstatt)
        .arg("bauen")
        .arg(&verzeichnis)
        .status();
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(Diagnose::neu(
            "bauen",
            Default::default(),
            "bauen.fehlgeschlagen",
            format!("Die Werkstatt endete mit {s}."),
        )),
        Err(e) => Err(Diagnose::neu(
            "bauen",
            Default::default(),
            "bauen.werkstatt",
            format!("Die Werkstatt konnte nicht gestartet werden: {e}"),
        )),
    }
}
