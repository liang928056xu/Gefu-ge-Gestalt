# Gefüge + Gestalt — Gesamtarchitektur

Version: 0.1.0 (Phase 1 eingefroren)
Stand: 2026-11-27

## 1. Grundentscheidung

Gefüge und Gestalt sind zwei getrennte Sprachen mit getrennten Frontends. Sie teilen
ausschließlich Infrastruktur, die keine Sprachsemantik enthält:

- `gemeinsam`: Drahtformat des Aufrufprotokolls, Versionskonstanten, Fehlerhülle.
- native Systembibliotheken (SQLite, Betriebssystem, Schrift- und Grafikrasterung).
- das Dateiformat der Schnittstellenverträge (JSON, ausschließlich zwischen Werkzeugen).

Es gibt **keinen** gemeinsamen Parser, keine gemeinsame Schlüsselworttabelle und keinen
gemeinsamen Interpreter. Ein Gestalt-Programm kann nicht als Gefüge-Programm geparst
werden und umgekehrt.

## 2. Bausteine

```text
Gefüge-Quelle (.gef)
  └─ gefuege (Rust-Bootstrap)
       ├─ wortanalyse   — eigener Lexer (NFC, deutsche Schlüsselwörter)
       ├─ satzbau       — eigener Parser → Gefüge-AST
       ├─ typpruefung   — Nominalsystem, Folgen, Strukturen, Zustände
       ├─ zustandspruefung / vertragspruefung
       ├─ deutung       — Referenzdeuter für Entwicklung und Tests
       ├─ nativ         — Cranelift-Codegen für den nativen Kern
       ├─ datenbank     — SQLite-ORM aus `tabelle`-Deklarationen
       └─ dienst        — HTTP-Diensthost, typisierte Zugänge
            │
            │  /aufruf  (JSON + HTTP/1.1, lokal oder TLS-Terminator davor)
            ▼
Gestalt-Quelle (.gest)
  └─ gestalt (Rust-Bootstrap)
       ├─ wortanalyse   — eigener, einzugbasierter Lexer
       ├─ satzbau       — eigener Parser → Gestalt-AST
       ├─ pruefung      — Steuerelement-, Attribut-, Bindungs- und Ereignisprüfung
       ├─ abbildung     — eigenes IR v2 (`.gir`, Mehrseiten, versioniert)
       ├─ gestaltung    — typisierte Stile, keine CSS-Erzeugung
       ├─ anordnung     — eigenes Layout (senkrecht/waagerecht/raster/ueberlagerung)
       ├─ rasterung     — tiny-skia + fontdue → RGBA-Puffer
       ├─ fenster       — minifb (Cocoa/X11/Win32), keine WebView
       └─ betrachter    — Fenster, Verlauf, Seitencache, Rechte
            │
            │  HTTP-Anfragen an Gefüge
            ▼
SQLite / Dateien / Geräte
```

`werkstatt` ist ein reiner Projektorchestrator. Er ruft die beiden eigenständigen
Compiler auf und erzeugt keine Sprachsemantik.

## 3. Vertragsfluss

1. Gefüge deklariert `schnittstelle` und `dienst`.
2. `gefuege vertrag <datei.gef>` erzeugt `vertraege/<name>.schnittstellen.json`.
3. Gestalt liest den Vertrag beim Übersetzen. Jeder `anfordern`-Aufruf wird gegen
   Zugangsname, Parameter, Typen und Rückgabetyp geprüft.
4. Zur Laufzeit wird ausschließlich das JSON-Drahtformat gesendet; es wird **kein**
   JavaScript/TypeScript-Bindungscode erzeugt.
5. Lokale Auslieferung und getrennter Dienst benutzen dasselbe Protokoll. Die
   Deuter-Auslieferung (`start`) startet den Dienst als Kindprozess auf
   `127.0.0.1`, bündelt die Laufzeiten und benötigt keine Entwicklungsinstallation.
   Ein echter Ein-Prozess-Monolith ist weiterhin geplanter Ausbau.

Drahtformat (Version 1):

```json
{
  "protokoll": 1,
  "schnittstelle": "Lagerdienst",
  "zugang": "Warenliste",
  "parameter": { "suchwort": "schraube", "sitzung": "…" }
}
```

Antwort:

```json
{ "ok": true, "daten": [ … ] }
```

oder

