use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use gestalt_sprache::abbildung;
use gestalt_sprache::betrachter::{self, Optionen};
use gestalt_sprache::stelle::Diagnose;

const HILFE: &str = "\
Gestalt 0.1.0 — deklarative Sprache für native Oberflächen

Aufruf:
  gestalt prüfen <seite.gest> [optionen]       Syntax, Steuerelemente, Bindungen und Verträge prüfen
  gestalt übersetzen <seite.gest> [optionen]   Typisiertes Oberflächen-IR schreiben
  gestalt öffnen <seite.gest> [optionen]       Seite in einem nativen Fenster ausführen
  gestalt darstellen <seite.gest> [optionen]   Wie „öffnen“
  gestalt abbilden <seite.gest> [optionen]     Seite ohne Fenster nach PNG zeichnen
  gestalt testen [verzeichnis]                 Prüfseiten kompilieren und rendern
  gestalt formatieren <seite.gest>             Quelle normalisieren
  gestalt hilfe                                Diese Hilfe
  gestalt version                              Version ausgeben

Optionen:
  --ansicht <name>        Ansicht in einer Datei auswählen
  --vertraege <verz.>     Verzeichnis mit .schnittstellen.json
  --adresse <url>         Gefüge-Dienst (Standard http://127.0.0.1:7878)
  --breite <zahl>         Fenster-/Abbildbreite
  --hoehe <zahl>          Fenster-/Abbildhöhe
  --warten <ms>           Vor einer Abbildung auf Netzwerkantworten warten
  --struktur              Bei abbilden eine JSON-Struktur der Treffer schreiben
  --zustand name=wert     Seitenzustand vor dem Start vorbelegen (wiederholbar)
  --sitzung <token>       Kurzform für --zustand sitzung=<token>
  -o, --ausgabe <pfad>    Ausgabedatei (.gir oder .png)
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
            println!("gestalt 0.1.0 (Gestalt-Sprachversion 0.1, IR 1)");
            Ok(())
        }
        "prüfen" | "pruefen" => cmd_pruefen(rest),
        "übersetzen" | "uebersetzen" => cmd_uebersetzen(rest),
        "öffnen" | "oeffnen" | "darstellen" => cmd_oeffnen(rest),
        "abbilden" => cmd_abbilden(rest),
        "testen" => cmd_testen(rest),
        "formatieren" => cmd_formatieren(rest),
        other => Err(Diagnose::neu(
            "cli",
            Default::default(),
            "cli.befehl",
            format!("Unbekannter Befehl „{other}“. Nutze „gestalt hilfe“."),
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
                "Es wird eine .gest-Datei erwartet.",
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

/// Liest wiederholte `--klick <name>` für die Abbildung.
fn klickliste(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--klick" {
            if let Some(name) = args.get(i + 1) {
                out.push(name.clone());
            }
            i += 2;
            continue;
        }
        i += 1;
    }
    out
}

/// Liest wiederholte `--zustand name=wert` und die Kurzform `--sitzung token`.
fn zustandsliste(args: &[String]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--zustand" {
            if let Some(paar) = args.get(i + 1) {
                if let Some((n, w)) = paar.split_once('=') {
                    out.push((n.to_string(), w.to_string()));
                }
            }
            i += 2;
            continue;
        }
        if args[i] == "--sitzung" {
            if let Some(token) = args.get(i + 1) {
                out.push(("sitzung".to_string(), token.clone()));
            }
            i += 2;
            continue;
        }
        i += 1;
    }
    out
}

fn lade(pfad: &str, args: &[String]) -> Result<abbildung::Geladen, Diagnose> {
    let ansicht = option(args, "--ansicht", "--ansicht");
    let vertraege = option(args, "--vertraege", "--vertraege").map(PathBuf::from);
    abbildung::lade_quelle(Path::new(pfad), ansicht.as_deref(), vertraege.as_deref())
}

fn optionen(args: &[String]) -> Optionen {
    Optionen {
        adresse: option(args, "--adresse", "--adresse")
            .or_else(|| std::env::var("GEFUEGE_ADRESSE").ok())
            .map(|a| {
                if a.starts_with("http://") {
                    format!("{a}/aufruf")
                } else {
                    format!("http://{a}/aufruf")
                }
            })
            .unwrap_or_else(|| "http://127.0.0.1:7878".to_string()),
        stilpfad: None,
        breite: option(args, "--breite", "--breite").and_then(|s| s.parse().ok()),
        hoehe: option(args, "--hoehe", "--hoehe").and_then(|s| s.parse().ok()),
    }
}

fn cmd_pruefen(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    if Path::new(pfad).extension().and_then(|s| s.to_str()) == Some("gir") {
        let ir = abbildung::lade_ir_datei(Path::new(pfad))
            .map_err(|e| Diagnose::neu(pfad, Default::default(), "gestalt.ir", e))?;
        println!(
            "prüfung erfolgreich: {pfad} ({} Seite(n), Start „{}“)",
            ir.ansichten.len(),
            ir.start
        );
        return Ok(());
    }
    let g = lade(pfad, args)?;
    println!(
        "prüfung erfolgreich: {pfad} ({} Seite(n), Start „{}“, {} Zustände auf der Startseite)",
        g.ir.ansichten.len(),
        g.ir.start,
        g.ir.ansichten
            .iter()
            .find(|a| a.name == g.ir.start)
            .map(|a| a.zustaende.len())
            .unwrap_or(0)
    );
    Ok(())
}

