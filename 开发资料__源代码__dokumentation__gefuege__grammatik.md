# Gefüge — Grammatik

**Grammatikrevision:** 2026-11-28 · **Sprachversion:** 0.1 · **Bezug:** C-Deuter
`kisten/gefuege-c` und Rust-Parser `kisten/gefuege/src/satzbau.rs`

Dieses Dokument ist die geprüfte, vollständige Grammatik der implementierten
Sprache. Es ersetzt die fehlerhafte EBNF in Abschnitt 5 der
[Sprachspezifikation](sprachspezifikation.md). Abweichungen der C-Referenz sind in
Abschnitt 10 ausdrücklich benannt; sie sind keine stillen Erweiterungen. Die
C-Bedienungsanleitung steht in [kisten/gefuege-c/LESEMICH.md](../../kisten/gefuege-c/LESEMICH.md).

## 1. Notation

- `"…"` ist ein Terminalsymbol.
- `{ x }` bedeutet null oder mehr Wiederholungen, `[ x ]` null oder einmal.
- `|` trennt Alternativen.
- `(* … *)` ist ein Kommentar in dieser Grammatik, kein Gefüge-Kommentar.
- `? … ?` ist eine außerhalb der Grammatik definierte Zeichenklasse.
- Semikolons sind **immer optional**. Zeilenumbrüche sind keine
  Anweisungsgrenzen; die Grammatik ist formatierungsunabhängig.

## 2. Quelldatei und Zeichen

```ebnf
datei      = [ bom ] , { leerzeichen | kommentar } , [ programm ] , eof ;
bom        = "\u{FEFF}" ;
leerzeichen = " " | "\t" | "\r" | "\n" | "\v" | "\f" ;
kommentar  = zeilenkommentar | blockkommentar ;
zeilenkommentar = "//" , { ? beliebiges Zeichen außer LF ? } ;
blockkommentar  = "/*" , { ? beliebiges Zeichen, nicht "*/" ? } , "*/" ;
```

- Endung: `.gef`, Kodierung UTF-8 ohne BOM (ein BOM wird toleriert).
- Zeilenenden: LF oder CRLF.
- Blockkommentare sind nicht verschachtelt.
- Ein Semikolon trennt Anweisungen optional. Ein Zeilenumbruch allein trennt
  nichts.
- Die C-Referenz normalisiert Bezeichner **nicht** per NFC; die Rust-Fassung
  normalisiert. NFC-konforme Quellen verhalten sich gleich. Zerlegte und
  zusammengesetzte Schreibweisen gelten in der C-Fassung als verschieden.

## 3. Schlüsselwörter

```text
als anfang austritt ausführen bedingung beginn bei benötigt besitzt
dienst eindeutig eintritt ende ergibt ergebnis fange falsch fest
für gefüge gilt importiere in ist leer leiht nach nicht optional
prüfe schnittstelle schlüssel setze solange sonst speichert tabelle
teilt überführen und verfahren versuche von voraussetzung wahr
wenn werk wirf zustand zustandswerk zugang
```

Einige Schlüsselwörter (`besitzt`, `leiht`, `teilt`, `von`, `ist`, `leer`,
`prüfe`, `bei`) sind derzeit reserviert, ohne Laufzeitsemantik.

Nicht Schlüsselwörter, sondern vordefinierte Bezeichner:

- Typnamen: `Ganzzahl`, `Dezimalzahl`, `Schrift`, `Wahrheitswert`, `Nichts`,
  `Zeitpunkt`, `Datenbank`, `Folge`, `Paar`, `Vielleicht`.
- Das Literal `nichts` ist ein gewöhnlicher Bezeichner mit reservierter
  Bedeutung im Ausdruck; es steht nicht in der Schlüsselwortliste.
- `wahr` und `falsch` **sind** Schlüsselwörter.

`exportiere` und `zurück` aus der älteren Spezifikation sind nicht implementiert
und daher keine Schlüsselwörter mehr.

## 4. Lexik

### 4.1 Bezeichner

```ebnf
bezeichner       = bezeichner_start , { bezeichner_teil } ;
bezeichner_start = ? Unicode-Buchstabe ? | "_" ;
bezeichner_teil  = ? Unicode-Buchstabe ? | ? Unicode-Ziffer ?
                 | "_" | ? Kombinationszeichen ? ;
```

