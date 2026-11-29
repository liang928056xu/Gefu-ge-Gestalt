# Voruntersuchung: Namen, Ideen und Abgrenzung

Stand: 2026-11-27. Methode: Websuche nach Sprach- und Werkzeugnamen, Sichtung
öffentlicher Dokumentationen, Abgleich der Entwurfsentscheidungen. Diese Untersuchung
behauptet **nicht**, dass weltweit keine ähnliche Idee existiert; sie dokumentiert den
gefundenen Stand und die eigene Entscheidung.

## 1. Namensprüfung

### Gefüge

- Die Suche nach einer Programmiersprache „Gefüge“ lieferte keinen einschlägigen
  Treffer. Der Begriff ist im Deutschen stark belegt (Werkstoffkunde, Soziologie,
  Grammatik), aber als Sprachmarke im engeren Softwareumfeld nicht auffindbar.
- Die Endung `.gef` wurde in der geprüften Suche nicht als etablierte
  Programmiersprachen-Endung gefunden. Eine Marken- und Domainprüfung für eine
  kommerzielle Veröffentlichung bleibt eine rechtliche Aufgabe und ist hier nicht
  ersetzt.
- Konsequenz: Der Name bleibt gemäß Auftrag. Die Schreibweise mit `ü` ist die
  Anzeigeform; alle Werkzeugnamen sind ASCII (`gefuege`).

### Gestalt

- **Konflikt:** Pinterest veröffentlicht eine React-basierte UI-Bibliothek namens
  „Gestalt“ ([pinterest.github.io/gestalt](https://pinterest.github.io/gestalt/)).
- **Konflikt:** Das BCDA/APS-Projekt „Gestalt“ erzeugt aus YAML Layoutdateien
  Steuerungsbildschirme ([bcda-aps.github.io/gestalt](https://bcda-aps.github.io/gestalt/concepts/)).
- **Konflikt:** Ein Rust-Projekt `iberi22/gestalt` bezeichnet sich als
  Multi-Agenten-Orchestrierung.
- Die Endung `.gest` wurde nicht als etablierte Sprach-Endung gefunden; die
  Kombination „Gestalt“ + eigener nativer Compiler ist in den geprüften Quellen nicht
  vorhanden.
- Konsequenz: Der Name bleibt gemäß Auftrag, wird aber **nicht** als konfliktfrei
  bezeichnet. Für eine öffentliche Markteinführung wären Namensänderung oder
  Markenlizenzierung zu prüfen.

## 2. Verwandte Techniken

| Thema | Bekannte Technik | Übernahme / Abgrenzung |
| --- | --- | --- |
| Zustandstypen | Typestate von Strom/Yemini (1986), Rust-Typestate-Muster | Eigene Syntax `zustandswerk`; Zustand ist Teil des nominalen Typs (`Bestellung@Bezahlt`) und wird im AST/IR geführt. Keine Übernahme von Rust-Makros. |
| Zustandsdiagramme | Harel-Statecharts (1987) | Nur flache, explizit deklarierte Zustände in Stufe 1; keine hierarchischen Charts, keine Broadcast-Semantik. Übergänge sind explizit und werden statisch auf Erreichbarkeit geprüft. |
| Verträge | Eiffel Design by Contract | `bedingung`, `voraussetzung`, `nachbedingung`; Invarianten werden an Strukturgrenzen geprüft, nicht als Kommentar behandelt. |
| Eigentum | Rust Borrowing, Pony-Referenzfähigkeiten | Gefüge führt eine deterministische Ressourcenklassifikation (`besitzt`, `leiht`, `teilt`) und gibt Ressourcen am Blockende frei. Kein Copy der Rust-Borrowchecker-Implementierung. |
| Deklarative UI | SwiftUI, Slint, Elm | Gestalt hat eine eigene einzugbasierte Grammatik, ein eigenes IR und einen eigenen Layout-/Zeichenbaum. Keine HTML/CSS/JS-Übersetzung. |
| Reaktivität | feingranulare Signale | Gestalt bindet Ausdrücke an einen typisierten Zustandsspeicher; Änderungen markieren nur abhängige Teilbäume. |
| Native Grafik | tiny-skia, fontdue, minifb | Erlaubte native Infrastruktur. Keine DOM-, WebView- oder Browser-Engine. |
| Datenbank | SQLite | SQLite ist die erste Persistenzschicht; SQL wird ausschließlich intern aus Tabellendeklarationen und typisierten Operationen erzeugt. |
| Protokoll | HTTP/1.1 + JSON | Bewusst etabliert, damit Reverse-Proxys, TLS und Werkzeuge nutzbar bleiben. Kein eigener Transportstandard in Stufe 1. |

Quellen:

- [IBM Research: Typestate (Strom/Yemini, 1986)](https://research.ibm.com/publications?author=92940&page=3)
- [Harel/Pnueli/Schmidt/Sherman: On the Formal Semantics of Statecharts (LICS 1987)](http://lics.siglog.org/archive/1987/HarelPnueliSchmidtS-OntheFormalSemantic.html)
- [Eiffel: Design by Contract](https://archive.eiffel.com/doc/online/eiffel50/intro/language/invitation-07.html)
- [Slint](https://slint.dev/)
- [Pinterest Gestalt](https://pinterest.github.io/gestalt/)
- [BCDA Gestalt](https://bcda-aps.github.io/gestalt/concepts/)

## 3. Eigene Entwurfsentscheidungen

1. **Getrennte Grammatiken, gemeinsamer Vertrag.** Gefüge ist geschwefelt und
   ausdrucksorientiert; Gestalt ist einzugbasiert und deklarativ. Die einzige
   Kopplung ist ein versionierter, typisierter Vertrag.
2. **Zustand als Typ, nicht als Zeichenkette.** `Bestellung@Bezahlt` ist ein anderer
   Typ als `Bestellung@Versendet`. Übergänge verbrauchen den alten Zustandswert und
   liefern den neuen; dadurch sind viele Fehler bereits statisch ausgeschlossen.
3. **Deterministische Ausführung.** Gefüge verbietet in Stufe 1 freie globale
   veränderliche Variablen. Jede Wirkung gehört zu einer Prozedur oder einem Dienst.
4. **Deutsch als Gestaltungssprache, nicht als Datenzwang.** Schlüsselwörter und
   Standardbibliothek sind deutsch; Zeichenketten, Datenbankinhalte und UI-Texte sind
   beliebiges Unicode.
5. **Keine stillen Übersetzungen in verbotene Technologien.** Gestalt erzeugt ein
   eigenes IR und zeichnet über eine native Rasterbibliothek. Gefüge erzeugt für den
   nativen Kern Maschinencode über Cranelift.
6. **Ehrlicher Reifegrad.** Die Spezifikation beschreibt das Ziel; STATUS.md und die
   Testmatrix beschreiben, was der jeweilige Build tatsächlich kann.

## 4. Was ausdrücklich nicht übernommen wurde

- keine Kopie von Yao/YaoPage, Lanxu, Élan oder Trama (Quelltexte wurden nicht
  verwendet),
- keine gemeinsame Schlüsselwortkonfiguration für zwei angeblich getrennte Sprachen,
- keine HTML/CSS/JavaScript-Zwischenstufe,
- keine WebView als Fenstercontainer,
- keine Python-Laufzeit.
