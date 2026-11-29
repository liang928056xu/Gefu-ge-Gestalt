# Gefüge — Sprachspezifikation 0.1

Status: **Sprachversion 0.1, Grammatikrevision 2026-11-28.** Die Grammatik wurde
gegen den Rust-Parser und den neuen C-Deuter geprüft; die vollständige Fassung
steht in der [Grammatik](02-语法规则（德文原文）.md). Die Implementierungsmatrix steht in
`STATUS.md`; diese Spezifikation beschreibt die normative Zielsprache, nicht jede
Stufe ist in jeder Laufzeit enthalten.

## 1. Zweck

Gefüge ist eine statisch typisierte, nativ kompilierbare Sprache für Geschäftslogik,
Datenmodelle, Zustandsstrukturen, Dienste und Systemprogrammierung. Die Quellsprache
ist deutsch. Die Ausführung ist deterministisch; Nebenwirkungen sind an Prozeduren,
Dienste und ausdrücklich markierte Übergänge gebunden.

## 2. Quelldateien und Zeichen

- Endung: `.gef`
- Kodierung: UTF-8 ohne BOM; ein BOM wird toleriert.
- Zeilenenden: LF oder CRLF.
- Die Rust-Fassung normalisiert Bezeichner vor dem Vergleich per NFC. `Straße` und
  `Strasse` sind **verschieden** (NFC vereinheitlicht nicht ß/ss); `Café` in
  zerlegter Form wird zu `Café` normalisiert. Die C-Fassung vergleicht byteweise
  und normalisiert nicht.
- Bezeichner beginnen mit einem Unicode-Buchstaben oder `_`, gefolgt von Buchstaben,
  Ziffern, `_` oder Kombinationszeichen.
- Kommentare: `//` bis Zeilenende und `/* … */` (nicht verschachtelt).
- Ein Semikolon trennt Anweisungen optional; Zeilenumbrüche sind keine
  Anweisungsgrenze. Die Grammatik ist dadurch unempfindlich gegen Formatierung.

## 3. Schlüsselwörter

```text
als anfang austritt ausführen bedingung beginn bei benötigt besitzt
dienst eindeutig eintritt ende ergibt ergebnis fange falsch fest
für gefüge gilt importiere in ist leer leiht nach nicht optional
prüfe schnittstelle schlüssel setze solange sonst speichert tabelle
teilt überführen und verfahren versuche von voraussetzung wahr
wenn werk wirf zustand zustandswerk zugang
```

Typnamen sind keine Schlüsselwörter, sondern vordefinierte Bezeichner:
`Ganzzahl`, `Dezimalzahl`, `Schrift`, `Wahrheitswert`, `Nichts`, `Zeitpunkt`,
`Datenbank`, `Folge`, `Paar`, `Vielleicht`. `nichts` ist kein Schlüsselwort,
sondern ein Bezeichner mit reservierter Literalbedeutung. `exportiere` und
`zurück` gehören nicht mehr zum implementierten Wortschatz.

## 4. Lexik

Die geprüfte Fassung steht vollständig in der [Grammatik](02-语法规则（德文原文）.md). Kurz:

```ebnf
datei           = [ bom ] , { leerzeichen | kommentar } , [ programm ] , eof ;
kommentar       = "//" , { ? außer LF ? }
                | "/*" , { ? nicht "*/" ? } , "*/" ;
bezeichner      = bezeichner_start , { bezeichner_teil } ;
bezeichner_start = ? Unicode-Buchstabe ? | "_" ;
bezeichner_teil  = ? Buchstabe ? | ? Ziffer ? | "_" | ? Kombinationszeichen ? ;

ganzzahl        = ziffer , { ziffer | "_" } ;
dezimalzahl     = ziffer , { ziffer | "_" } , "," , ziffer , { ziffer | "_" } ;
schrift         = "„" , { schriftzeichen | flucht } , "“"
                | '"' , { schriftzeichen | flucht } , '"' ;
flucht          = "\" , ( "n" | "t" | "r" | "\" | '"' | "„" | "“"
                        | "u{" , hex , "}" ) ;
```

