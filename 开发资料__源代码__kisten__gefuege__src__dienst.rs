use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gemeinsam::{Antwort, Aufruf, PROTOKOLLVERSION};

use crate::datenbank::Datenbank;
use crate::deutung::Deuter;
use crate::satz::{Programm, Typ};

pub struct Dienstkonfiguration {
    pub adresse: String,
    pub datenbankpfad: String,
}

pub struct Dienst {
    deuter: Deuter,
    programm: Programm,
}

impl Dienst {
    pub fn neu(programm: Programm, konfiguration: Dienstkonfiguration) -> Result<Self, String> {
        let db = Datenbank::oeffnen(&konfiguration.datenbankpfad)
            .map_err(|e| format!("Datenbank konnte nicht geöffnet werden: {e}"))?;
        db.schema_anlegen(&programm)
            .map_err(|e| format!("Schema konnte nicht angelegt werden: {e}"))?;
        let deuter = Deuter::neu(programm.clone()).mit_datenbank(db);
        Ok(Self { deuter, programm })
    }

    pub fn starten(programm: Programm, konfiguration: Dienstkonfiguration) -> Result<(), String> {
        let adresse = konfiguration.adresse.clone();
        let dienst = Arc::new(Mutex::new(Self::neu(programm, konfiguration)?));
        let listener = TcpListener::bind(&adresse)
            .map_err(|e| format!("Der Dienst konnte nicht an {adresse} gebunden werden: {e}"))?;
        println!("Gefüge-Dienst lauscht auf http://{adresse}/aufruf");
        println!("Protokollversion: {PROTOKOLLVERSION}");
        for strom in listener.incoming() {
            match strom {
                Ok(strom) => {
                    let dienst = Arc::clone(&dienst);
                    std::thread::spawn(move || {
                        if let Err(e) = behandle_verbindung(strom, dienst) {
                            eprintln!("fehler[netzwerk.verbindung]: {e}");
                        }
                    });
                }
                Err(e) => eprintln!("fehler[netzwerk.annahme]: {e}"),
            }
        }
        Ok(())
    }

    fn aufruf(&mut self, aufruf: &Aufruf) -> Antwort {
        if aufruf.protokoll != PROTOKOLLVERSION {
            return Antwort::fehler(
                "netzwerk.protokoll",
                format!(
                    "Protokollversion {} wird nicht unterstützt (erwartet {}).",
                    aufruf.protokoll, PROTOKOLLVERSION
                ),
            );
        }
        let Some(dienst) = self.programm.dienst(&aufruf.schnittstelle) else {
            return Antwort::fehler(
                "dienst.unbekannt",
                format!("Der Dienst „{}“ ist nicht vorhanden.", aufruf.schnittstelle),
            );
        };
        let Some(zugang) = dienst.zugaenge.iter().find(|z| z.name == aufruf.zugang) else {
            return Antwort::fehler(
                "zugang.unbekannt",
                format!(
                    "Der Zugang „{}“ ist im Dienst „{}“ nicht vorhanden.",
                    aufruf.zugang, aufruf.schnittstelle
                ),
            );
        };
                let typ = zugang.ergebnis.clone();
        if let Err(e) = self.deuter.transaktion_starten() {
            return Antwort::fehler("datenbank.transaktion", e);
        }
        match self.deuter.rufe_zugang(
            &aufruf.schnittstelle,
            &aufruf.zugang,
            aufruf.parameter.clone(),
            aufruf.sitzung.as_deref(),
        ) {
            Ok(wert) => match self.deuter.transaktion_bestaetigen() {
                Ok(()) => {
                    let daten = self.deuter.json_ergebnis(&wert, &typ);
                    Antwort::erfolg(daten)
                }
                Err(e) => Antwort::fehler("datenbank.transaktion", e),
            },
            Err(e) => {
                let _ = self.deuter.transaktion_zurueckrollen();
                let art = if e.art.is_empty() {
                    "intern.fehler".to_string()
                } else {
                    e.art.clone()
                };
                Antwort::fehler(art, e.text)
            }
        }
    }
}

