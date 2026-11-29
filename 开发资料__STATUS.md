# Entwicklungsstatus


Stand: 2026-11-28 17:35 (Asia/Shanghai)
Sprachversionen: Gefüge 0.1.0 / Gestalt 0.1.0 · Gefüge-Grammatikrevision 2026-11-28
Protokoll: 1 · Vertragsformat: 1 · Gestalt-IR: 2
Aktueller Abschnitt: **Phase 1 abgeschlossen; Phase-2-Ausbau mit fünf Anwendungen, nativen JSON-Routen inkl. Schrift, Persistenz, UI, Modbus, MQTT und POSIX-Seriell lauffähig**

> Dieses Dokument ist die verbindliche Wahrheit über den Reifegrad. Es beschreibt
> ausdrücklich auch, was **nicht** fertig ist. Die Spezifikationen beschreiben das
> Ziel; sie sind keine Behauptung, dass jede Zielstufe bereits implementiert wurde.

## 1. Was nachweislich läuft

### 1.1 Gefüge

- eigener Lexer mit UTC-8/Unicode-NFC, deutschen Schlüsselwörtern, Dezimalkomma,
  `„…“`-Strings, Kommentaren und präzisen deutschen Diagnosen
- eigener Parser für Strukturen, Tabellen, Prozeduren, Werke, Zustandswerke,
  Schnittstellen, Dienste, Vertragsregeln, Verzweigungen, Schleifen, Fehlerbehandlung
- Dateiimporte mit relativer Auflösung, einmaligem Laden und Zyklusdiagnose
  (flache Einbindung ohne Namensraum)
- Dateisystemfunktionen: lesen, schreiben, anfügen, löschen, Existenz, Verzeichnisse,
  Pfadverbindung; getestet in `dateien.gef`
- Zustandsdaten in `zustand`-Blöcken, Konstruktion `Werk@Zustand { … }`, Laufzeitübergänge
  mit Guard/Aktion (optional ein Zustandsparameter), Datenübernahme; getestet in
  `zustand.gef`
- Versionierte SQLite-Updates (`speicher_aktualisieren_versioniert`), Konfliktfehler,
  `zustand_name`, Transaktion pro Dienstaufruf mit Rollback; getestet in der
  Auftragsverwaltung
- HTTP-POST-Client, Wartefunktion und periodische Gestalt-Aktualisierung (`bei tick`);
  Gerätesimulator und SQLite-Telemetrie im Gerätemonitor
- Modbus-TCP-Client (FC3/FC16) mit echtem MBAP-Protokoll und deutschem Fehlerbild
- MQTT-3.1.1-Client (Publish/Subscribe QoS 0) mit Paketcodec und Mock-Broker-Test
- POSIX-Seriell (Raw 8N1, Zeitlimits, Fehlerpfad); Hardware/PTY nicht in der Sandbox verifiziert
- Statistik-/Regressionsfunktionen (Median, Standardabweichung, Korrelation,
  lineare Regression); Datenanalyse-Projekt mit SQLite und Gestalt-Diagramm
- statische Typprüfung inkl. Nominaltypen, Folgen, Tabellen, Zustandsübergängen,
  Dienstsignaturen, Vertragsregeln und einiger eingebauter Signaturen
- Gantt-Diagramm, Projekt-/Aufgabenverwaltung, Rollenfreigabe und
  Mehrbenutzer-Versionen im Projektbüro
- Deuter (Entwicklungsinterpreter) für Arithmetik, exakte Dezimalzahlen, Strings,
  Folgen, Prozeduren, Rekursion, Fehler, Strukturen und SQLite
- native Übersetzung mit Cranelift: Ganzzahlen, Wahrheitswerte, lokale Variablen,
  Prozeduren/Rekursion, `wenn`, `solange`, `ausgeben`, echtes Mach-O-Binary auf
  macOS arm64; ELF/PE sind code-seitig vorgesehen, aber **nicht verifiziert**
