# minifb — lokale native Fassung

Dies ist eine lokal angepasste Fassung von `minifb 0.29.0`
(https://github.com/emoon/rust_minifb, MIT OR Apache-2.0). Änderungen:

- Entfernung aller `wasm32`-Zielabhängigkeiten (`js-sys`, `wasm-bindgen`, `web-sys`).
- Entfernung der nicht benötigten Beispiele und Entwicklungsabhängigkeiten.
- Ersetzung von `web-time` durch `std::time` (nur native Ziele).
- Keine Änderung der nativen macOS-/X11-/Windows-Fensterlogik.

Die Fassung wird ausschließlich als native Fenster- und Eingabeschicht verwendet.
Sie enthält keine Web-Renderer-, DOM- oder Skript-Laufzeit.
