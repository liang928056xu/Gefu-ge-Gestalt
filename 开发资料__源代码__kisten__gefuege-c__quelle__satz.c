/*
 * Satzbau: Parser für Gefüge.
 *
 * Der Parser ist ein rekursiver Abstiegsparser. Fehler werden mit longjmp
 * zum Aufrufer zurückgetragen; ein Fehler beendet den gesamten Analysevorgang.
 */
#define _POSIX_C_SOURCE 200809L

#include "gefuege.h"

#include <setjmp.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>

#define VEKTOR_PUSH(daten, anzahl, kapazitaet, wert)                                  \
    do {                                                                              \
        if ((anzahl) == (kapazitaet)) {                                                \
            (kapazitaet) = (kapazitaet) ? (kapazitaet) * 2 : 8;                        \
            (daten) = xrealloc((daten), (kapazitaet) * sizeof(*(daten)));              \
        }                                                                             \
        (daten)[(anzahl)++] = (wert);                                                  \
    } while (0)

typedef struct {
    TokenListe *tokens;
    size_t pos;
    const char *datei;
    jmp_buf sprung;
    Diagnose *fehler;
} Parser;

static Parser *P;

static Token *aktuell(void) {
    return &P->tokens->daten[P->pos];
}

static Token *voraus(size_t n) {
    size_t i = P->pos + n;
    if (i >= P->tokens->anzahl) i = P->tokens->anzahl - 1;
    return &P->tokens->daten[i];
}

static Token *weiter(void) {
    Token *t = aktuell();
    if (t->art != T_ENDE) P->pos++;
    return t;
}

static bool ist(Tokenart art) {
    return aktuell()->art == art;
}

static bool ist_schluessel(Schluessel s) {
    return aktuell()->art == T_SCHLUESSEL && aktuell()->schluessel == s;
}

static void fehler_werfen(int zeile, int spalte, const char *code,
                          const char *format, ...) {
    va_list ap;
    va_start(ap, format);
    char text[2048];
    vsnprintf(text, sizeof text, format, ap);
    va_end(ap);
    diagnose_setzen(P->fehler, P->datei, zeile, spalte, code, "%s", text);
    longjmp(P->sprung, 1);
}

static Token *erwarte(Tokenart art, const char *was) {
    if (!ist(art)) {
        fehler_werfen(aktuell()->zeile, aktuell()->spalte, "satz.token",
                      "%s erwartet, gefunden wurde %s.", was,
                      token_beschreibung(aktuell()));
    }
    return weiter();
}

static Token *erwarte_schluessel(Schluessel s, const char *was) {
    if (!ist_schluessel(s)) {
        fehler_werfen(aktuell()->zeile, aktuell()->spalte, "satz.schluessel",
                      "%s erwartet, gefunden wurde %s.", was,
                      token_beschreibung(aktuell()));
    }
    return weiter();
}

static char *erwarte_bezeichner(const char *was) {
    if (!ist(T_BEZEICHNER)) {
        fehler_werfen(aktuell()->zeile, aktuell()->spalte, "satz.bezeichner",
                      "%s erwartet, gefunden wurde %s.", was,
                      token_beschreibung(aktuell()));
    }
    return xstrdup(weiter()->text);
}

static void optional_semikolon(void) {
    if (ist(T_SEMIKOLON)) weiter();
}

static Ausdruck *ausdruck_neu(Ausdruckart art, int zeile, int spalte) {
    Ausdruck *a = xmalloc(sizeof *a);
    memset(a, 0, sizeof *a);
    a->art = art;
    a->zeile = zeile;
    a->spalte = spalte;
    return a;
}

static Anweisung *anweisung_neu(Anweisungsart art, int zeile, int spalte) {
    Anweisung *a = xmalloc(sizeof *a);
    memset(a, 0, sizeof *a);
    a->art = art;
    a->zeile = zeile;
    a->spalte = spalte;
    return a;
}

static Block *block_neu(int zeile, int spalte) {
    Block *b = xmalloc(sizeof *b);
    memset(b, 0, sizeof *b);
    b->zeile = zeile;
    b->spalte = spalte;
    return b;
}

static Programm *programm_parse(void);

/* ------------------------------------------------------------------ */
/* Typen                                                              */
/* ------------------------------------------------------------------ */

static bool ist_attribut_bezeichner(const Token *t) {
    return t->art == T_BEZEICHNER &&
           (strcmp(t->text, "anmeldung") == 0 ||
            strcmp(t->text, "rolle") == 0 ||
            strcmp(t->text, "zeitlimit") == 0 ||
            strcmp(t->text, "protokoll") == 0);
}

static Typ *typ_basis_parse(void) {
    Token *t = aktuell();
    if (!ist(T_BEZEICHNER)) {
        fehler_werfen(t->zeile, t->spalte, "satz.typname",
                      "Typname erwartet, gefunden wurde %s.", token_beschreibung(t));
    }
    char *name = erwarte_bezeichner("Typname");
    if (strcmp(name, "Ganzzahl") == 0) return typ_neu(TYP_GANZZAHL);
    if (strcmp(name, "Dezimalzahl") == 0) return typ_neu(TYP_DEZIMALZAHL);
    if (strcmp(name, "Schrift") == 0) return typ_neu(TYP_SCHRIFT);
    if (strcmp(name, "Wahrheitswert") == 0) return typ_neu(TYP_WAHRHEITSWERT);
    if (strcmp(name, "Nichts") == 0) return typ_neu(TYP_NICHTS);
    if (strcmp(name, "Zeitpunkt") == 0) return typ_neu(TYP_ZEITPUNKT);
    if (strcmp(name, "Datenbank") == 0) return typ_neu(TYP_DATENBANK);
    if (strcmp(name, "Folge") == 0) {
        erwarte(T_LECK, "„[“");
        Typ *innen = typ_basis_parse();
        erwarte(T_RECK, "„]“");
        return typ_folge(innen);
    }
    if (strcmp(name, "Paar") == 0) {
        erwarte(T_LECK, "„[“");
        Typ *a = typ_basis_parse();
        erwarte(T_KOMMA, "„,“");
        Typ *b = typ_basis_parse();
        erwarte(T_RECK, "„]“");
        return typ_paar(a, b);
    }
    if (strcmp(name, "Vielleicht") == 0) {
        erwarte(T_LECK, "„[“");
        Typ *innen = typ_basis_parse();
        erwarte(T_RECK, "„]“");
        return typ_vielleicht(innen);
    }
    return typ_benannt(name);
}

