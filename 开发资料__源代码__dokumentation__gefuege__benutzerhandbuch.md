# Gefüge — Benutzerhandbuch

Version 0.1.0 · Stand 2026-11-27

Dieses Handbuch beschreibt die **tatsächlich implementierte** Arbeitssprache. Die
normative Grammatik steht in der [Sprachspezifikation](sprachspezifikation.md); dort
sind auch Zielmerkmale beschrieben, die noch nicht implementiert sind.

## 1. Bauen und starten

```bash
cargo build --release
./ziel/release/gefuege hilfe
./ziel/release/gefuege version
```

Die Entwicklungsausführung benutzt den Deuter. Nur `übersetzen` erzeugt ein natives
Mach-O/ELF/PE-Programm; der native Kern ist derzeit auf Ganzzahlen und
Wahrheitswerte beschränkt.

## 2. Erstes Programm

`hallo.gef`:

```text
werk Begrüßung {
    beginn {
        wert name :: Schrift := „Welt“
        ausgeben „Hallo, “ + name + „!“
    }
}
```

```bash
gefuege prüfen hallo.gef
gefuege ausführen hallo.gef
```

Ausgabe:

```text
Hallo, Welt!
```

### Dezimalzahlen

```text
wert preis :: Dezimalzahl := 18,50
wert menge :: Ganzzahl := 3
ausgeben menge * preis
```

Ausgabe: `55,50`. Gemischte Ganz-/Dezimalrechnung wird exakt nach Dezimalzahl
erweitert. Es gibt keinen binären Gleitkomma-Zwischenweg.

### Prozeduren und Rekursion

```text
verfahren Fakultät [n :: Ganzzahl] ergibt Ganzzahl {
    wenn n <= 1 {
        ergebnis 1
    }
    ergebnis n * Fakultät[n - 1]
}
```

## 3. Strukturen, Tabellen, Invarianten

```text
gefüge Ware {
    nummer :: Schrift
    bestand :: Ganzzahl
    preis :: Dezimalzahl

    bedingung bestand >= 0
    bedingung preis >= 0
}
```

Beim Aufbau wird die Invariante geprüft:

```text
wert w :: Ware := Ware {
    nummer: „A-1“,
    bestand: 10,
    preis: 4,50
}
```

Eine Tabelle erzeugt zusätzlich ein SQLite-Schema:

```text
tabelle Bestand {
    nummer :: Schrift @schlüssel
    bezeichnung :: Schrift
    bestand :: Ganzzahl
    preis :: Dezimalzahl
}
```

## 4. Datenbank

```bash
gefuege ausführen programm.gef --datenbank daten/lager.db
```

Die Datenbank wird beim Start geöffnet; Tabellen werden aus `tabelle`-Deklarationen
angelegt. Reguläre Operationen:

```text
wert alle :: Folge[Ware] := speicher_alle[Ware]
wert treffer :: Folge[Ware] := speicher_suchen[Ware; „schraube“]
speicher_anlegen[Ware; neue_ware]
speicher_aktualisieren[Ware; geänderte_ware]
speicher_löschen[Ware; „A-1001“]
```

Sie erzeugen parametrisierte SQL-Anweisungen. Deklarierte Typen werden auf SQLite
abgebildet:

| Gefüge | SQLite |
| --- | --- |
| `Ganzzahl` | INTEGER |
| `Dezimalzahl` | TEXT kanonisch mit vier Nachkommastellen |
| `Wahrheitswert` | INTEGER 0/1 |
| `Schrift` | TEXT |
| `Zeitpunkt` | INTEGER Mikrosekunden |
| `Vielleicht[T]` | nullable |


### Versionierte Updates und Konflikte

```text
wert version :: Ganzzahl := speicher_version[Auftrag; „AU-1001“]

wert geändert :: Auftrag := Auftrag { … }
wert neu :: Auftrag := speicher_aktualisieren_versioniert[
    Auftrag;
    geändert;
    version
]
```

`speicher_aktualisieren_versioniert` prüft die verborgene `_version`-Spalte und
erhöht sie atomar. Bei einem veralteten Stand entsteht `datenbank.konflikt`; der
Dienst rollt die Transaktion zurück. `konflikt[„Text“]` löst denselben typisierten
Fehler aus, wenn die Geschäftslogik ihn vorab erkennen muss.

