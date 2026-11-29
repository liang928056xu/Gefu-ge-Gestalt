//! Minimaler Modbus-TCP-Client (Funktionscodes 3 und 16).
//! Register werden als 16-Bit-Werte gelesen/geschrieben und als Ganzzahl geliefert.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

fn verbinde(adresse: &str, zeitlimit: Duration) -> Result<TcpStream, String> {
    let ziel = adresse
        .to_socket_addrs()
        .map_err(|e| format!("Modbus-Adresse „{adresse}“ ist ungültig: {e}"))?
        .next()
        .ok_or_else(|| format!("Modbus-Adresse „{adresse}“ ist nicht erreichbar."))?;
    let strom = TcpStream::connect_timeout(&ziel, zeitlimit)
        .map_err(|e| format!("Keine Modbus-Verbindung zu „{adresse}“: {e}"))?;
    strom
        .set_read_timeout(Some(zeitlimit))
        .map_err(|e| e.to_string())?;
    strom
        .set_write_timeout(Some(zeitlimit))
        .map_err(|e| e.to_string())?;
    Ok(strom)
}

fn sende(strom: &mut TcpStream, transaktion: u16, einheit: u8, pdu: &[u8]) -> Result<Vec<u8>, String> {
    let mut paket = Vec::with_capacity(7 + pdu.len());
    paket.extend_from_slice(&transaktion.to_be_bytes());
    paket.extend_from_slice(&0u16.to_be_bytes());
    let laenge = (pdu.len() + 1) as u16;
    paket.extend_from_slice(&laenge.to_be_bytes());
    paket.push(einheit);
    paket.extend_from_slice(pdu);
    strom
        .write_all(&paket)
        .map_err(|e| format!("Modbus-Anfrage konnte nicht gesendet werden: {e}"))?;
    let mut kopf = [0u8; 7];
    strom
        .read_exact(&mut kopf)
        .map_err(|e| format!("Modbus-Antwortkopf fehlt: {e}"))?;
    let antwort_transaktion = u16::from_be_bytes([kopf[0], kopf[1]]);
    if antwort_transaktion != transaktion {
        return Err("Modbus-Transaktionskennung stimmt nicht.".into());
    }
    let laenge = u16::from_be_bytes([kopf[4], kopf[5]]) as usize;
    if laenge <= 1 || laenge > 260 {
        return Err("Ungültige Modbus-Antwortlänge.".into());
    }
    let mut pdu_antwort = vec![0u8; laenge - 1];
    strom
        .read_exact(&mut pdu_antwort)
        .map_err(|e| format!("Modbus-Antwort unvollständig: {e}"))?;
    if pdu_antwort[0] & 0x80 != 0 {
        let code = pdu_antwort.get(1).copied().unwrap_or(0);
        return Err(format!("Modbus-Ausnahme {code}."));
    }
    Ok(pdu_antwort)
}

pub fn lesen(
    adresse: &str,
    einheit: u8,
    start: u16,
    anzahl: u16,
    zeitlimit: Duration,
) -> Result<Vec<i64>, String> {
    if anzahl == 0 || anzahl > 125 {
        return Err("Modbus-Lesemenge muss zwischen 1 und 125 liegen.".into());
    }
    let mut strom = verbinde(adresse, zeitlimit)?;
    let pdu = [
        3,
        (start >> 8) as u8,
        start as u8,
        (anzahl >> 8) as u8,
        anzahl as u8,
    ];
    let antwort = sende(&mut strom, 1, einheit, &pdu)?;
    let bytezahl = antwort.get(1).copied().unwrap_or(0) as usize;
    if antwort.len() < 2 + bytezahl || bytezahl != anzahl as usize * 2 {
        return Err("Modbus-Leseantwort hat eine unerwartete Länge.".into());
    }
    let mut werte = Vec::with_capacity(anzahl as usize);
    for i in 0..anzahl as usize {
        let o = 2 + i * 2;
        werte.push(u16::from_be_bytes([antwort[o], antwort[o + 1]]) as i64);
    }
    Ok(werte)
}

pub fn schreiben(
    adresse: &str,
    einheit: u8,
    register: u16,
    werte: &[i64],
    zeitlimit: Duration,
) -> Result<(), String> {
    if werte.is_empty() || werte.len() > 123 {
        return Err("Modbus-Schreibmenge muss zwischen 1 und 123 liegen.".into());
    }
    let mut pdu = Vec::with_capacity(6 + werte.len() * 2);
    pdu.push(16);
    pdu.extend_from_slice(&register.to_be_bytes());
    pdu.extend_from_slice(&(werte.len() as u16).to_be_bytes());
    pdu.push((werte.len() * 2) as u8);
    for wert in werte {
        if !(0..=65535).contains(wert) {
            return Err("Modbus-Register müssen zwischen 0 und 65535 liegen.".into());
        }
        pdu.extend_from_slice(&(*wert as u16).to_be_bytes());
    }
    let mut strom = verbinde(adresse, zeitlimit)?;
    let antwort = sende(&mut strom, 2, einheit, &pdu)?;
    if antwort.len() < 5 {
        return Err("Modbus-Schreibantwort ist zu kurz.".into());
    }
    Ok(())
}