- Vorzeichen sind Teil des unären Minus, nicht des Literals.
- Dezimalzahlen haben höchstens vier Nachkommastellen; mehr sind ein Fehler.
- `->` und `→` sind gleichwertig; `::`, `:` und `:=` sind verschieden.
- Ungleichheit ist `<>` (nicht `!=`); logisch sind `und`, `oder`, `nicht`.
- Ein Semikolon trennt optional; Zeilenumbrüche trennen nicht.
- Die Rust-Fassung normalisiert Bezeichner per NFC; die C-Fassung nicht.

## 5. Vollständige EBNF

Die folgende EBNF ist die korrigierte normative Kurzfassung. Einzelheiten,
Mehrdeutigkeitsauflösungen und die C-Abweichungen stehen in der
[Grammatik](02-语法规则（德文原文）.md).

```ebnf
programm        = { import_dekl | top_dekl } ;
import_dekl     = "importiere" , schrift , [ "als" , bezeichner ] , [ ";" ] ;
top_dekl        = struktur | tabelle | prozedur | werk | zustandswerk
                | schnittstelle | dienst ;

struktur        = "gefüge" , bezeichner , "{" ,
                    { feld_dekl | bedingung_dekl } , "}" ;
feld_dekl       = bezeichner , "::" , typ , [ ";" ] ;
bedingung_dekl  = "bedingung" , ausdruck , [ ";" ] ;

tabelle         = "tabelle" , bezeichner , "{" , { tabellen_feld } , "}" ;
tabellen_feld   = bezeichner , "::" , basis_typ ,
                  { "@" , tabellen_attribut } , [ ";" ] ;
tabellen_attribut = "schlüssel" | "eindeutig" | "optional" ;

prozedur        = "verfahren" , bezeichner ,
                  "[" , [ parameter_liste ] , "]" ,
                  [ "ergibt" , typ ] ,
                  "{" , { vertragszeile } , { anweisung } , "}" ;
parameter_liste = parameter , { ";" , parameter } , [ ";" ] ;
parameter       = bezeichner , "::" , typ ;
vertragszeile   = ( "benötigt" | "speichert" | "gilt" ) , ausdruck , [ ";" ] ;

werk            = "werk" , bezeichner , "{" , "beginn" , block , "}" ;

zustandswerk    = "zustandswerk" , bezeichner , "{" ,
                    { zustand_dekl | anfang_dekl | ende_dekl | wechsel } , "}" ;
zustand_dekl    = "zustand" , bezeichner , [ "{" , { feld_dekl_basis } , "}" ] ;
feld_dekl_basis = bezeichner , "::" , basis_typ , [ ";" ] ;
anfang_dekl     = "anfang" , bezeichner ;
ende_dekl       = "ende" , bezeichner ;
wechsel         = "wechsel" , bezeichner , "->" , bezeichner , "{" ,
                    { wechsel_klausel } , "}" ;
wechsel_klausel = "voraussetzung" , bezeichner , [ ";" ]
                | "ausführen" , bezeichner , [ ";" ]
                | "eintritt" , block
                | "austritt" , block ;

schnittstelle   = "schnittstelle" , bezeichner , "{" , { zugang_dekl } , "}" ;
zugang_dekl     = "zugang" , bezeichner , "[" , [ parameter_liste ] , "]"
                  , "ergibt" , typ , { zugangsattribut } , [ ";" ] ;
dienst          = "dienst" , bezeichner , "{" , { zugang_impl } , "}" ;
zugang_impl     = "zugang" , bezeichner , "[" , [ parameter_liste ] , "]"
                  , "ergibt" , typ , { zugangsattribut } , block ;
zugangsattribut = "@" , ( "anmeldung"
                        | "rolle" , ":" , bezeichner
                        | "zeitlimit" , ":" , ganzzahl
                        | "protokoll" , ":" , ganzzahl ) ;

block           = "{" , { anweisung } , "}" ;
anweisung       = deklaration | zuweisung | ausgabe | ergebnis | wenn
                | solange | fuer | versuche | wirf | uebergang
                | ausdruck_anweisung ;
deklaration     = ( "wert" | "fest" ) , bezeichner , [ "::" , typ ] , ":=" ,
                  ausdruck , [ ";" ] ;
zuweisung       = "setze" , bezeichner , ":=" , ausdruck , [ ";" ] ;
ausgabe         = "ausgeben" , ausdruck , [ ";" ] ;
ergebnis        = "ergebnis" , [ ausdruck ] , [ ";" ] ;
wenn            = "wenn" , ausdruck , block ,
                  { "sonst" , "wenn" , ausdruck , block } ,
                  [ "sonst" , block ] ;
solange         = "solange" , ausdruck , block ;
fuer            = "für" , bezeichner , "in" , ausdruck , block ;
versuche        = "versuche" , block , "fange" , bezeichner , block ;
wirf            = "wirf" , ausdruck , [ ";" ] ;
uebergang       = "überführen" , bezeichner , "nach" , bezeichner , [ ";" ] ;
ausdruck_anweisung = ausdruck , [ ";" ] ;

typ             = basis_typ | bezeichner , "@" , bezeichner ;
basis_typ       = "Ganzzahl" | "Dezimalzahl" | "Schrift" | "Wahrheitswert"
                | "Nichts" | "Zeitpunkt" | "Datenbank"
                | "Folge" , "[" , typ , "]"
                | "Paar" , "[" , typ , "," , typ , "]"
                | "Vielleicht" , "[" , typ , "]"
                | bezeichner ;

ausdruck        = oder ;
oder            = und , { "oder" , und } ;
und             = nicht , { "und" , nicht } ;
nicht           = [ "nicht" ] , vergleich ;
vergleich       = summe , { vergleichsoperator , summe } ;
vergleichsoperator = "=" | "<>" | "<" | ">" | "<=" | ">=" ;
summe           = produkt , { ( "+" | "-" ) , produkt } ;
produkt         = einheit , { ( "*" | "/" | "%" ) , einheit } ;
einheit         = "-" , einheit | postfix ;
postfix         = primitiv , { "." , bezeichner | "[" , ausdruck , "]" } ;

primitiv        = ganzzahl | dezimalzahl | schrift | "wahr" | "falsch"
                | "nichts"
                | "[" , [ ausdruck , { ";" , ausdruck } , [ ";" ] ] , "]"
                | "(" , ausdruck , ")"
                | bezeichner , "@" , bezeichner ,
                  [ "{" , [ feldwerte ] , "}" ]
                | bezeichner , "[" ,
                  [ ausdruck , { ";" , ausdruck } , [ ";" ] ] , "]"
                | bezeichner , "{" , [ feldwerte ] , "}"
                | bezeichner ;
feldwerte       = feldwert , { ( "," | ";" ) , feldwert } , [ ( "," | ";" ) ] ;
feldwert        = bezeichner , ":" , ausdruck ;
```

