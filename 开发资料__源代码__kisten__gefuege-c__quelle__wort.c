/*
 * Wörter: UTF-8-Lexer für Gefüge.
 */
#define _POSIX_C_SOURCE 200809L

#include "gefuege.h"

#include <ctype.h>
#include <errno.h>
#include <locale.h>
#include <wctype.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    const char *quelle;
    const char *datei;
    size_t pos;
    int zeile;
    int spalte;
} Lexer;

static const struct {
    const char *wort;
    Schluessel schluessel;
} SCHLUESSEL[] = {
    {"werk", K_WERK}, {"beginn", K_BEGINN}, {"wert", K_WERT},
    {"fest", K_FEST}, {"ausgeben", K_AUSGEBEN}, {"verfahren", K_VERFAHREN},
    {"ergibt", K_ERGIBT}, {"ergebnis", K_ERGEBNIS}, {"gefüge", K_GEFUEGE},
    {"bedingung", K_BEDINGUNG}, {"zustandswerk", K_ZUSTANDSWERK},
    {"zustand", K_ZUSTAND}, {"anfang", K_ANFANG}, {"ende", K_ENDE},
    {"wechsel", K_WECHSEL}, {"voraussetzung", K_VORAUSSETZUNG},
    {"ausführen", K_AUSFUEHREN}, {"überführen", K_UEBERFUEHREN},
    {"nach", K_NACH}, {"wenn", K_WENN}, {"sonst", K_SONST},
    {"solange", K_SOLANGE}, {"für", K_FUER}, {"in", K_IN},
    {"nicht", K_NICHT}, {"wahr", K_WAHR}, {"falsch", K_FALSCH},
    {"und", K_UND}, {"oder", K_ODER}, {"setze", K_SETZE},
    {"versuche", K_VERSUCHE}, {"fange", K_FANGE}, {"wirf", K_WIRF},
    {"dienst", K_DIENST}, {"zugang", K_ZUGANG},
    {"schnittstelle", K_SCHNITTSTELLE}, {"tabelle", K_TABELLE},
    {"schlüssel", K_SCHLUESSEL}, {"eindeutig", K_EINDEUTIG},
    {"optional", K_OPTIONAL}, {"importiere", K_IMPORTIERE},
    {"als", K_ALS}, {"benötigt", K_BENOETIGT}, {"speichert", K_SPEICHERT},
    {"gilt", K_GILT}, {"besitzt", K_BESITZT}, {"leiht", K_LEIHT},
    {"teilt", K_TEILT}, {"von", K_VON}, {"ist", K_IST},
    {"leer", K_LEER}, {"prüfe", K_PRUEFE}, {"bei", K_BEI},
    {"eintritt", K_EINTRITT}, {"austritt", K_AUSTRITT}
};

const char *schluessel_text(Schluessel s) {
    for (size_t i = 0; i < sizeof SCHLUESSEL / sizeof SCHLUESSEL[0]; i++) {
        if (SCHLUESSEL[i].schluessel == s) return SCHLUESSEL[i].wort;
    }
    return "?";
}

static bool schluessel_finden(const char *wort, Schluessel *ziel) {
    for (size_t i = 0; i < sizeof SCHLUESSEL / sizeof SCHLUESSEL[0]; i++) {
        if (strcmp(SCHLUESSEL[i].wort, wort) == 0) {
            *ziel = SCHLUESSEL[i].schluessel;
            return true;
        }
    }
    return false;
}

const char *token_beschreibung(const Token *t) {
    static char puffer[256];
    switch (t->art) {
        case T_ENDE: return "Dateiende";
        case T_BEZEICHNER: snprintf(puffer, sizeof puffer, "Bezeichner „%s“", t->text); return puffer;
        case T_SCHLUESSEL: snprintf(puffer, sizeof puffer, "Schlüsselwort „%s“", t->text); return puffer;
        case T_GANZZAHL: snprintf(puffer, sizeof puffer, "Ganzzahl %s", t->text); return puffer;
        case T_DEZIMALZAHL: snprintf(puffer, sizeof puffer, "Dezimalzahl %s", t->text); return puffer;
        case T_SCHRIFT: return "Zeichenkette";
        case T_LGESCHWEIFT: return "„{“";
        case T_RGESCHWEIFT: return "„}“";
        case T_LKLAMMER: return "„(“";
        case T_RKLAMMER: return "„)“";
        case T_LECK: return "„[“";
        case T_RECK: return "„]“";
        case T_DOPPELPUNKT: return "„::“";
        case T_DOPPELPUNKT_EINFACH: return "„:“";
        case T_ZUWEISUNG: return "„:=“";
        case T_SEMIKOLON: return "„;“";
        case T_KOMMA: return "„,“";
        case T_PUNKT: return "„.“";
        case T_AT: return "„@“";
        case T_PFEIL: return "„->“";
        case T_PLUS: return "„+“";
        case T_MINUS: return "„-“";
        case T_STERN: return "„*“";
        case T_SCHRAEGSTRICH: return "„/“";
        case T_PROZENT: return "„%“";
        case T_GLEICH: return "„=“";
        case T_UNGLEICH: return "„<>“";
        case T_KLEINER: return "„<“";
        case T_GROESSER: return "„>“";
        case T_KLEINER_GLEICH: return "„<=“";
        case T_GROESSER_GLEICH: return "„>=“";
    }
    return "?";
}

