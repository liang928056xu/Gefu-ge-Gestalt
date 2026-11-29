# Gestalt — Sprachspezifikation 0.1

Status: **eingefroren für Stufe 1** (2026-11-27). Gestalt ist eine eigenständige,
deklarative Oberflächensprache. Sie besitzt einen eigenen Lexer, Parser, ein eigenes
AST, eigene Semantik und ein eigenes typisiertes Oberflächen-IR. Gestalt erzeugt
weder HTML noch CSS noch JavaScript.

## 1. Zweck und Grenze

Gestalt beschreibt Fenster, Seiten, Steuerelemente, Layout, Stil, lokalen
Oberflächenzustand, Ereignisse und typisierte Aufrufe an Gefüge-Dienste. Fachliche
Entscheidungen, Datenbankzugriffe, Rechteprüfungen und Sicherheitsvalidierung gehören
in Gefüge. Gestalt darf Eingaben vorprüfen, aber niemals die letzte Autorität sein.

## 2. Quelldateien

- Endung: `.gest`
- UTF-8 ohne BOM, LF oder CRLF.
- Einzug: Leerzeichen; Tabulatoren sind ein Fehler. Ein Einzugsschritt ist eine
  beliebige positive Anzahl Leerzeichen, muss aber innerhalb einer Datei konsistent
  sein (Standard: 4).
- Kommentar: `#` bis Zeilenende.
- Bezeichner: NFC-normalisiert, Unicode-Buchstabe oder `_` am Anfang.
- Eine Datei enthält eine oder mehrere `ansicht`-Blöcke (Seiten), optional
  `gestaltung`-Blöcke (Stile) und künftig `baustein`-Blöcke (Komponenten).
- Stringliterale: `„…“` oder `"…"` mit denselben Fluchten wie Gefüge.

## 3. Schlüsselwörter

```text
als anfordern ansicht auswahl bei beiänderung baustein bild breite
daten diagramm eingabe empfangen ergebnis farbe fensterschließen
fläche folge fortsetzung für gesperrt gestaltung größe höhe in index
karte kennwort knopf länge liste mehrzeilig menü mit nach name
normal raster reihe satz schalter schieber schrift seite senkrecht
spalte statusleiste stil tabelle taste text thema titel ueberlagerung
umrandung waagerecht wechseln wenn wiederhole wert zeile zustand
```

Schlüsselwörter sind kontextsensitiv: `schrift`, `tabelle` usw. sind an
Steuerelementposition Schlüsselwörter, in Ausdrücken dürfen sie als Feldnamen
auftreten, wenn sie nach `.` stehen.

## 4. Lexik

```ebnf
datei         = { einheit } , eof ;
einheit       = ansicht | gestaltung | baustein ;
ansicht       = "ansicht" , bezeichner , ":" , { ansicht_zeile } ;
gestaltung    = "gestaltung" , bezeichner , ":" , { zustandsregel } ;
baustein      = "baustein" , bezeichner , [ "[" , parameter , { "," , parameter } , "]" ] ,
                ":" , { ansicht_zeile } ;
```

## 5. Vollständige EBNF