/* Typ mit optionalem Zustandssuffix (nur bei benannten Typen). */
static Typ *typ_parse(void) {
    Typ *t = typ_basis_parse();
    if (ist(T_AT) && t->art == TYP_BENANNT && !ist_attribut_bezeichner(voraus(1))) {
        weiter();
        char *zustand = erwarte_bezeichner("Zustandsname");
        return typ_zustand(t->name, zustand);
    }
    return t;
}

/* ------------------------------------------------------------------ */
/* Deklarationen                                                      */
/* ------------------------------------------------------------------ */

static Import import_parse(void) {
    Token *start = weiter();
    if (!ist(T_SCHRIFT)) {
        fehler_werfen(aktuell()->zeile, aktuell()->spalte, "satz.importpfad",
                      "Nach „importiere“ wird ein Zeichenkettenpfad erwartet.");
    }
    char *pfad = xstrdup(weiter()->text);
    char *name = NULL;
    if (ist_schluessel(K_ALS)) {
        weiter();
        name = erwarte_bezeichner("Importname");
    }
    optional_semikolon();
    Import i;
    i.pfad = pfad;
    i.name = name;
    i.zeile = start->zeile;
    i.spalte = start->spalte;
    return i;
}

static Struktur *struktur_parse(void) {
    Token *start = weiter();
    char *name = erwarte_bezeichner("Strukturname");
    erwarte(T_LGESCHWEIFT, "„{“");
    Struktur *s = xmalloc(sizeof *s);
    memset(s, 0, sizeof *s);
    s->name = name;
    s->zeile = start->zeile;
    s->spalte = start->spalte;
    while (!ist(T_RGESCHWEIFT)) {
        if (ist(T_ENDE)) {
            fehler_werfen(start->zeile, start->spalte, "satz.block_offen",
                          "Der Strukturblock wurde nicht geschlossen.");
        }
        if (ist_schluessel(K_BEDINGUNG)) {
            weiter();
            Ausdruck *b = NULL;
            /* Vorwärtsdeklaration der Ausdrucksfunktion */
            extern Ausdruck *satz_ausdruck_parse(void);
            b = satz_ausdruck_parse();
            VEKTOR_PUSH(s->bedingungen.daten, s->bedingungen.anzahl,
                        s->bedingungen.kapazitaet, b);
            optional_semikolon();
            continue;
        }
        Feld f;
        f.zeile = aktuell()->zeile;
        f.spalte = aktuell()->spalte;
        f.name = erwarte_bezeichner("Feldname");
        erwarte(T_DOPPELPUNKT, "„::“");
        f.typ = typ_parse();
        VEKTOR_PUSH(s->felder.daten, s->felder.anzahl, s->felder.kapazitaet, f);
        optional_semikolon();
    }
    weiter();
    return s;
}

static Tabelle *tabelle_parse(void) {
    Token *start = weiter();
    char *name = erwarte_bezeichner("Tabellenname");
    erwarte(T_LGESCHWEIFT, "„{“");
    Tabelle *t = xmalloc(sizeof *t);
    memset(t, 0, sizeof *t);
    t->name = name;
    t->zeile = start->zeile;
    t->spalte = start->spalte;
    while (!ist(T_RGESCHWEIFT)) {
        if (ist(T_ENDE)) {
            fehler_werfen(start->zeile, start->spalte, "satz.block_offen",
                          "Der Tabellenblock wurde nicht geschlossen.");
        }
        Tabellenfeld f;
        f.zeile = aktuell()->zeile;
        f.spalte = aktuell()->spalte;
        f.name = erwarte_bezeichner("Spaltenname");
        erwarte(T_DOPPELPUNKT, "„::“");
        f.typ = typ_basis_parse();
        f.schluessel = false;
        f.eindeutig = false;
        f.optional = false;
        while (ist(T_AT)) {
            weiter();
            if (ist_schluessel(K_SCHLUESSEL)) {
                f.schluessel = true;
            } else if (ist_schluessel(K_EINDEUTIG)) {
                f.eindeutig = true;
            } else if (ist_schluessel(K_OPTIONAL)) {
                f.optional = true;
            } else {
                fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                              "satz.tabellenattribut",
                              "Erwartet wird @schlüssel, @eindeutig oder @optional.");
            }
            weiter();
        }
        VEKTOR_PUSH(t->felder.daten, t->felder.anzahl, t->felder.kapazitaet, f);
        optional_semikolon();
    }
    weiter();
    return t;
}

static Parameter parameter_parse(void) {
    Parameter p;
    p.zeile = aktuell()->zeile;
    p.spalte = aktuell()->spalte;
    p.name = erwarte_bezeichner("Parametername");
    erwarte(T_DOPPELPUNKT, "„::“");
    p.typ = typ_parse();
    return p;
}

static void parameter_liste_parse(ParameterListe *liste) {
    if (ist(T_RECK)) return;
    for (;;) {
        Parameter p = parameter_parse();
        VEKTOR_PUSH(liste->daten, liste->anzahl, liste->kapazitaet, p);
        if (ist(T_SEMIKOLON)) {
            weiter();
            if (ist(T_RECK)) break;
            continue;
        }
        break;
    }
}

