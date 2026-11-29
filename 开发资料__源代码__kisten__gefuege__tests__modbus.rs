use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use gefuege_sprache::modbus;

#[test]
fn modbus_liest_und_schreibt_register() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = listener.local_addr().unwrap().to_string();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for runde in 0..2 {
            let (mut strom, _) = listener.accept().unwrap();
            let mut kopf = [0u8; 7];
            strom.read_exact(&mut kopf).unwrap();
            let laenge = u16::from_be_bytes([kopf[4], kopf[5]]) as usize;
            let mut pdu = vec![0u8; laenge - 1];
            strom.read_exact(&mut pdu).unwrap();
            if runde == 0 {
                let anzahl = u16::from_be_bytes([pdu[3], pdu[4]]);
                let mut antwort = vec![0u8; 9 + anzahl as usize * 2];
                antwort[0..2].copy_from_slice(&kopf[0..2]);
                antwort[2..4].copy_from_slice(&0u16.to_be_bytes());
                let l = (3 + anzahl as usize * 2) as u16;
                antwort[4..6].copy_from_slice(&l.to_be_bytes());
                antwort[6] = 1;
                antwort[7] = 3;
                antwort[8] = (anzahl * 2) as u8;
                for i in 0..anzahl as usize {
                    let wert = (11 + i as u16 * 11).to_be_bytes();
                    antwort[9 + i * 2] = wert[0];
                    antwort[10 + i * 2] = wert[1];
                }
                strom.write_all(&antwort).unwrap();
            } else {
                let mut antwort = vec![0u8; 12];
                antwort[0..2].copy_from_slice(&kopf[0..2]);
                antwort[2..4].copy_from_slice(&0u16.to_be_bytes());
                antwort[4..6].copy_from_slice(&6u16.to_be_bytes());
                antwort[6] = 1;
                antwort[7] = 16;
                antwort[8..10].copy_from_slice(&pdu[1..3]);
                antwort[10..12].copy_from_slice(&pdu[3..5]);
                strom.write_all(&antwort).unwrap();
            }
            tx.send(()).unwrap();
        }
    });
    let werte = modbus::lesen(&adresse, 1, 0, 3, Duration::from_secs(2)).unwrap();
    assert_eq!(werte, vec![11, 22, 33]);
    modbus::schreiben(&adresse, 1, 10, &[100, 200], Duration::from_secs(2)).unwrap();
    rx.recv_timeout(Duration::from_secs(2)).unwrap();
    rx.recv_timeout(Duration::from_secs(2)).unwrap();
}
