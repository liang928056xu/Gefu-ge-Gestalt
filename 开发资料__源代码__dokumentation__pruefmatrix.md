# Prüfmatrix

Stand 2026-11-27. Diese Matrix trennt **automatisch geprüft** von **manuell/
eingeschränkt geprüft** und von **nicht geprüft**. Sie ist kein Wunschzettel.

## 1. Gefüge

| Merkmal | Test | Status |
| --- | --- | --- |
| Deutsche Schlüsselwörter | `wortanalyse::tests` | bestanden |
| UTF-8/NFC | `wortanalyse::tests::normalisiert_nfc` | bestanden |
| Kommentare | `wortanalyse::tests::kommentare_werden_uebersprungen` | bestanden |
| Dezimalkomma/Genauigkeit | `dezimal::tests` | bestanden |
| Parser Werk/Ausdruck | `satzbau::tests::parst_werk_und_ausdruck` | bestanden |
| Parser Struktur/Invariante | `satzbau::tests::parst_gefuege_und_bedingung` | bestanden |
| Parser Zustandswerk | `satzbau::tests::parst_zustandswerk` | bestanden |
| Parser Dienst | `satzbau::tests::parst_dienst` | bestanden |
| Typfehler | `typpruefung::tests::lehnt_typfehler_ab` | bestanden |
| Illegaler Zustand | `typpruefung::tests::lehnt_illegalen_wechsel_ab` | bestanden |
| Gültiger Zustand | `typpruefung::tests::akzeptiert_gueltigen_wechsel` | bestanden |
| Rekursion/Prozeduren | `nativ::tests` + Beispiel | bestanden |
| Native Objektdatei/Mach-O | `nativ::tests::erzeugt_echtes_maschinenprogramm` | bestanden |
| Nativer Kurzschluss | `kurzschluss_tests` | bestanden |
| Nativer JSON-Dienst | `./werkzeuge/nativdienst_pruefung.sh` | bestanden (Summe, Produkt, Schrift-Hallo, Mach-O) |
| Modbus TCP (FC3/FC16) | `cargo test -p gefuege --test modbus` | bestanden (echter MBAP-Austausch) |
| MQTT 3.1.1 (QoS 0) | `cargo test -p gefuege --test mqtt` | bestanden (Publish/Subscribe gegen Mock-Broker) |
| Seriell POSIX | `cargo test -p gefuege --lib seriell` | Fehlerpfad bestanden; PTY/Hardware in Sandbox ignoriert |




| SQLite anlegen/lesen | E2E Lagerverwaltung | bestanden |
| Zustandskonstruktion/Übergang | Prüfsuite `zustand.gef` | bestanden (Guard, Aktion, Datenübernahme) |
| Zustandsdaten-Schema | `typpruefung::zustands_tests` | 2 bestanden (ungleiches Schema, falscher Feldtyp) |
| Versionsupdate/Konflikt | `auftrag_e2e` + HTTP-Test | bestanden (`datenbank.konflikt`) |
| Dienst-Transaktion/Rollback | `datenbank::tests::transaktion_rollt_zurueck` | bestanden |
| Auftrags-Workflow | `./werkzeuge/auftrag_pruefung.sh` | bestanden (Anlegen, Prüfen, Freigeben, Rolle) |
| HTTP-Telemetrie + SQLite | `./werkzeuge/geraete_pruefung.sh` | bestanden (Simulator, Alarm, Historie) |
| Gestalt-Tick-Aktualisierung | `geraet_e2e` | bestanden (Messwerte wachsen) |
| Statistikfunktionen | `statistik::tests` | bestanden (Median, Stdabw., Regression, Korrelation) |
| Datenanalyse-Projekt | `./werkzeuge/analyse_pruefung.sh` | bestanden (SQLite, Kennzahlen, Gestalt) |
| Projektbüro (Mehrbenutzer) | `./werkzeuge/projekt_pruefung.sh` | bestanden (Aufgabe, Konflikt, Rolle, Gantt) |
| Gantt-Diagramm | `projekt_e2e` + Screenshot | bestanden |




| Zustandsdaten/Schema | `typpruefung` + `zustand.gef` | bestanden, gleiche Feldmenge erzwungen |
| Dateien lesen/schreiben/löschen | Prüfsuite `dateien.gef` | bestanden |
| Importe | Prüfsuite `importe.gef` | bestanden |
| Explizite Mehrschritt-Transaktion | — | **nicht implementiert** |
| HTTP + Sitzung + Rolle | E2E + manuelle Aufrufe | bestanden |
| Rollenverweigerung | `lager_e2e::normale_rolle_darf_nicht_anlegen` | bestanden |
| Zustands-Persistenz | — | **nicht implementiert** |
| Ownership/Lebenszeiten | — | **nicht implementiert** |
| Module/Importe | Prüfsuite `importe.gef` | bestanden (flach, ohne Namensraum) |
| Generics | — | **nicht implementiert** |
| Bootstrapping | — | **nicht begonnen** |
| Windows/Linux-Nativlink | — | **nicht verifiziert** |

