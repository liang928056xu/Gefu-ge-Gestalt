use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use gefuege_sprache::mqtt;

fn lies_paket(strom: &mut TcpStream) -> (u8, Vec<u8>) {
    let mut kopf = [0u8; 1];
    strom.read_exact(&mut kopf).unwrap();
    let mut laenge = 0usize;
    let mut faktor = 1usize;
    loop {
        let mut b = [0u8; 1];
        strom.read_exact(&mut b).unwrap();
        laenge += (b[0] & 0x7f) as usize * faktor;
        if b[0] & 0x80 == 0 {
            break;
        }
        faktor *= 128;
    }
    let mut koerper = vec![0u8; laenge];
    strom.read_exact(&mut koerper).unwrap();
    (kopf[0], koerper)
}

fn sende(strom: &mut TcpStream, kopf: u8, koerper: &[u8]) {
    let mut laenge = koerper.len();
    strom.write_all(&[kopf]).unwrap();
    loop {
        let mut b = (laenge % 128) as u8;
        laenge /= 128;
        if laenge > 0 {
            b |= 0x80;
        }
        strom.write_all(&[b]).unwrap();
        if laenge == 0 {
            break;
        }
    }
    strom.write_all(koerper).unwrap();
}

#[test]
fn mqtt_veroeffentlicht_und_abonniert() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = listener.local_addr().unwrap().to_string();
    let (tx, rx) = mpsc::channel();
    let server = thread::spawn(move || {
        // Publish-Verbindung
        {
            let (mut s, _) = listener.accept().unwrap();
            let (kopf, _) = lies_paket(&mut s);
            assert_eq!(kopf, 0x10);
            sende(&mut s, 0x20, &[0, 0]);
            let (kopf, body) = lies_paket(&mut s);
            assert_eq!(kopf, 0x30);
            let thema_len = u16::from_be_bytes([body[0], body[1]]) as usize;
            let thema = String::from_utf8_lossy(&body[2..2 + thema_len]).to_string();
            let nutzlast = String::from_utf8_lossy(&body[2 + thema_len..]).to_string();
            tx.send((thema, nutzlast)).unwrap();
        }
        // Subscribe-Verbindung
        {
            let (mut s, _) = listener.accept().unwrap();
            let (kopf, _) = lies_paket(&mut s);
            assert_eq!(kopf, 0x10);
            sende(&mut s, 0x20, &[0, 0]);
            let (kopf, _) = lies_paket(&mut s);
            assert_eq!(kopf, 0x82);
            sende(&mut s, 0x90, &[0, 1, 0]);
            for text in ["eins", "zwei"] {
                let mut body = Vec::new();
                body.extend_from_slice(&(4u16).to_be_bytes());
                body.extend_from_slice(b"test");
                body.extend_from_slice(text.as_bytes());
                sende(&mut s, 0x30, &body);
                thread::sleep(Duration::from_millis(20));
            }
        }
    });
    mqtt::veroeffentlichen(&adresse, "test", "hallo", "client-1", Duration::from_secs(2)).unwrap();
    assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), ("test".into(), "hallo".into()));
    let nachrichten = mqtt::abonnieren(&adresse, "test", "client-2", 2, Duration::from_secs(3)).unwrap();
    assert_eq!(nachrichten, vec!["eins", "zwei"]);
    server.join().unwrap();
}