- nativer JSON-HTTP-Dienst-Teilpfad: mehrere Ganzzahl-Zugänge, echte Cranelift-Routen
- SQLite: Schema aus `tabelle`, CRUD, Suche, exakte Dezimaltexte,
  Primärschlüssel, eindeutige Spalten, `Vielleicht`/NULL-Mapping; explizite
  Mehrschritt-Transaktionen fehlen noch
- HTTP-Dienst: `/gesundheit`, `/aufruf`, Sitzungen, Rollenprüfung, typisierte
  Fehlerhülle, begrenzte Anfragegröße und Zeitlimits
- Vertragserzeugung als `.schnittstellen.json`
- Gefüge-CLI: `prüfen`, `ausführen`, `übersetzen`, `vertrag`, `dienst`, `testen`,
  `formatieren`, `hilfe`, `version`
- C-Deuter `kisten/gefuege-c`: eigener Lexer, Parser, Deuter, Verträge,
  Zustandswerke, Importe, Standardbibliothek, Tabellen mit JSON-Persistenz,
  eigener HTTP/1.1-Dienst mit Sitzung/Rollenprüfung und HTTP-Client; reines
  C11, doppelklickbares `.app`-Bündel mit nativem C/AppKit-Fenster und
  interaktiver REPL
- C-Dienst gegen die Gestalt-E2E-Suiten geprüft: Lager (4), Aufträge (1),
  Gerätemonitor (1), Datenanalyse (1), Projektbüro (1) – alle bestanden
- C-Interaktionsprüfung `kisten/gefuege-c/pruefungen/run_all.sh`: 120 Prüfungen
  (CLI, Pipe-REPL, HTTP-Dienst, natives Fenster, Doppelklick, Grenzfälle,
  geteilte Datenablage) –
  alle bestanden

### 1.2 Gestalt

- eigener, einzugbasierter Lexer/Parser (kein Gefüge-Parser)
- eigenes AST und eigenes, versioniertes JSON-IR (`.gir`) inklusive eingebetteter
  Stile und Verträge
- statische Prüfung von Zuständen, Attributen, Zweiweg-Bindungen, Ereignissen,
  Tabellenfeldern, Diagrammfeldern und Backend-Aufrufen gegen den Vertrag
- native Layout- und Zeichenpipeline (tiny-skia + fontdue), keine HTML/CSS/JS-Stufe
- native Fensterschicht (lokale minifb-Fassung, ohne WASM-Ziele)
- gerenderte Steuerelemente: Text, Taste, ein-/mehrzeilige Eingabe, Kennwort, Suche,
  Zahl, Karte, Tabelle (Scrollen, Sortieren per Kopfklick), Diagramm, Fortschritt,
  Trennlinie, Ladeanzeige, Leerzustand, Bild-Platzhalter, Kästchen, Schalter,
  Schieber, Auswahl
- Diagramme nativ: Säule, Balken, Linie, Punkte, Fläche, Kreis
- echte Eingabe, Fokus, Backspace/Enter/ASCII-Tasten, Mausklick, Hover-Stile,
  Fenstergröße, Mausrad-Scrollen der Tabelle
- asynchrone HTTP-Aufrufe mit UI-freundlicher Nebenläufigkeit; veraltete Antworten
  werden nach einem Seitenwechsel verworfen
- mehrere Ansichten pro Datei, typisierte Seitenparameter, native Adressleiste mit
  Seitenliste, Verlauf mit Zurück/Vorwärts/Neuladen, `bei tick`
- interaktive Kästchen, Schalter, Schieber und Auswahlfelder
- Offscreen-Rendering als PNG plus optionaler JSON-Struktur der Trefferflächen
- `gestalt`-CLI: `prüfen`, `übersetzen`, `öffnen`, `darstellen`, `abbilden`,
  `testen`, `formatieren`, `hilfe`, `version`
- `.gir` kann wieder geöffnet/abgebildet werden

### 1.3 Werkstatt