Die C-Fassung benutzt `iswalpha`/`iswdigit` und eine Bereichsheuristik; sie
akzeptiert insbesondere deutsche Umlaute und `ß`. Satzzeichen wie `„`, `“`, `→`
sind keine Bezeichnerzeichen.

### 4.2 Zahlen

```ebnf
ganzzahl    = ziffernfolge ;
dezimalzahl = ziffernfolge , "," , ziffer , { ziffer | "_" } ;
ziffernfolge = ziffer , { ziffer | "_" } ;
ziffer      = "0" … "9" ;
```

- Ein Vorzeichen ist **kein** Teil des Literals; `-5` ist unäres Minus.
- `_` ist ein optionaler Trenner.
- Dezimalzahlen haben höchstens vier Nachkommastellen; mehr sind ein
  Übersetzungsfehler (`typ.dezimal_zu_genau`).
- Es gibt kein Dezimalpunkt-Literal; `1.5` ist kein Literal. In der
  Standardbibliothek akzeptiert `dezimal[„1.5“]` den Punkt tolerant.

### 4.3 Zeichenketten

```ebnf
schrift     = "„" , { schriftzeichen | flucht } , "“"
            | '"' , { schriftzeichen | flucht } , '"' ;
flucht      = "\\" , ( "n" | "t" | "r" | "\\" | '"' | "„" | "“"
                     | "u{" , hex , "}" ) ;
hex         = hexziffer , { hexziffer } ;
hexziffer   = "0" … "9" | "a" … "f" | "A" … "F" ;
```

- Beide Anführungszeichenpaare sind zulässig, auch gemischt geöffnet/geschlossen
  werden sie nicht.
- `\u{…}` akzeptiert 1 bis 6 Hexziffern; Surrogatcodebereiche und Werte über
  `U+10FFFF` sind Fehler.
- Zeilenumbrüche in Zeichenketten sind zulässig (mehrzeilige Texte).

### 4.4 Operatoren und Begrenzer

```text
{  }  (  )  [  ]  ;  ,  .  @  ->  →  +  -  *  /  %  =  <>  <  >  <=  >=  :=  ::  :
```

- `->` und `→` sind gleichwertig.
- `::` deklariert einen Typ, `:` trennt Feldwerte und Attribute, `:=` weist zu.
- Es gibt kein `!=`; Ungleichheit ist `<>`.
- Es gibt kein `&&`/`||`; logische Operatoren sind `und`/`oder`.

## 5. Vollständige Syntax

### 5.1 Programm und Importe

```ebnf
programm    = { import_dekl | top_dekl } ;
import_dekl = "importiere" , schrift , [ "als" , bezeichner ] , [ ";" ] ;
top_dekl    = struktur | tabelle | prozedur | werk | zustandswerk
            | schnittstelle | dienst ;
```

Importe dürfen zwischen Deklarationen stehen. Der Alias wird geparst, aber die
Deklarationen werden flach eingebunden. Pfade werden relativ zur importierenden
Datei aufgelöst; Zyklen und doppeltes Laden werden erkannt.

### 5.2 Strukturen

```ebnf
struktur       = "gefüge" , bezeichner , "{" ,
                   { feld_dekl | bedingung_dekl } , "}" ;
feld_dekl      = bezeichner , "::" , typ , [ ";" ] ;
bedingung_dekl = "bedingung" , ausdruck , [ ";" ] ;
```

`bedingung` ist eine Invariante. Sie wird nach dem Aufbau und nach jeder
Veränderung geprüft. Die C-Fassung prüft sie beim Aufbau; direkte
Feldveränderungen gibt es nicht.

### 5.3 Tabellen

```ebnf
tabelle           = "tabelle" , bezeichner , "{" , { tabellen_feld } , "}" ;
tabellen_feld     = bezeichner , "::" , basis_typ ,
                    { "@" , tabellen_attribut } , [ ";" ] ;
tabellen_attribut = "schlüssel" | "eindeutig" | "optional" ;
```

Tabellenfelder dürfen **keinen** Zustandstyp (`Werk@Zustand`) tragen.

### 5.4 Prozeduren und Verträge

```ebnf
prozedur       = "verfahren" , bezeichner ,
                 "[" , [ parameter_liste ] , "]" ,
                 [ "ergibt" , typ ] ,
                 "{" , { vertragszeile } , { anweisung } , "}" ;
parameter_liste = parameter , { ";" , parameter } , [ ";" ] ;
parameter       = bezeichner , "::" , typ ;
vertragszeile   = ( "benötigt" | "speichert" | "gilt" ) , ausdruck , [ ";" ] ;
```