/* ------------------------------------------------------------------ */
/* Zeichenbewegung                                                    */
/* ------------------------------------------------------------------ */

static bool lexer_zeichen(Lexer *l, uint32_t *cp) {
    if (l->quelle[l->pos] == '\0') return false;
    if (!utf8_dekodieren(l->quelle, &l->pos, cp)) return false;
    if (*cp == '\n') {
        l->zeile++;
        l->spalte = 1;
    } else {
        l->spalte++;
    }
    return true;
}

static bool lexer_vorschau(const Lexer *l, uint32_t *cp) {
    size_t pos = l->pos;
    if (l->quelle[pos] == '\0') return false;
    return utf8_dekodieren(l->quelle, &pos, cp);
}

static void token_anfuegen(TokenListe *liste, Token t) {
    if (liste->anzahl == liste->kapazitaet) {
        liste->kapazitaet = liste->kapazitaet ? liste->kapazitaet * 2 : 64;
        liste->daten = xrealloc(liste->daten, liste->kapazitaet * sizeof(Token));
    }
    liste->daten[liste->anzahl++] = t;
}

static Token token_neu(Tokenart art, char *text, int zeile, int spalte) {
    Token t;
    memset(&t, 0, sizeof t);
    t.art = art;
    t.text = text ? text : xstrdup("");
    t.zeile = zeile;
    t.spalte = spalte;
    return t;
}

/* ------------------------------------------------------------------ */
/* Kommentare und Leerraum                                            */
/* ------------------------------------------------------------------ */

static bool ueberspringe_leerraum(Lexer *l, Diagnose *fehler) {
    for (;;) {
        char c = l->quelle[l->pos];
        if (c == ' ' || c == '\t' || c == '\r' || c == '\n' ||
            c == '\v' || c == '\f') {
            uint32_t cp;
            lexer_zeichen(l, &cp);
            continue;
        }
        /* BOM nur an Dateianfang (und tolerant überall am Anfang) */
        if ((unsigned char)c == 0xEF &&
            (unsigned char)l->quelle[l->pos + 1] == 0xBB &&
            (unsigned char)l->quelle[l->pos + 2] == 0xBF) {
            l->pos += 3;
            continue;
        }
        if (c == '/' && l->quelle[l->pos + 1] == '/') {
            while (l->quelle[l->pos] != '\0' && l->quelle[l->pos] != '\n') {
                uint32_t cp;
                lexer_zeichen(l, &cp);
            }
            continue;
        }
        if (c == '/' && l->quelle[l->pos + 1] == '*') {
            int zeile = l->zeile;
            int spalte = l->spalte;
            uint32_t cp;
            lexer_zeichen(l, &cp);
            lexer_zeichen(l, &cp);
            bool geschlossen = false;
            while (lexer_zeichen(l, &cp)) {
                if (cp == '*' && l->quelle[l->pos] == '/') {
                    lexer_zeichen(l, &cp);
                    geschlossen = true;
                    break;
                }
            }
            if (!geschlossen) {
                diagnose_setzen(fehler, l->datei, zeile, spalte,
                                "wort.kommentar_offen",
                                "Der Blockkommentar wurde nicht mit „*/“ geschlossen.");
                return false;
            }
            continue;
        }
        break;
    }
    return true;
}

/* ------------------------------------------------------------------ */
/* Literale                                                           */
/* ------------------------------------------------------------------ */

