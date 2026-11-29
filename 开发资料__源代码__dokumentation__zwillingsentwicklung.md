# Zwillingsentwicklung — Gefüge und Gestalt zusammen

Version 0.1.0 · Stand 2026-11-27

## 1. Rollenverteilung

| Frage | Zuständig |
| --- | --- |
| Datenmodell, Regeln, Rechte, Berechnungen | Gefüge |
| Datenbank, Transaktionen, Dienst | Gefüge |
| Fenster, Seiten, Layout, Stil | Gestalt |
| Lokale Oberflächenzustände, Fokus, Hover | Gestalt |
| Letzte Validierung einer Aktion | Gefüge |
| Netzwerktransport | gemeinsames Protokoll, implementiert in beiden Laufzeiten |

Gestalt darf Eingaben vorprüfen, aber niemals die letzte Sicherheitsinstanz sein.
Ein ausgeblendeter Knopf ist keine Berechtigung.

## 2. Projektstruktur

```text
Anwendung/
├── vorhaben.gef                 # gültiges Gefüge-Manifest
├── hintergrund/
│   ├── hauptwerk.gef            # Tabellen, Schnittstelle, Dienst, Initialisierung
│   └── ...
├── oberfläche/                  # im Beispiel „oberflaeche“
│   ├── hauptseite.gest
│   └── ...
├── gestaltung/
│   └── erscheinung.gest
├── verträge/                    # im Beispiel „vertraege“
│   └── Dienst.schnittstellen.json
├── ressourcen/
├── prüfungen/                   # im Beispiel „pruefungen“
└── auslieferung/
```

Der Beispielpfad verwendet ASCII-Umlautschreibweisen in Verzeichnisnamen, damit
Werkzeuge auf allen Plattformen robust arbeiten. Anzeigenamen und Quelltext bleiben
deutsch mit Umlauten.

## 3. Arbeitsablauf

```bash
# Projekt erzeugen
werkstatt neu Warenverwaltung

# Verträge erzeugen und beide Sprachen prüfen
werkstatt prüfen

# Dienst starten, Seite öffnen
werkstatt entwickeln

# Tests beider Sprachen
werkstatt testen

# Startbare Deuter-Auslieferung und Paket
werkstatt bauen
werkstatt verpacken

# Quellreinheit des Geschäftsprojekts
werkstatt reinheit
```

`werkstatt entwickeln` startet Gefüge auf `127.0.0.1:7878` und übergibt die Adresse an
Gestalt. Der Dienst wird beim Schließen des Fensters beendet.

## 4. Beispiel: Lagerverwaltung

```bash
cargo build --release
./ziel/release/gefuege ausführen \
  beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank /tmp/lager.db

./ziel/release/gefuege dienst \
  beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --datenbank /tmp/lager.db --adresse 127.0.0.1:7878

./ziel/release/gestalt öffnen \
  beispiele/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege beispiele/lagerverwaltung/vertraege \
  --adresse http://127.0.0.1:7878
```

Ablauf:

1. Gestalt zeigt die Anmeldung.
2. `anfordern Lagerdienst.Anmelden` sendet Benutzer und Kennwort.
3. Gefüge sucht den Benutzer in SQLite, prüft den gesalzenen Kennwort-Hash und
   erzeugt eine Sitzung.
4. Gestalt speichert die Sitzung im Zustand `sitzung` und lädt in `danach`
   Warenliste und Kennzahlen.
5. Weitere Aufrufe senden die Sitzung automatisch mit.
6. Gefüge prüft bei jedem geschützten Zugang Sitzung und Rolle erneut.
7. Die Oberfläche zeigt Tabelle, Kennzahlen und Diagramm; Fehler erscheinen sichtbar.


## 4a. Zweites Validierungsprojekt: Auftragsverwaltung

`beispiele/auftragsverwaltung` verbindet:

- eine Gefüge-Zustandsmaschine (`Neu → Geprüft → Freigegeben`),
- eine versionierte SQLite-Tabelle,
- typisierte Dienstzugänge mit Rollenprüfung,
- eine Gestalt-Oberfläche für Anlegen, Prüfen und Freigeben.

Jeder Dienstaufruf läuft in einer SQLite-Transaktion; ein Fehler rollt zurück. Die
Oberfläche sendet die erwartete Version mit. Ein veralteter Stand wird als
`datenbank.konflikt` abgelehnt und sichtbar angezeigt. Ein normaler Benutzer darf
Aufträge anlegen, aber nicht prüfen oder freigeben.

```bash
./werkzeuge/auftrag_pruefung.sh
```


## 4b. Drittes Validierungsprojekt: Gerätemonitor

`beispiele/geraetemonitor` enthält:

- Gefüge-Dienst mit Geräte-, Messwert- und Benutzertabellen,
- separaten `.gef`-Gerätesimulator,
- HTTP-Telemetrie mit Gerätetoken, Alarmgrenzen und SQLite-Historie,
- Gestalt-Seite mit Tabelle und Linienchart,
- Aktualisierung über `bei tick` einmal pro Sekunde.