**Korrektur gegenüber 0.1:** Der Vertrag ist kein eigener `{ … }`-Block. Die
Vertragszeilen stehen am Anfang des Prozedurrumpfs; derselbe Block enthält
danach die Anweisungen.

- `benötigt` = Vorbedingung, vor dem Rumpf geprüft.
- `speichert` = Nachbedingung, nach dem Rumpf geprüft.
- `gilt` = Invariante; sie wird nach dem Rumpf geprüft (bei Prozeduren mit
  Ergebnis nach der Nachbedingung, bei Prozeduren ohne Ergebnis direkt danach).
- `alt` ist nicht implementiert.

### 5.5 Werke

```ebnf
werk = "werk" , bezeichner , "{" , "beginn" , block , "}" ;
```

### 5.6 Zustandswerke

```ebnf
zustandswerk = "zustandswerk" , bezeichner , "{" ,
                 { zustand_dekl | anfang_dekl | ende_dekl | wechsel } , "}" ;
zustand_dekl = "zustand" , bezeichner , [ "{" , { feld_dekl_basis } , "}" ] ;
feld_dekl_basis = bezeichner , "::" , basis_typ , [ ";" ] ;
anfang_dekl  = "anfang" , bezeichner ;
ende_dekl    = "ende" , bezeichner ;
wechsel      = "wechsel" , bezeichner , "->" , bezeichner , "{" ,
                 { wechsel_klausel } , "}" ;
wechsel_klausel = "voraussetzung" , bezeichner , [ ";" ]
                | "ausführen" , bezeichner , [ ";" ]
                | "eintritt" , block
                | "austritt" , block ;
```

- Die Reihenfolge der Klauseln im Wechsel ist beliebig; wiederholte Klauseln
  überschreiben die vorherige.
- `anfang` und `ende` müssen genau einmal vorkommen.
- Die Spezifikation verlangt für alle Zustände dasselbe Feld-Schema. Die C-Laufzeit
  prüft die Felder des jeweils konstruierten Zustands; sie vergleicht die Schemata
  der Zustände nicht automatisch.
- Zustandsdaten werden mit `Werk@Zustand { feld: wert, … }` aufgebaut.

### 5.7 Schnittstellen und Dienste

```ebnf
schnittstelle = "schnittstelle" , bezeichner , "{" , { zugang_dekl } , "}" ;
zugang_dekl   = "zugang" , bezeichner , "[" , [ parameter_liste ] , "]"
                , "ergibt" , typ , { zugangsattribut } , [ ";" ] ;
dienst        = "dienst" , bezeichner , "{" , { zugang_impl } , "}" ;
zugang_impl   = "zugang" , bezeichner , "[" , [ parameter_liste ] , "]"
                , "ergibt" , typ , { zugangsattribut } , block ;
zugangsattribut = "@" , ( "anmeldung"
                        | "rolle" , ":" , bezeichner
                        | "zeitlimit" , ":" , ganzzahl
                        | "protokoll" , ":" , ganzzahl ) ;
```

**Korrektur gegenüber 0.1:** Attribute werden mit `@rolle: verwalter`
geschrieben, nicht `@rolle:verwalter` als ein Terminal und nicht mit `@` vor
dem Rollennamen. `@anmeldung` allein hat keinen Doppelpunkt. `@protokoll: 1` ist
die einzige unterstützte Protokollversion.

### 5.8 Blöcke und Anweisungen

```ebnf
block      = "{" , { anweisung } , "}" ;
anweisung  = deklaration | zuweisung | ausgabe | ergebnis | wenn | solange
           | fuer | versuche | wirf | uebergang | ausdruck_anweisung ;
deklaration = ( "wert" | "fest" ) , bezeichner , [ "::" , typ ] , ":=" ,
              ausdruck , [ ";" ] ;
zuweisung  = "setze" , bezeichner , ":=" , ausdruck , [ ";" ] ;
ausgabe    = "ausgeben" , ausdruck , [ ";" ] ;
ergebnis   = "ergebnis" , [ ausdruck ] , [ ";" ] ;
wenn       = "wenn" , ausdruck , block ,
             { "sonst" , "wenn" , ausdruck , block } ,
             [ "sonst" , block ] ;
solange    = "solange" , ausdruck , block ;
fuer       = "für" , bezeichner , "in" , ausdruck , block ;
versuche   = "versuche" , block , "fange" , bezeichner , block ;
wirf       = "wirf" , ausdruck , [ ";" ] ;
uebergang  = "überführen" , bezeichner , "nach" , bezeichner , [ ";" ] ;
ausdruck_anweisung = ausdruck , [ ";" ] ;
```