static bool unicode_buchstabe(uint32_t cp) {
    if (cp < 0x80) return isalpha((int)cp) != 0;
    if (iswalpha((wint_t)cp)) return true;
    /* Ersatz für Umgebungen ohne UTF-8-CTYPE: allgemeine Satzzeichen und
     * Symbole ausschließen, Buchstabenbereiche zulassen. */
    if (cp >= 0x2000 && cp <= 0x2BFF) return false;
    if (cp >= 0x3000 && cp <= 0x303F) return false;
    if (cp >= 0xFE00 && cp <= 0xFE6F) return false;
    if (cp >= 0xFF00 && cp <= 0xFF20) return false;
    return true;
}

static bool ist_bezeichner_start(uint32_t cp) {
    return cp == '_' || unicode_buchstabe(cp);
}

static bool ist_bezeichner_teil(uint32_t cp) {
    if (cp == '_') return true;
    if (cp >= 0x0300 && cp <= 0x036F) return true;
    if (cp < 0x80) return isalnum((int)cp) != 0;
    if (iswalpha((wint_t)cp) || iswdigit((wint_t)cp)) return true;
    return unicode_buchstabe(cp) && !(cp >= 0x2000 && cp <= 0x2BFF);
}

static char *lese_bezeichner(Lexer *l) {
    Puffer p;
    puffer_neu(&p);
    for (;;) {
        uint32_t cp;
        size_t vorher = l->pos;
        if (!lexer_vorschau(l, &cp)) break;
        if (!ist_bezeichner_teil(cp)) break;
        lexer_zeichen(l, &cp);
        puffer_textlaenge(&p, l->quelle + vorher, l->pos - vorher);
    }
    return puffer_fertig(&p);
}

static bool lese_zahl(Lexer *l, Diagnose *fehler, Token *ziel) {
    int zeile = l->zeile;
    int spalte = l->spalte;
    Puffer roh;
    puffer_neu(&roh);
    while (l->quelle[l->pos] >= '0' && l->quelle[l->pos] <= '9') {
        puffer_zeichen(&roh, l->quelle[l->pos++]);
        l->spalte++;
    }
    while (l->quelle[l->pos] == '_') {
        l->pos++;
        l->spalte++;
        while (l->quelle[l->pos] >= '0' && l->quelle[l->pos] <= '9') {
            puffer_zeichen(&roh, l->quelle[l->pos++]);
            l->spalte++;
        }
    }
    if (l->quelle[l->pos] == ',' &&
        l->quelle[l->pos + 1] >= '0' && l->quelle[l->pos + 1] <= '9') {
        l->pos++;
        l->spalte++;
        puffer_zeichen(&roh, ',');
        size_t nachkomma = 0;
        while (l->quelle[l->pos] >= '0' && l->quelle[l->pos] <= '9') {
            puffer_zeichen(&roh, l->quelle[l->pos++]);
            l->spalte++;
            nachkomma++;
        }
        while (l->quelle[l->pos] == '_') {
            l->pos++;
            l->spalte++;
            while (l->quelle[l->pos] >= '0' && l->quelle[l->pos] <= '9') {
                puffer_zeichen(&roh, l->quelle[l->pos++]);
                l->spalte++;
                nachkomma++;
            }
        }
        if (nachkomma > 4) {
            diagnose_setzen(fehler, l->datei, zeile, spalte,
                            "typ.dezimal_zu_genau",
                            "Dezimalzahlen haben höchstens vier Nachkommastellen.");
            return false;
        }
        char *text = puffer_fertig(&roh);
        *ziel = token_neu(T_DEZIMALZAHL, text, zeile, spalte);
        return true;
    }
    char *text = puffer_fertig(&roh);
    errno = 0;
    char *ende = NULL;
    (void)strtoll(text, &ende, 10);
    if (errno == ERANGE || (ende && *ende)) {
        diagnose_setzen(fehler, l->datei, zeile, spalte,
                        "wort.ganzzahl_bereich",
                        "Die Ganzzahl liegt außerhalb des Bereichs von 64 Bit.");
        return false;
    }
    *ziel = token_neu(T_GANZZAHL, text, zeile, spalte);
    return true;
}