static Prozedur *prozedur_parse(void) {
    Token *start = weiter();
    Prozedur *p = xmalloc(sizeof *p);
    memset(p, 0, sizeof *p);
    p->name = erwarte_bezeichner("Prozedurname");
    p->zeile = start->zeile;
    p->spalte = start->spalte;
    erwarte(T_LECK, "„[“");
    parameter_liste_parse(&p->parameter);
    erwarte(T_RECK, "„]“");
    if (ist_schluessel(K_ERGIBT)) {
        weiter();
        p->ergebnis = typ_parse();
    }
    erwarte(T_LGESCHWEIFT, "„{“");
    for (;;) {
        Vertragsart art;
        if (ist_schluessel(K_BENOETIGT)) art = VORBEDINGUNG;
        else if (ist_schluessel(K_SPEICHERT)) art = NACHBEDINGUNG;
        else if (ist_schluessel(K_GILT)) art = INVARIANTE;
        else break;
        Token *regel = weiter();
        extern Ausdruck *satz_ausdruck_parse(void);
        Ausdruck *a = satz_ausdruck_parse();
        Vertragsregel r;
        r.art = art;
        r.ausdruck = a;
        r.zeile = regel->zeile;
        r.spalte = regel->spalte;
        VEKTOR_PUSH(p->vertrag.daten, p->vertrag.anzahl,
                    p->vertrag.kapazitaet, r);
        optional_semikolon();
    }
    /* parse_block_weiter erwartet, dass „{“ bereits gelesen ist. */
    extern Block *satz_block_weiter_parse(void);
    p->rumpf = satz_block_weiter_parse();
    return p;
}

static Werk *werk_parse(void) {
    Token *start = weiter();
    Werk *w = xmalloc(sizeof *w);
    memset(w, 0, sizeof *w);
    w->name = erwarte_bezeichner("Werkname");
    w->zeile = start->zeile;
    w->spalte = start->spalte;
    erwarte(T_LGESCHWEIFT, "„{“");
    erwarte_schluessel(K_BEGINN, "„beginn“");
    extern Block *satz_block_parse(void);
    w->rumpf = satz_block_parse();
    erwarte(T_RGESCHWEIFT, "„}“");
    return w;
}

static Wechsel wechsel_parse(void) {
    Token *start = weiter();
    Wechsel w;
    memset(&w, 0, sizeof w);
    w.zeile = start->zeile;
    w.spalte = start->spalte;
    w.von = erwarte_bezeichner("Ausgangszustand");
    erwarte(T_PFEIL, "„->“");
    w.nach = erwarte_bezeichner("Zielzustand");
    erwarte(T_LGESCHWEIFT, "„{“");
    while (!ist(T_RGESCHWEIFT)) {
        if (ist_schluessel(K_VORAUSSETZUNG)) {
            weiter();
            w.voraussetzung = erwarte_bezeichner("Voraussetzungsprozedur");
            optional_semikolon();
        } else if (ist_schluessel(K_AUSFUEHREN)) {
            weiter();
            w.ausfuehren = erwarte_bezeichner("Aktionsprozedur");
            optional_semikolon();
        } else if (ist_schluessel(K_EINTRITT)) {
            weiter();
            extern Block *satz_block_parse(void);
            w.eintritt = satz_block_parse();
        } else if (ist_schluessel(K_AUSTRITT)) {
            weiter();
            extern Block *satz_block_parse(void);
            w.austritt = satz_block_parse();
        } else {
            fehler_werfen(aktuell()->zeile, aktuell()->spalte, "satz.wechsel",
                          "Im Wechsel wird voraussetzung, ausführen, eintritt "
                          "oder austritt erwartet, gefunden wurde %s.",
                          token_beschreibung(aktuell()));
        }
    }
    weiter();
    return w;
}

static Zustandswerk *zustandswerk_parse(void) {
    Token *start = weiter();
    Zustandswerk *z = xmalloc(sizeof *z);
    memset(z, 0, sizeof *z);
    z->name = erwarte_bezeichner("Name des Zustandswerks");
    z->zeile = start->zeile;
    z->spalte = start->spalte;
    erwarte(T_LGESCHWEIFT, "„{“");
    bool anfang_gesehen = false;
    bool ende_gesehen = false;
    while (!ist(T_RGESCHWEIFT)) {
        if (ist(T_ENDE)) {
            fehler_werfen(start->zeile, start->spalte, "satz.block_offen",
                          "Das Zustandswerk wurde nicht geschlossen.");
        }
        if (ist_schluessel(K_ZUSTAND)) {
            weiter();
            char *name = erwarte_bezeichner("Zustandsname");
            for (size_t i = 0; i < z->zustaende_anzahl; i++) {
                if (strcmp(z->zustaende[i], name) == 0) {
                    fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                                  "zustand.doppelt",
                                  "Der Zustand „%s“ ist bereits deklariert.", name);
                }
            }
            VEKTOR_PUSH(z->zustaende, z->zustaende_anzahl,
                        z->zustaende_kapazitaet, name);
            Zustandsdaten daten;
            memset(&daten, 0, sizeof daten);
            daten.zustand = name;
            if (ist(T_LGESCHWEIFT)) {
                weiter();
                while (!ist(T_RGESCHWEIFT)) {
                    Feld f;
                    f.zeile = aktuell()->zeile;
                    f.spalte = aktuell()->spalte;
                    f.name = erwarte_bezeichner("Zustandsfeld");
                    erwarte(T_DOPPELPUNKT, "„::“");
                    f.typ = typ_basis_parse();
                    for (size_t i = 0; i < daten.felder.anzahl; i++) {
                        if (strcmp(daten.felder.daten[i].name, f.name) == 0) {
                            fehler_werfen(f.zeile, f.spalte, "zustand.feld_doppelt",
                                          "Das Zustandsfeld „%s“ ist doppelt "
                                          "deklariert.", f.name);
                        }
                    }
                    VEKTOR_PUSH(daten.felder.daten, daten.felder.anzahl,
                                daten.felder.kapazitaet, f);
                    optional_semikolon();
                }
                weiter();
            }
            VEKTOR_PUSH(z->daten, z->daten_anzahl, z->daten_kapazitaet, daten);
        } else if (ist_schluessel(K_ANFANG)) {
            weiter();
            z->anfang = erwarte_bezeichner("Anfangszustand");
            anfang_gesehen = true;
        } else if (ist_schluessel(K_ENDE)) {
            weiter();
            z->ende = erwarte_bezeichner("Endzustand");
            ende_gesehen = true;
        } else if (ist_schluessel(K_WECHSEL)) {
            Wechsel w = wechsel_parse();
            VEKTOR_PUSH(z->wechsel.daten, z->wechsel.anzahl,
                        z->wechsel.kapazitaet, w);
        } else {
            fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                          "satz.zustandswerk",
                          "Im Zustandswerk wird zustand, anfang, ende oder "
                          "wechsel erwartet, gefunden wurde %s.",
                          token_beschreibung(aktuell()));
        }
    }
    weiter();
    if (!anfang_gesehen) {
        fehler_werfen(start->zeile, start->spalte, "zustand.anfang_fehlt",
                      "Das Zustandswerk deklariert keinen Anfangszustand.");
    }
    if (!ende_gesehen) {
        fehler_werfen(start->zeile, start->spalte, "zustand.ende_fehlt",
                      "Das Zustandswerk deklariert keinen Endzustand.");
    }
    return z;
}