**Korrekturen gegenüber der Fassung 0.1:**

1. Der Prozedurvertrag ist kein eigener Block. `benötigt`, `speichert` und
   `gilt` stehen am Anfang desselben `{ … }`-Blocks wie der Rumpf.
2. `schnittstellen_attribut` hieß falsch und war syntaktisch falsch geklammert;
   Attribute lauten `@anmeldung`, `@rolle: name`, `@zeitlimit: n`,
   `@protokoll: 1`.
3. Der Zustandswechsel enthält `{ … }`-Klauseln; `->` ist ein Terminal.
4. Die Typregel erlaubt `Werk@Zustand` nur nach einem benannten Typ, nicht nach
   `Folge[…]`.
5. Aufruf und Index sind syntaktisch nicht identisch: `bezeichner[ … ]` ist ein
   Aufruf-AST; die Laufzeit löst eine sichtbare Variable als Index auf.
   `postfix[…]` ist nur für Nicht-Bezeichner-Ausdrücke ein Index.
6. Strukturaufbau `Name { … }` ist nur bei groß beginnendem `Name` zulässig.
7. Feldtrenner sind `,` **oder** `;`; abschließende Trenner sind erlaubt.
8. `import_dekl` darf zwischen Top-Deklarationen stehen; die frühere Grammatik
   erlaubte Importe nur am Anfang.