static bool lese_schrift(Lexer *l, Diagnose *fehler, Token *ziel) {
    int zeile = l->zeile;
    int spalte = l->spalte;
    uint32_t oeffner;
    lexer_zeichen(l, &oeffner);
    uint32_t schliesser = (oeffner == 0x201E) ? 0x201C : '"';
    Puffer p;
    puffer_neu(&p);
    for (;;) {
        if (l->quelle[l->pos] == '\0') {
            diagnose_setzen(fehler, l->datei, zeile, spalte,
                            "wort.schrift_offen",
                            "Die Zeichenkette wurde nicht geschlossen.");
            return false;
        }
        size_t start = l->pos;
        uint32_t cp;
        lexer_zeichen(l, &cp);
        if (cp == schliesser) break;
        if (cp == '\\') {
            if (l->quelle[l->pos] == '\0') {
                diagnose_setzen(fehler, l->datei, zeile, spalte,
                                "wort.flucht_offen",
                                "Fluchtsequenz am Dateiende.");
                return false;
            }
            uint32_t f;
            lexer_zeichen(l, &f);
            switch (f) {
                case 'n': puffer_zeichen(&p, '\n'); break;
                case 't': puffer_zeichen(&p, '\t'); break;
                case 'r': puffer_zeichen(&p, '\r'); break;
                case '\\': puffer_zeichen(&p, '\\'); break;
                case '"': puffer_zeichen(&p, '"'); break;
                case 0x201E: {
                    char *s = utf8_aus_codepoint(0x201E);
                    puffer_text(&p, s);
                    break;
                }
                case 0x201C: {
                    char *s = utf8_aus_codepoint(0x201C);
                    puffer_text(&p, s);
                    break;
                }
                case 'u': {
                    if (l->quelle[l->pos] != '{') {
                        diagnose_setzen(fehler, l->datei, zeile, spalte,
                                        "wort.unicode_flucht",
                                        "Nach „\\u“ wird „{…}“ erwartet.");
                        return false;
                    }
                    l->pos++;
                    l->spalte++;
                    Puffer hex;
                    puffer_neu(&hex);
                    while (l->quelle[l->pos] != '\0' && l->quelle[l->pos] != '}') {
                        puffer_zeichen(&hex, l->quelle[l->pos++]);
                        l->spalte++;
                    }
                    if (l->quelle[l->pos] != '}') {
                        diagnose_setzen(fehler, l->datei, zeile, spalte,
                                        "wort.unicode_flucht",
                                        "Unicode-Flucht nicht geschlossen.");
                        return false;
                    }
                    l->pos++;
                    l->spalte++;
                    char *hex_text = puffer_fertig(&hex);
                    char *ende = NULL;
                    errno = 0;
                    unsigned long wert = strtoul(hex_text, &ende, 16);
                    if (errno == ERANGE || !*hex_text || (ende && *ende) ||
                        wert > 0x10FFFF || (wert >= 0xD800 && wert <= 0xDFFF)) {
                        diagnose_setzen(fehler, l->datei, zeile, spalte,
                                        "wort.unicode_flucht",
                                        "Ungültige Unicode-Hexadezimalzahl.");
                        return false;
                    }
                    char *s = utf8_aus_codepoint((uint32_t)wert);
                    puffer_text(&p, s);
                    break;
                }
                default: {
                    char *ftext = utf8_aus_codepoint(f);
                    diagnose_setzen(fehler, l->datei, zeile, spalte,
                                    "wort.flucht_unbekannt",
                                    "Unbekannte Fluchtsequenz „\\%s“.", ftext);
                    return false;
                }
            }
            continue;
        }
        /* Zeichen unverändert übernehmen */
        puffer_textlaenge(&p, l->quelle + start, l->pos - start);
    }
    char *text = puffer_fertig(&p);
    *ziel = token_neu(T_SCHRIFT, text, zeile, spalte);
    return true;
}

/* ------------------------------------------------------------------ */
/* Hauptschleife                                                      */
/* ------------------------------------------------------------------ */

