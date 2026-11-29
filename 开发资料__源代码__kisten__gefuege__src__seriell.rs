//! Serielle Schnittstelle (POSIX). Windows wird in dieser Stufe nicht unterstützt.

#[cfg(unix)]
mod unix {
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_int, c_short, c_ulong};

    #[derive(Debug)]
pub struct Seriellfehler(pub String);

    fn baudrate(wert: i64) -> Option<c_ulong> {
        Some(match wert {
            1200 => libc::B1200 as c_ulong,
            2400 => libc::B2400 as c_ulong,
            4800 => libc::B4800 as c_ulong,
            9600 => libc::B9600 as c_ulong,
            19200 => libc::B19200 as c_ulong,
            38400 => libc::B38400 as c_ulong,
            57600 => libc::B57600 as c_ulong,
            115200 => libc::B115200 as c_ulong,
            _ => return None,
        })
    }

    pub fn oeffnen(pfad: &str, baud: i64) -> Result<i64, Seriellfehler> {
        let cpfad = CString::new(pfad).map_err(|_| Seriellfehler("Pfad enthält Nullbyte.".into()))?;
        let fd = unsafe { libc::open(cpfad.as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_NONBLOCK) };
        if fd < 0 {
            return Err(Seriellfehler(format!(
                "Serieller Port „{pfad}“ konnte nicht geöffnet werden: {}",
                std::io::Error::last_os_error()
            )));
        }
        let mut tty: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut tty) } != 0 {
            let e = std::io::Error::last_os_error();
            unsafe { libc::close(fd) };
            return Err(Seriellfehler(format!("tcgetattr: {e}")));
        }
        unsafe { libc::cfmakeraw(&mut tty) };
        let speed = baudrate(baud).ok_or_else(|| {
            Seriellfehler(format!("Nicht unterstützte Baudrate {baud}. Erlaubt: 1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200."))
        })?;
        if unsafe { libc::cfsetispeed(&mut tty, speed) } != 0
            || unsafe { libc::cfsetospeed(&mut tty, speed) } != 0
        {
            unsafe { libc::close(fd) };
            return Err(Seriellfehler("Baudrate konnte nicht gesetzt werden.".into()));
        }
        tty.c_cflag |= libc::CLOCAL | libc::CREAD;
        tty.c_cflag &= !libc::CSTOPB;
        tty.c_cflag &= !libc::PARENB;
        tty.c_cflag &= !libc::CSIZE;
        tty.c_cflag |= libc::CS8;
        tty.c_cc[libc::VMIN] = 0;
        tty.c_cc[libc::VTIME] = 0;
        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &tty) } != 0 {
            let e = std::io::Error::last_os_error();
            unsafe { libc::close(fd) };
            return Err(Seriellfehler(format!("tcsetattr: {e}")));
        }
        Ok(fd as i64)
    }

    pub fn schreiben(fd: i64, text: &str) -> Result<(), Seriellfehler> {
        let mut rest = text.as_bytes();
        while !rest.is_empty() {
            let n = unsafe {
                libc::write(
                    fd as c_int,
                    rest.as_ptr() as *const libc::c_void,
                    rest.len(),
                )
            };
            if n < 0 {
                return Err(Seriellfehler(format!(
                    "Serielles Schreiben fehlgeschlagen: {}",
                    std::io::Error::last_os_error()
                )));
            }
            rest = &rest[n as usize..];
        }
        Ok(())
    }

    pub fn lesen(fd: i64, max: usize, timeout_ms: i64) -> Result<String, Seriellfehler> {
        let mut pfd = libc::pollfd {
            fd: fd as c_int,
            events: libc::POLLIN,
            revents: 0,
        };
        let rc = unsafe { libc::poll(&mut pfd, 1, timeout_ms.max(0) as c_int) };
        if rc < 0 {
            return Err(Seriellfehler(format!(
                "Serielles Warten fehlgeschlagen: {}",
                std::io::Error::last_os_error()
            )));
        }
        if rc == 0 {
            return Ok(String::new());
        }
        let mut puffer = vec![0u8; max.max(1)];
        let n = unsafe {
            libc::read(
                fd as c_int,
                puffer.as_mut_ptr() as *mut libc::c_void,
                puffer.len(),
            )
        };
        if n < 0 {
            return Err(Seriellfehler(format!(
                "Serielles Lesen fehlgeschlagen: {}",
                std::io::Error::last_os_error()
            )));
        }
        Ok(String::from_utf8_lossy(&puffer[..n as usize]).to_string())
    }

    pub fn schliessen(fd: i64) -> Result<(), Seriellfehler> {
        if unsafe { libc::close(fd as c_int) } != 0 {
            return Err(Seriellfehler("Serieller Port konnte nicht geschlossen werden.".into()));
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub fn pty_oeffnen() -> Result<(i64, String), Seriellfehler> {
        unsafe {
            let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
            if master < 0 {
                return Err(Seriellfehler("posix_openpt fehlgeschlagen.".into()));
            }
            if libc::grantpt(master) != 0 || libc::unlockpt(master) != 0 {
                libc::close(master);
                return Err(Seriellfehler("pty grant/unlock fehlgeschlagen.".into()));
            }
            let name = libc::ptsname(master);
            if name.is_null() {
                libc::close(master);
                return Err(Seriellfehler("ptsname fehlgeschlagen.".into()));
            }
            let text = CStr::from_ptr(name as *const c_char).to_string_lossy().to_string();
            Ok((master as i64, text))
        }
    }
}

#[cfg(unix)]
pub use unix::{lesen, oeffnen, pty_oeffnen, schliessen, schreiben};

#[cfg(unix)]
pub type Fehler = unix::Seriellfehler;

#[cfg(not(unix))]
pub struct Fehler(pub String);

#[cfg(not(unix))]
pub fn oeffnen(_pfad: &str, _baud: i64) -> Result<i64, Fehler> {
    Err(Fehler("Serielle Schnittstellen werden unter Windows in Stufe 1 nicht unterstützt.".into()))
}

#[cfg(not(unix))]
pub fn schreiben(_fd: i64, _text: &str) -> Result<(), Fehler> {
    Err(Fehler("Serielle Schnittstellen werden unter Windows in Stufe 1 nicht unterstützt.".into()))
}

#[cfg(not(unix))]
pub fn lesen(_fd: i64, _max: usize, _timeout_ms: i64) -> Result<String, Fehler> {
    Err(Fehler("Serielle Schnittstellen werden unter Windows in Stufe 1 nicht unterstützt.".into()))
}

#[cfg(not(unix))]
pub fn schliessen(_fd: i64) -> Result<(), Fehler> {
    Err(Fehler("Serielle Schnittstellen werden unter Windows in Stufe 1 nicht unterstützt.".into()))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn oeffnen_meldet_fehler_fuer_unbekannten_pfad() {
        assert!(oeffnen("/definitiv/nicht/vorhanden", 9600).is_err());
    }

    #[test]
    #[ignore = "Pseudoterminal ist in der DSH-Sandbox nicht verfügbar; auf einem normalen macOS/Linux-System ausführen"]
    fn pty_lesen_und_schreiben() {
        let (master, slave) = pty_oeffnen().unwrap();
        let fd = oeffnen(&slave, 9600).unwrap();
        unsafe {
            let text = b"ping";
            libc::write(master as i32, text.as_ptr() as *const libc::c_void, text.len());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        let gelesen = lesen(fd, 32, 1000).unwrap();
        assert!(gelesen.contains("ping"), "{gelesen:?}");
        schliessen(fd).unwrap();
        unsafe { libc::close(master as i32) };
    }
}