- `neu` erzeugt ein echtes, sofort prüfbares Projekt mit Vertrag, Backend, Seite,
  Stil, Prüfungen und Manifest
- `prüfen` erzeugt Verträge, prüft beide Sprachen
- `entwickeln`/`starten` startet den Dienst und öffnet die native Seite
- `testen` führt beide Prüfsuiten aus
- `bauen` erzeugt eine startbare **Deuter-Auslieferung** mit gebündelten Laufzeiten;
  `start` startet Dienst und Oberfläche
- `verpacken` erzeugt ein `.tar.gz`
- `reinheit` prüft Geschäftsquellen auf fremde Programmiersprachen und Web-/DOM-Marker

## 2. Nachgewiesene Tests (2026-11-27)
| Alle Unit-/Integrationstests | `cargo test` | 41 bestanden, 0 fehlgeschlagen, 8 E2E-Tests ignoriert; zusätzlich 34 Dokumentationstests der lokalen minifb-Fassung |
| Prüfung | Befehl | Ergebnis |
| --- | --- | --- |
| Alle Unit-/Integrationstests | `cargo test` | 38 bestanden, 0 fehlgeschlagen, 8 E2E-Tests ignoriert; zusätzlich 34 Dokumentationstests der lokalen minifb-Fassung |
| Reproduzierbarer Build | `./werkzeuge/bauen.sh` | Release-Build mit lokalem Cargo-Zwischenspeicher |
| E2E-Skript | `./werkzeuge/endpruefung.sh` | 4 bestanden (frische SQLite-Datenbank) |
| Auftrags-E2E | `./werkzeuge/auftrag_pruefung.sh` | 1 bestanden (Zustand, Version, Konflikt, Rolle) |
| Geräte-E2E | `./werkzeuge/geraete_pruefung.sh` | 1 bestanden (HTTP-Telemetrie, Tick, SQLite-Historie) |
| Analyse-E2E | `./werkzeuge/analyse_pruefung.sh` | 1 bestanden (Statistik, Regression, Gestalt) |
| Modbus TCP | `cargo test -p gefuege --test modbus` | bestanden (FC3/FC16, Mock-Server) |
| Seriell (POSIX) | `cargo test -p gefuege --lib seriell` | 1 bestanden; echter PTY-Test in Sandbox ignoriert |
| MQTT 3.1.1 | `cargo test -p gefuege --test mqtt` | bestanden (CONNECT, PUBLISH, SUBSCRIBE, Mock-Broker) |
| Projektbüro-E2E | `./werkzeuge/projekt_pruefung.sh` | 1 bestanden (Aufgaben, Konflikt, Rolle, Gantt) |
| Nativer JSON-Dienst | `./werkzeuge/nativdienst_pruefung.sh` | bestanden (Summe, Produkt, Schrift-Hallo, JSON, Mach-O) |
| Gefüge-Sprachtests | `cargo test -p gefuege` | 22 bestanden |
| Gestalt-Sprachtests | `cargo test -p gestalt` | 8 bestanden |
| Gestalt-Interaktion | `cargo test -p gestalt --test interaktion` | 1 bestanden (Eingabe → Zustand → Taste) |
| Gestalt-Navigation | `cargo test -p gestalt --test navigation` | 1 bestanden (Seitenwechsel, Parameter, Zurück/Vor, Neuladen) |
| Gestalt-Steuerelemente | `cargo test -p gestalt --test widgets` | 2 bestanden (Kästchen, Schalter, Schieber, Auswahl, Timer) |
| Echte Anmeldung | `cargo test -p gestalt --test lager_e2e -- --ignored` | bestanden |
| Ware über Oberfläche anlegen | dito | bestanden, SQLite-Eintrag sichtbar |
| Rollenverweigerung | dito | bestanden, normaler Benutzer erhält Dienstfehler |
| Berichtsseite per Navigation | dito | bestanden, echte Warenliste nach Seitenwechsel |
| Auftrag durchlaufen | `cargo test -p gestalt --test auftrag_e2e -- --ignored` | bestanden, SQLite-Phase/Version geprüft |
| Gefüge-Prüfsuite | `./ziel/debug/gefuege testen beispiele/lagerverwaltung/pruefungen` | 4 bestanden (Rechnung, Importe, Dateien, Zustand) |
| Gestalt-Prüfsuite | `./ziel/debug/gestalt testen beispiele/lagerverwaltung/pruefungen` | 1 bestanden, echtes PNG gerendert |
| Nativ | `./ziel/debug/gefuege übersetzen beispiele/nativ/fakultaet.gef` | `3628800`, Datei: Mach-O 64-bit executable arm64 |
| Reinheit Auftragsverwaltung | `./ziel/debug/werkstatt reinheit beispiele/auftragsverwaltung` | 5 Quellen, 0 Verstöße |
| Reinheit Gerätemonitor | `./ziel/debug/werkstatt reinheit beispiele/geraetemonitor` | 6 Quellen, 0 Verstöße |
| Reinheit Datenanalyse | `./ziel/debug/werkstatt reinheit beispiele/datenanalyse` | 5 Quellen, 0 Verstöße |
| Reinheit Projektbüro | `./ziel/debug/werkstatt reinheit beispiele/projektbuero` | 5 Quellen, 0 Verstöße |
| Nativer Kurzschluss | `cargo test -p gefuege kurzschluss` | bestanden, Division im nicht gewählten Zweig wird nicht ausgeführt |
| Offscreen | `./ziel/debug/gestalt abbilden …` | echtes PNG 1180×900 |
| Fenster | `./ziel/debug/gestalt öffnen …` | Prozess blieb drei Sekunden stabil; keine WebView |
| Startbare Auslieferung | `werkstatt bauen` + `auslieferung/start` | Dienst erreichbar, native Oberfläche gestartet |
| Reinheit | `./ziel/debug/werkstatt reinheit beispiele/lagerverwaltung` | 10 Quellen, 0 Verstöße |