```ebnf
ansicht_zeile   = eigenschaft | zustandsdekl | ereignis | bedingung | schleife
                | anforderung | aktion | container | steuerelement | baustein_nutzung ;
eigenschaft     = bezeichner , ( "←" | "↔" ) , ausdruck ;
zustandsdekl    = "zustand" , bezeichner , [ "::" , typ ] , "←" , ausdruck ;
ereignis        = "bei" , ereignisname , ":" , { aktion } ;
ereignisname    = "start" | "drücken" | "ändern" | "eingabe" | "absenden"
                | "fokus" | "verlassen" | "schließen" | "tick"
                | "netzwerkantwort" | "tastendruck" ;
bedingung       = "wenn" , ausdruck , ":" , { ansicht_zeile } [ "sonst" , ":" , { ansicht_zeile } ] ;
schleife        = "wiederhole" , bezeichner , "in" , ausdruck , ":" , { ansicht_zeile } ;
container       = ( "senkrecht" | "waagerecht" | "raster" | "ueberlagerung" )
                , [ bezeichner ] , ":" , { ansicht_zeile } ;
steuerelement   = steuertyp , [ bezeichner ] , ":" , { eigenschaft | ereignis | bedingung | schleife } ;
steuertyp       = "schrift" | "taste" | "eingabe" | "kennwort" | "mehrzeilig"
                | "zahl" | "auswahl" | "kaestchen" | "schalter" | "schieber"
                | "tabelle" | "liste" | "karte" | "diagramm" | "fortschritt"
                | "bild" | "trennlinie" | "reiter" | "menue" | "seitenleiste"
                | "statuszeile" | "suche" | "datum" | "zeit" | "datei"
                | "leerzustand" | "ladeanzeige" ;
baustein_nutzung = "nutze" , bezeichner , [ "als" , bezeichner ] , ":" ,
                   { "mit" , bezeichner , "←" , ausdruck , ";" } ;
anforderung     = "anfordern" , dienst , "." , zugang ,
                  { "mit" , bezeichner , "←" , ausdruck } ,
                  { "empfangen" , "→" , bezeichner } ,
                  [ "bei" , "fehler" , "→" , bezeichner ] ;
aktion          = "setze" , bezeichner , "←" , ausdruck
                | "wechseln" , bezeichner , [ "mit" , bezeichner , "←" , ausdruck ]
                | "fensterschließen"
                | "ergebnis" , ausdruck ;
dienst          = bezeichner ;
zugang          = bezeichner ;

zustandsregel   = ( "normal" | "bei" , zustandsname ) , ":" , { eigenschaft } ;
zustandsname    = "zeigerkontakt" | "gesperrt" | "fokus" | "ausgewählt"
                | "gedrückt" | "fehler" | "warnung" | "erfolg" ;

typ             = "Schrift" | "Ganzzahl" | "Dezimalzahl" | "Wahrheitswert"
                | "Nichts" | "Folge" , "[" , typ , "]"
                | "Paar" , "[" , typ , "," , typ , "]" ;
parameter       = bezeichner , "::" , typ ;

ausdruck        = oder ;
oder            = und , { "oder" , und } ;
und             = gleichheit , { "und" , gleichheit } ;
gleichheit      = vergleich , { ( "=" | "<>" ) , vergleich } ;
vergleich       = summe , { ( "<" | ">" | "<=" | ">=" ) , summe } ;
summe           = produkt , { ( "+" | "-" ) , produkt } ;
produkt         = paar , { ( "*" | "/" | "%" ) , paar } ;
paar            = einheit , [ "×" , einheit ] ;
einheit         = [ "nicht" ] , postfix ;
postfix         = primitiv , { "." , bezeichner | "[" , ausdruck , "]" } ;
primitiv        = zahl | schrift | "wahr" | "falsch" | "nichts"
                | "[" , [ ausdruck , { ";" , ausdruck } ] , "]"
                | "farbe" , "(" , ausdruck , ";" , ausdruck , ";" , ausdruck
                  [ ";" , ausdruck ] , ")"
                | bezeichner , [ "(" , [ ausdruck , { ";" , ausdruck } ] , ")" ]
                | "(" , ausdruck , ")" ;
```

Mehrdeutigkeiten werden aufgelöst durch:

- `Name(` ist immer ein Aufruf, `Name[` immer Indexzugriff. Beide sind keine
  Steuerelemente, weil Steuerelemente am Zeilenanfang stehen.
- `×` erzeugt ein `Paar`; es ist kein Ersatz für Multiplikation, das ist `*`.
- `bei fehler → name` gehört zur vorangehenden `anfordern`-Anweisung und muss auf
  derselben oder einer tiefer eingerückten Zeile stehen. Zur Vereinfachung wird in
  Stufe 1 die tiefere Einrückung verwendet. Die Aktion wird bei einem Dienstfehler
  ausgeführt; der Fehlertext wird an `name` gebunden.

## 6. Typsystem

Gestalt prüft:

- Zustands-, Eigenschafts- und Bindungsausdrücke gegen deklarierte Typen.
- Steuerelementattribute gegen ihre Signatur (siehe unten).
- Ereignisse gegen die Fähigkeiten des Steuerelements.
- Aufrufe gegen den Gefüge-Vertrag.
- Tabellenspalten gegen die Felder des Zeilentyps.
- Diagrammfelder gegen die Datenfelder.

Die Typprüfung ist statisch, soweit die Daten aus dem Vertrag bekannt sind. Werte aus
dem Netzwerk werden zur Laufzeit gegen den Vertrag validiert (Form, Pflichtfelder,
Typen, Nullbarkeit). Ein Verstoß ist ein `vertrag.ungültige_antwort`-Fehler, kein
stiller Absturz.