```json
{ "ok": false, "fehler": { "art": "berechtigung", "text": "Keine Berechtigung" } }
```

Fehlertexte werden an der Dienstgrenze klassifiziert. Interne Pfade, SQL-Fragmente und
Stackinformationen werden nicht ausgeliefert.

## 4. Threadmodell

- **Gestalt**: genau ein UI-Thread. Netzwerkaufrufe laufen in einem Arbeitsfaden; das
  Ergebnis wird über einen Kanal in die Ereignisschleife eingespeist. Der UI-Thread
  blockiert nie auf Netzwerk oder Datenbank.
- **Gefüge-Dienst**: ein Annahmefaden pro Verbindung, eine serialisierte
  Schreibtransaktion pro Datenbankverbindung. Lesezugriffe dürfen parallel erfolgen.
- **Abbruch**: Beim Schließen einer Seite werden Timer, offene Anfragen und Bindungen
  freigegeben; verspätete Antworten werden verworfen.

## 5. Sicherheitsmodell

- Dienst ist standardmäßig an `127.0.0.1` gebunden.
- Authentifizierung über zufällige Sitzungskennungen (32 Byte, hexadezimal).
- Kennwörter werden mit SHA-256 und individuellem Zufallssalz gehasht; Vergleiche
  laufen in konstanter Zeit. (Für Produktion ist Argon2id vorgesehen; die
  Standardbibliothek kapselt den Algorithmus, damit ein Wechsel ohne Sprachänderung
  möglich ist.)
- Jeder Zugang deklariert Authentifizierungs- und Rollenanforderung im Vertrag.
- Gestalt blendet nur aus; die Durchsetzung erfolgt ausschließlich im Dienst.
- Remote-Gestalt-Pakete laufen im eingeschränkten Modus (geplant: Signaturprüfung,
  Herkunftsgrenze, keine Dateisystem- oder Prozessrechte).
- Dateipfade werden kanonisiert und auf die Projektwurzel begrenzt.

## 6. Native Codegenerierung

Der Rust-Bootstrap ist ausdrücklich erlaubt. Der native Pfad nutzt Cranelift und linkt
mit dem Systemlinker ein echtes Objektformat (Mach-O/ELF/PE). In Stufe 1 werden
ganzzahlige Programme, lokale Variablen, Rechenausdrücke, Verzweigungen, Schleifen und
Prozeduraufrufe nativ erzeugt. Nicht unterstützte Typen werden mit einer präzisen
Diagnose abgelehnt; es gibt keinen stillen Fallback auf den Deuter.

Zusätzlich existiert ein **nativer HTTP-Dienst-Teilpfad**: `gefuege nativ-dienst`
erzeugt mehrere Maschinencode-Routen mit je zwei Ganzzahl- oder Schrift-Parametern,
bettet Routenmetadaten
ein, linkt gegen die native Laufzeit `libgefuege_laufzeit.a` und startet einen echten
JSON-HTTP-Server. Der produktive
Dienst mit SQLite, Strings, Auth und mehreren Zugängen läuft weiterhin im Deuter.

Der Deuter (`gefuege ausführen`) ist ein Entwicklungs- und Testwerkzeug und wird nicht
als „nativ kompiliert“ bezeichnet. Gestalt-Laufzeit und Betrachter sind native
Rust-Programme; die von ihnen ausgeführten `.gest`-Quellen werden in eigenes IR
übersetzt. Die vollständige native Kompilierung des Geschäftsdienstes bleibt die
zentrale offene Stufe.


## 7. Dateiformate

| Endung | Bedeutung |
| --- | --- |
| `.gef` | Gefüge-Quelltext |
| `.gest` | Gestalt-Seite, Stil oder Komponente |
| `.gir` | typisiertes Gestalt-IR (JSON, versioniert, mehrere Ansichten) |
| `.schnittstellen.json` | typisierter Vertrag |
| `.gvertrag` | kompakter Vertrag für die Auslieferung (geplant) |
| `.gmodul` | natives Gefüge-Modul (Objektdatei, Stufe 2) |

## 8. Nicht-Ziele der ersten Stufe

- keine WebView, kein DOM, kein HTML/CSS/JS
- keine Übersetzung nach Python, C, C++ oder Rust als Ausführungspfad
- kein IDE in Stufe 1
- kein vollständiges Selbst-Bootstrapping; der Bootstrap bleibt Rust
