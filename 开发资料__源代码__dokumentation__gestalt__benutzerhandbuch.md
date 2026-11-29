# Gestalt — Benutzerhandbuch

Version 0.1.0 · Stand 2026-11-27

Gestalt ist eine eigenständige, deklarative Oberflächensprache. Sie hat einen eigenen
Lexer, Parser, Typprüfung, ein eigenes IR und eine eigene native Zeichenpipeline.
Die normative Grammatik steht in der [Sprachspezifikation](sprachspezifikation.md).

## 1. Bauen und prüfen

```bash
cargo build --release
./ziel/release/gestalt prüfen seite.gest --vertraege vertraege
./ziel/release/gestalt öffnen seite.gest --vertraege vertraege
```

## 2. Erste Seite

```text
ansicht Begrüßung:
    titel ← „Hallo“
    größe ← 900 × 600
    hintergrund ← farbe(246; 247; 250)

    zustand name :: Schrift ← „Welt“

    senkrecht:
        innenraum ← 28
        abstand ← 12

        schrift:
            inhalt ← „Guten Morgen“
            schriftgröße ← 28

        eingabe Name:
            platzhalter ← „Ihr Name“
            wert ↔ name

        taste Sagen:
            inhalt ← „Sagen“
            bei drücken:
                setze name ← „Hallo, Gestalt!“

        schrift:
            inhalt ← name
```

Einrückung mit Leerzeichen; Tabulatoren sind Fehler. `←` ist eine Einweg-, `↔` eine
Zweiweg-Bindung. `×` erzeugt ein Paar (Fenstergröße), `*` ist Multiplikation.

## 3. Ausdrücke

- Zeichenketten: `„Text“` oder `"Text"`
- Zahlen: `42`, `4,85` (deutsches Komma)
- Wahrheitswerte: `wahr`, `falsch`
- Listen: `[„a“; „b“]`
- Farbe: `farbe(35; 94; 170)` oder mit Alpha
- Feldzugriff: `ware.bestand`
- Index: `waren[0]`
- Aufruf: `text(wert)`, `länge(waren)`, `summe(folge)`
- Operatoren: `+ - * / %`, `= <> < <= > >=`, `und`, `oder`, `nicht`
- Bedingung: `wenn …:` mit optionalem `sonst:`
- Wiederholung: `wiederhole x in folge:`

Aufrufe benutzen runde Klammern; eckige Klammern sind ausschließlich Indexzugriff.

## 4. Steuerelemente

Deklariert und geparst (Rendering-Teilmenge in Klammern):

```text
schrift        Text (gerendert)
taste          Taste (gerendert, klickbar)
eingabe        Texteingabe (gerendert)
kennwort       Kennworteingabe (gerendert, maskiert)
mehrzeilig     mehrzeilige Eingabe (Eingabe gerendert)
zahl           Zahleneingabe (gerendert)
suche          Suchfeld (gerendert)
karte          Karte (gerendert)
tabelle        Tabelle (gerendert, scrollbar)
diagramm       Diagramm (gerendert)
fortschritt    Fortschrittsbalken (gerendert)
trennlinie     Linie (gerendert)
ladeanzeige    Ladehinweis (gerendert)
leerzustand    Leerhinweis (gerendert)
bild           Bildplatzhalter (gerendert, keine Dekodierung)
kaestchen       Kästchen, klickbar (Wahrheitswert)
schalter        Schalter, klickbar (Wahrheitswert)
schieber        Schieber 0–100, klickbar (Ganzzahl)
auswahl         Auswahlfeld, klickbar (Schrift, `optionen`)
reiter, menue, seitenleiste, statuszeile, datum, zeit, datei
               deklarierbar, noch ohne echte Interaktion
```

Container:

```text
senkrecht      vertikale Anordnung
waagerecht     horizontale Anordnung
raster         Zellenraster, Attribut `spalten`
ueberlagerung  Stapelung, Treffer von oben nach unten
```

Gemeinsame Attribute: `breite`, `höhe`, `abstand`, `innenraum`, `außenraum`,
`hintergrund`, `vordergrund`, `rundung`, `stil`, `sichtbar`, `ausrichtung`,
`gewicht`, `schriftgröße`, `inhalt`, `titel`.

## 5. Ereignisse

```text
bei start:
bei drücken:
bei ändern:
bei eingabe:
bei absenden:
bei fokus:
bei verlassen:
bei schließen:
bei tick:
```

Aktionen:

```text
setze zustand ← ausdruck
anfordern Dienst.Zugang
    mit parameter ← ausdruck
    empfangen → zustand
    danach:
        weitere Aktion
    bei fehler → fehlerzustand
wechseln Seite
fensterschließen
```

Die Sitzung wird bei Aufrufen automatisch aus dem Zustand `sitzung` als
Sitzungskennung mitgesendet, sofern vorhanden. Geschützte Zugänge benötigen diesen
Zustand bereits bei der Übersetzung.

## 6. Backend-Vertrag

```bash
gefuege vertrag hintergrund/hauptwerk.gef -o vertraege
gestalt prüfen oberflaeche/lager.gest --vertraege vertraege
```

Der Compiler prüft:

- Dienst und Zugang existieren
- Pflichtparameter sind vorhanden
- Parameter- und Rückgabetypen passen
- geschützte Zugänge eine `sitzung` deklarieren
- Tabellen-/Diagrammfelder gegen die Vertragsstruktur

Antworten werden zur Laufzeit in Gestalt-Werte übersetzt. Ein Dienstfehler wird an
den `bei fehler`-Zustand gebunden; ohne Bindung erscheint eine sichtbare Fehlerzeile.