## 7. Attribute

| Attribut | Typ | Bedeutung |
| --- | --- | --- |
| `inhalt` | `Schrift` | Beschriftung |
| `wert` | typabhängig | Wert eines Eingabefelds |
| `titel` | `Schrift` | Fenster- oder Kartentitel |
| `größe` | `Paar[Ganzzahl,Ganzzahl]` | Fenstergröße |
| `breite`, `höhe` | `Ganzzahl` | feste Maße |
| `mindestbreite`, `mindesthöhe` | `Ganzzahl` | Untergrenzen |
| `abstand` | `Ganzzahl` | Abstand zwischen Kindern |
| `innenraum` | `Ganzzahl` oder `Paar` | Innenabstand |
| `außenraum` | `Ganzzahl` oder `Paar` | Außenabstand |
| `hintergrund` | `Farbe` | Füllfarbe |
| `vordergrund` | `Farbe` | Text-/Zeichenfarbe |
| `rahmen` | `Paar[Ganzzahl,Farbe]` | Breite und Farbe |
| `rundung` | `Ganzzahl` | Eckenradius |
| `schatten` | `Paar[Ganzzahl,Farbe]` | Versatz und Farbe |
| `schriftart` | `Schrift` | logischer Schriftname |
| `schriftgröße` | `Ganzzahl` | Punktgröße |
| `gewicht` | `Ganzzahl` | 400, 600, 700 |
| `ausrichtung` | `Schrift` | `links`, `mitte`, `rechts` |
| `stil` | Bezeichner | benannte Gestaltung |
| `sichtbar` | `Wahrheitswert` | Sichtbarkeit |
| `aktiv` | `Wahrheitswert` | Bedienbarkeit |
| `platzhalter` | `Schrift` | Hinweistext |
| `spalten`, `felder`, `breiten` | `Folge[Schrift]` / `Folge[Ganzzahl]` | Tabellenmodell |
| `zeilen` | `Folge[Struktur]` | Tabellendaten |
| `art` | `Schrift` | Diagrammart |
| `daten`, `kategorie`, `wertfeld` | Datenbindung | Diagrammdaten |
| `thema` | `Schrift` | `hell` oder `dunkel` |
| `gestaltung` | `Schrift` | Pfad zur Stildatei |
| `fenster` | `Schrift` | Fenstertitel |

Unbekannte Attribute sind Fehler; sie werden nicht still ignoriert.

## 8. Layout

Gestalt benutzt ein eigenes Kastenmodell:

1. **Messung**: Jeder Knoten meldet eine natürliche Größe und eine minimale Größe.
2. **Breitenverteilung**: `senkrecht` gibt die verfügbare Breite weiter;
   `waagerecht` verteilt Breite nach festen Breiten und `gewicht` (Standard 1).
3. **Höhenverteilung**: `senkrecht` verteilt die Resthöhe nach `gewicht`; feste
   Höhen bleiben erhalten.
4. **Innenraum** wird vor der Kindverteilung abgezogen; `abstand` zwischen Kindern.
5. **Überlauf** wird in Stufe 1 beschnitten und in der Debug-Ansicht markiert.
6. **Raster** nutzt Spaltenanzahl und gleiche Zellbreiten; Zellen schrumpfen bis zur
   Mindestbreite, danach wird umgebrochen.
7. **Überlagerung** stapelt Kinder in Deklarationsreihenfolge; Treffer gehen von oben
   nach unten.
8. **Zyklenerkennung**: Ein Kind darf nicht von sich selbst abhängen. Der Compiler
   erkennt direkte und indirekte Layoutzyklen über Bausteine und lehnt sie ab.
9. Hoch-DPI: Alle Maße sind logische Punkte; die Laufzeit skaliert beim Zeichnen.
10. Text wird mit Schriftmetriken gemessen. Bei fehlender Glyphe wird die
    Ersatzschriftkette benutzt.

## 9. Reaktivität und Ereignisse

- Jede Seite besitzt einen typisierten Zustandsspeicher.
- `←` ist eine Einwegaktualisierung vom Ausdruck zum Attribut.
- `↔` ist eine zweiseitige Bindung: Benutzereingabe schreibt in den Zustand, eine
  Zustandsänderung aktualisiert das Steuerelement.