Die Telemetrie nutzt lokales HTTP, nicht MQTT oder Modbus. Diese Protokolle bleiben
als nächste IoT-Ausbaustufe offen.

```bash
./werkzeuge/geraete_pruefung.sh
```


## 4c. Viertes Validierungsprojekt: Datenanalyse

`beispiele/datenanalyse` verbindet:

- Gefüge-Statistikfunktionen (Median, Standardabweichung, Pearson-Korrelation,
  lineare Regression),
- eine SQLite-Messreihe,
- einen typisierten Analysedienst,
- eine Gestalt-Oberfläche mit Kennzahlen, Tabelle und nativem Streudiagramm.

```bash
./werkzeuge/analyse_pruefung.sh
```

Damit waren vier der fünf geforderten Validierungsprojekte vorhanden; das fünfte
Projekt folgt im nächsten Abschnitt.


## 4d. Fünftes Validierungsprojekt: Projektbüro

`beispiele/projektbuero` ist die Mehrbenutzer-Kollaborationsanwendung:

- Gefüge-Dienst mit Projekten, Aufgaben, Verantwortlichen und Rollen,
- versionierte Aufgaben-Updates mit Konflikterkennung,
- Freigabe nur durch die Rolle `verwalter`,
- Gestalt-Client mit Aufgaben-Tabelle, Formularen und nativem Gantt-Diagramm,
- getrennter Dienstprozess auf Port 7882.

```bash
./werkzeuge/projekt_pruefung.sh
```

Damit sind alle fünf geforderten Validierungsprojekte vorhanden.

## 5. Vertrag

Der Vertrag ist die einzige typisierte Kopplung. Er enthält:

- Name der Schnittstelle
- Zugänge
- Parameter mit Typ und Optionalität
- Ergebnistyp
- Anmelde- und Rollenanforderung
- Zeitlimit
- Fehlerarten
- Strukturdefinitionen (aus `gefüge` und `tabelle`)

Datei:

```text
vertraege/Lagerdienst.schnittstellen.json
```

Versionen:

```text
Vertragsformat 1 · Protokoll 1
```

Der Gestalt-Compiler liest den Vertrag. Es wird kein JavaScript/TypeScript-Binding
erzeugt.

## 6. Lokal und getrennt

- **Entwicklung/momentaner Monolith:** Zwei Prozesse, lokaler HTTP-Dienst und native
  Gestalt-Oberfläche. Kein Browser.
- **Getrennter Dienst:** Gefüge kann auf einem anderen Rechner laufen; Gestalt erhält
  eine Basisadresse. TLS ist derzeit über einen vorgeschalteten Terminator
  vorzusehen.
- **Ein-Prozess-Monolith:** spezifiziert, aber noch nicht implementiert.

## 7. Sicherheit

- Dienst bindet standardmäßig an `127.0.0.1`.
- Kennwörter: SHA-256 mit 16 Byte Zufallssalz (für Produktion ist Argon2id geplant;
  die Schnittstelle ist gekapselt).
- Sitzungen: 32 Zufallsbytes, hexadezimal; im Prozessspeicher.
- Rollenprüfung im Dienst, nicht in Gestalt.
- SQL ausschließlich intern und parametrisiert.
- Fehlertexte an der Grenze klassifiziert; keine Stacktraces.
- Anfragegröße 4 MiB, Lese-/Schreibzeitlimit 30 s.
- Keine Remote-Gestalt-Pakete in Stufe 1.

## 8. Auslieferung — ehrlicher Stand

`werkstatt bauen` erzeugt eine **eigenständig startbare Deuter-Auslieferung**:

- Gestalt-IR aller Seiten
- Gefüge-Quelltext des Dienstes
- Verträge und Stile
- gebündelte native Werkzeugbinaries (`gefuege`, `gestalt`, `start`)
- SQLite-Datenverzeichnis
- Manifest, Startkonfiguration und deutsches `lese_mich.txt`

Start:

```bash
beispiele/lagerverwaltung/auslieferung/start
```

Es wird keine Rust-, Python- oder Node-Installation benötigt. Der Gefüge-Dienst läuft
jedoch weiterhin im Deuter, nicht als vollständig nativ kompilierter Diensthost.
Signaturen, Notarisierung, `.app`/`.exe`-Hüllen und die Verifikation auf Linux/Windows
fehlen. `/STATUS.md` und die erzeugte `lese_mich.txt` sagen das ausdrücklich.

## 9. Qualitätsregeln für Erweiterungen

1. Keine Änderung der eingefrorenen Grammatik ohne Versionswechsel.
2. Jede neue Funktion erhält Tests, die den echten Pfad ausführen.
3. Keine Erfolgsmeldungen ohne tatsächliche Wirkung.
4. Keine Web-Technik als Abkürzung.
5. Dokumentation und STATUS im selben Commit aktualisieren.
6. Vertragsänderungen erhöhen die Vertragsversion.
7. Kein Agent ändert fremde Schnittstellen ohne Abstimmung.