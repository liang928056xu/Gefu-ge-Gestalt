//! Minimaler MQTT-3.1.1-Client: CONNECT, PUBLISH QoS 0 und SUBSCRIBE QoS 0.
//! Kein TLS, keine persistente Sitzung, keine QoS-1/2-Zustellung.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

fn verbinde(adresse: &str, zeitlimit: Duration) -> Result<TcpStream, String> {
    let ziel = adresse
        .to_socket_addrs()
        .map_err(|e| format!("MQTT-Adresse „{adresse}“ ist ungültig: {e}"))?
        .next()
        .ok_or_else(|| format!("MQTT-Adresse „{adresse}“ ist nicht erreichbar."))?;
    let strom = TcpStream::connect_timeout(&ziel, zeitlimit)
        .map_err(|e| format!("Keine MQTT-Verbindung zu „{adresse}“: {e}"))?;
    strom
        .set_read_timeout(Some(zeitlimit))
        .map_err(|e| e.to_string())?;
    strom
        .set_write_timeout(Some(zeitlimit))
        .map_err(|e| e.to_string())?;
    Ok(strom)
}

fn utf8(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + text.len());
    out.extend_from_slice(&(text.len() as u16).to_be_bytes());
    out.extend_from_slice(text.as_bytes());
    out
}

fn restlaenge(mut n: usize) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut b = (n % 128) as u8;
        n /= 128;
        if n > 0 {
            b |= 0x80;
        }
        out.push(b);
        if n == 0 {
            break;
        }
    }
    out
}

fn packet(kopf: u8, koerper: &[u8]) -> Vec<u8> {
    let mut out = vec![kopf];
    out.extend(restlaenge(koerper.len()));
    out.extend_from_slice(koerper);
    out
}

fn sende(strom: &mut TcpStream, kopf: u8, koerper: &[u8]) -> Result<(), String> {
    strom
        .write_all(&packet(kopf, koerper))
        .map_err(|e| format!("MQTT-Paket konnte nicht gesendet werden: {e}"))
}

fn lies_restlaenge(strom: &mut TcpStream) -> Result<usize, String> {
    let mut wert = 0usize;
    let mut faktor = 1usize;
    for _ in 0..4 {
        let mut b = [0u8; 1];
        strom
            .read_exact(&mut b)
            .map_err(|e| format!("MQTT-Längenbyte fehlt: {e}"))?;
        wert += (b[0] & 0x7f) as usize * faktor;
        if b[0] & 0x80 == 0 {
            return Ok(wert);
        }
        faktor *= 128;
    }
    Err("MQTT-Restlänge ist ungültig.".into())
}

fn lies_paket(strom: &mut TcpStream) -> Result<(u8, Vec<u8>), String> {
    let mut kopf = [0u8; 1];
    strom
        .read_exact(&mut kopf)
        .map_err(|e| format!("MQTT-Kopf fehlt: {e}"))?;
    let laenge = lies_restlaenge(strom)?;
    let mut koerper = vec![0u8; laenge];
    strom
        .read_exact(&mut koerper)
        .map_err(|e| format!("MQTT-Paket unvollständig: {e}"))?;
    Ok((kopf[0], koerper))
}

fn verbinde_mqtt(strom: &mut TcpStream, client: &str) -> Result<(), String> {
    let mut koerper = Vec::new();
    koerper.extend_from_slice(&utf8("MQTT"));
    koerper.push(4);
    koerper.push(0b0000_0010);
    koerper.extend_from_slice(&60u16.to_be_bytes());
    koerper.extend_from_slice(&utf8(client));
    sende(strom, 0x10, &koerper)?;
    let (kopf, antwort) = lies_paket(strom)?;
    if kopf != 0x20 || antwort.len() != 2 {
        return Err("Ungültige MQTT-CONNACK-Antwort.".into());
    }
    if antwort[1] != 0 {
        return Err(format!("MQTT-Verbindung abgelehnt (Code {}).", antwort[1]));
    }
    Ok(())
}

fn trenne(strom: &mut TcpStream) {
    let _ = sende(strom, 0xE0, &[]);
}

pub fn veroeffentlichen(
    adresse: &str,
    thema: &str,
    nutzlast: &str,
    client: &str,
    zeitlimit: Duration,
) -> Result<(), String> {
    let mut strom = verbinde(adresse, zeitlimit)?;
    verbinde_mqtt(&mut strom, client)?;
    let mut koerper = utf8(thema);
    koerper.extend_from_slice(nutzlast.as_bytes());
    sende(&mut strom, 0x30, &koerper)?;
    trenne(&mut strom);
    Ok(())
}

pub fn abonnieren(
    adresse: &str,
    thema: &str,
    client: &str,
    anzahl: usize,
    zeitlimit: Duration,
) -> Result<Vec<String>, String> {
    if anzahl == 0 {
        return Err("Die MQTT-Abonnementanzahl muss positiv sein.".into());
    }
    let mut strom = verbinde(adresse, zeitlimit)?;
    verbinde_mqtt(&mut strom, client)?;
    let mut koerper = 1u16.to_be_bytes().to_vec();
    koerper.extend_from_slice(&utf8(thema));
    koerper.push(0);
    sende(&mut strom, 0x82, &koerper)?;
    let (kopf, antwort) = lies_paket(&mut strom)?;
    if kopf != 0x90 || antwort.len() < 3 || antwort[2] == 0x80 {
        return Err("MQTT-SUBACK wurde abgelehnt.".into());
    }
    let mut nachrichten = Vec::new();
    while nachrichten.len() < anzahl {
        let (kopf, koerper) = lies_paket(&mut strom)?;
        if kopf & 0xF0 != 0x30 {
            continue;
        }
        if koerper.len() < 2 {
            return Err("MQTT-PUBLISH ist zu kurz.".into());
        }
        let themenlaenge = u16::from_be_bytes([koerper[0], koerper[1]]) as usize;
        if koerper.len() < 2 + themenlaenge {
            return Err("MQTT-PUBLISH-Thema ist unvollständig.".into());
        }
        let empfangen = String::from_utf8_lossy(&koerper[2 + themenlaenge..]).to_string();
        nachrichten.push(empfangen);
    }
    trenne(&mut strom);
    Ok(nachrichten)
}