static Zugang zugang_parse(bool mit_rumpf) {
    Token *start = erwarte_schluessel(K_ZUGANG, "„zugang“");
    Zugang z;
    memset(&z, 0, sizeof z);
    z.zeile = start->zeile;
    z.spalte = start->spalte;
    z.zeitlimit_ms = 30000;
    z.name = erwarte_bezeichner("Zugangsname");
    erwarte(T_LECK, "„[“");
    parameter_liste_parse(&z.parameter);
    erwarte(T_RECK, "„]“");
    erwarte_schluessel(K_ERGIBT, "„ergibt“");
    z.ergebnis = typ_parse();
    while (ist(T_AT)) {
        weiter();
        if (!ist(T_BEZEICHNER)) {
            fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                          "satz.zugangsattribut",
                          "Zugangsattribut erwartet, gefunden wurde %s.",
                          token_beschreibung(aktuell()));
        }
        char *attr = xstrdup(weiter()->text);
        if (strcmp(attr, "anmeldung") == 0) {
            z.anmeldung = true;
        } else if (strcmp(attr, "rolle") == 0) {
            erwarte(T_DOPPELPUNKT_EINFACH, "„:“");
            char *rolle = erwarte_bezeichner("Rollenname");
            VEKTOR_PUSH(z.rollen, z.rollen_anzahl, z.rollen_kapazitaet, rolle);
        } else if (strcmp(attr, "zeitlimit") == 0) {
            erwarte(T_DOPPELPUNKT_EINFACH, "„:“");
            if (!ist(T_GANZZAHL)) {
                fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                              "satz.zeitlimit",
                              "Nach @zeitlimit: wird eine positive Ganzzahl "
                              "erwartet.");
            }
            z.zeitlimit_ms = strtol(weiter()->text, NULL, 10);
            if (z.zeitlimit_ms <= 0) {
                fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                              "satz.zeitlimit",
                              "Nach @zeitlimit: wird eine positive Ganzzahl "
                              "erwartet.");
            }
        } else if (strcmp(attr, "protokoll") == 0) {
            erwarte(T_DOPPELPUNKT_EINFACH, "„:“");
            if (!ist(T_GANZZAHL) || strcmp(aktuell()->text, "1") != 0) {
                fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                              "satz.protokoll",
                              "Dieser Compiler unterstützt nur Protokollversion 1.");
            }
            weiter();
        } else {
            fehler_werfen(start->zeile, start->spalte, "satz.zugangsattribut",
                          "Unbekanntes Zugangsattribut „@%s“.", attr);
        }
    }
    if (mit_rumpf) {
        extern Block *satz_block_parse(void);
        z.rumpf = satz_block_parse();
    } else {
        optional_semikolon();
    }
    return z;
}

static Schnittstelle *schnittstelle_parse(void) {
    Token *start = weiter();
    Schnittstelle *s = xmalloc(sizeof *s);
    memset(s, 0, sizeof *s);
    s->name = erwarte_bezeichner("Schnittstellenname");
    s->zeile = start->zeile;
    s->spalte = start->spalte;
    erwarte(T_LGESCHWEIFT, "„{“");
    while (!ist(T_RGESCHWEIFT)) {
        Zugang z = zugang_parse(false);
        VEKTOR_PUSH(s->zugaenge.daten, s->zugaenge.anzahl,
                    s->zugaenge.kapazitaet, z);
    }
    weiter();
    return s;
}

static Dienst *dienst_parse(void) {
    Token *start = weiter();
    Dienst *d = xmalloc(sizeof *d);
    memset(d, 0, sizeof *d);
    d->name = erwarte_bezeichner("Dienstname");
    d->zeile = start->zeile;
    d->spalte = start->spalte;
    erwarte(T_LGESCHWEIFT, "„{“");
    while (!ist(T_RGESCHWEIFT)) {
        Zugang z = zugang_parse(true);
        VEKTOR_PUSH(d->zugaenge.daten, d->zugaenge.anzahl,
                    d->zugaenge.kapazitaet, z);
    }
    weiter();
    return d;
}

/* ------------------------------------------------------------------ */
/* Anweisungen                                                        */
/* ------------------------------------------------------------------ */

Block *satz_block_weiter_parse(void) {
    Token *start = aktuell();
    Block *b = block_neu(start->zeile, start->spalte);
    while (!ist(T_RGESCHWEIFT)) {
        if (ist(T_ENDE)) {
            fehler_werfen(start->zeile, start->spalte, "satz.block_offen",
                          "Der Block wurde nicht mit „}“ geschlossen.");
        }
        extern Anweisung *satz_anweisung_parse(void);
        Anweisung *a = satz_anweisung_parse();
        VEKTOR_PUSH(b->anweisungen.daten, b->anweisungen.anzahl,
                    b->anweisungen.kapazitaet, a);
    }
    weiter();
    return b;
}

Block *satz_block_parse(void) {
    erwarte(T_LGESCHWEIFT, "„{“");
    return satz_block_weiter_parse();
}