- `ergebnis` ohne Ausdruck liefert `nichts`.
- `sonst wenn` ist Zucker für einen weiteren Zweig; es entsteht kein
  zusätzlicher Block.
- `wert` deklariert eine veränderliche Bindung, `fest` eine Konstante.
- Eine Zuweisung an eine Konstante ist ein Laufzeitfehler.
- Zustandswerte dürfen nicht mit `setze` zugewiesen werden; dafür gibt es
  `überführen`.

### 5.9 Typen

```ebnf
typ       = basis_typ | bezeichner , "@" , bezeichner ;
basis_typ = "Ganzzahl" | "Dezimalzahl" | "Schrift" | "Wahrheitswert"
          | "Nichts" | "Zeitpunkt" | "Datenbank"
          | "Folge" , "[" , typ , "]"
          | "Paar" , "[" , typ , "," , typ , "]"
          | "Vielleicht" , "[" , typ , "]"
          | bezeichner ;
```

- Der Zustandstyp `Werk@Zustand` ist nur nach einem benannten Typ zulässig,
  nicht nach `Folge[…]`.
- `typ` in Strukturfeldern und Parametern erlaubt Zustandstypen; Tabellen- und
  Zustandsdatenfelder verwenden `basis_typ`.
- Typnamen sind keine Schlüsselwörter; `Folge`, `Paar` und `Vielleicht` sind
  vordefinierte Bezeichner.

### 5.10 Ausdrücke

```ebnf
ausdruck    = oder ;
oder        = und , { "oder" , und } ;
und         = nicht , { "und" , nicht } ;
nicht       = [ "nicht" ] , vergleich ;
vergleich   = summe , { vergleichsoperator , summe } ;
summe       = produkt , { ( "+" | "-" ) , produkt } ;
produkt     = einheit , { ( "*" | "/" | "%" ) , einheit } ;
einheit     = "-" , einheit | postfix ;
postfix     = primitiv , { "." , bezeichner | "[" , ausdruck , "]" } ;
vergleichsoperator = "=" | "<>" | "<" | ">" | "<=" | ">=" ;

primitiv    = ganzzahl | dezimalzahl | schrift | "wahr" | "falsch" | "nichts"
            | liste
            | "(" , ausdruck , ")"
            | zustandsbau
            | aufruf
            | strukturbau
            | bezeichner ;
liste       = "[" , [ ausdruck , { ";" , ausdruck } , [ ";" ] ] , "]" ;
aufruf      = bezeichner , "[" , [ ausdruck , { ";" , ausdruck } , [ ";" ] ] , "]" ;
zustandsbau = bezeichner , "@" , bezeichner ,
              [ "{" , [ feldwerte ] , "}" ] ;
strukturbau = bezeichner , "{" , [ feldwerte ] , "}" ;
feldwerte   = feldwert , { ( "," | ";" ) , feldwert } , [ ( "," | ";" ) ] ;
feldwert    = bezeichner , ":" , ausdruck ;
```

#### Auflösung der Mehrdeutigkeiten

1. **`Name[ … ]` ist beim Parsen immer ein Aufruf.** Erst die Laufzeit
   entscheidet: Ist `Name` eine sichtbare Variable, wird der eine Ausdruck als
   Index benutzt; sonst wird eine Prozedur oder eingebaute Funktion aufgerufen.
   Deshalb ist `folge[0]` ein Aufruf-AST mit Laufzeit-Index, während
   `folge.feld[0]` über `postfix` ein Index ist.
2. **`Name { … }` ist ein Strukturaufbau**, wenn `Name` mit einem Großbuchstaben
   beginnt (C: ASCII `A`–`Z` oder Nicht-ASCII-Heuristik). Sonst bleibt `Name`
   ein Bezeichner; ein folgendes `{` wäre dann ein Syntaxfehler.
3. **`Werk@Zustand { … }`** ist ein Zustandsaufbau. Der Ausdruck kann ohne
   Feldblock stehen, wenn der Zustand keine Datenfelder hat.