## 7. Stile

Stildatei:

```text
gestaltung Haupttaste:
    normal:
        hintergrund ← farbe(35; 94; 170)
        vordergrund ← farbe(255; 255; 255)
        rundung ← 8
    bei zeigerkontakt:
        hintergrund ← farbe(28; 78; 145)
```

Seite:

```text
gestaltung ← „../gestaltung/erscheinung.gest“

taste Speichern:
    inhalt ← „Speichern“
    stil ← „Haupttaste“
```

Stile werden beim Übersetzen in das IR eingebettet. Die Laufzeit löst Zustandsstile
(Hover, Fokus) und explizite Attribute auf. Es wird kein CSS erzeugt.

## 8. Layout

- Vertikal: Kinder untereinander, `abstand` zwischen ihnen, `innenraum` innen.
- Horizontal: Kinder nebeneinander; `breite` oder `gewicht`/`anteil` verteilt.
- Raster: `spalten` Zellen, gleichmäßige Aufteilung.
- Überlagerung: volle Fläche, Zeichenreihenfolge von unten nach oben.
- Explizite `breite` wird respektiert; `ausrichtung ← „mitte“` zentriert.
- Überlauf wird beschnitten. Es gibt noch keinen allgemeinen Seiten-Scrollbereich.
- Hoch-DPI-Skalierung ist vorbereitet, aber noch nicht vollständig kalibriert.

## 9. Fenster und Offscreen

```bash
# natives Fenster
gestalt öffnen seite.gest \
  --vertraege vertraege \
  --adresse http://127.0.0.1:7878

# PNG ohne Fenster
gestalt abbilden seite.gest \
  --vertraege vertraege \
  -o /tmp/seite.png --struktur --breite 1180 --hoehe 900

# IR übersetzen und wieder öffnen
gestalt übersetzen seite.gest --vertraege vertraege -o seite.gir
gestalt öffnen seite.gir
```

`--struktur` schreibt zusätzlich `<datei>.struktur.json` mit den Trefferflächen,
Zuständen und Ereignissen. Damit lassen sich Layout und Bedienbarkeit automatisiert
prüfen.

## 9a. Seiten und Verlauf

Eine Datei darf mehrere `ansicht`-Blöcke enthalten. Beim Übersetzen entsteht ein
mehrseitiges IR; die erste Ansicht (oder `--ansicht`) ist die Startseite.

```text
ansicht Liste:
    …
    taste Öffnen:
        bei drücken:
            wechseln Detail mit nummer ← ausgewählt

ansicht Detail:
    zustand nummer :: Schrift ← „“
    ...
    taste Zurück:
        bei drücken:
            wechseln Liste
```

- `wechseln Ziel mit parameter ← ausdruck` prüft Ziel und Parametertypen statisch.
- Der Zustand jeder besuchten Seite wird für den Verlauf zwischengespeichert.
- Zurück/Vorwärts/Neuladen: `Cmd`/`Alt` + Pfeil links/rechts bzw. `Cmd`/`Alt` + `R`.
- Beim Seitenwechsel werden offene Anfragen der alten Seite verworfen, Timer
  zurückgesetzt und der Fokus gelöscht.
- `bei tick:` läuft einmal pro Sekunde, solange die Seite aktiv ist.
- Ein `.gir` enthält alle Seiten und die Startseite.


### Adressleiste des Betrachters

Der native Gestalt-Betrachter besitzt eine feste Adressleiste über dem Seiteninhalt:

- Zurück / Vorwärts / Neu laden
- direkte Eingabe eines Seitennamens mit Enter
- Seitenliste aller Ansichten
- Esc bricht die Adressbearbeitung ab
- Tab bewegt den Fokus zwischen Eingabefeldern

Die Leiste ist deutsch beschriftet und keine Web-Adresszeile.

## 10. Eingabe

Unterstützt: Fokus per Mausklick, Textzeichen der Tastatur (ASCII und deutsche
Zeichen, soweit die native Tastenabbildung sie liefert), Backspace, Enter, Mausrad
über Tabellen, Fenstergrößenänderung, Klick auf Kästchen/Schalter/Schieber/Auswahl.

Noch nicht unterstützt: IME-Komposition für CJK, Clipboard, Auswahlmarkierung,
Rechtschreibprüfung, Touch, Barrierefreiheitsbaum.

## 11. Fehlerbehandlung

```text
gestalt prüfen seite.gest
```

Beispiel:

```text
seite.gest:14:9: fehler[gestalt.attribut]: Das Attribut „farbe“ ist für dieses Element nicht zulässig.
```

Die Laufzeit zeigt unerwartete Ereignisfehler in einer roten Statusfläche. Netzwerk-
fehler werden nicht still geschluckt.

## 12. Grenzen

Verbindlich: [STATUS.md](../../STATUS.md). Besonders relevant:

- lokale Mehrseiten-Navigation mit Parametern, Verlauf und Neuladen; keine Fernseiten
- Diagramme inkl. Gantt nativ; Radar/Hitze/Gauge/Zustands-/Netzdiagramm fehlen
- keine Fernseiten-Sandbox
- Tabellen mit Sortierung/Scrollen, aber ohne Filter/Pagination
- mehrere Steuertypen sind deklariert, aber nicht interaktiv
- einfacher Sekundentakt (`bei tick`) vorhanden; keine Animationen/Barrierefreiheit/IME
- keine Pixel-Baseline-Tests