static Anweisung *wenn_parse(void) {
    Token *start = weiter();
    Anweisung *a = anweisung_neu(S_WENN, start->zeile, start->spalte);
    extern Ausdruck *satz_ausdruck_parse(void);
    extern Block *satz_block_parse(void);
    Ausdruck *bedingung = satz_ausdruck_parse();
    Block *rumpf = satz_block_parse();
    Wennzweig zweig = {bedingung, rumpf};
    VEKTOR_PUSH(a->u.wenn.zweige, a->u.wenn.zweige_anzahl,
                a->u.wenn.zweige_kapazitaet, zweig);
    while (ist_schluessel(K_SONST)) {
        weiter();
        if (ist_schluessel(K_WENN)) {
            weiter();
            Ausdruck *b = satz_ausdruck_parse();
            Block *r = satz_block_parse();
            Wennzweig z = {b, r};
            VEKTOR_PUSH(a->u.wenn.zweige, a->u.wenn.zweige_anzahl,
                        a->u.wenn.zweige_kapazitaet, z);
        } else {
            a->u.wenn.sonst = satz_block_parse();
            break;
        }
    }
    return a;
}

Anweisung *satz_anweisung_parse(void) {
    Token *start = aktuell();
    if (ist_schluessel(K_WERT) || ist_schluessel(K_FEST)) {
        bool fest = ist_schluessel(K_FEST);
        weiter();
        Anweisung *a = anweisung_neu(S_DEKLARATION, start->zeile, start->spalte);
        a->u.deklaration.fest = fest;
        a->u.deklaration.name = erwarte_bezeichner("Variablenname");
        if (ist(T_DOPPELPUNKT)) {
            weiter();
            a->u.deklaration.typ = typ_parse();
        }
        erwarte(T_ZUWEISUNG, "„:=“");
        extern Ausdruck *satz_ausdruck_parse(void);
        a->u.deklaration.wert = satz_ausdruck_parse();
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_SETZE)) {
        weiter();
        Anweisung *a = anweisung_neu(S_ZUWEISUNG, start->zeile, start->spalte);
        a->u.zuweisung.name = erwarte_bezeichner("Zielvariable");
        erwarte(T_ZUWEISUNG, "„:=“");
        extern Ausdruck *satz_ausdruck_parse(void);
        a->u.zuweisung.wert = satz_ausdruck_parse();
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_AUSGEBEN)) {
        weiter();
        Anweisung *a = anweisung_neu(S_AUSGABE, start->zeile, start->spalte);
        extern Ausdruck *satz_ausdruck_parse(void);
        a->u.ausgabe = satz_ausdruck_parse();
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_ERGEBNIS)) {
        weiter();
        Anweisung *a = anweisung_neu(S_ERGEBNIS, start->zeile, start->spalte);
        if (!ist(T_RGESCHWEIFT) && !ist(T_SEMIKOLON)) {
            extern Ausdruck *satz_ausdruck_parse(void);
            a->u.ergebnis = satz_ausdruck_parse();
        }
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_WENN)) {
        Anweisung *a = wenn_parse();
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_SOLANGE)) {
        weiter();
        Anweisung *a = anweisung_neu(S_SOLANGE, start->zeile, start->spalte);
        extern Ausdruck *satz_ausdruck_parse(void);
        extern Block *satz_block_parse(void);
        a->u.solange.bedingung = satz_ausdruck_parse();
        a->u.solange.rumpf = satz_block_parse();
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_FUER)) {
        weiter();
        Anweisung *a = anweisung_neu(S_FUER, start->zeile, start->spalte);
        a->u.fuer.name = erwarte_bezeichner("Laufvariable");
        erwarte_schluessel(K_IN, "„in“");
        extern Ausdruck *satz_ausdruck_parse(void);
        extern Block *satz_block_parse(void);
        a->u.fuer.quelle = satz_ausdruck_parse();
        a->u.fuer.rumpf = satz_block_parse();
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_VERSUCHE)) {
        weiter();
        Anweisung *a = anweisung_neu(S_VERSUCHE, start->zeile, start->spalte);
        extern Block *satz_block_parse(void);
        a->u.versuche.rumpf = satz_block_parse();
        erwarte_schluessel(K_FANGE, "„fange“");
        a->u.versuche.fehlername = erwarte_bezeichner("Fehlername");
        a->u.versuche.fang = satz_block_parse();
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_WIRF)) {
        weiter();
        Anweisung *a = anweisung_neu(S_WIRF, start->zeile, start->spalte);
        extern Ausdruck *satz_ausdruck_parse(void);
        a->u.wirf = satz_ausdruck_parse();
        optional_semikolon();
        return a;
    }
    if (ist_schluessel(K_UEBERFUEHREN)) {
        weiter();
        Anweisung *a = anweisung_neu(S_UEBERFUEHREN, start->zeile, start->spalte);
        a->u.uebergang.name = erwarte_bezeichner("Zustandsvariable");
        erwarte_schluessel(K_NACH, "„nach“");
        a->u.uebergang.nach = erwarte_bezeichner("Zielzustand");
        optional_semikolon();
        return a;
    }
    extern Ausdruck *satz_ausdruck_parse(void);
    Ausdruck *e = satz_ausdruck_parse();
    optional_semikolon();
    Anweisung *a = anweisung_neu(S_AUSDRUCK, start->zeile, start->spalte);
    a->u.ausdruck = e;
    return a;
}

/* ------------------------------------------------------------------ */
/* Ausdrücke                                                          */
/* ------------------------------------------------------------------ */

static Ausdruck *rechnung_neu(Rechenart art, Ausdruck *l, Ausdruck *r,
                              int zeile, int spalte) {
    Ausdruck *a = ausdruck_neu(A_RECHNUNG, zeile, spalte);
    a->u.rechnung.art = art;
    a->u.rechnung.links = l;
    a->u.rechnung.rechts = r;
    return a;
}

static Ausdruck *oder_parse(void);
static Ausdruck *und_parse(void);
static Ausdruck *nicht_parse(void);
static Ausdruck *vergleich_parse(void);
static Ausdruck *summe_parse(void);
static Ausdruck *produkt_parse(void);
static Ausdruck *einheit_parse(void);
static Ausdruck *postfix_parse(void);
static Ausdruck *primitiv_parse(void);

static Ausdruck *oder_parse(void) {
    Ausdruck *links = und_parse();
    while (ist_schluessel(K_ODER)) {
        Token *op = weiter();
        Ausdruck *rechts = und_parse();
        links = rechnung_neu(R_ODER, links, rechts, op->zeile, op->spalte);
    }
    return links;
}