Jeder Dienstaufruf läuft in `BEGIN IMMEDIATE … COMMIT`. Ein Fehler im Zugang führt zu
`ROLLBACK`. Es gibt noch keine vom Geschäftsentwickler gesteuerten verschachtelten
Transaktionen.

## 5. Dienst und Vertrag

```text
schnittstelle Lagerdienst {
    zugang Warenliste [suchwort :: Schrift] ergibt Folge[Ware] @anmeldung
    zugang WareAnlegen [nummer :: Schrift; preis :: Dezimalzahl] ergibt Ware
        @anmeldung @rolle: verwalter
}

dienst Lagerdienst {
    zugang Warenliste [suchwort :: Schrift] ergibt Folge[Ware] @anmeldung {
        ergebnis speicher_suchen[Ware; suchwort]
    }
    zugang WareAnlegen [nummer :: Schrift; preis :: Dezimalzahl] ergibt Ware
        @anmeldung @rolle: verwalter {
        ergebnis speicher_anlegen[Ware; Ware {
            nummer: nummer, bezeichnung: „…“, bestand: 0,
            mindestbestand: 0, preis: preis
        }]
    }
}
```

Vertrag erzeugen:

```bash
gefuege vertrag programm.gef -o vertraege
```

Dienst starten:

```bash
gefuege dienst programm.gef \
  --datenbank daten/lager.db \
  --adresse 127.0.0.1:7878
```

Endpunkte:

```text
GET  /gesundheit
POST /aufruf
```

Aufruf:

```json
{
  "protokoll": 1,
  "schnittstelle": "Lagerdienst",
  "zugang": "Warenliste",
  "parameter": {"suchwort": ""},
  "sitzung": "…"
}
```

Die Sitzung wird nicht als Geschäftsparameter deklariert; sie ist Teil des
Drahtformats. Zugänge mit `@anmeldung` verlangen sie. Rollen werden **im Dienst**
geprüft, nicht in der Oberfläche.

## 6. Authentifizierung im Geschäftsprogramm

Die Beispielanwendung zeigt den vollständigen Weg:

```text
wert hash :: Schrift := kennwort_hash[„geheim“]
wenn kennwort_prüfen[eingabe; hash] {
    ergebnis sitzung_erzeugen[benutzer; rolle]
}
```

Verfügbare Funktionen:

- `kennwort_hash[klar]`
- `kennwort_prüfen[klar; gespeichert]`
- `sitzung_erzeugen[benutzer; rolle]`
- `sitzung_prüfen[token]`
- `sitzung_rolle[token]`
- `sitzung_abmelden[token]`

Sitzungen leben im Dienstprozess; ein Neustart macht sie ungültig. Das ist für die
erste Stufe bewusst so.

## 7. Fehler

```text
wirf „Der Bestand darf nicht negativ werden.“
```

```text
versuche {
    gefährlich[]
} fange fehler {
    ausgeben fehler
}
```

Fachliche Fehler erscheinen im Dienst als `anwendung.fehler`, Eingabefehler als
`eingabe.ungueltig`, Rechtefehler als `berechtigung.verweigert`. Interne Pfade und
SQL-Texte werden nicht ausgeliefert.

## 8. Nativ übersetzen

```bash
gefuege übersetzen beispiele/nativ/fakultaet.gef -o /tmp/fakultaet
/tmp/fakultaet
file /tmp/fakultaet
```

Aktuell unterstützt:

- `Ganzzahl`, `Wahrheitswert`
- lokale Variablen, Zuweisungen, `wenn`, `solange`, `ausgeben`, `ergebnis`
- Prozeduren, Argumente, Rekursion
- `+ - * / %`, Vergleiche, `nicht`, `und`, `oder` (kurzschließend)

Nicht unterstützt und mit Diagnose abgelehnt:

- Strings, Dezimalzahlen, Folgen, Strukturen, Tabellen
- `für`, `versuche`, `wirf`, Zustandswechsel
- Datenbank, Dienste und Netzwerk

Der erzeugte Code ist ein echtes Objektformat; er wird mit dem Systemlinker gebunden.




## 8a. Nativer JSON-HTTP-Dienst (Teilpfad)

```bash
gefuege nativ-dienst dienst.gef --dienst Rechner --port 7891 -o dienst
./dienst
curl -X POST http://127.0.0.1:7891/aufruf \
  -H 'Content-Type: application/json' \
  -d '{"zugang":"Summe","parameter":{"a":20,"b":22}}'
```

Der native Dienst:

- kompiliert mehrere Routen mit je zwei `Ganzzahl`-Parametern zu Maschinencode,
- bettet die Routenmetadaten als JSON in das Programm ein,
- linkt gegen `libgefuege_laufzeit.a`,
- startet einen echten HTTP/1.1-Server,
- antwortet im gemeinsamen JSON-Aufrufprotokoll (`ok`, `daten`, `fehler`).

Aktuelle Grenze: zwei Parameter pro Zugang, Typen `Ganzzahl` oder `Schrift`,
kein SQLite, keine Authentifizierung, keine Vertragsvalidierung. Es wird kein
JavaScript und keine Web-Schicht erzeugt.


## 9. Dateien und einfache Importe

Verfügbar:

```text
datei_lesen[pfad]                 -> Schrift
datei_schreiben[pfad; text]       -> Nichts
datei_anfügen[pfad; text]         -> Nichts
datei_existiert[pfad]             -> Wahrheitswert
datei_löschen[pfad]               -> Wahrheitswert
verzeichnis_anlegen[pfad]         -> Nichts
verzeichnis_liste[pfad]           -> Folge[Schrift]
pfad_verbinden[teil; teil]        -> Schrift
```

Die Funktionen werfen `datei.fehler` mit deutschem Text. Relative Pfade beziehen sich
auf das Arbeitsverzeichnis des Prozesses. Für den Dienst sollten Schreibziele
außerhalb des Anwendungsdatenverzeichnisses gemieden werden.

Importe:

```text
importiere „module/mathe.gef“ als Mathe
```

Der Compiler löst den Pfad relativ zur importierenden Datei auf, lädt jede Datei
einmal und lehnt Zyklen ab. Die Deklarationen werden derzeit flach eingebunden; ein
echter Namensraum ist noch nicht implementiert.


## 9b. Netzwerk und Telemetrie

```text
http_anfrage[url; rumpf]  -> Schrift   // HTTP/1.1 POST, nur http://
warte[millisekunden]      -> Nichts
```

`http_anfrage` sendet `rumpf` als `application/json; charset=utf-8` und liefert den
Antwortkörper. Nicht-2xx-Status werden als `netzwerk.fehler` gemeldet. TLS ist nicht
eingebaut; für entfernte Dienste ist ein vorgeschalteter TLS-Terminator erforderlich.

Der Gerätemonitor zeigt den Einsatz: Ein eigenständiges `.gef`-Programm erzeugt
Telemetrie, sendet sie per HTTP an den Dienst und wartet eine Sekunde. Das ist
ausdrücklich **kein MQTT-/Modbus-Client**.


## 9c. Statistik und Regression

```text
median[folge]                    -> Dezimalzahl
standardabweichung[folge]        -> Dezimalzahl   // Stichprobe, n-1
korrelation[x; y]                -> Dezimalzahl   // Pearson, -1..1
lineare_regression[x; y]         -> Folge[Dezimalzahl] // [Steigung; Achsenabschnitt]
```

Die Funktionen akzeptieren Folgen von `Ganzzahl` oder `Dezimalzahl`; das Ergebnis
ist immer `Dezimalzahl` mit vier Nachkommastellen. Leere Folgen, konstante x-Werte
und ungleiche Längen erzeugen typisierte `statistik.fehler`.


### Modbus TCP

```text
modbus_lesen[„host:port“; einheit; start; anzahl]  -> Folge[Ganzzahl]
modbus_schreiben[„host:port“; einheit; start; werte] -> Nichts
```

Der Client spricht Modbus TCP mit den Funktionscodes 3 (Halteregister lesen) und
16 (mehrere Register schreiben). Register sind 16-Bit-Werte; der Client prüft
Transaktionskennung, Antwortlänge und Ausnahmeantworten. Jeder Aufruf öffnet eine
eigene TCP-Verbindung mit Zeitlimit. Ein Modbus-Server ist nicht Teil der Sprache.


### MQTT 3.1.1

```text
mqtt_veröffentlichen[adresse; thema; nutzlast; clientkennung] -> Nichts
mqtt_abonnieren[adresse; thema; clientkennung; anzahl; zeitlimit_ms] -> Folge[Schrift]
```

Der Client spricht MQTT 3.1.1 mit QoS 0. Er erzeugt CONNECT/CONNACK, PUBLISH,
SUBSCRIBE/SUBACK und DISCONNECT als echte Pakete. Nicht enthalten: TLS, QoS 1/2,
persistente Sitzungen, Will-Nachrichten und ein MQTT-Broker in der Sprache. Der
Integrationstest nutzt einen nativen Mock-Broker.