Die E2E-Tests setzen einen laufenden Dienst auf `127.0.0.1:7878` voraus und sind
deshalb standardmäßig ignoriert. Der Dienst wurde für die Prüfung mit einer echten
SQLite-Datei gestartet.

## 3. Bewusste Lücken (nicht als fertig deklariert)

### Gefüge

- **Diensthost ist nur teilweise nativ.** `gefuege nativ-dienst` kompiliert mehrere
  JSON-HTTP-Zugänge mit je zwei Ganzzahl- oder Schrift-Parametern zu Maschinencode.
  Der produktive Dienst mit SQLite, Auth und komplexen Typen läuft weiterhin im Deuter.
- Native Codegenerierung unterstützt keine Dezimalzahlen, Folgen, Strukturen,
  Zustandswerte, Fehlerbehandlung oder Datenbank; Schrift ist für Dienstparameter,
  Rückgaben, Literale, Verkettung und Gleichheit verfügbar. Nicht unterstützte Programme werden
  mit `nativ.nicht_unterstuetzt` abgelehnt; es gibt keinen stillen Deuter-Fallback.
- Zustandswerte können konstruiert, überführt und über versionierte Tabellen-Updates
  persistiert werden; Dienstaufrufe laufen in einer SQLite-Transaktion mit Rollback.
  Eine automatische Zustands-ORM, ein allgemeines Versionsschema für beliebige
  Zustandswerke und DB-Transaktionen pro Übergang (statt pro Aufruf) fehlen. Die
  Zustandsdaten-Schemata müssen je Zustand identisch sein.
- Ownership-/Lebenszeitprüfung ist spezifiziert, aber nicht implementiert.
- Generics, echte Namensraummodule (flache Importe existieren), `alt`-Ausdrücke,
  vollständige Standardbibliothek, TLS, Upload/Download,
  Migrationen, Backup/Restore und Audit-Log fehlen.