9. `nichts` ist kein Schlüsselwort; `exportiere` und `zurück` sind entfernt.
10. Vergleiche parsen linksassoziativ als Kette; die frühere Grammatik erlaubte
    nur einen Vergleich.

Mehrdeutigkeiten werden so aufgelöst:

- `Name[ … ]` ist ein Aufruf; ist `Name` eine Variable, wird der Ausdruck als
  Index ausgewertet.
- `Name { … }` ist ein Strukturaufbau, wenn `Name` groß beginnt.
- `sonst wenn` wird als weiterer Zweig ohne zusätzlichen Block modelliert.
- `nicht` bindet nur den folgenden Vergleich: `nicht a und b` ist
  `(nicht a) und b`.

## 6. Typsystem

### 6.1 Nominale Typen

Strukturen, Tabellen und Zustandswerke sind nominal. Zwei Strukturen mit gleichen
Feldern sind nicht austauschbar. Jedes Feld muss beim Aufbau genau einmal gesetzt
werden; fehlende oder zusätzliche Felder sind Fehler.

### 6.2 Basistypen

| Typ | Wertebereich / Darstellung |
| --- | --- |
| `Ganzzahl` | vorzeichenbehaftet, 64 Bit, Zweierkomplement |
| `Dezimalzahl` | Festkomma, 4 Nachkommastellen, 128-Bit-Koeffizient |
| `Schrift` | UTF-8-Zeichenkette, unveränderlich |
| `Wahrheitswert` | `wahr` / `falsch` |
| `Nichts` | einziger Wert `nichts` |
| `Zeitpunkt` | Unix-Zeit in Mikrosekunden plus Zeitzonenkennung |
| `Folge[T]` | geordnete, veränderliche Liste homogener Werte |
| `Paar[A,B]` | zwei benannte Positionen `erstes`, `zweites` |
| `Vielleicht[T]` | `nichts` oder `T` |

### 6.3 Vereinheitlichung

- Numerische Mischung `Ganzzahl`/`Dezimalzahl` ist in `+ - * /` und Vergleichen
  zulässig; das Ergebnis wird exakt nach `Dezimalzahl` erweitert. `%` verlangt
  gleiche Typen. Es gibt keine Umwandlung nach Gleitkomma.
- `+` ist für `Schrift + Schrift`, beide Zahlen und `Folge + Folge` definiert.
- Vergleichsoperatoren liefern `Wahrheitswert`; `=` ist strukturell definiert.
- `und`/`oder` werten kurzschließend aus und verlangen `Wahrheitswert`.
- Bedingungen verlangen `Wahrheitswert`; es gibt keine Wahrheitsähnlichkeit.

### 6.4 Typinferenz

`wert x := ausdruck` leitet den Typ ab, wenn er eindeutig ist. Öffentliche
Prozedursignaturen, Strukturfelder und Dienstzugänge benötigen explizite Typen.
`fest` deklariert Unveränderlichkeit; eine Zuweisung an eine Konstante ist ein Fehler.

## 7. Zustandsstrukturen

Ein `zustandswerk` deklariert einen nominalen Trägerzustand. Ein typisierter Wert
`Werk@Zustand` existiert nur in genau diesem Zustand.

Ein Zustand kann eigene Datenfelder deklarieren:

```text
zustand Geprüft {
    nummer :: Schrift
    menge :: Ganzzahl
}
```

In Stufe 1 müssen alle Zustände desselben Zustandswerks dasselbe Feld-Schema
besitzen. Ein Zustandswert wird mit einem typisierten Aufbau erzeugt:

```text
wert a :: Auftrag@Neu := Auftrag@Neu {
    nummer: „A-1“,
    menge: 5
}
```

`voraussetzung` und `ausführen` dürfen entweder keinen Parameter oder genau einen
Parameter vom Typ `Werk@Quellzustand` besitzen. `eintritt` und `austritt` sind
gewöhnliche Blöcke ohne Ergebnis; ein `ergebnis` darin ist ein Laufzeitfehler. Der Deuter übergibt den aktuellen
Zustandswert an diesen Parameter; die Datenfelder bleiben beim Übergang erhalten.