bool wort_analysiere(const char *quelle, const char *datei, TokenListe *liste,
                     Diagnose *fehler) {
    setlocale(LC_CTYPE, "");
    Lexer l;
    l.quelle = quelle ? quelle : "";
    l.datei = datei ? datei : "<eingabe>";
    l.pos = 0;
    l.zeile = 1;
    l.spalte = 1;
    memset(liste, 0, sizeof *liste);

    if ((unsigned char)l.quelle[0] == 0xEF &&
        (unsigned char)l.quelle[1] == 0xBB &&
        (unsigned char)l.quelle[2] == 0xBF) {
        l.pos = 3;
    }

    for (;;) {
        if (!ueberspringe_leerraum(&l, fehler)) return false;
        int zeile = l.zeile;
        int spalte = l.spalte;
        if (l.quelle[l.pos] == '\0') {
            token_anfuegen(liste, token_neu(T_ENDE, "", zeile, spalte));
            return true;
        }
        uint32_t cp;
        if (!lexer_vorschau(&l, &cp)) {
            token_anfuegen(liste, token_neu(T_ENDE, "", zeile, spalte));
            return true;
        }
        if (ist_bezeichner_start(cp)) {
            char *wort = lese_bezeichner(&l);
            Schluessel s;
            if (schluessel_finden(wort, &s)) {
                Token t = token_neu(T_SCHLUESSEL, xstrdup(wort), zeile, spalte);
                t.schluessel = s;
                token_anfuegen(liste, t);
            } else {
                token_anfuegen(liste, token_neu(T_BEZEICHNER, wort, zeile, spalte));
            }
            continue;
        }
        if (cp >= '0' && cp <= '9') {
            Token t;
            if (!lese_zahl(&l, fehler, &t)) return false;
            token_anfuegen(liste, t);
            continue;
        }
        if (cp == 0x201E || cp == '"') {
            Token t;
            if (!lese_schrift(&l, fehler, &t)) return false;
            token_anfuegen(liste, t);
            continue;
        }

        size_t token_start = l.pos;
        Tokenart art;
        Token t;
        switch (cp) {
            case '{': art = T_LGESCHWEIFT; lexer_zeichen(&l, &cp); break;
            case '}': art = T_RGESCHWEIFT; lexer_zeichen(&l, &cp); break;
            case '(': art = T_LKLAMMER; lexer_zeichen(&l, &cp); break;
            case ')': art = T_RKLAMMER; lexer_zeichen(&l, &cp); break;
            case '[': art = T_LECK; lexer_zeichen(&l, &cp); break;
            case ']': art = T_RECK; lexer_zeichen(&l, &cp); break;
            case ';': art = T_SEMIKOLON; lexer_zeichen(&l, &cp); break;
            case ',': art = T_KOMMA; lexer_zeichen(&l, &cp); break;
            case '.': art = T_PUNKT; lexer_zeichen(&l, &cp); break;
            case '@': art = T_AT; lexer_zeichen(&l, &cp); break;
            case '+': art = T_PLUS; lexer_zeichen(&l, &cp); break;
            case '-':
                lexer_zeichen(&l, &cp);
                if (l.quelle[l.pos] == '>') {
                    lexer_zeichen(&l, &cp);
                    art = T_PFEIL;
                } else {
                    art = T_MINUS;
                }
                break;
            case 0x2192: art = T_PFEIL; lexer_zeichen(&l, &cp); break;
            case '*': art = T_STERN; lexer_zeichen(&l, &cp); break;
            case '/': art = T_SCHRAEGSTRICH; lexer_zeichen(&l, &cp); break;
            case '%': art = T_PROZENT; lexer_zeichen(&l, &cp); break;
            case ':':
                lexer_zeichen(&l, &cp);
                if (l.quelle[l.pos] == '=') {
                    lexer_zeichen(&l, &cp);
                    art = T_ZUWEISUNG;
                } else if (l.quelle[l.pos] == ':') {
                    lexer_zeichen(&l, &cp);
                    art = T_DOPPELPUNKT;
                } else {
                    art = T_DOPPELPUNKT_EINFACH;
                }
                break;
            case '=': art = T_GLEICH; lexer_zeichen(&l, &cp); break;
            case '<':
                lexer_zeichen(&l, &cp);
                if (l.quelle[l.pos] == '>') {
                    lexer_zeichen(&l, &cp);
                    art = T_UNGLEICH;
                } else if (l.quelle[l.pos] == '=') {
                    lexer_zeichen(&l, &cp);
                    art = T_KLEINER_GLEICH;
                } else {
                    art = T_KLEINER;
                }
                break;
            case '>':
                lexer_zeichen(&l, &cp);
                if (l.quelle[l.pos] == '=') {
                    lexer_zeichen(&l, &cp);
                    art = T_GROESSER_GLEICH;
                } else {
                    art = T_GROESSER;
                }
                break;
            default: {
                char *ct = utf8_aus_codepoint(cp);
                diagnose_setzen(fehler, l.datei, zeile, spalte,
                                "wort.unbekanntes_zeichen",
                                "Das Zeichen „%s“ ist in Gefüge nicht zulässig.", ct);
                return false;
            }
        }
        t = token_neu(art, xstrndup(l.quelle + token_start, l.pos - token_start),
                      zeile, spalte);
        token_anfuegen(liste, t);
    }
}