4. **`nichts`** wird als Bezeichner gelesen und im Ausdruck zum Literal. Es kann
   nicht als Prozedurname aufgerufen werden.
5. **Feldtrenner** in Struktur-, Zustands- und Tabellenaufbauten sind `,` oder
   `;`; ein abschließender Trenner ist erlaubt.
6. **Vergleiche sind linksassoziativ** und dürfen verkettet werden
   (`a < b < c` parst, ist aber semantisch meist ein Typfehler). Die
   Spezifikation empfiehlt, nur einen Vergleich pro Ausdruck zu schreiben.
7. **`nicht`** bindet nur den folgenden Vergleich, nicht den ganzen
   `und`-Ausdruck: `nicht a und b` ist `(nicht a) und b`.

## 6. Rangfolge

| Rang | Form | Assoziativität |
| --- | --- | --- |
| 1 (niedrigste) | `oder` | links |
| 2 | `und` | links |
| 3 | `nicht` (Präfix) | rechts |
| 4 | `= <> < > <= >=` | links (Kette) |
| 5 | `+ -` | links |
| 6 | `* / %` | links |
| 7 | unäres `-` | rechts |
| 8 | `.feld`, `[index]` | links |
| 9 (höchste) | Literale, Namen, Aufrufe, Aufbauten, `( … )` | – |

## 7. Gültigkeitsregeln (Auszug)

- Ein Programm enthält beliebig viele Deklarationen; ausgeführt wird ein
  `werk` (Standard: das erste).
- Prozeduren sind rekursiv; die maximale Tiefe ist 1024.
- `ergebnis` verlässt die Prozedur sofort. Fehlt es bei deklariertem
  Ergebnistyp, ist das ein Laufzeitfehler.
- Blöcke öffnen einen Namensbereich. Prozeduren sehen **nur** ihre Parameter,
  keine äußeren Bindungen.
- `für` iteriert über eine Kopie der Folge; die Laufvariable ist im Rumpf
  konstant.
- Bedingungen, `und`, `oder` und `nicht` verlangen `Wahrheitswert`; es gibt
  keine Wahrheitsähnlichkeit.
- `=`, `<>` vergleichen strukturell; `<`, `>`, `<=`, `>=` sind für Zahlen,
  `Schrift`, `Wahrheitswert` und `Nichts` definiert.
- Ganzzahlüberlauf, Division durch null und Dezimalüberlauf sind
  Laufzeitfehler.
- Ein nicht behandeltes `wirf` beendet das Programm mit Exitcode 1.

## 8. Standardbibliothek (C-Referenz)

Die C-Fassung implementiert:

| Gruppe | Namen |
| --- | --- |
| Text | `länge`, `text`, `groß`, `klein`, `enthält`, `ersetzt`, `teile`, `teil`, `verbinde` |
| Zahlen | `ganzzahl`, `dezimal`, `abs`, `runde`, `aufrunden`, `abrunden`, `wurzel`, `sinus`, `kosinus`, `zufall` |
| Folgen | `anfügen`, `sortiert`, `summe`, `mittelwert`, `minimum`, `maximum` |
| Statistik | `median`, `standardabweichung`, `korrelation`, `lineare_regression` |
| Zeit | `jetzt`, `warte` |
| Sicherheit | `kennwort_hash`, `kennwort_prüfen`, `sitzung_erzeugen`, `sitzung_prüfen`, `sitzung_rolle`, `sitzung_abmelden` |
| Dateien | `datei_lesen`, `datei_schreiben`, `datei_anfügen`, `datei_existiert`, `datei_löschen`, `verzeichnis_anlegen`, `verzeichnis_liste`, `pfad_verbinden` |
| Zustand | `zustand_name`, `zustand_werk` |
| Speicher | `speicher_alle`, `speicher_suchen`, `speicher_anlegen`, `speicher_aktualisieren`, `speicher_löschen`, `speicher_version`, `speicher_aktualisieren_versioniert` |
| Fehler | `konflikt` |
| Netz | `http_anfrage` |

`http_anfrage[adresse; aufruf_json]` sendet ein JSON-Objekt an einen
Gefüge-HTTP-Dienst und liefert die Antwort als JSON-Text.

Nicht in der C-Fassung: `modbus_lesen`, `modbus_schreiben`, `mqtt_*`,
`seriell_*`. Sie liefern `schnittstelle.nicht_unterstuetzt`.