static Ausdruck *und_parse(void) {
    Ausdruck *links = nicht_parse();
    while (ist_schluessel(K_UND)) {
        Token *op = weiter();
        Ausdruck *rechts = nicht_parse();
        links = rechnung_neu(R_UND, links, rechts, op->zeile, op->spalte);
    }
    return links;
}

static Ausdruck *nicht_parse(void) {
    if (ist_schluessel(K_NICHT)) {
        Token *op = weiter();
        Ausdruck *a = ausdruck_neu(A_NICHT, op->zeile, op->spalte);
        a->u.nicht.innen = vergleich_parse();
        return a;
    }
    return vergleich_parse();
}

static Ausdruck *vergleich_parse(void) {
    Ausdruck *links = summe_parse();
    for (;;) {
        Rechenart art;
        if (ist(T_GLEICH)) art = R_GLEICH;
        else if (ist(T_UNGLEICH)) art = R_UNGLEICH;
        else if (ist(T_KLEINER)) art = R_KLEINER;
        else if (ist(T_KLEINER_GLEICH)) art = R_KLEINER_GLEICH;
        else if (ist(T_GROESSER)) art = R_GROESSER;
        else if (ist(T_GROESSER_GLEICH)) art = R_GROESSER_GLEICH;
        else break;
        Token *op = weiter();
        Ausdruck *rechts = summe_parse();
        links = rechnung_neu(art, links, rechts, op->zeile, op->spalte);
    }
    return links;
}

static Ausdruck *summe_parse(void) {
    Ausdruck *links = produkt_parse();
    for (;;) {
        Rechenart art;
        if (ist(T_PLUS)) art = R_PLUS;
        else if (ist(T_MINUS)) art = R_MINUS;
        else break;
        Token *op = weiter();
        Ausdruck *rechts = produkt_parse();
        links = rechnung_neu(art, links, rechts, op->zeile, op->spalte);
    }
    return links;
}

static Ausdruck *produkt_parse(void) {
    Ausdruck *links = einheit_parse();
    for (;;) {
        Rechenart art;
        if (ist(T_STERN)) art = R_MAL;
        else if (ist(T_SCHRAEGSTRICH)) art = R_GETEILT;
        else if (ist(T_PROZENT)) art = R_REST;
        else break;
        Token *op = weiter();
        Ausdruck *rechts = einheit_parse();
        links = rechnung_neu(art, links, rechts, op->zeile, op->spalte);
    }
    return links;
}

static Ausdruck *einheit_parse(void) {
    if (ist(T_MINUS)) {
        Token *op = weiter();
        Ausdruck *a = ausdruck_neu(A_NEGATION, op->zeile, op->spalte);
        a->u.negation.innen = einheit_parse();
        return a;
    }
    return postfix_parse();
}

static Ausdruck *postfix_parse(void) {
    Ausdruck *a = primitiv_parse();
    for (;;) {
        if (ist(T_PUNKT)) {
            Token *op = weiter();
            char *name = erwarte_bezeichner("Feldname");
            Ausdruck *neu = ausdruck_neu(A_FELD, op->zeile, op->spalte);
            neu->u.feld.basis = a;
            neu->u.feld.name = name;
            a = neu;
        } else if (ist(T_LECK)) {
            Token *op = weiter();
            Ausdruck *index = satz_ausdruck_parse();
            erwarte(T_RECK, "„]“");
            Ausdruck *neu = ausdruck_neu(A_INDEX, op->zeile, op->spalte);
            neu->u.index.basis = a;
            neu->u.index.index = index;
            a = neu;
        } else {
            break;
        }
    }
    return a;
}

static void ausdruck_liste_parse(AusdruckListe *liste, Tokenart ende) {
    if (ist(ende)) return;
    for (;;) {
        Ausdruck *a = satz_ausdruck_parse();
        VEKTOR_PUSH(liste->daten, liste->anzahl, liste->kapazitaet, a);
        if (ist(T_SEMIKOLON)) {
            weiter();
            if (ist(ende)) break;
            continue;
        }
        break;
    }
}

static void feldbau_liste_parse(FeldbauListe *liste) {
    if (ist(T_RGESCHWEIFT)) return;
    for (;;) {
        Feldbau f;
        f.name = erwarte_bezeichner("Feldname");
        erwarte(T_DOPPELPUNKT_EINFACH, "„:“");
        f.wert = satz_ausdruck_parse();
        VEKTOR_PUSH(liste->daten, liste->anzahl, liste->kapazitaet, f);
        if (ist(T_KOMMA) || ist(T_SEMIKOLON)) {
            weiter();
            if (ist(T_RGESCHWEIFT)) break;
            continue;
        }
        break;
    }
}

static bool beginnt_gross(const char *text) {
    if (!text || !*text) return false;
    unsigned char c = (unsigned char)text[0];
    if (c >= 'A' && c <= 'Z') return true;
    if (c >= 0xC0) return true; /* grobe, aber brauchbare Unicode-Heuristik */
    return false;
}