Regeln:


1. `anfang` und `ende` müssen deklarierte Zustände sein.
2. Jeder Zustand muss vom Anfang aus über mindestens einen Übergang erreichbar sein.
3. Mindestens ein Endzustand muss erreichbar sein; ein deklariertes Ende darf nicht
   unerreichbar sein.
4. Ein Übergang darf nicht aus dem Endzustand herausführen.
5. `überführen wert nach Ziel` ist nur zulässig, wenn der statische Typ von `wert`
   `Werk@Quelle` ist und ein Übergang `Quelle -> Ziel` existiert.
6. `voraussetzung` ist eine Prozedur mit Rückgabetyp `Wahrheitswert`; sie wird vor dem
   Übergang ausgeführt. Schlägt sie fehl, bleibt der Zustand unverändert.
7. `ausführen` ist eine Prozedur ohne Rückgabe; sie läuft in derselben Transaktion.
   Wirft sie einen Fehler, wird der gesamte Übergang zurückgerollt.
8. Ein Übergang verbraucht den alten Wert. Nach `überführen` ist die alte Bindung
   ungültig (Ownership).
9. Statisch erkennbare illegale Übergänge werden abgelehnt. Dynamische Guardfehler
   erzeugen einen Laufzeitfehler `zustand.übergang_abgelehnt`.
10. Die Datenbankpersistenz speichert Zustand und eine Versionsnummer. Ein Update mit
    veralteter Version erzeugt `zustand.konflikt`.

## 8. Verträge und Invarianten

- `bedingung` in einer Struktur ist eine Invariante. Sie wird nach dem Aufbau und nach
  jeder Veränderung geprüft. Verletzung: `vertrag.invariante`.
- `benötigt` ist eine Vorbedingung, `speichert` eine Nachbedingung.
- `alt ausdruck` in Nachbedingungen bezeichnet den Wert bei Prozedureintritt
  (Stufe 3).
- Vertragsausdrücke dürfen keine Nebenwirkungen haben; der Compiler weist Aufrufe von
  Prozeduren mit Wirkung in Verträgen zurück.
- In der Entwicklungsausführung sind alle Prüfungen aktiv. Ein späterer
  Veröffentlichungsmodus darf Invarianten an Vertrauensgrenzen nicht abschalten.

## 9. Eigentum und Ressourcen

Jeder Wert hat genau einen Eigentümer. `Folge`, `Datenbank`, Dateien und
Netzwerkverbindungen sind Ressourcen.

- Zuweisung einer Ressource verschiebt sie (move); die alte Bindung wird ungültig.
- `leiht x` erzeugt eine zeitlich begrenzte Ausleihe innerhalb des Blocks.
- `teilt x` erzeugt eine unveränderliche, gemeinsam nutzbare Sicht.
- Ressourcen werden deterministisch am Blockende freigegeben, auch bei Fehlern.
- Zyklen sind in Stufe 1 verboten. `Vielleicht` kann Ressourcen besitzen und gibt sie
  beim Überschreiben frei.
- Der statische Prüfer meldet Benutzung nach Bewegung, doppelte Freigabe und Ausleihen
  über die Lebenszeit des Eigentümers hinaus.

## 10. Ausführungssemantik

- Ausdrücke werden von links nach rechts ausgewertet.
- `und`/`oder` sind kurzschließend.
- `für` iteriert über eine Kopie der Folge; Veränderungen der Folge während der
  Iteration beeinflussen die Iteration nicht.
- Prozeduren sind rekursiv; die maximale Aufruftiefe beträgt standardmäßig 1024 und
  ist konfigurierbar. Überschreitung: `laufzeit.rekursionstiefe`.
- Ganzzahlüberlauf ist ein Fehler `laufzeit.überlauf`.
- Division durch null ist ein Fehler `laufzeit.division_durch_null`.
- Ein nicht behandelter Fehler beendet das `werk` mit Exitcode 1 und einer
  deutschen Diagnose auf stderr.

## 11. Fehler