- `formatieren` normalisiert derzeit nur Zeilenenden, nachlaufende Leerzeichen und
  die Schlusszeile; es ist kein struktureller Pretty-Printer.
- Linux- und Windows-Nativcode sowie Service-Binaries sind nicht verifiziert.

### C-Deuter

- Tabellen als JSON-Snapshot statt SQLite; keine SQL-Abfragen, keine
  Mehrtabellen-Transaktionen
- kein Modbus/MQTT/Seriell; HTTP-Dienst und `http_anfrage` sind vorhanden
- keine statische Typprüfung, keine NFC-Normalisierung
- `gilt`, `benötigt`, `speichert` werden ausgewertet; `alt`, `leiht`, `teilt`
  ohne Laufzeitsemantik
- Sitzungstoken nur im Prozess, acht Stunden gültig, ohne Signatur/TLS
- reiner Befehlszeilenaufruf prüft `@rolle` nicht; der HTTP-Dienst schon

### Gestalt

- keine Fernseiten, keine Bausteine; lokale Navigation und Verlauf sind vorhanden
- keine IME-, Clipboard-, Barrierefreiheits- oder Animationsunterstützung; ein
  einfacher Sekundentakt (`bei tick`) ist vorhanden
- Steuertypen sind deklariert, aber nicht alle gerendert: Reiter, Menü,
  Seitenleiste, Statuszeile, Datum, Zeit und Datei fehlen als echte interaktive
  Widgets.
- Tabelle: Scrollen und Sortieren per Kopfklick vorhanden; Filter, Pagination,
  Virtualisierung und Inline-Bearbeitung fehlen.
- Diagramme: sieben Arten inkl. Gantt; Radar, Hitze, Gauge und Zustands-/Netzdiagramm fehlen;
  Zoom/Tooltip sind nicht umgesetzt.
- Layout: vertikal, horizontal, Raster, Überlagerung; Anker-/Spaltenlayout,
  erweiterte Constraint-Auflösung und Layoutzyklenerkennung fehlen.
- Stile: Farben, Rundung, Abstände, Zustandsstyles; Schatten/Rahmen sind im Renderer
  noch nicht vollständig umgesetzt.
- Fernseiten-Sandbox, Signaturprüfung, TLS-Zwang und Ressourcenintegrität fehlen.
- `formatieren` ist wie bei Gefüge nur eine Basisnormalisierung.

### Werkstatt und Auslieferung

- `bauen` erzeugt eine eigenständig startbare **Deuter-Auslieferung**: native
  Werkzeugbinaries, `.gir`, Verträge, Stile, Quelltext und SQLite-Verzeichnis werden
  gebündelt; `start` öffnet Dienst und Oberfläche ohne Entwicklungsinstallation.
  Der Dienst selbst läuft jedoch weiterhin im Deuter, nicht als vollständig nativer
  Maschinencode des Geschäftsdienstes.
- Es gibt keine Signatur, Notarisierung, Installer oder Autoupdate.
- Die Reinheitsprüfung ist eine Heuristik auf Quelldateien und Markern; sie ersetzt
  keine vollständige Binär-/Supply-Chain-Prüfung.

## 4. Abhängigkeiten und verbotene Technik

Native Zielabhängigkeiten (`cargo tree --target aarch64-apple-darwin`):

- `cranelift-*` (Codegen), `rusqlite` (SQLite), `sha2`
- `tiny-skia`, `fontdue`, `png`
- lokale minifb-Fassung (native macOS/X11/Win32-Fenster)
- `serde`/`serde_json`

Es gibt **keine** Abhängigkeit von Python, Node.js, npm, React, Vue, WebView,
Chromium, `web-sys`, `js-sys` oder einer Browser-Render-Engine im nativen Zielbaum.
`wasmtime-internal-core` erscheint als interner Bestandteil des Cranelift-Baums; es
wird nicht als Web-Laufzeit verwendet. Der Cargo-Lock enthält keine `web-sys`- oder
`js-sys`-Pakete mehr (nach Entfernung der WASM-Zielabhängigkeiten aus der lokalen
minifb-Fassung).