fn cmd_uebersetzen(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let g = lade(pfad, args)?;
    let ziel = option(args, "-o", "--ausgabe")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = PathBuf::from(pfad);
            p.set_extension("gir");
            p
        });
    abbildung::schreibe_ir(&g.ir, &ziel)
        .map_err(|e| Diagnose::neu(pfad, Default::default(), "gestalt.ir", e))?;
    println!("Oberflächen-IR geschrieben: {}", ziel.display());
    Ok(())
}

fn lade_anzeigbar(
    pfad: &str,
    args: &[String],
) -> Result<(gestalt_sprache::satz::IrDokument, Option<PathBuf>), Diagnose> {
    if Path::new(pfad).extension().and_then(|s| s.to_str()) == Some("gir") {
        let mut ir = abbildung::lade_ir_datei(Path::new(pfad))
            .map_err(|e| Diagnose::neu(pfad, Default::default(), "gestalt.ir", e))?;
        if let Some(start) = option(args, "--ansicht", "--ansicht") {
            if !ir.ansichten.iter().any(|a| a.name == start) {
                return Err(Diagnose::neu(
                    pfad,
                    Default::default(),
                    "gestalt.ansicht_unbekannt",
                    format!("Die Ansicht „{start}“ ist nicht enthalten."),
                ));
            }
            ir.start = start;
        }
        Ok((ir, None))
    } else {
        let g = lade(pfad, args)?;
        let stil = g.stilpfad.clone();
        Ok((g.ir, stil))
    }
}

fn cmd_oeffnen(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let (ir, stil) = lade_anzeigbar(pfad, args)?;
    let mut opt = optionen(args);
    if opt.stilpfad.is_none() {
        opt.stilpfad = stil;
    }
    if let Some(b) = opt.breite {
        if b < 480 {
            return Err(Diagnose::neu(
                pfad,
                Default::default(),
                "gestalt.fenster",
                "Die Mindestbreite ist 480.",
            ));
        }
    }
    if let Some(h) = opt.hoehe {
        if h < 360 {
            return Err(Diagnose::neu(
                pfad,
                Default::default(),
                "gestalt.fenster",
                "Die Mindesthöhe ist 360.",
            ));
        }
    }
    betrachter::oeffne(ir, opt)
        .map_err(|e| Diagnose::neu(pfad, Default::default(), "gestalt.fenster", e))
}

fn cmd_abbilden(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let (ir, stil) = lade_anzeigbar(pfad, args)?;
    let mut opt = optionen(args);
    if opt.stilpfad.is_none() {
        opt.stilpfad = stil;
    }
    let ziel = option(args, "-o", "--ausgabe")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = PathBuf::from(pfad);
            p.set_extension("png");
            p
        });
    let warten = option(args, "--warten", "--warten")
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let struktur = hat_flag(args, "--struktur");
    let mit_leiste = hat_flag(args, "--leiste");
    let vorbelegung = zustandsliste(args);
    let klicks = klickliste(args);
    betrachter::abbilden(
        ir,
        opt,
        &ziel,
        Duration::from_millis(warten),
        struktur,
        &vorbelegung,
        mit_leiste,
        &klicks,
    )
        .map_err(|e| Diagnose::neu(pfad, Default::default(), "gestalt.abbilden", e))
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
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("gest"))
        .collect();
    dateien.sort();
    let mut bestanden = 0;
    let mut fehlgeschlagen = 0;
    for datei in dateien {
        let text = datei.display().to_string();
        let ergebnis = (|| -> Result<(), String> {
            let geladen = abbildung::lade_quelle(&datei, None, None).map_err(|e| e.to_string())?;
            let mut lz = gestalt_sprache::laufzeit::Laufzeit::neu(
                geladen.ir.clone(),
                "http://127.0.0.1:7878/aufruf",
                geladen.stilpfad.clone(),
            )?;
            lz.warte_auf_netz(Duration::from_millis(100));
            let pixmap = gestalt_sprache::laufzeit::zeichne(&mut lz, 900, 600);
            if pixmap.width() != 900 || pixmap.height() != 600 {
                return Err("Die Abbildung hat die falsche Größe.".into());
            }
            Ok(())
        })();
        match ergebnis {
            Ok(()) => {
                bestanden += 1;
                println!("bestanden: {text}");
            }
            Err(e) => {
                fehlgeschlagen += 1;
                eprintln!("fehlgeschlagen: {text}\n  {e}");
            }
        }
    }
    println!("Prüfung: {bestanden} bestanden, {fehlgeschlagen} fehlgeschlagen");
    if fehlgeschlagen > 0 {
        Err(Diagnose::neu(
            "prüfungen",
            Default::default(),
            "test.fehlgeschlagen",
            "Mindestens eine Prüfseite ist fehlgeschlagen.",
        ))
    } else {
        Ok(())
    }
}

fn cmd_formatieren(args: &[String]) -> Result<(), Diagnose> {
    let pfad = datei_argument(args)?;
    let quelle = std::fs::read_to_string(pfad)
        .map_err(|e| Diagnose::neu(pfad, Default::default(), "cli.datei_lesen", e.to_string()))?;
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