`wirf ausdruck` löst einen Fehler aus. Der Ausdruck muss `Schrift` sein. `versuche`
fängt jeden Fehler, bindet seinen Text und führt den Fangblock aus.

Fehlerarten an Systemgrenzen:

```text
eingabe.ungültig
datenbank.fehler
datenbank.konflikt
netzwerk.fehler
berechtigung.verweigert
zustand.übergang_abgelehnt
vertrag.invariante
laufzeit.überlauf
laufzeit.rekursionstiefe
```

## 12. Tabellen und Datenbank

`tabelle` erzeugt ein nominales Strukturäquivalent und ein SQLite-Schema. Typabbildung:

| Gefüge | SQLite |
| --- | --- |
| `Ganzzahl` | `INTEGER` |
| `Dezimalzahl` | `TEXT` (kanonisch, 4 Nachkommastellen) |
| `Wahrheitswert` | `INTEGER` 0/1 |
| `Schrift` | `TEXT` |
| `Zeitpunkt` | `TEXT` ISO-8601 |
| `Vielleicht[T]` | nullable Spalte |

Primärschlüssel entstehen aus `@schlüssel`, Eindeutigkeit aus `@eindeutig`. Ein
fehlender Wert bei `@optional` wird als `nichts` gelesen. Standardoperationen der
Stufe 1:

```text
speicher_alle[T]
speicher_suchen[T; begriff]
speicher_anlegen[T; wert]
speicher_aktualisieren[T; wert]
speicher_löschen[T; schlüssel]
speicher_version[T; schlüssel]
speicher_aktualisieren_versioniert[T; wert; erwartete_version]
```

Sie erzeugen parametrisierte SQL-Anweisungen; Benutzereingaben werden nie in SQL
interpoliert. Ein Geschäftsentwickler schreibt für diese Operationen kein SQL.
`speicher_aktualisieren_versioniert` prüft die verborgene `_version`-Spalte; ein
veralteter Stand erzeugt `datenbank.konflikt`. Jeder Dienstaufruf läuft in einer
SQLite-Transaktion mit Rollback bei Fehlern.

> **C-Referenz:** Der C-Deuter (`kisten/gefuege-c`) bildet Schlüssel,
> Eindeutigkeit und die verborgene `_version`-Spalte in C nach. Persistiert wird
> optional als JSON-Datei (`--daten`), nicht als SQLite-Datenbank. Die
> SQL-Abbildung gilt für den Rust-Deuter.

## 13. Dienste und Verträge

Ein `dienst` implementiert dieselben Zugänge, die eine `schnittstelle` deklariert.
Jeder Zugang ist eine typisierte Funktion; die Parameter werden vor dem Aufruf gegen
den Vertrag geprüft. Der Dienst antwortet ausschließlich mit Daten, Fehlern und
Ressourcen, nie mit HTML.

## 14. Module

`importiere „pfad/datei.gef“ als name` lädt Deklarationen der importierten Datei.
Pfade werden relativ zur importierenden Datei aufgelöst; Zyklen sind ein Fehler und
dieselbe Datei wird nur einmal geladen. Der Alias wird derzeit akzeptiert, aber die
Deklarationen werden noch flach in das Programm eingebunden (kein echter
Namensraum). Eine Begrenzung auf eine Projektwurzel ist noch nicht implementiert.

## 15. Diagnosen

Jede Diagnose enthält:

```text
datei:zeile:spalte: fehler[code]: deutscher Text
```

Beispiel:

```text
hauptwerk.gef:12:9: fehler[typ.nicht_zahl]: Der Ausdruck hat den Typ Schrift, erwartet wird Ganzzahl.
```

Warnungen verwenden `warnung[code]` und verändern den Exitcode nicht. Alle
Fehlermeldungen der eigenen Schichten sind deutsch.

## 16. Versionierung

- Sprachversion: `0.1`
- Grammatikrevision: `2026-11-28` (siehe [Grammatik](02-语法规则（德文原文）.md))
- Drahtprotokoll: `1`
- Vertragsformat: `1`
- IR-Version (geplant): `1`

Ein Compiler lehnt eine höhere Hauptversion ab und warnt bei einer höheren
Nebenversion.
