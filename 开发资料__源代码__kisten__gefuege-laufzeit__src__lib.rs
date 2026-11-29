//! Native Laufzeit für native Gefüge-Dienste.
//! HTTP und JSON-Transport liegen hier; die Routen sind Cranelift-Maschinencode.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use serde::Deserialize;

pub type Handler = unsafe extern "C" fn(route: i64, a: i64, b: i64) -> i64;

#[derive(Debug, Deserialize)]
struct Routeninfo {
    n: String,
    p: Vec<String>,
    #[serde(default)]
    t: Vec<String>,
    #[serde(default)]
    r: String,
}

#[derive(Debug, Deserialize)]
struct Aufruf {
    #[serde(default)]
    zugang: String,
    #[serde(default)]
    parameter: serde_json::Value,
}

use std::sync::Mutex;

static TEXTE: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gefuege_text_neu(ptr: *const u8, len: usize) -> i64 {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let text = String::from_utf8_lossy(bytes).to_string();
    let mut texte = TEXTE.lock().unwrap_or_else(|e| e.into_inner());
    texte.push(text);
    (texte.len() - 1) as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gefuege_text_verketten(a: i64, b: i64) -> i64 {
    let mut texte = TEXTE.lock().unwrap_or_else(|e| e.into_inner());
    let links = texte.get(a as usize).cloned().unwrap_or_default();
    let rechts = texte.get(b as usize).cloned().unwrap_or_default();
    texte.push(format!("{links}{rechts}"));
    (texte.len() - 1) as i64
}

fn text_wert(handle: i64) -> String {
    let texte = TEXTE.lock().unwrap_or_else(|e| e.into_inner());
    texte.get(handle as usize).cloned().unwrap_or_default()
}

/// Startet einen nativen HTTP/1.1-Dienst.
/// Die Routenmetadaten werden als JSON vom generierten Programm übergeben.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gefuege_dienst_starten(
    port: i64,
    handler: Handler,
    metadaten: *const u8,
    metadaten_laenge: usize,
) -> i32 {
    let rohdaten = unsafe { std::slice::from_raw_parts(metadaten, metadaten_laenge) };
    let routen: Vec<Routeninfo> = match serde_json::from_slice(rohdaten) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("fehler[nativ.dienst.metadaten]: {e}");
            return -1;
        }
    };
    let adresse = format!("127.0.0.1:{}", port.max(1));
    let listener = match TcpListener::bind(&adresse) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("fehler[nativ.dienst.bind]: {adresse}: {e}");
            return -1;
        }
    };
    eprintln!(
        "Gefüge-Nativdienst lauscht auf http://{adresse}/aufruf ({} Route(n))",
        routen.len()
    );
    for strom in listener.incoming() {
        match strom {
            Ok(strom) => {
                if let Err(e) = behandle(strom, handler, &routen) {
                    eprintln!("fehler[nativ.dienst.verbindung]: {e}");
                }
            }
            Err(e) => eprintln!("fehler[nativ.dienst.annahme]: {e}"),
        }
    }
    0
}

unsafe fn behandle(
    mut strom: TcpStream,
    handler: Handler,
    routen: &[Routeninfo],
) -> std::io::Result<()> {
    let _ = strom.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = strom.set_write_timeout(Some(Duration::from_secs(10)));
    let mut puffer = vec![0u8; 65536];
    let gelesen = strom.read(&mut puffer)?;
    let text = String::from_utf8_lossy(&puffer[..gelesen]);
    let pfad = text
        .lines()
        .next()
        .and_then(|z| z.split_whitespace().nth(1))
        .unwrap_or("/");
    if pfad == "/gesundheit" {
        return antworte(&mut strom, 200, "{\"ok\":true,\"dienst\":\"gefuege-nativ\"}");
    }
    if !pfad.starts_with("/aufruf") {
        return antworte(&mut strom, 404, "{\"ok\":false,\"fehler\":{\"art\":\"netzwerk.pfad\",\"text\":\"Unbekannter Pfad.\"}}");
    }
    let koerper = text.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
    let aufruf: Aufruf = match serde_json::from_str(koerper) {
        Ok(a) => a,
        Err(e) => {
            let antwort = format!(
                "{{\"ok\":false,\"fehler\":{{\"art\":\"netzwerk.json\",\"text\":{}}}}}",
                serde_json::to_string(&format!("Ungültiges Aufruf-JSON: {e}")).unwrap()
            );
            return antworte(&mut strom, 400, &antwort);
        }
    };
    let Some((index, route)) = routen.iter().enumerate().find(|(_, r)| r.n == aufruf.zugang) else {
        let antwort = format!(
            "{{\"ok\":false,\"fehler\":{{\"art\":\"zugang.unbekannt\",\"text\":{}}}}}",
            serde_json::to_string(&format!("Unbekannter Zugang „{}“.", aufruf.zugang)).unwrap()
        );
        return antworte(&mut strom, 200, &antwort);
    };
        let arg = |i: usize| -> i64 {
        let typ = route.t.get(i).map(String::as_str).unwrap_or("ganzzahl");
        let wert = route
            .p
            .get(i)
            .and_then(|n| aufruf.parameter.get(n));
        if typ == "schrift" {
            let text = wert.and_then(|v| v.as_str()).unwrap_or("");
            unsafe { gefuege_text_neu(text.as_ptr(), text.len()) }
        } else {
            wert.and_then(|v| v.as_i64()).unwrap_or(0)
        }
    };
    let a = arg(0);
    let b = arg(1);
    let ergebnis = unsafe { handler(index as i64, a, b) };
    let antwort = if route.r == "schrift" {
        format!(
            "{{\"ok\":true,\"daten\":{}}}",
            serde_json::to_string(&text_wert(ergebnis)).unwrap()
        )
    } else {
        format!("{{\"ok\":true,\"daten\":{ergebnis}}}")
    };

    antworte(&mut strom, 200, &antwort)
}

fn antworte(strom: &mut TcpStream, status: u16, text: &str) -> std::io::Result<()> {
    let koerper = text.as_bytes();
    let kopf = format!(
        "HTTP/1.1 {status} OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        koerper.len()
    );
    strom.write_all(kopf.as_bytes())?;
    strom.write_all(koerper)?;
    strom.flush()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gefuege_text_gleich(a: i64, b: i64) -> i64 {
    let texte = TEXTE.lock().unwrap_or_else(|e| e.into_inner());
    let links = texte.get(a as usize);
    let rechts = texte.get(b as usize);
    if links == rechts { 1 } else { 0 }
}