## 2. Gestalt

| Merkmal | Test | Status |
| --- | --- | --- |
| Einzug/Tabs | `wort::tests` | bestanden |
| Ansicht/Eigenschaften | `satzbau::tests::parst_kleine_ansicht` | bestanden |
| Anfordern/Aktionen | `satzbau::tests::parst_anfordern` | bestanden |
| Attributprüfung | `pruefung::tests::lehnt_unbekanntes_attribut_ab` | bestanden |
| Zustandsprüfung | `pruefung::tests::lehnt_unbekannten_zustand_ab` | bestanden |
| Vertragsprüfung | Lagerprojekt `gestalt prüfen` | bestanden |
| Eingabe → Zustand | `interaktion` | bestanden |
| Taste → Aktion | `interaktion` | bestanden |
| Login → Warenliste | `lager_e2e::anmeldung_und_warenliste` | bestanden |
| Ware anlegen über UI | `lager_e2e::ware_ueber_oberflaeche_anlegen` | bestanden |
| Rollenverweigerung sichtbar | `lager_e2e::normale_rolle_darf_nicht_anlegen` | bestanden |
| Offscreen-PNG | `gestalt testen`, `abbilden` | bestanden |
| IR schreiben/lesen | `übersetzen` + `öffnen` | bestanden |
| Natives Fenster | manueller 3-s-Start | Prozess stabil |
| Tabellen-Scrollen | Code vorhanden | **nicht automatisiert geprüft** |
| Tabellen-Sortierung | Code + Kopfklick | **nicht automatisiert geprüft** |
| Tabellen-Filter/Pagination | — | **nicht implementiert** |
| Seitenwechsel/Verlauf | `navigation` | bestanden (Parameter, Zurück/Vor, Neuladen) |
| Zusätzliche Steuerelemente | `widgets` | bestanden (Kästchen, Schalter, Schieber, Auswahl) |
| Timer `bei tick` | `widgets::tick_ereignis_laeuft_einmal_pro_sekunde` | bestanden |
| Berichtsseite per Navigation | `lager_e2e::berichtsseite_mit_navigation` | bestanden |
| Alle 27 Widgets interaktiv | — | **nicht implementiert** |
| IME/Clipboard/A11y | — | **nicht implementiert** |
| Animationen | — | **nicht implementiert** |
| Remote-Seiten-Sandbox | — | **nicht implementiert** |
| Pixel-Baselines | — | **nicht implementiert** |

## 3. Werkstatt und Auslieferung

| Merkmal | Test | Status |
| --- | --- | --- |
| Projekt erzeugen | `werkstatt neu` (manuell) | bestanden |
| Projekt prüfen | `werkstatt prüfen` | bestanden |
| Beide Testsuiten | `werkstatt testen` | bestanden |
| Deuter-Auslieferung | `werkstatt bauen` + `auslieferung/start` | bestanden (Dienst erreichbar, Fenster) |
| `.tar.gz` | `werkstatt verpacken` | bestanden |
| Quellreinheit | `werkstatt reinheit` | bestanden (Heuristik) |
| Einzelplatz ohne Toolchain | — | **nicht implementiert** |
| Signatur/Notarisierung | — | **nicht implementiert** |
| Drei Plattformpakete | — | **nicht verifiziert** |

## 4. Reproduzierbare Befehle

```bash
cargo test
cargo test -p gestalt --test lager_e2e -- --ignored
./ziel/debug/gefuege testen beispiele/lagerverwaltung/pruefungen
./ziel/debug/gestalt testen beispiele/lagerverwaltung/pruefungen
./ziel/debug/gefuege übersetzen beispiele/nativ/fakultaet.gef -o /tmp/fakultaet
./ziel/debug/werkstatt reinheit beispiele/lagerverwaltung
```

E2E setzt einen Dienst mit frischer Datenbank voraus:

```bash
rm -f /tmp/pruef.db*
./ziel/release/gefuege ausführen \
  beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank /tmp/pruef.db
./ziel/release/gefuege dienst \
  beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --datenbank /tmp/pruef.db --adresse 127.0.0.1:7878 &
```

## 5. Bewusste Nicht-Tests

- Dokumentationsbeispiele außerhalb des Lagerprojekts werden nicht automatisch
  kompiliert. Die Spezifikation ist teilweise Zielbeschreibung.
- Die Windows-/Linux-Pfade werden in dieser macOS-Umgebung nicht ausgeführt.
- Sicherheitstests sind Funktions-, keine Penetrationstests.