### Serielle Schnittstelle (POSIX)

```text
seriell_öffnen[pfad; baud]               -> Ganzzahl (Handle)
seriell_schreiben[handle; text]          -> Nichts
seriell_lesen[handle; max; zeitlimit_ms] -> Schrift
seriell_schließen[handle]                -> Nichts
```

Raw-Modus, 8N1, keine Flusskontrolle. Unterstützte Baudraten: 1200, 2400, 4800,
9600, 19200, 38400, 57600, 115200. Ein Zeitlimit von 0 prüft nur einmal. Windows wird
in Stufe 1 nicht unterstützt. Reale Geräte und der Pseudoterminal-Test müssen außerhalb
der DSH-Sandbox ausgeführt werden.

## 10. Prüfungen

Konvention: `.gef`-Dateien in `prüfungen/` werden vom ersten `werk` ausgeführt. Eine
danebenliegende `.erwartet`-Datei vergleicht die `ausgeben`-Zeilen.

```bash
gefuege testen pruefungen
```

Formatieren (Basisfunktion):

```bash
gefuege formatieren programm.gef
```

## 11. Zustandsstrukturen mit Daten

```text
zustandswerk Auftrag {
    zustand Neu {
        nummer :: Schrift
        menge :: Ganzzahl
    }
    zustand Geprüft {
        nummer :: Schrift
        menge :: Ganzzahl
    }
    anfang Neu
    ende Geprüft

    wechsel Neu -> Geprüft {
        voraussetzung prüfbar
        ausführen protokolliere
    }
}

verfahren prüfbar [a :: Auftrag@Neu] ergibt Wahrheitswert {
    ergebnis a.menge > 0
}

verfahren protokolliere [a :: Auftrag@Neu] {
    ausgeben „geprüft: “ + a.nummer
}

werk Haupt {
    beginn {
        wert a :: Auftrag@Neu := Auftrag@Neu {
            nummer: „A-1“,
            menge: 5
        }
        überführen a nach Geprüft
        ausgeben a.menge
    }
}
```

Regeln der aktuellen Implementierung:

- Datenfelder eines Zustandswerks müssen in allen Zuständen dieselben Namen und Typen
  haben.
- Guard und Aktion dürfen null oder einen Parameter vom Typ des Quellzustands haben.
- Die Daten werden beim Übergang mitgeführt.
- Illegale Übergänge und falsche Guard-/Aktionssignaturen werden statisch abgelehnt.
- Noch nicht implementiert: Persistenz, Versionsnummern, Konflikterkennung und
  Transaktionen pro Übergang. Der Test `zustand.gef` prüft Konstruktion, Guard,
  Aktion, Datenübernahme und statische Ablehnung.

## 12. Grenzen

Siehe [STATUS.md](../../STATUS.md). Besonders wichtig:

- Der Dienst läuft noch im Deuter, nicht als vollständig nativer Prozess.
- Zustandswerte sind statisch prüfbar, aber noch nicht vollständig zur Laufzeit
  konstruierbar und persistent.
- Generics, Module, Ownership-Prüfer, vollständige Standardbibliothek und IoT fehlen.
## 13. C-Deuter

Neben dem Rust-Deuter existiert eine eigenständige C11-Referenz:

```bash
cd kisten/gefuege-c
make install
cd ../..
./gefuege-c beispiele/nativ/fakultaet.gef
open "Gefüge C.app"
```

Sie benötigt weder Rust noch Python/Node und enthält keine Hostskripte.

Auch der Dienst ist enthalten:

```bash
./gefuege-c dienst beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --adresse 127.0.0.1:7878 --daten /tmp/lager.json
```

`gefuege-c` spricht dasselbe HTTP-Protokoll wie der Rust-Deuter
(`POST /aufruf`, `GET /gesundheit`) und setzt `@anmeldung` und `@rolle` durch.
Tabellen werden als JSON-Datei gesichert. Die vorhandenen Gestalt-E2E-Tests
laufen unverändert gegen diesen Dienst.

Die vollständige Bedienung, die REPL-Befehle und die Grenzen stehen in
[kisten/gefuege-c/LESEMICH.md](../../kisten/gefuege-c/LESEMICH.md). Die geprüfte
Grammatik und die C-spezifischen Abweichungen stehen in der
[Grammatik](grammatik.md).