fn behandle_verbindung(mut strom: TcpStream, dienst: Arc<Mutex<Dienst>>) -> std::io::Result<()> {
    strom.set_read_timeout(Some(Duration::from_secs(30)))?;
    strom.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut leser = BufReader::new(strom.try_clone()?);
    let mut anfragezeile = String::new();
    if leser.read_line(&mut anfragezeile)? == 0 {
        return Ok(());
    }
    let teile: Vec<&str> = anfragezeile.trim_end().split(' ').collect();
    if teile.len() < 2 {
        return antworte(
            &mut strom,
            400,
            &Antwort::fehler("netzwerk.anfrage", "Ungültige HTTP-Anfrage."),
        );
    }
    let methode = teile[0];
    let pfad = teile[1];
    let mut inhalt_laenge = 0usize;
    let mut kopfzeilen = Vec::new();
    loop {
        let mut zeile = String::new();
        if leser.read_line(&mut zeile)? == 0 {
            break;
        }
        if zeile == "\r\n" || zeile == "\n" {
            break;
        }
        if let Some((name, wert)) = zeile.split_once(':') {
            let name = name.trim().to_ascii_lowercase();
            let wert = wert.trim().to_string();
            if name == "content-length" {
                inhalt_laenge = wert.parse().unwrap_or(0);
            }
            kopfzeilen.push((name, wert));
        }
    }
    if methode == "GET" && pfad == "/gesundheit" {
        let anzahl = dienst.lock().map(|d| d.programm.dienste.len()).unwrap_or(0);
        return antworte_json(
            &mut strom,
            200,
            &serde_json::json!({
                "ok": true,
                "dienst": "gefuege",
                "dienste": anzahl,
                "protokoll": PROTOKOLLVERSION
            }),
        );
    }
        if methode == "GET" && (pfad == "/" || pfad == "/index.html") {
        let anzahl = dienst.lock().map(|d| d.programm.dienste.len()).unwrap_or(0);
        return antworte_json(
            &mut strom,
            200,
            &serde_json::json!({
                "ok": true,
                "dienst": "gefuege",
                "dienste": anzahl,
                "protokoll": PROTOKOLLVERSION,
                "aufruf": "POST /aufruf",
                "gesundheit": "GET /gesundheit"
            }),
        );
    }
    if methode != "POST" || !pfad.starts_with("/aufruf") {
        return antworte(
            &mut strom,
            404,
            &Antwort::fehler("netzwerk.pfad", "Unbekannter Pfad. Nutze POST /aufruf oder GET /gesundheit."),
        );
    }
    if inhalt_laenge > 4 * 1024 * 1024 {
        return antworte(
            &mut strom,
            413,
            &Antwort::fehler("netzwerk.zu_gross", "Die Anfrage ist zu groß."),
        );
    }
    let mut koerper = vec![0u8; inhalt_laenge];
    leser.read_exact(&mut koerper)?;
    let aufruf: Aufruf = match serde_json::from_slice(&koerper) {
        Ok(a) => a,
        Err(e) => {
            return antworte(
                &mut strom,
                400,
                &Antwort::fehler(
                    "netzwerk.json",
                    format!("Die Anfrage ist kein gültiges Aufruf-JSON: {e}"),
                ),
            );
        }
    };
    let antwort = match dienst.lock() {
        Ok(mut d) => d.aufruf(&aufruf),
        Err(_) => Antwort::fehler("intern.fehler", "Der Dienst ist nicht verfügbar."),
    };
    antworte(&mut strom, 200, &antwort)
}

fn antworte(strom: &mut TcpStream, status: u16, antwort: &Antwort) -> std::io::Result<()> {
    let koerper = serde_json::to_vec(antwort).unwrap_or_else(|_| b"{}".to_vec());
    antworte_roh(strom, status, "application/json; charset=utf-8", &koerper)
}

fn antworte_json(
    strom: &mut TcpStream,
    status: u16,
    wert: &serde_json::Value,
) -> std::io::Result<()> {
    let koerper = serde_json::to_vec(wert).unwrap_or_else(|_| b"{}".to_vec());
    antworte_roh(strom, status, "application/json; charset=utf-8", &koerper)
}

fn antworte_roh(
    strom: &mut TcpStream,
    status: u16,
    typ: &str,
    koerper: &[u8],
) -> std::io::Result<()> {
    let grund = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    let kopf = format!(
        "HTTP/1.1 {status} {grund}\r\nContent-Type: {typ}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        koerper.len()
    );
    strom.write_all(kopf.as_bytes())?;
    strom.write_all(koerper)?;
    strom.flush()
}

pub fn typ_anzeige(typ: &Typ) -> String {
    typ.anzeige()
}
