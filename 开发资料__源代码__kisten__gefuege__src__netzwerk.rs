use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Einfacher HTTP/1.1-POST-Client für lokale Geräte- und Telemetrie-Dienste.
/// Es wird bewusst nur unverschlüsseltes HTTP unterstützt; TLS gehört vor den Dienst.
pub fn http_post(url: &str, rumpf: &str, zeitlimit: Duration) -> Result<String, String> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| "Die URL muss mit „http://“ beginnen.".to_string())?;
    let (host_port, pfad) = match rest.split_once('/') {
        Some((h, p)) => (h, format!("/{p}")),
        None => (rest, "/".to_string()),
    };
    if host_port.is_empty() {
        return Err("Die URL enthält keinen Host.".into());
    }
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (
            h.to_string(),
            p.parse::<u16>()
                .map_err(|_| "Ungültiger Port in der URL.".to_string())?,
        ),
        None => (host_port.to_string(), 80),
    };
    let adresse = format!("{host}:{port}");
    let ziel = adresse
        .to_socket_addrs()
        .map_err(|e| format!("Die Adresse „{adresse}“ ist nicht auflösbar: {e}"))?
        .next()
        .ok_or_else(|| format!("Die Adresse „{adresse}“ ist nicht erreichbar."))?;
    let mut strom = TcpStream::connect_timeout(&ziel, zeitlimit)
        .map_err(|e| format!("Keine Verbindung zu „{adresse}“: {e}"))?;
    strom
        .set_read_timeout(Some(zeitlimit))
        .map_err(|e| e.to_string())?;
    strom
        .set_write_timeout(Some(zeitlimit))
        .map_err(|e| e.to_string())?;
    let bytes = rumpf.as_bytes();
    let kopf = format!(
        "POST {pfad} HTTP/1.1\r\nHost: {adresse}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    strom
        .write_all(kopf.as_bytes())
        .and_then(|_| strom.write_all(bytes))
        .and_then(|_| strom.flush())
        .map_err(|e| format!("Anfrage konnte nicht gesendet werden: {e}"))?;
    let mut antwort = Vec::new();
    strom
        .read_to_end(&mut antwort)
        .map_err(|e| format!("Antwort konnte nicht gelesen werden: {e}"))?;
    let text = String::from_utf8_lossy(&antwort);
    let (kopf, koerper) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| "Ungültige HTTP-Antwort.".to_string())?;
    let status = kopf
        .lines()
        .next()
        .and_then(|z| z.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| "Ungültige HTTP-Statuszeile.".to_string())?;
    if !(200..300).contains(&status) {
        return Err(format!("HTTP-Status {status}"));
    }
    Ok(koerper.to_string())
}