`cc` wird für die native minifb-Fensterschicht und für das Linken von
Cranelift-Objektdateien verwendet. Das ist zulässige native Infrastruktur, kein
Geschäftsquelltext.

## 5. Nächste Schritte in Prioritätsreihenfolge

1. **Gestalt-Stabilität:** Tabellen-Sortierung/Filter, alle versprochenen Widgets,
   Fernseiten, Layoutzyklen, Style-Rahmen/Schatten, Snapshot-Tests.
2. **Gefüge-Nativpfad:** Dezimalzahlen/Folgen/Strukturen im Codegen,
   SQLite/Auth und flexible Parameter im nativen Dienst, Plattformverifikation
   (mehrere JSON-Routen mit Ganzzahl und Schrift laufen bereits).
3. **Zustandssemantik:** automatische Zustands-ORM, Transaktionen pro Übergang,
   Ownership-Prüfer (Konstruktion, Übergänge und manuelle versionierte Persistenz
   existieren).
4. **Eigenständige Auslieferung:** gebündelter nativer Diensthost, Ressourcenpfade,
   `.app`/`.exe`/ELF, Signatur, Notarisierung.
5. **IoT und Standardbibliothek:** echte Seriell-Hardware, MQTT-QoS 1/2/TLS;
   HTTP-Telemetrie, MQTT/Modbus/POSIX-Seriell und ein .gef-Simulator existieren.
6. **Selbst-Bootstrapping:** Gefüge-Compiler in Gefüge, Reproducible Build.
7. **Alle fünf Validierungsprojekte** sind vorhanden. Ihr Betrieb, ihre
   Nebenläufigkeit und ihre Auslieferung können weiter gehärtet werden.

## 6. Aktuelle Defekte / Risiken

- `gestalt abbilden` und Screenshots hängen von einer vorhandenen Systemschrift ab;
  `GESTALT_SCHRIFT` kann gesetzt werden. Fehlt eine passende Schrift, bricht die
  Laufzeit mit einer deutschen Meldung ab.
- Das native Fenster unterstützt noch keine IME-Eingabe für CJK; Anzeige von
  CJK-Daten funktioniert mit einer Unicode-Schrift, Eingabe nur ASCII/deutsche
  Tastaturzeichen.
- Diagrammbeschriftungen werden hart auf die Spaltenbreite beschnitten; bei vielen
  Kategorien sind sie schwer lesbar. Tooltips/Zoom fehlen.
- Numerische Eingabefelder zeigen initial `0`, weil der Zustand typisiert ist; ein
  leerer numerischer Zwischenzustand ist noch nicht modelliert.
- Die E2E-Tests hinterlassen Datensätze in der verwendeten SQLite-Datei. Für
  reproduzierbare Prüfungen ist eine frische Datenbank zu verwenden.
- Der Dienst hostet mehrere Verbindungen, serialisiert aber alle Aufrufe über einen
  Mutex; Durchsatz ist für Entwicklung ausreichend, nicht für Last.
- `gestalt testen` prüft derzeit Kompilierung und Rendering, keine Pixel-Baselines.
- Der Seitenzustand wird bei Fenstergrößenänderung neu berechnet; komplexe
  Überläufe werden beschnitten, nicht gescrollt.

## 7. Wiederaufnahme nach Unterbrechung

1. `git status` / Dateiliste prüfen; diesen Status lesen.
2. `cargo build` und `cargo test` ausführen.
3. Dienst mit frischer Datenbank starten, E2E-Tests ausführen.
4. Keine eingefrorene Syntax ohne Versionswechsel ändern.
5. Zuerst die Lücke „Nativpfad Diensthost“ oder die Gestalt-Widget-Lücken schließen,
   nicht neue Baustellen eröffnen.
