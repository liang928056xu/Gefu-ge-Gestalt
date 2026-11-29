use std::fs;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Startmanifest {
    name: String,
    hintergrund: String,
    seite: String,
    #[serde(default = "standard_vertraege")]
    vertraege: String,
    #[serde(default = "standard_datenbank")]
    datenbank: String,
    #[serde(default = "standard_adresse")]
    adresse: String,
    #[serde(default)]
    initialisieren: bool,
}

fn standard_vertraege() -> String {
    "vertraege".into()
}
fn standard_datenbank() -> String {
    "daten/anwendung.db".into()
}
fn standard_adresse() -> String {
    "127.0.0.1:7878".into()
}

fn main() -> ExitCode {
    match starten() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fehler[start]: {e}");
            ExitCode::FAILURE
        }
    }
}

fn starten() -> Result<(), String> {
    let exe =
        std::env::current_exe().map_err(|e| format!("Eigener Pfad nicht ermittelbar: {e}"))?;
    let app = exe
        .parent()
        .ok_or_else(|| "Das Auslieferungsverzeichnis ist ungültig.".to_string())?
        .to_path_buf();
    let manifest_pfad = app.join("start.json");
    let text = fs::read_to_string(&manifest_pfad).map_err(|e| {
        format!(
            "Die Startdatei „{}“ konnte nicht gelesen werden: {e}",
            manifest_pfad.display()
        )
    })?;
    let manifest: Startmanifest =
        serde_json::from_str(&text).map_err(|e| format!("Die Startdatei ist ungültig: {e}"))?;
    let gefuege = pfad(&app, "werkzeuge/gefuege");
    let gestalt = pfad(&app, "werkzeuge/gestalt");
    for p in [&gefuege, &gestalt] {
        if !p.exists() {
            return Err(format!("Die Laufzeitdatei „{}“ fehlt.", p.display()));
        }
    }
    let datenbank = pfad_relativ(&app, &manifest.datenbank);
    if let Some(eltern) = datenbank.parent() {
        fs::create_dir_all(eltern).map_err(|e| e.to_string())?;
    }
    let hintergrund = pfad_relativ(&app, &manifest.hintergrund);
    let seite = pfad_relativ(&app, &manifest.seite);
    if !hintergrund.exists() {
        return Err(format!(
            "Der Hintergrund „{}“ fehlt.",
            hintergrund.display()
        ));
    }
    if !seite.exists() {
        return Err(format!("Die Oberfläche „{}“ fehlt.", seite.display()));
    }
    if manifest.initialisieren {
        let status = Command::new(&gefuege)
            .arg("ausführen")
            .arg(&hintergrund)
            .arg("--werk")
            .arg("Initialisieren")
            .arg("--datenbank")
            .arg(&datenbank)
            .status()
            .map_err(|e| format!("Die Initialisierung konnte nicht gestartet werden: {e}"))?;
        if !status.success() {
            return Err("Die Initialisierung ist fehlgeschlagen.".into());
        }
    }
    let log_pfad = datenbank
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("dienst.log");
    let log = fs::File::create(&log_pfad).map_err(|e| e.to_string())?;
    let mut dienst = Command::new(&gefuege)
        .arg("dienst")
        .arg(&hintergrund)
        .arg("--datenbank")
        .arg(&datenbank)
        .arg("--adresse")
        .arg(&manifest.adresse)
        .stdout(Stdio::from(log.try_clone().map_err(|e| e.to_string())?))
        .stderr(Stdio::from(log))
        .spawn()
        .map_err(|e| format!("Der Gefüge-Dienst konnte nicht gestartet werden: {e}"))?;
    if let Err(e) = warte_auf_dienst(&manifest.adresse, &mut dienst, Duration::from_secs(12)) {
        beende(&mut dienst);
        return Err(format!("{e} Siehe {}", log_pfad.display()));
    }
    println!("{} startet. Dienst: {}", manifest.name, manifest.adresse);
    let vertraege = pfad_relativ(&app, &manifest.vertraege);
    let status = Command::new(&gestalt)
        .arg("öffnen")
        .arg(&seite)
        .arg("--vertraege")
        .arg(&vertraege)
        .arg("--adresse")
        .arg(format!("http://{}", manifest.adresse))
        .status();
    beende(&mut dienst);
    status.map_err(|e| format!("Gestalt konnte nicht gestartet werden: {e}"))?;
    Ok(())
}

fn pfad(app: &Path, relativ: &str) -> PathBuf {
    app.join(relativ)
}

fn pfad_relativ(app: &Path, relativ: &str) -> PathBuf {
    let p = PathBuf::from(relativ);
    if p.is_absolute() { p } else { app.join(p) }
}

fn warte_auf_dienst(adresse: &str, kind: &mut Child, zeitlimit: Duration) -> Result<(), String> {
    let start = Instant::now();
    while start.elapsed() < zeitlimit {
        if let Some(status) = kind.try_wait().map_err(|e| e.to_string())? {
            return Err(format!("Der Dienst wurde vorzeitig beendet ({status})."));
        }
        if TcpStream::connect(adresse).is_ok() {
            return Ok(());
        }
        sleep(Duration::from_millis(100));
    }
    Err("Der Dienst hat das Zeitlimit beim Start überschritten.".into())
}

fn beende(kind: &mut Child) {
    let _ = kind.kill();
    let _ = kind.wait();
}