## 9. Diagnosen

```text
datei:zeile:spalte: fehler[code]: deutscher Text
```

Beispiele:

```text
hauptwerk.gef:12:9: fehler[satz.token]: „)“ erwartet, gefunden wurde „}“.
hauptwerk.gef:3:5: fehler[satz.bezeichner]: Variablenname erwartet, gefunden wurde Schlüsselwort „wenn“.
```

Laufzeitfehler tragen denselben Code-Raum, z. B. `laufzeit.ueberlauf`,
`vertrag.invariante`, `zustand.uebergang_abgelehnt`, `datenbank.konflikt`.

## 10. Abweichungen der C-Referenz

Die C-Fassung ist eine eigenständige, vollständig in C geschriebene
Referenzimplementierung. Sie ist bewusst kein Ersatz für den Rust-Compiler in
allen Zielmerkmalen. Verbindlich gleich sind Lexik, Satzbau, Werte, Prozeduren,
Verträge, Zustandswerke, Importe und die obige Grammatik. Abweichend:

1. **Keine NFC-Normalisierung.** Bezeichner werden byteweise verglichen.
2. **Keine statische Typprüfung.** Typen werden geparst und an Bindungen
   geführt; die Laufzeit prüft Werte dynamisch. Ein Programm kann daher
   typfremde Werte zuweisen, wenn die Laufzeitoperation es zulässt.
3. **Kein SQLite, aber JSON-Persistenz.** `tabelle` liegt im Arbeitsspeicher;
   mit `--daten <pfad>` wird der Inhalt als JSON-Datei gesichert und beim Start
   geladen. Schlüssel, Eindeutigkeit und Versionen werden in C nachgebildet.
   Es gibt keine SQL-Abfragen und keine Transaktionen über mehrere Tabellen.
   Jeder schreibende Zugriff — auch jeder HTTP-Aufruf — läuft unter einer
   POSIX-Dateisperre (`<datei>.lock`, `fcntl`-Record-Lock) und liest die Ablage
   vorher neu ein. Dienst und eigenständige Programme dürfen dieselbe Datei
   daher gefahrlos abwechselnd benutzen; der zweite Schreiber wartet, statt die
   Änderungen des ersten zu überschreiben. Der Preis: jeder Aufruf zahlt ein
   Neuladen (bei 300 Datensätzen rund 5 ms).
4. **HTTP ja, Modbus/MQTT/Seriell nein.** `gefuege-c dienst` spricht HTTP/1.1
   mit `/aufruf`, `/gesundheit` und `/` und setzt Anmeldung und Rollen durch.
   `http_anfrage` ist als Client vorhanden. Modbus, MQTT und POSIX-Seriell
   fehlen.
5. **Rollen nur über den Dienst.** `@anmeldung` und `@rolle` werden im
   HTTP-Dienst durchgesetzt; der reine Befehlszeilenaufruf nutzt das zuletzt
   erzeugte Sitzungstoken und prüft die Rolle nicht.
6. **`gilt` wird ausgewertet** – wie `benötigt` und `speichert`.
7. **`alt` ist nicht implementiert.**
8. **Ownership/`leiht`/`teilt`** sind reservierte Wörter ohne Laufzeitsemantik.
9. **Tabellensuche** ist eine Unicode-betonte Teilstringsuche (klein
   geschrieben), kein SQLite-LIKE mit allen Regeln.
10. **Unicode-Groß-/Kleinschreibung** deckt ASCII und die wichtigsten
    lateinischen Buchstaben ab; volle Unicode-Fallfaltung fehlt.
11. **Kein Freigabespeicher.** Der C-Deuter gibt Laufzeitwerte nicht einzeln
    frei; sehr lange Schleifen oder Sitzungen wachsen im Speicher. Für
    Beispiele und typische Werk-Läufe ist das unkritisch.
12. **Sitzungen leben im Prozess.** Das HTTP-Token gilt acht Stunden, ist aber
    nicht signiert und überlebt keinen Neustart. Es gibt kein TLS.
13. **Interaktive Sitzung meldet unvollständige Eingabe.** Endet die Eingabe
    (Dateiende), während ein Block, eine Klammer oder eine Zeichenkette offen
    ist, erscheint `eingabe.unvollstaendig`; im Skriptbetrieb ist der Exitcode
    dann 1.