static Ausdruck *primitiv_parse(void) {
    Token *t = aktuell();
    if (ist(T_GANZZAHL)) {
        weiter();
        Ausdruck *a = ausdruck_neu(A_GANZZAHL, t->zeile, t->spalte);
        a->u.ganzzahl = strtoll(t->text, NULL, 10);
        return a;
    }
    if (ist(T_DEZIMALZAHL)) {
        weiter();
        Ausdruck *a = ausdruck_neu(A_DEZIMALZAHL, t->zeile, t->spalte);
        a->u.dezimal = xstrdup(t->text);
        return a;
    }
    if (ist(T_SCHRIFT)) {
        weiter();
        Ausdruck *a = ausdruck_neu(A_SCHRIFT, t->zeile, t->spalte);
        a->u.schrift = xstrdup(t->text);
        return a;
    }
    if (ist_schluessel(K_WAHR)) {
        weiter();
        Ausdruck *a = ausdruck_neu(A_WAHRHEIT, t->zeile, t->spalte);
        a->u.wahrheit = true;
        return a;
    }
    if (ist_schluessel(K_FALSCH)) {
        weiter();
        Ausdruck *a = ausdruck_neu(A_WAHRHEIT, t->zeile, t->spalte);
        a->u.wahrheit = false;
        return a;
    }
    if (ist(T_LECK)) {
        Token *op = weiter();
        Ausdruck *a = ausdruck_neu(A_FOLGE, op->zeile, op->spalte);
        ausdruck_liste_parse(&a->u.folge, T_RECK);
        erwarte(T_RECK, "„]“");
        return a;
    }
    if (ist(T_LKLAMMER)) {
        weiter();
        Ausdruck *a = satz_ausdruck_parse();
        erwarte(T_RKLAMMER, "„)“");
        return a;
    }
    if (ist(T_BEZEICHNER)) {
        char *name = xstrdup(weiter()->text);
        if (ist(T_AT)) {
            weiter();
            char *zustand = erwarte_bezeichner("Zustandsname");
            Ausdruck *a = ausdruck_neu(A_ZUSTANDSBAU, t->zeile, t->spalte);
            a->u.zustandsbau.werk = name;
            a->u.zustandsbau.zustand = zustand;
            if (ist(T_LGESCHWEIFT)) {
                weiter();
                feldbau_liste_parse(&a->u.zustandsbau.felder);
                erwarte(T_RGESCHWEIFT, "„}“");
            }
            return a;
        }
        if (strcmp(name, "nichts") == 0) {
            return ausdruck_neu(A_NICHTS, t->zeile, t->spalte);
        }
        if (ist(T_LECK)) {
            weiter();
            Ausdruck *a = ausdruck_neu(A_AUFRUF, t->zeile, t->spalte);
            a->u.aufruf.name = name;
            ausdruck_liste_parse(&a->u.aufruf.argumente, T_RECK);
            erwarte(T_RECK, "„]“");
            return a;
        }
        if (ist(T_LGESCHWEIFT) && beginnt_gross(name)) {
            weiter();
            Ausdruck *a = ausdruck_neu(A_STRUKTUR, t->zeile, t->spalte);
            a->u.struktur.name = name;
            feldbau_liste_parse(&a->u.struktur.felder);
            erwarte(T_RGESCHWEIFT, "„}“");
            return a;
        }
        Ausdruck *a = ausdruck_neu(A_NAME, t->zeile, t->spalte);
        a->u.name = name;
        return a;
    }
    fehler_werfen(t->zeile, t->spalte, "satz.ausdruck_erwartet",
                  "Ausdruck erwartet, gefunden wurde %s.", token_beschreibung(t));
    return NULL;
}

Ausdruck *satz_ausdruck_parse(void) {
    return oder_parse();
}

/* ------------------------------------------------------------------ */
/* Programm                                                           */
/* ------------------------------------------------------------------ */

static Programm *programm_parse(void) {
    Programm *p = programm_neu(P->datei);
    while (!ist(T_ENDE)) {
        if (ist_schluessel(K_IMPORTIERE)) {
            Import i = import_parse();
            VEKTOR_PUSH(p->importe.daten, p->importe.anzahl,
                        p->importe.kapazitaet, i);
        } else if (ist_schluessel(K_GEFUEGE)) {
            Struktur *s = struktur_parse();
            VEKTOR_PUSH(p->strukturen, p->strukturen_anzahl,
                        p->strukturen_kapazitaet, s);
        } else if (ist_schluessel(K_TABELLE)) {
            Tabelle *t = tabelle_parse();
            VEKTOR_PUSH(p->tabellen, p->tabellen_anzahl,
                        p->tabellen_kapazitaet, t);
        } else if (ist_schluessel(K_VERFAHREN)) {
            Prozedur *pr = prozedur_parse();
            VEKTOR_PUSH(p->prozeduren, p->prozeduren_anzahl,
                        p->prozeduren_kapazitaet, pr);
        } else if (ist_schluessel(K_WERK)) {
            Werk *w = werk_parse();
            VEKTOR_PUSH(p->werke, p->werke_anzahl, p->werke_kapazitaet, w);
        } else if (ist_schluessel(K_ZUSTANDSWERK)) {
            Zustandswerk *z = zustandswerk_parse();
            VEKTOR_PUSH(p->zustandswerke, p->zustandswerke_anzahl,
                        p->zustandswerke_kapazitaet, z);
        } else if (ist_schluessel(K_SCHNITTSTELLE)) {
            Schnittstelle *s = schnittstelle_parse();
            VEKTOR_PUSH(p->schnittstellen, p->schnittstellen_anzahl,
                        p->schnittstellen_kapazitaet, s);
        } else if (ist_schluessel(K_DIENST)) {
            Dienst *d = dienst_parse();
            VEKTOR_PUSH(p->dienste, p->dienste_anzahl,
                        p->dienste_kapazitaet, d);
        } else {
            fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                          "satz.deklaration_erwartet",
                          "Auf oberster Ebene wird eine Deklaration erwartet, "
                          "gefunden wurde %s.", token_beschreibung(aktuell()));
        }
    }
    return p;
}

static bool analysiere_mit_modus(const char *quelle, const char *datei,
                                 Programm **programm, Ausdruck **ausdruck,
                                 bool nur_ausdruck) {
    TokenListe tokens;
    Diagnose *fehler = xmalloc(sizeof *fehler);
    memset(fehler, 0, sizeof *fehler);
    if (!wort_analysiere(quelle, datei, &tokens, fehler)) {
        /* Der Aufrufer erhält die Diagnose; hier ist ein statischer Puffer
         * nicht ausreichend, deshalb wird die Diagnose direkt ausgegeben. */
        static Diagnose letzte;
        letzte = *fehler;
        if (programm) *programm = NULL;
        if (ausdruck) *ausdruck = NULL;
        /* Fehler nach außen tragen: Der Aufrufer prüft den Rückgabewert.
         * Die konkrete Diagnose wird über den globalen Zeiger bereitgestellt. */
        extern Diagnose satz_letzte_diagnose;
        satz_letzte_diagnose = letzte;
        return false;
    }
    Parser parser;
    parser.tokens = &tokens;
    parser.pos = 0;
    parser.datei = datei;
    parser.fehler = fehler;
    P = &parser;
    if (setjmp(parser.sprung) != 0) {
        extern Diagnose satz_letzte_diagnose;
        satz_letzte_diagnose = *fehler;
        if (programm) *programm = NULL;
        if (ausdruck) *ausdruck = NULL;
        return false;
    }
    if (nur_ausdruck) {
        Ausdruck *a = satz_ausdruck_parse();
        if (!ist(T_ENDE)) {
            fehler_werfen(aktuell()->zeile, aktuell()->spalte,
                          "satz.ende_erwartet",
                          "Nach dem Ausdruck wurde %s gefunden.",
                          token_beschreibung(aktuell()));
        }
        *ausdruck = a;
        return true;
    }
    Programm *p = programm_parse();
    if (!ist(T_ENDE)) {
        fehler_werfen(aktuell()->zeile, aktuell()->spalte, "satz.ende_erwartet",
                      "Nach dem Programm wurde %s gefunden.",
                      token_beschreibung(aktuell()));
    }
    *programm = p;
    return true;
}

