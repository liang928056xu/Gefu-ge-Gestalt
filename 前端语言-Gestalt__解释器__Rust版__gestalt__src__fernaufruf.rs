use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use gemeinsam::{Antwort, Aufruf};

#[derive(Debug, Clone)]
pub struct Ferndienst {
    pub host: String,
    pub port: u16,
    pub pfad: String,
}

impl Ferndienst {
    pub fn aus_adresse(adresse: &str) -> Result<Self, String> {
        let rest = adresse
            .strip_prefix("http://")
            .ok_or_else(|| "Die Dienstadresse muss mit „http://“ beginnen.".to_string())?;
        let (host_port, pfad) = match rest.split_once('/') {
            Some((h, p)) => (h, format!("/{p}")),
            None => (rest, "/aufruf".to_string()),
        };
        let (host, port) = match host_port.rsplit_once(':') {
            Some((h, p)) => (
                h.to_string(),
                p.parse::<u16>()
                    .map_err(|_| "Ungültiger Port in der Dienstadresse.".to_string())?,
            ),
            None => (host_port.to_string(), 80),
        };
        let pfad = if pfad == "/" {
            "/aufruf".to_string()
        } else {
            pfad
        };
        Ok(Self { host, port, pfad })
    }

    pub fn aufrufen(&self, aufruf: &Aufruf, zeitlimit: Duration) -> Result<Antwort, String> {
        let adresse = format!("{}:{}", self.host, self.port);
        let ziel = adresse
            .to_socket_addrs()
            .map_err(|e| format!("Die Dienstadresse „{adresse}“ ist nicht auflösbar: {e}"))?
            .next()
            .ok_or_else(|| format!("Die Dienstadresse „{adresse}“ ist nicht erreichbar."))?;
        let mut strom = TcpStream::connect_timeout(&ziel, zeitlimit)
            .map_err(|e| format!("Keine Verbindung zum Gefüge-Dienst: {e}"))?;
        strom
            .set_read_timeout(Some(zeitlimit))
            .map_err(|e| e.to_string())?;
        strom
            .set_write_timeout(Some(zeitlimit))
            .map_err(|e| e.to_string())?;
        let koerper = serde_json::to_vec(aufruf)
            .map_err(|e| format!("Der Aufruf konnte nicht serialisiert werden: {e}"))?;
        let kopf = format!(
            "POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
            self.pfad,
            adresse,
            koerper.len()
        );
        strom
            .write_all(kopf.as_bytes())
            .and_then(|_| strom.write_all(&koerper))
            .and_then(|_| strom.flush())
            .map_err(|e| format!("Der Aufruf konnte nicht gesendet werden: {e}"))?;
        let mut leser = BufReader::new(strom);
        let mut statuszeile = String::new();
        leser
            .read_line(&mut statuszeile)
            .map_err(|e| format!("Keine Antwort vom Dienst: {e}"))?;
        let status: u16 = statuszeile
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| "Ungültige HTTP-Antwort.".to_string())?;
        let mut laenge = 0usize;
        loop {
            let mut zeile = String::new();
            if leser.read_line(&mut zeile).map_err(|e| e.to_string())? == 0 {
                break;
            }
            if zeile == "\r\n" || zeile == "\n" {
                break;
            }
            if let Some((name, wert)) = zeile.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    laenge = wert.trim().parse().unwrap_or(0);
                }
            }
        }
        let mut puffer = vec![0u8; laenge];
        leser
            .read_exact(&mut puffer)
            .map_err(|e| format!("Die Antwort wurde unvollständig gelesen: {e}"))?;
        let antwort: Antwort = serde_json::from_slice(&puffer)
            .map_err(|e| format!("Die Dienstantwort ist kein gültiges JSON: {e}"))?;
        if status != 200 && antwort.ok {
            return Err(format!("Der Dienst antwortete mit HTTP {status}."));
        }
        Ok(antwort)
    }
}

pub fn leite_fehlertext(antwort: &Antwort) -> String {
    antwort
        .fehler
        .as_ref()
        .map(|f| f.text.clone())
        .unwrap_or_else(|| "Unbekannter Dienstfehler.".to_string())
}