- Bindungsausdrücke werden bei Änderung ihrer Abhängigkeiten neu ausgewertet.
- Nur betroffene Teilbäume werden neu gezeichnet.
- Ereignisse laufen im UI-Thread; Netzwerkaufrufe werden ausgelagert. Die
  Ereignisschleife bleibt bedienbar.
- Beim Verlassen einer Seite werden Timer, offene Anfragen und Bindungen abgemeldet;
  späte Antworten werden verworfen.
- Ereignisse: `start`, `drücken`, `ändern`, `eingabe`, `absenden`, `fokus`,
  `verlassen`, `schließen`, `tick`, `netzwerkantwort`, `tastendruck`.
- Standardreihenfolge: Eingabe → Zustand → Validierung → Ereignis → Neuzeichnen.

## 10. Stile

`gestaltung` deklariert typisierte Stilregeln. Die Abschnitte `normal`,
`bei zeigerkontakt`, `bei gesperrt`, `bei fokus`, `bei gedrückt` usw. sind
Zustandsvarianten. Die Priorität ist:

```text
explizites Attribut am Steuerelement
  > zustandsabhängige Stilregel
  > normale Stilregel
  > Thema-Standard
```

Stile werden als typisierte Daten in das IR geschrieben. Es wird kein CSS erzeugt.
Farben sind RGBA mit 8 Bit pro Kanal; Deckkraft ist der vierte Wert 0–255.

## 11. Diagramme

Unterstützte Arten: `linie`, `balken`, `saeule`, `kreis`, `punkte`, `fläche`,
`radar`, `hitze`, `anzeige`, `zeitreihe`, `gantt`, `zustand`, `netz`, `benutzerdefiniert`.
Diagramme lesen echte Bindungsdaten, zeichnen Achsen, Legende, Raster und Tooltips und
unterstützen Zoom sowie Bild-Export. Die erste Stufe implementiert Linie, Säule,
Balken, Kreis, Punkte und Fläche nativ.

## 12. Seiten und Verlauf

`wechseln Ziel [mit parameter ← ausdruck]` öffnet eine Seite. Der Betrachter führt
einen Verlauf mit Zurück/Vorwärts/Neuladen. Seitenparameter werden beim Aufbau gegen
die Deklaration geprüft. Beim Verlassen werden Timer und offene Anfragen verworfen; der Seitenzustand wird für den Verlauf zwischengespeichert.

## 13. Vertrag und Fehler

`anfordern` benennt Dienst und Zugang. Der Compiler prüft gegen den Vertrag:

- Parameter existieren und haben passende Typen.
- Pflichtparameter sind vorhanden.
- Rückgabetyp passt zur Empfangsbindung.
- Authentifizierungs- und Rollenanforderung sind sichtbar; ein geschützter Zugang
  ohne gesetzte Sitzung ist ein Übersetzungsfehler, sofern der Compiler den
  Sitzungszustand nachweisen kann.

Netzwerkfehler werden als typisierte Fehler an `bei fehler → name` gebunden. Ohne
Fehlerbehandlung wird eine sichtbare deutsche Fehlermeldung angezeigt. Es gibt keine
stillen Erfolgsmeldungen.

## 14. Sicherheit

- Remote-Seiten laufen standardmäßig ohne Dateisystem-, Prozess- und Datenbankrechte.
- Nur ausdrücklich freigegebene Dienste und Quellen dürfen kontaktiert werden.
- Ressourcen werden inhaltsgeprüft und, sobald verfügbar, signiert.
- Ein Seitenpaket kann keine nativen Erweiterungen nachladen.
- Anmeldedaten werden nicht in Logs geschrieben.

## 15. Diagnosen

```text
seite.gest:14:5: fehler[gestalt.unbekanntes_attribut]: Das Attribut „farbe“ ist für „taste“ nicht bekannt. Meinten Sie „hintergrund“?
```

Alle eigenen Fehlertexte sind deutsch. Die Meldung enthält Datei, Zeile, Spalte und
einen stabilen Code.

## 16. Versionierung

- Sprachversion: `0.1`
- IR-Version: `2`
- Vertragsformat: `1`
- Protokoll: `1`

Das IR ist ein versioniertes JSON-Dokument. Eine Laufzeit mit niedrigerer
IR-Hauptversion lehnt die Datei mit einer klaren Meldung ab.