Diagnose satz_letzte_diagnose;

bool satz_analysiere(const char *quelle, const char *datei, Programm **programm,
                     Diagnose *fehler) {
    bool ok = analysiere_mit_modus(quelle, datei, programm, NULL, false);
    if (!ok && fehler) *fehler = satz_letzte_diagnose;
    return ok;
}

bool satz_analysiere_ausdruck(const char *quelle, const char *datei,
                              Ausdruck **ausdruck, Diagnose *fehler) {
    bool ok = analysiere_mit_modus(quelle, datei, NULL, ausdruck, true);
    if (!ok && fehler) *fehler = satz_letzte_diagnose;
    return ok;
}

/* ------------------------------------------------------------------ */
/* Programmhilfen                                                     */
/* ------------------------------------------------------------------ */

Programm *programm_neu(const char *datei) {
    Programm *p = xmalloc(sizeof *p);
    memset(p, 0, sizeof *p);
    p->datei = xstrdup(datei ? datei : "<eingabe>");
    return p;
}

#define LISTE_ANHAENGEN(ziel_daten, ziel_anzahl, ziel_kapazitaet, quelle_daten, quelle_anzahl) \
    do {                                                                                       \
        for (size_t i_ = 0; i_ < (quelle_anzahl); i_++) {                                      \
            VEKTOR_PUSH((ziel_daten), (ziel_anzahl), (ziel_kapazitaet), (quelle_daten)[i_]);   \
        }                                                                                      \
    } while (0)

void programm_verschmelzen(Programm *ziel, const Programm *teil) {
    LISTE_ANHAENGEN(ziel->strukturen, ziel->strukturen_anzahl,
                    ziel->strukturen_kapazitaet,
                    teil->strukturen, teil->strukturen_anzahl);
    LISTE_ANHAENGEN(ziel->tabellen, ziel->tabellen_anzahl,
                    ziel->tabellen_kapazitaet,
                    teil->tabellen, teil->tabellen_anzahl);
    LISTE_ANHAENGEN(ziel->prozeduren, ziel->prozeduren_anzahl,
                    ziel->prozeduren_kapazitaet,
                    teil->prozeduren, teil->prozeduren_anzahl);
    LISTE_ANHAENGEN(ziel->werke, ziel->werke_anzahl,
                    ziel->werke_kapazitaet,
                    teil->werke, teil->werke_anzahl);
    LISTE_ANHAENGEN(ziel->zustandswerke, ziel->zustandswerke_anzahl,
                    ziel->zustandswerke_kapazitaet,
                    teil->zustandswerke, teil->zustandswerke_anzahl);
    LISTE_ANHAENGEN(ziel->schnittstellen, ziel->schnittstellen_anzahl,
                    ziel->schnittstellen_kapazitaet,
                    teil->schnittstellen, teil->schnittstellen_anzahl);
    LISTE_ANHAENGEN(ziel->dienste, ziel->dienste_anzahl,
                    ziel->dienste_kapazitaet,
                    teil->dienste, teil->dienste_anzahl);
}

/* Die Suche läuft rückwärts, damit die interaktive Sitzung Deklarationen
 * bequem neu fassen kann. */
Struktur *programm_struktur(const Programm *p, const char *name) {
    for (size_t i = p->strukturen_anzahl; i > 0; i--) {
        if (strcmp(p->strukturen[i - 1]->name, name) == 0) return p->strukturen[i - 1];
    }
    return NULL;
}

Tabelle *programm_tabelle(const Programm *p, const char *name) {
    for (size_t i = p->tabellen_anzahl; i > 0; i--) {
        if (strcmp(p->tabellen[i - 1]->name, name) == 0) return p->tabellen[i - 1];
    }
    return NULL;
}

Prozedur *programm_prozedur(const Programm *p, const char *name) {
    for (size_t i = p->prozeduren_anzahl; i > 0; i--) {
        if (strcmp(p->prozeduren[i - 1]->name, name) == 0) return p->prozeduren[i - 1];
    }
    return NULL;
}

Werk *programm_werk(const Programm *p, const char *name) {
    for (size_t i = p->werke_anzahl; i > 0; i--) {
        if (strcmp(p->werke[i - 1]->name, name) == 0) return p->werke[i - 1];
    }
    return NULL;
}

Zustandswerk *programm_zustandswerk(const Programm *p, const char *name) {
    for (size_t i = p->zustandswerke_anzahl; i > 0; i--) {
        if (strcmp(p->zustandswerke[i - 1]->name, name) == 0) {
            return p->zustandswerke[i - 1];
        }
    }
    return NULL;
}

Dienst *programm_dienst(const Programm *p, const char *name) {
    for (size_t i = p->dienste_anzahl; i > 0; i--) {
        if (strcmp(p->dienste[i - 1]->name, name) == 0) return p->dienste[i - 1];
    }
    return NULL;
}

Schnittstelle *programm_schnittstelle(const Programm *p, const char *name) {
    for (size_t i = p->schnittstellen_anzahl; i > 0; i--) {
        if (strcmp(p->schnittstellen[i - 1]->name, name) == 0) {
            return p->schnittstellen[i - 1];
        }
    }
    return NULL;
}
