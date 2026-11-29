/*
 * Deuter: Auswertung, Umgebung, Verträge, Zustandswerke, Tabellen und
 * Standardbibliothek. Alles in C, ohne externe Laufzeit.
 */
#define _POSIX_C_SOURCE 200809L

#include "gefuege.h"

#include <dirent.h>
#include <errno.h>
#include <math.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>

#ifndef M_PI
#define M_PI 3.14159265358979323846
#endif

/* ------------------------------------------------------------------ */
/* Tabellen- und Sitzungsspeicher                                     */
/* ------------------------------------------------------------------ */

typedef struct {
    Wert *wert;
    int64_t version;
} Zeile;

typedef struct {
    Tabelle *tabelle;
    Zeile *zeilen;
    size_t anzahl;
    size_t kapazitaet;
} TabelleSpeicher;

struct TabellenSpeicher {
    TabelleSpeicher *daten;
    size_t anzahl;
    size_t kapazitaet;
};

/* ------------------------------------------------------------------ */
/* Umgebung                                                           */
/* ------------------------------------------------------------------ */

static Ebene *ebene_neu(Ebene *eltern) {
    Ebene *e = xmalloc(sizeof *e);
    e->bindungen = NULL;
    e->eltern = eltern;
    return e;
}

static void ebene_oeffnen(Deuter *d) {
    d->ebene = ebene_neu(d->ebene);
}

static void ebene_schliessen(Deuter *d) {
    if (d->ebene && d->ebene->eltern) d->ebene = d->ebene->eltern;
}

static Bindung *bindung_lokal(Ebene *e, const char *name) {
    for (Bindung *b = e->bindungen; b; b = b->naechste) {
        if (strcmp(b->name, name) == 0) return b;
    }
    return NULL;
}

static Bindung *bindung_suchen(Ebene *e, const char *name) {
    for (Ebene *eb = e; eb; eb = eb->eltern) {
        Bindung *b = bindung_lokal(eb, name);
        if (b) return b;
    }
    return NULL;
}

static void deut_fehler(Deuter *d, const char *art, const char *format, ...) {
    if (d->fehler.art[0] != '\0') return;
    snprintf(d->fehler.art, sizeof d->fehler.art, "%s", art);
    va_list ap;
    va_start(ap, format);
    vsnprintf(d->fehler.text, sizeof d->fehler.text, format, ap);
    va_end(ap);
}

static void fehler_loeschen(Deuter *d) {
    d->fehler.art[0] = '\0';
    d->fehler.text[0] = '\0';
}

static bool binden(Deuter *d, const char *name, Wert *wert, Typ *typ, bool fest) {
    if (!d->ebene) return false;
    if (bindung_lokal(d->ebene, name)) {
        deut_fehler(d, "namen.doppelt",
                    "Die Variable „%s“ ist bereits deklariert.", name);
        return false;
    }
    Bindung *b = xmalloc(sizeof *b);
    b->name = xstrdup(name);
    b->wert = wert;
    b->typ = typ;
    b->fest = fest;
    b->naechste = d->ebene->bindungen;
    d->ebene->bindungen = b;
    return true;
}

/* ------------------------------------------------------------------ */
/* Wertehilfen                                                        */
/* ------------------------------------------------------------------ */

static bool ist_zahl(const Wert *w) {
    return w && (w->art == WERT_GANZZAHL || w->art == WERT_DEZIMALZAHL);
}

static bool als_dezimal(Deuter *d, const Wert *w, i128 *ziel) {
    if (!w) {
        deut_fehler(d, "intern.fehler", "Zahlenwert fehlt.");
        return false;
    }
    if (w->art == WERT_DEZIMALZAHL) {
        *ziel = w->u.dezimalzahl;
        return true;
    }
    if (w->art == WERT_GANZZAHL) {
        i128 x = (i128)w->u.ganzzahl * 10000;
        if (x / 10000 != (i128)w->u.ganzzahl) {
            deut_fehler(d, "laufzeit.ueberlauf", "Dezimalüberlauf.");
            return false;
        }
        *ziel = x;
        return true;
    }
    char *t = wert_typname(w);
    deut_fehler(d, "typ.dezimalzahl",
                "Es wird eine Zahl erwartet, gefunden wurde %s.", t);
    return false;
}

static bool wahrheit_streng(Deuter *d, const Wert *w, bool *ziel) {
    if (w && w->art == WERT_WAHRHEIT) {
        *ziel = w->u.wahrheit;
        return true;
    }
    char *t = wert_typname(w);
    deut_fehler(d, "typ.wahrheitswert",
                "Es wird ein Wahrheitswert erwartet, gefunden wurde %s.", t);
    return false;
}

static Wert *rechne(Deuter *d, Rechenart art, Wert *l, Wert *r);

/* ------------------------------------------------------------------ */
/* Ausdrücke                                                          */
/* ------------------------------------------------------------------ */

static bool werte(Deuter *d, Ausdruck *a, Wert **ziel);
static Wert *rufe_prozedur(Deuter *d, const char *name, Wert **argumente,
                           size_t anzahl);
static Wert *rufe_builtin(Deuter *d, const char *name, Wert **argumente,
                          size_t anzahl);

static bool index_wert(Deuter *d, Wert *basis, Wert *index, Wert **ziel) {
    int64_t i = 0;
    if (!wert_als_ganzzahl(index, &i)) {
        deut_fehler(d, "laufzeit.index", "Der Index muss eine Ganzzahl sein.");
        return false;
    }
    if (basis->art == WERT_FOLGE) {
        if (i < 0 || (size_t)i >= basis->u.folge.anzahl) {
            deut_fehler(d, "laufzeit.index",
                        "Der Index %lld liegt außerhalb der Folge.",
                        (long long)i);
            return false;
        }
        *ziel = wert_kopie(basis->u.folge.daten[i]);
        return true;
    }
    if (basis->art == WERT_SCHRIFT) {
        *ziel = wert_schrift_uebernehmen(utf8_zeichen_an(
            basis->u.schrift, i < 0 ? 0 : (size_t)i));
        return true;
    }
    char *t = wert_typname(basis);
    deut_fehler(d, "intern.fehler", "%s ist nicht indexierbar.", t);
    return false;
}

static bool ist_speicher_builtin(const char *name) {
    return strcmp(name, "speicher_alle") == 0 ||
           strcmp(name, "speicher_suchen") == 0 ||
           strcmp(name, "speicher_anlegen") == 0 ||
           strcmp(name, "speicher_aktualisieren") == 0 ||
           strcmp(name, "speicher_aktualisieren_versioniert") == 0 ||
           strcmp(name, "speicher_version") == 0 ||
           strcmp(name, "speicher_löschen") == 0;
}

static bool werte_aufruf(Deuter *d, Ausdruck *a, Wert **ziel) {
    const char *name = a->u.aufruf.name;
    AusdruckListe *liste = &a->u.aufruf.argumente;

    /* Ein vorhandener Name ist ein Indexzugriff, kein Aufruf. */
    Bindung *b = d->ebene ? bindung_suchen(d->ebene, name) : NULL;
    if (b) {
        if (liste->anzahl != 1) {
            deut_fehler(d, "intern.fehler",
                        "„%s“ ist eine Variable und erwartet genau einen Index.",
                        name);
            return false;
        }
        Wert *index = NULL;
        if (!werte(d, liste->daten[0], &index)) return false;
        return index_wert(d, b->wert, index, ziel);
    }

    Wert **argumente = xmalloc(liste->anzahl * sizeof(Wert *));
    size_t anzahl = 0;
    bool speicher = ist_speicher_builtin(name);
    if (speicher && liste->anzahl > 0 &&
        liste->daten[0]->art == A_NAME) {
        argumente[anzahl++] = wert_schrift(liste->daten[0]->u.name);
        for (size_t i = 1; i < liste->anzahl; i++) {
            Wert *w = NULL;
            if (!werte(d, liste->daten[i], &w)) return false;
            argumente[anzahl++] = w;
        }
    } else {
        for (size_t i = 0; i < liste->anzahl; i++) {
            Wert *w = NULL;
            if (!werte(d, liste->daten[i], &w)) return false;
            argumente[anzahl++] = w;
        }
    }

    if (programm_prozedur(d->programm, name)) {
        *ziel = rufe_prozedur(d, name, argumente, anzahl);
        return *ziel != NULL;
    }
    *ziel = rufe_builtin(d, name, argumente, anzahl);
    return *ziel != NULL;
}


static int vergleichswerte(Deuter *d, Wert *l, Wert *r, int *ordnung) {
    if (ist_zahl(l) && ist_zahl(r)) {
        i128 a, b;
        if (!als_dezimal(d, l, &a) || !als_dezimal(d, r, &b)) return 0;
        *ordnung = a < b ? -1 : (a > b ? 1 : 0);
        return 1;
    }
    if (l->art == WERT_SCHRIFT && r->art == WERT_SCHRIFT) {
        int c = strcmp(l->u.schrift, r->u.schrift);
        *ordnung = c < 0 ? -1 : (c > 0 ? 1 : 0);
        return 1;
    }
    if (l->art == WERT_WAHRHEIT && r->art == WERT_WAHRHEIT) {
        *ordnung = (int)l->u.wahrheit - (int)r->u.wahrheit;
        return 1;
    }
    if (l->art == WERT_NICHTS && r->art == WERT_NICHTS) {
        *ordnung = 0;
        return 1;
    }
    char *a = wert_typname(l);
    char *b = wert_typname(r);
    deut_fehler(d, "intern.fehler",
                "Ungültiger Vergleich zwischen %s und %s.", a, b);
    return 0;
}

static Wert *rechne(Deuter *d, Rechenart art, Wert *l, Wert *r) {
    if (art == R_GLEICH) return wert_wahrheit(wert_gleich(l, r));
    if (art == R_UNGLEICH) return wert_wahrheit(!wert_gleich(l, r));
    if (art == R_KLEINER || art == R_KLEINER_GLEICH ||
        art == R_GROESSER || art == R_GROESSER_GLEICH) {
        int ordnung = 0;
        if (!vergleichswerte(d, l, r, &ordnung)) return NULL;
        bool wahr = false;
        switch (art) {
            case R_KLEINER: wahr = ordnung < 0; break;
            case R_KLEINER_GLEICH: wahr = ordnung <= 0; break;
            case R_GROESSER: wahr = ordnung > 0; break;
            case R_GROESSER_GLEICH: wahr = ordnung >= 0; break;
            default: break;
        }
        return wert_wahrheit(wahr);
    }
    if (art == R_PLUS) {
        if (l->art == WERT_GANZZAHL && r->art == WERT_GANZZAHL) {
            int64_t erg;
            if (__builtin_add_overflow(l->u.ganzzahl, r->u.ganzzahl, &erg)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Ganzzahlüberlauf.");
                return NULL;
            }
            return wert_ganzzahl(erg);
        }
        if (l->art == WERT_SCHRIFT && r->art == WERT_SCHRIFT) {
            return wert_schrift(xasprintf("%s%s", l->u.schrift, r->u.schrift));
        }
        if (l->art == WERT_FOLGE && r->art == WERT_FOLGE) {
            Wert *f = wert_folge();
            for (size_t i = 0; i < l->u.folge.anzahl; i++) {
                wert_folge_anfuegen(f, wert_kopie(l->u.folge.daten[i]));
            }
            for (size_t i = 0; i < r->u.folge.anzahl; i++) {
                wert_folge_anfuegen(f, wert_kopie(r->u.folge.daten[i]));
            }
            return f;
        }
        if (ist_zahl(l) && ist_zahl(r)) {
            i128 a, b, c;
            if (!als_dezimal(d, l, &a) || !als_dezimal(d, r, &b)) return NULL;
            if (!dezimal_add(a, b, &c)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Dezimalüberlauf.");
                return NULL;
            }
            return wert_dezimal(c);
        }
        deut_fehler(d, "intern.fehler", "Ungültige Addition.");
        return NULL;
    }
    if (art == R_MINUS) {
        if (l->art == WERT_GANZZAHL && r->art == WERT_GANZZAHL) {
            int64_t erg;
            if (__builtin_sub_overflow(l->u.ganzzahl, r->u.ganzzahl, &erg)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Ganzzahlüberlauf.");
                return NULL;
            }
            return wert_ganzzahl(erg);
        }
        if (ist_zahl(l) && ist_zahl(r)) {
            i128 a, b, c;
            if (!als_dezimal(d, l, &a) || !als_dezimal(d, r, &b)) return NULL;
            if (!dezimal_sub(a, b, &c)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Dezimalüberlauf.");
                return NULL;
            }
            return wert_dezimal(c);
        }
        deut_fehler(d, "intern.fehler", "Ungültige Subtraktion.");
        return NULL;
    }
    if (art == R_MAL) {
        if (l->art == WERT_GANZZAHL && r->art == WERT_GANZZAHL) {
            int64_t erg;
            if (__builtin_mul_overflow(l->u.ganzzahl, r->u.ganzzahl, &erg)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Ganzzahlüberlauf.");
                return NULL;
            }
            return wert_ganzzahl(erg);
        }
        if (ist_zahl(l) && ist_zahl(r)) {
            i128 a, b, c;
            if (!als_dezimal(d, l, &a) || !als_dezimal(d, r, &b)) return NULL;
            if (!dezimal_mul(a, b, &c)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Dezimalüberlauf.");
                return NULL;
            }
            return wert_dezimal(c);
        }
        deut_fehler(d, "intern.fehler", "Ungültige Multiplikation.");
        return NULL;
    }
    if (art == R_GETEILT) {
        if (l->art == WERT_GANZZAHL && r->art == WERT_GANZZAHL) {
            if (r->u.ganzzahl == 0) {
                deut_fehler(d, "laufzeit.division_durch_null",
                            "Division durch null.");
                return NULL;
            }
            if (l->u.ganzzahl == INT64_MIN && r->u.ganzzahl == -1) {
                deut_fehler(d, "laufzeit.ueberlauf", "Ganzzahlüberlauf.");
                return NULL;
            }
            return wert_ganzzahl(l->u.ganzzahl / r->u.ganzzahl);
        }
        if (ist_zahl(l) && ist_zahl(r)) {
            i128 a, b, c;
            if (!als_dezimal(d, l, &a) || !als_dezimal(d, r, &b)) return NULL;
            if (b == 0) {
                deut_fehler(d, "laufzeit.division_durch_null",
                            "Division durch null.");
                return NULL;
            }
            if (!dezimal_div(a, b, &c)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Dezimalüberlauf.");
                return NULL;
            }
            return wert_dezimal(c);
        }
        deut_fehler(d, "intern.fehler", "Ungültige Division.");
        return NULL;
    }
    if (art == R_REST) {
        if (l->art == WERT_GANZZAHL && r->art == WERT_GANZZAHL) {
            if (r->u.ganzzahl == 0) {
                deut_fehler(d, "laufzeit.division_durch_null",
                            "Rest durch null.");
                return NULL;
            }
            return wert_ganzzahl(l->u.ganzzahl % r->u.ganzzahl);
        }
        deut_fehler(d, "intern.fehler", "Ungültiger Rest.");
        return NULL;
    }
    deut_fehler(d, "intern.fehler", "Unbekannte Rechenart.");
    return NULL;
}

/* ------------------------------------------------------------------ */
/* Strukturbau und Invarianten                                        */
/* ------------------------------------------------------------------ */

static bool pruefe_invarianten(Deuter *d, Struktur *def, Wert *wert) {
    if (!def || def->bedingungen.anzahl == 0) return true;
    ebene_oeffnen(d);
    for (size_t i = 0; i < wert->u.struktur.anzahl; i++) {
        binden(d, wert->u.struktur.felder[i].name,
               wert->u.struktur.felder[i].wert, typ_neu(TYP_UNBEKANNT), true);
    }
    bool ok = true;
    for (size_t i = 0; i < def->bedingungen.anzahl && ok; i++) {
        Wert *b = NULL;
        if (!werte(d, def->bedingungen.daten[i], &b)) {
            ok = false;
            break;
        }
        bool wahr = false;
        if (!wahrheit_streng(d, b, &wahr)) {
            ok = false;
            break;
        }
        if (!wahr) {
            deut_fehler(d, "vertrag.invariante",
                        "Die Invariante von „%s“ ist verletzt.", def->name);
            ok = false;
        }
    }
    ebene_schliessen(d);
    return ok;
}

static bool baue_struktur(Deuter *d, Ausdruck *a, Wert **ziel) {
    const char *name = a->u.struktur.name;
    Struktur *def = programm_struktur(d->programm, name);
    Tabelle *tab = def ? NULL : programm_tabelle(d->programm, name);
    if (!def && !tab) {
        deut_fehler(d, "struktur.unbekannt",
                    "Die Struktur „%s“ ist nicht deklariert.", name);
        return false;
    }
    Wert *w = wert_struktur(name);
    for (size_t i = 0; i < a->u.struktur.felder.anzahl; i++) {
        Feldbau *f = &a->u.struktur.felder.daten[i];
        if (wert_feld(w, f->name)) {
            deut_fehler(d, "struktur.feld_doppelt",
                        "Das Feld „%s“ wurde mehrfach gesetzt.", f->name);
            return false;
        }
        Wert *fw = NULL;
        if (!werte(d, f->wert, &fw)) return false;
        wert_struktur_setzen(w, f->name, fw);
    }
    size_t anzahl = def ? def->felder.anzahl : tab->felder.anzahl;
    for (size_t i = 0; i < anzahl; i++) {
        const char *fn = def ? def->felder.daten[i].name : tab->felder.daten[i].name;
        bool optional = tab ? tab->felder.daten[i].optional : false;
        if (!wert_feld(w, fn)) {
            if (optional) {
                wert_struktur_setzen(w, fn, wert_nichts());
            } else {
                deut_fehler(d, "struktur.feld_fehlt",
                            "Beim Aufbau von „%s“ fehlt das Feld „%s“.",
                            name, fn);
                return false;
            }
        }
    }
    for (size_t i = 0; i < w->u.struktur.anzahl; i++) {
        const char *fn = w->u.struktur.felder[i].name;
        bool bekannt = false;
        for (size_t k = 0; k < anzahl; k++) {
            const char *dn = def ? def->felder.daten[k].name : tab->felder.daten[k].name;
            if (strcmp(fn, dn) == 0) {
                bekannt = true;
                break;
            }
        }
        if (!bekannt) {
            deut_fehler(d, "struktur.feld_unbekannt",
                        "„%s“ hat kein Feld „%s“.", name, fn);
            return false;
        }
    }
    if (def && !pruefe_invarianten(d, def, w)) return false;
    *ziel = w;
    return true;
}

static Zustandsdaten *zustandsdaten_finden(Zustandswerk *z, const char *zustand) {
    for (size_t i = 0; i < z->daten_anzahl; i++) {
        if (strcmp(z->daten[i].zustand, zustand) == 0) return &z->daten[i];
    }
    return NULL;
}

static bool baue_zustand(Deuter *d, Ausdruck *a, Wert **ziel) {
    Zustandswerk *z = programm_zustandswerk(d->programm, a->u.zustandsbau.werk);
    if (!z) {
        deut_fehler(d, "zustand.unbekannt",
                    "Das Zustandswerk „%s“ ist nicht deklariert.",
                    a->u.zustandsbau.werk);
        return false;
    }
    bool bekannt = false;
    for (size_t i = 0; i < z->zustaende_anzahl; i++) {
        if (strcmp(z->zustaende[i], a->u.zustandsbau.zustand) == 0) {
            bekannt = true;
            break;
        }
    }
    if (!bekannt) {
        deut_fehler(d, "zustand.ziel_unbekannt",
                    "Der Zustand „%s“ ist nicht deklariert.",
                    a->u.zustandsbau.zustand);
        return false;
    }
    Wert *w = wert_zustand(a->u.zustandsbau.werk, a->u.zustandsbau.zustand);
    for (size_t i = 0; i < a->u.zustandsbau.felder.anzahl; i++) {
        Feldbau *f = &a->u.zustandsbau.felder.daten[i];
        if (wert_feld(w, f->name)) {
            deut_fehler(d, "zustand.feld_doppelt",
                        "Das Zustandsfeld „%s“ wurde mehrfach gesetzt.", f->name);
            return false;
        }
        Wert *fw = NULL;
        if (!werte(d, f->wert, &fw)) return false;
        wert_zustand_setzen(w, f->name, fw);
    }
    Zustandsdaten *daten = zustandsdaten_finden(z, a->u.zustandsbau.zustand);
    if (daten) {
        for (size_t i = 0; i < daten->felder.anzahl; i++) {
            const char *fn = daten->felder.daten[i].name;
            if (!wert_feld(w, fn)) {
                deut_fehler(d, "zustand.feld_fehlt",
                            "Beim Aufbau von %s@%s fehlt das Feld „%s“.",
                            z->name, a->u.zustandsbau.zustand, fn);
                return false;
            }
        }
    }
    *ziel = w;
    return true;
}

/* ------------------------------------------------------------------ */
/* Ausdrücke auswerten                                                */
/* ------------------------------------------------------------------ */

static bool werte(Deuter *d, Ausdruck *a, Wert **ziel) {
    switch (a->art) {
        case A_GANZZAHL:
            *ziel = wert_ganzzahl(a->u.ganzzahl);
            return true;
        case A_DEZIMALZAHL: {
            bool ok = false;
            i128 wert = dezimal_aus_text(a->u.dezimal, &ok);
            if (!ok) {
                deut_fehler(d, "typ.dezimal_ungueltig",
                            "„%s“ ist keine gültige Dezimalzahl.", a->u.dezimal);
                return false;
            }
            *ziel = wert_dezimal(wert);
            return true;
        }
        case A_SCHRIFT:
            *ziel = wert_schrift(a->u.schrift);
            return true;
        case A_WAHRHEIT:
            *ziel = wert_wahrheit(a->u.wahrheit);
            return true;
        case A_NICHTS:
            *ziel = wert_nichts();
            return true;
        case A_FOLGE: {
            Wert *f = wert_folge();
            for (size_t i = 0; i < a->u.folge.anzahl; i++) {
                Wert *w = NULL;
                if (!werte(d, a->u.folge.daten[i], &w)) return false;
                wert_folge_anfuegen(f, w);
            }
            *ziel = f;
            return true;
        }
        case A_NAME: {
            Bindung *b = d->ebene ? bindung_suchen(d->ebene, a->u.name) : NULL;
            if (!b) {
                deut_fehler(d, "namen.unbekannt",
                            "Die Variable „%s“ ist nicht deklariert.", a->u.name);
                return false;
            }
            *ziel = wert_kopie(b->wert);
            return true;
        }
        case A_AUFRUF:
            return werte_aufruf(d, a, ziel);
        case A_FELD: {
            Wert *basis = NULL;
            if (!werte(d, a->u.feld.basis, &basis)) return false;
            Wert *f = wert_feld(basis, a->u.feld.name);
            if (!f) {
                deut_fehler(d, "intern.fehler",
                            "Das Feld „%s“ fehlt.", a->u.feld.name);
                return false;
            }
            *ziel = wert_kopie(f);
            return true;
        }
        case A_INDEX: {
            Wert *basis = NULL, *index = NULL;
            if (!werte(d, a->u.index.basis, &basis)) return false;
            if (!werte(d, a->u.index.index, &index)) return false;
            return index_wert(d, basis, index, ziel);
        }
        case A_STRUKTUR:
            return baue_struktur(d, a, ziel);
        case A_ZUSTANDSBAU:
            return baue_zustand(d, a, ziel);
        case A_NEGATION: {
            Wert *innen = NULL;
            if (!werte(d, a->u.negation.innen, &innen)) return false;
            if (innen->art == WERT_GANZZAHL) {
                int64_t n;
                if (__builtin_sub_overflow(0, innen->u.ganzzahl, &n)) {
                    deut_fehler(d, "laufzeit.ueberlauf", "Ganzzahlüberlauf.");
                    return false;
                }
                *ziel = wert_ganzzahl(n);
                return true;
            }
            if (innen->art == WERT_DEZIMALZAHL) {
                *ziel = wert_dezimal(-innen->u.dezimalzahl);
                return true;
            }
            deut_fehler(d, "intern.fehler", "Negation eines Nicht-Zahlenwerts.");
            return false;
        }
        case A_NICHT: {
            Wert *innen = NULL;
            if (!werte(d, a->u.nicht.innen, &innen)) return false;
            bool w = false;
            if (!wahrheit_streng(d, innen, &w)) return false;
            *ziel = wert_wahrheit(!w);
            return true;
        }
        case A_RECHNUNG: {
            if (a->u.rechnung.art == R_UND) {
                Wert *links = NULL;
                if (!werte(d, a->u.rechnung.links, &links)) return false;
                bool w = false;
                if (!wahrheit_streng(d, links, &w)) return false;
                if (!w) {
                    *ziel = wert_wahrheit(false);
                    return true;
                }
                Wert *rechts = NULL;
                if (!werte(d, a->u.rechnung.rechts, &rechts)) return false;
                if (!wahrheit_streng(d, rechts, &w)) return false;
                *ziel = wert_wahrheit(w);
                return true;
            }
            if (a->u.rechnung.art == R_ODER) {
                Wert *links = NULL;
                if (!werte(d, a->u.rechnung.links, &links)) return false;
                bool w = false;
                if (!wahrheit_streng(d, links, &w)) return false;
                if (w) {
                    *ziel = wert_wahrheit(true);
                    return true;
                }
                Wert *rechts = NULL;
                if (!werte(d, a->u.rechnung.rechts, &rechts)) return false;
                if (!wahrheit_streng(d, rechts, &w)) return false;
                *ziel = wert_wahrheit(w);
                return true;
            }
            Wert *links = NULL, *rechts = NULL;
            if (!werte(d, a->u.rechnung.links, &links)) return false;
            if (!werte(d, a->u.rechnung.rechts, &rechts)) return false;
            *ziel = rechne(d, a->u.rechnung.art, links, rechts);
            return *ziel != NULL;
        }
    }
    deut_fehler(d, "intern.fehler", "Unbekannter Ausdruck.");
    return false;
}

/* ------------------------------------------------------------------ */
/* Anweisungen                                                        */
/* ------------------------------------------------------------------ */

typedef enum {
    FLUSS_WEITER,
    FLUSS_ERGEBNIS,
    FLUSS_FEHLER
} Fluss;

static Fluss fuehre_block(Deuter *d, Block *block, Wert **ergebnis);
static Fluss fuehre_anweisungen(Deuter *d, AnweisungListe *liste, Wert **ergebnis);

static Fluss fuehre_anweisung(Deuter *d, Anweisung *a, Wert **ergebnis) {
    switch (a->art) {
        case S_DEKLARATION: {
            Wert *w = NULL;
            if (!werte(d, a->u.deklaration.wert, &w)) return FLUSS_FEHLER;
            if (!binden(d, a->u.deklaration.name, w,
                        a->u.deklaration.typ ? a->u.deklaration.typ
                                             : typ_neu(TYP_UNBEKANNT),
                        a->u.deklaration.fest)) {
                return FLUSS_FEHLER;
            }
            return FLUSS_WEITER;
        }
        case S_ZUWEISUNG: {
            Bindung *b = d->ebene ? bindung_suchen(d->ebene, a->u.zuweisung.name) : NULL;
            if (!b) {
                deut_fehler(d, "namen.unbekannt",
                            "Die Variable „%s“ ist nicht deklariert.",
                            a->u.zuweisung.name);
                return FLUSS_FEHLER;
            }
            if (b->fest) {
                deut_fehler(d, "typ.konstante",
                            "Die Konstante „%s“ kann nicht verändert werden.",
                            a->u.zuweisung.name);
                return FLUSS_FEHLER;
            }
            if (b->typ && b->typ->art == TYP_ZUSTAND) {
                deut_fehler(d, "zustand.direktzuweisung",
                            "Zustandswerte dürfen nicht direkt zugewiesen werden; "
                            "verwende überführen.");
                return FLUSS_FEHLER;
            }
            Wert *w = NULL;
            if (!werte(d, a->u.zuweisung.wert, &w)) return FLUSS_FEHLER;
            b->wert = w;
            return FLUSS_WEITER;
        }
        case S_AUSGABE: {
            Wert *w = NULL;
            if (!werte(d, a->u.ausgabe, &w)) return FLUSS_FEHLER;
            char *text = wert_text(w);
            if (!d->still) {
                fputs(text, stdout);
                fputc('\n', stdout);
                fflush(stdout);
            }
            return FLUSS_WEITER;
        }
        case S_ERGEBNIS: {
            Wert *w = wert_nichts();
            if (a->u.ergebnis && !werte(d, a->u.ergebnis, &w)) return FLUSS_FEHLER;
            *ergebnis = w;
            return FLUSS_ERGEBNIS;
        }
        case S_WENN: {
            for (size_t i = 0; i < a->u.wenn.zweige_anzahl; i++) {
                Wert *b = NULL;
                if (!werte(d, a->u.wenn.zweige[i].bedingung, &b)) {
                    return FLUSS_FEHLER;
                }
                bool w = false;
                if (!wahrheit_streng(d, b, &w)) return FLUSS_FEHLER;
                if (w) {
                    Fluss f = fuehre_block(d, a->u.wenn.zweige[i].rumpf, ergebnis);
                    return f;
                }
            }
            if (a->u.wenn.sonst) {
                return fuehre_block(d, a->u.wenn.sonst, ergebnis);
            }
            return FLUSS_WEITER;
        }
        case S_SOLANGE: {
            size_t schutz = 0;
            for (;;) {
                Wert *b = NULL;
                if (!werte(d, a->u.solange.bedingung, &b)) return FLUSS_FEHLER;
                bool w = false;
                if (!wahrheit_streng(d, b, &w)) return FLUSS_FEHLER;
                if (!w) break;
                if (++schutz > 10000000) {
                    deut_fehler(d, "laufzeit.schleife",
                                "Die Schleife wurde nach zehn Millionen "
                                "Durchläufen abgebrochen.");
                    return FLUSS_FEHLER;
                }
                Fluss f = fuehre_block(d, a->u.solange.rumpf, ergebnis);
                if (f != FLUSS_WEITER) return f;
            }
            return FLUSS_WEITER;
        }
        case S_FUER: {
            Wert *quelle = NULL;
            if (!werte(d, a->u.fuer.quelle, &quelle)) return FLUSS_FEHLER;
            if (quelle->art != WERT_FOLGE) {
                deut_fehler(d, "intern.fehler",
                            "Für-Schleife über einen Nicht-Folge-Wert.");
                return FLUSS_FEHLER;
            }
            for (size_t i = 0; i < quelle->u.folge.anzahl; i++) {
                ebene_oeffnen(d);
                if (!binden(d, a->u.fuer.name,
                            wert_kopie(quelle->u.folge.daten[i]),
                            typ_neu(TYP_UNBEKANNT), true)) {
                    ebene_schliessen(d);
                    return FLUSS_FEHLER;
                }
                Fluss f = fuehre_block(d, a->u.fuer.rumpf, ergebnis);
                ebene_schliessen(d);
                if (f != FLUSS_WEITER) return f;
            }
            return FLUSS_WEITER;
        }
        case S_VERSUCHE: {
            Fluss f = fuehre_block(d, a->u.versuche.rumpf, ergebnis);
            if (f != FLUSS_FEHLER) return f;
            char *text = xstrdup(d->fehler.text);
            fehler_loeschen(d);
            ebene_oeffnen(d);
            if (!binden(d, a->u.versuche.fehlername, wert_schrift(text),
                        typ_neu(TYP_SCHRIFT), true)) {
                ebene_schliessen(d);
                return FLUSS_FEHLER;
            }
            f = fuehre_block(d, a->u.versuche.fang, ergebnis);
            ebene_schliessen(d);
            return f;
        }
        case S_WIRF: {
            Wert *w = NULL;
            if (!werte(d, a->u.wirf, &w)) return FLUSS_FEHLER;
            char *text = wert_text(w);
            deut_fehler(d, "anwendung.fehler", "%s", text);
            return FLUSS_FEHLER;
        }
        case S_UEBERFUEHREN: {
            Bindung *b = d->ebene ? bindung_suchen(d->ebene, a->u.uebergang.name) : NULL;
            if (!b) {
                deut_fehler(d, "namen.unbekannt",
                            "Die Variable „%s“ ist nicht deklariert.",
                            a->u.uebergang.name);
                return FLUSS_FEHLER;
            }
            if (b->wert->art != WERT_ZUSTAND) {
                deut_fehler(d, "zustand.typ",
                            "„%s“ ist kein Zustandswert.", a->u.uebergang.name);
                return FLUSS_FEHLER;
            }
            char *werk = b->wert->u.zustand.werk;
            char *von = b->wert->u.zustand.zustand;
            Zustandswerk *z = programm_zustandswerk(d->programm, werk);
            if (!z) {
                deut_fehler(d, "intern.fehler", "Zustandswerk %s fehlt.", werk);
                return FLUSS_FEHLER;
            }
            Wechsel *w = NULL;
            for (size_t i = 0; i < z->wechsel.anzahl; i++) {
                if (strcmp(z->wechsel.daten[i].von, von) == 0 &&
                    strcmp(z->wechsel.daten[i].nach, a->u.uebergang.nach) == 0) {
                    w = &z->wechsel.daten[i];
                    break;
                }
            }
            if (!w) {
                deut_fehler(d, "zustand.uebergang_abgelehnt",
                            "Der Wechsel von %s@%s nach %s@%s ist nicht erlaubt.",
                            werk, von, werk, a->u.uebergang.nach);
                return FLUSS_FEHLER;
            }
            if (w->voraussetzung) {
                Prozedur *p = programm_prozedur(d->programm, w->voraussetzung);
                Wert *args[1];
                size_t n = 0;
                if (p && p->parameter.anzahl == 1) args[n++] = wert_kopie(b->wert);
                Wert *guard = rufe_prozedur(d, w->voraussetzung, args, n);
                if (!guard) return FLUSS_FEHLER;
                bool wahr = false;
                if (!wahrheit_streng(d, guard, &wahr)) return FLUSS_FEHLER;
                if (!wahr) {
                    deut_fehler(d, "zustand.uebergang_abgelehnt",
                                "Die Voraussetzung „%s“ ist nicht erfüllt.",
                                w->voraussetzung);
                    return FLUSS_FEHLER;
                }
            }
            if (w->austritt) {
                Fluss af = fuehre_block(d, w->austritt, ergebnis);
                if (af != FLUSS_WEITER) {
                    if (af == FLUSS_ERGEBNIS) {
                        deut_fehler(d, "intern.fehler",
                                    "Ergebnis in einem Austrittsblock.");
                    }
                    return FLUSS_FEHLER;
                }
            }
            if (w->ausfuehren) {
                Prozedur *p = programm_prozedur(d->programm, w->ausfuehren);
                Wert *args[1];
                size_t n = 0;
                if (p && p->parameter.anzahl == 1) args[n++] = wert_kopie(b->wert);
                if (!rufe_prozedur(d, w->ausfuehren, args, n)) return FLUSS_FEHLER;
            }
            if (w->eintritt) {
                Fluss ef = fuehre_block(d, w->eintritt, ergebnis);
                if (ef != FLUSS_WEITER) {
                    if (ef == FLUSS_ERGEBNIS) {
                        deut_fehler(d, "intern.fehler",
                                    "Ergebnis in einem Eintrittsblock.");
                    }
                    return FLUSS_FEHLER;
                }
            }
            b->wert->u.zustand.zustand = xstrdup(a->u.uebergang.nach);
            if (b->typ && b->typ->art == TYP_ZUSTAND) {
                b->typ = typ_zustand(werk, a->u.uebergang.nach);
            }
            return FLUSS_WEITER;
        }
        case S_AUSDRUCK: {
            Wert *w = NULL;
            if (!werte(d, a->u.ausdruck, &w)) return FLUSS_FEHLER;
            return FLUSS_WEITER;
        }
    }
    deut_fehler(d, "intern.fehler", "Unbekannte Anweisung.");
    return FLUSS_FEHLER;
}

static Fluss fuehre_anweisungen(Deuter *d, AnweisungListe *liste, Wert **ergebnis) {
    for (size_t i = 0; i < liste->anzahl; i++) {
        Fluss f = fuehre_anweisung(d, liste->daten[i], ergebnis);
        if (f != FLUSS_WEITER) return f;
    }
    return FLUSS_WEITER;
}

static Fluss fuehre_block(Deuter *d, Block *block, Wert **ergebnis) {
    ebene_oeffnen(d);
    Fluss f = fuehre_anweisungen(d, &block->anweisungen, ergebnis);
    ebene_schliessen(d);
    return f;
}

/* ------------------------------------------------------------------ */
/* Prozeduren und Verträge                                            */
/* ------------------------------------------------------------------ */

static bool pruefe_invarianten_regeln(Deuter *d, Prozedur *p) {
    for (size_t i = 0; i < p->vertrag.anzahl; i++) {
        if (p->vertrag.daten[i].art != INVARIANTE) continue;
        Wert *w = NULL;
        if (!werte(d, p->vertrag.daten[i].ausdruck, &w)) return false;
        bool wahr = false;
        if (!wahrheit_streng(d, w, &wahr)) return false;
        if (!wahr) {
            deut_fehler(d, "vertrag.invariante",
                        "Die Invariante von „%s“ ist verletzt.", p->name);
            return false;
        }
    }
    return true;
}

static bool pruefe_nachbedingungen(Deuter *d, Prozedur *p) {
    for (size_t i = 0; i < p->vertrag.anzahl; i++) {
        if (p->vertrag.daten[i].art != NACHBEDINGUNG) continue;
        Wert *w = NULL;
        if (!werte(d, p->vertrag.daten[i].ausdruck, &w)) return false;
        bool wahr = false;
        if (!wahrheit_streng(d, w, &wahr)) return false;
        if (!wahr) {
            deut_fehler(d, "vertrag.nachbedingung",
                        "Die Nachbedingung von „%s“ ist verletzt.", p->name);
            return false;
        }
    }
    return true;
}

static bool pruefe_vorbedingungen(Deuter *d, Prozedur *p) {
    for (size_t i = 0; i < p->vertrag.anzahl; i++) {
        if (p->vertrag.daten[i].art != VORBEDINGUNG) continue;
        Wert *w = NULL;
        if (!werte(d, p->vertrag.daten[i].ausdruck, &w)) return false;
        bool wahr = false;
        if (!wahrheit_streng(d, w, &wahr)) return false;
        if (!wahr) {
            deut_fehler(d, "vertrag.vorbedingung",
                        "Die Vorbedingung von „%s“ ist verletzt.", p->name);
            return false;
        }
    }
    return true;
}

static Wert *rufe_prozedur(Deuter *d, const char *name, Wert **argumente,
                           size_t anzahl) {
    Prozedur *p = programm_prozedur(d->programm, name);
    if (!p) {
        deut_fehler(d, "intern.fehler", "Prozedur „%s“ fehlt.", name);
        return NULL;
    }
    if (p->parameter.anzahl != anzahl) {
        deut_fehler(d, "intern.fehler",
                    "Prozedur „%s“: falsche Argumentzahl (%zu statt %zu).",
                    name, anzahl, p->parameter.anzahl);
        return NULL;
    }
    if (d->tiefe >= 1024) {
        deut_fehler(d, "laufzeit.rekursionstiefe",
                    "Die maximale Aufruftiefe von 1024 wurde überschritten.");
        return NULL;
    }
    d->tiefe++;
    Ebene *alte = d->ebene;
    d->ebene = ebene_neu(NULL);
    for (size_t i = 0; i < anzahl; i++) {
        if (!binden(d, p->parameter.daten[i].name, argumente[i],
                    p->parameter.daten[i].typ, false)) {
            d->ebene = alte;
            d->tiefe--;
            return NULL;
        }
    }
    Wert *ergebnis = NULL;
    bool ok = pruefe_vorbedingungen(d, p);
    Fluss f = FLUSS_WEITER;
    if (ok) f = fuehre_block(d, p->rumpf, &ergebnis);
    if (ok && f == FLUSS_WEITER) {
        if (p->ergebnis) {
            deut_fehler(d, "laufzeit.ergebnis_fehlt",
                        "Die Prozedur „%s“ hat kein Ergebnis geliefert.", name);
            ok = false;
        } else {
            ergebnis = wert_nichts();
        }
    }
    if (ok && f == FLUSS_FEHLER) ok = false;
    if (ok && f == FLUSS_ERGEBNIS) {
        ok = pruefe_invarianten_regeln(d, p) && pruefe_nachbedingungen(d, p);
    } else if (ok && f == FLUSS_WEITER) {
        ok = pruefe_invarianten_regeln(d, p);
    }
    d->ebene = alte;
    d->tiefe--;
    if (!ok) return NULL;
    return ergebnis ? ergebnis : wert_nichts();
}

static double jetzt_sekunden(void);
#define SITZUNG_DAUER 28800.0

/* ------------------------------------------------------------------ */
/* Tabellenspeicher (prozesslokal, ohne JSON-Datei)                    */
/* ------------------------------------------------------------------ */

static TabelleSpeicher *tabellen_speicher_finden(Deuter *d, Tabelle *t) {
    for (size_t i = 0; i < d->speicher->anzahl; i++) {
        if (d->speicher->daten[i].tabelle == t) return &d->speicher->daten[i];
    }
    if (d->speicher->anzahl == d->speicher->kapazitaet) {
        d->speicher->kapazitaet = d->speicher->kapazitaet
            ? d->speicher->kapazitaet * 2 : 8;
        d->speicher->daten = xrealloc(d->speicher->daten,
                                      d->speicher->kapazitaet * sizeof(TabelleSpeicher));
    }
    TabelleSpeicher *neu = &d->speicher->daten[d->speicher->anzahl++];
    memset(neu, 0, sizeof *neu);
    neu->tabelle = t;
    return neu;
}

static const char *text_argument(Deuter *d, Wert **args, size_t n, size_t i) {
    if (i >= n || !args[i] || args[i]->art != WERT_SCHRIFT) {
        deut_fehler(d, "intern.fehler", "Textargument %zu erwartet.", i + 1);
        return NULL;
    }
    return args[i]->u.schrift;
}

static Tabelle *tabelle_argument(Deuter *d, Wert **args, size_t n) {
    const char *name = text_argument(d, args, n, 0);
    if (!name) return NULL;
    Tabelle *t = programm_tabelle(d->programm, name);
    if (!t) {
        deut_fehler(d, "datenbank.tabelle",
                    "Die Tabelle „%s“ ist nicht deklariert.", name);
        return NULL;
    }
    return t;
}

static bool feld_gleich(Wert *a, const char *aname, Wert *b, const char *bname) {
    Wert *x = wert_feld(a, aname);
    Wert *y = wert_feld(b, bname);
    if (!x || !y) return false;
    return wert_gleich(x, y);
}

static bool zeile_schluessel_gleich(Tabelle *t, Wert *a, Wert *b) {
    size_t keys = 0;
    for (size_t i = 0; i < t->felder.anzahl; i++) {
        if (!t->felder.daten[i].schluessel) continue;
        keys++;
        if (!feld_gleich(a, t->felder.daten[i].name, b, t->felder.daten[i].name)) {
            return false;
        }
    }
    return keys > 0;
}

static bool zeile_schluessel_gleich_wert(Tabelle *t, Wert *zeile, Wert *schluessel,
                                         Tabellenfeld *feld) {
    (void)t;
    Wert *x = wert_feld(zeile, feld->name);
    if (!x || !schluessel) return false;
    return wert_gleich(x, schluessel);
}

static bool tabelle_pruefen_zeile(Deuter *d, Tabelle *t, Wert *wert) {
    if (!wert || wert->art != WERT_STRUKTUR) {
        deut_fehler(d, "datenbank.wert",
                    "Für „%s“ wird ein Strukturwert erwartet.", t->name);
        return false;
    }
    for (size_t i = 0; i < t->felder.anzahl; i++) {
        Tabellenfeld *f = &t->felder.daten[i];
        if (!wert_feld(wert, f->name) && !f->optional) {
            deut_fehler(d, "datenbank.feld",
                        "Beim Schreiben in „%s“ fehlt das Feld „%s“.",
                        t->name, f->name);
            return false;
        }
    }
    return true;
}

static bool tabelle_eindeutig(Deuter *d, TabelleSpeicher *ts, Wert *wert,
                              size_t ignorieren) {
    for (size_t i = 0; i < ts->anzahl; i++) {
        if (i == ignorieren) continue;
        for (size_t k = 0; k < ts->tabelle->felder.anzahl; k++) {
            Tabellenfeld *f = &ts->tabelle->felder.daten[k];
            if (!f->schluessel && !f->eindeutig) continue;
            Wert *a = wert_feld(wert, f->name);
            Wert *b = wert_feld(ts->zeilen[i].wert, f->name);
            if (a && b && wert_gleich(a, b)) {
                deut_fehler(d, "datenbank.fehler",
                            "Ein Datensatz mit diesem Schlüssel ist in „%s“ "
                            "bereits vorhanden.", ts->tabelle->name);
                return false;
            }
        }
    }
    return true;
}

static bool zeile_enthaelt(Wert *zeile, Tabelle *t, const char *begriff) {
    char *klein = utf8_klein(begriff);
    for (size_t i = 0; i < t->felder.anzahl; i++) {
        Tabellenfeld *f = &t->felder.daten[i];
        if (f->typ->art != TYP_SCHRIFT && f->typ->art != TYP_GANZZAHL &&
            f->typ->art != TYP_DEZIMALZAHL) {
            continue;
        }
        Wert *w = wert_feld(zeile, f->name);
        if (!w) continue;
        char *text = wert_text(w);
        char *text_klein = utf8_klein(text);
        bool treffer = strstr(text_klein, klein) != NULL;
        if (treffer) return true;
    }
    return false;
}

static int zeilen_vergleich(const void *a, const void *b) {
    Zeile *x = *(Zeile *const *)a;
    Zeile *y = *(Zeile *const *)b;
    if (x->wert->u.struktur.anzahl == 0) return 0;
    if (y->wert->u.struktur.anzahl == 0) return 0;
    char *tx = wert_text(x->wert->u.struktur.felder[0].wert);
    char *ty = wert_text(y->wert->u.struktur.felder[0].wert);
    return strcmp(tx, ty);
}

static Wert *zeilen_als_folge(TabelleSpeicher *ts, bool (*filter)(Wert *, Tabelle *, const char *),
                              const char *begriff) {
    Zeile **auswahl = xmalloc(ts->anzahl * sizeof(Zeile *));
    size_t n = 0;
    for (size_t i = 0; i < ts->anzahl; i++) {
        if (!filter || filter(ts->zeilen[i].wert, ts->tabelle, begriff)) {
            auswahl[n++] = &ts->zeilen[i];
        }
    }
    qsort(auswahl, n, sizeof(Zeile *), zeilen_vergleich);
    Wert *folge = wert_folge();
    for (size_t i = 0; i < n; i++) {
        wert_folge_anfuegen(folge, wert_kopie(auswahl[i]->wert));
    }
    return folge;
}

static long long zeile_finden(TabelleSpeicher *ts, Wert *wert) {
    for (size_t i = 0; i < ts->anzahl; i++) {
        if (zeile_schluessel_gleich(ts->tabelle, ts->zeilen[i].wert, wert)) {
            return (long long)i;
        }
    }
    return -1;
}

static Wert *speicher_builtin(Deuter *d, const char *name, Wert **args, size_t n) {
    Tabelle *t = tabelle_argument(d, args, n);
    if (!t) return NULL;
    TabelleSpeicher *ts = tabellen_speicher_finden(d, t);
    if (strcmp(name, "speicher_alle") == 0) {
        return zeilen_als_folge(ts, NULL, NULL);
    }
    if (strcmp(name, "speicher_suchen") == 0) {
        const char *begriff = text_argument(d, args, n, 1);
        if (!begriff) return NULL;
        return zeilen_als_folge(ts, zeile_enthaelt, begriff);
    }
    if (strcmp(name, "speicher_anlegen") == 0) {
        if (n < 2 || !args[1] || args[1]->art != WERT_STRUKTUR) {
            deut_fehler(d, "datenbank.wert", "Ein Strukturwert wird erwartet.");
            return NULL;
        }
        if (!tabelle_pruefen_zeile(d, t, args[1])) return NULL;
        if (!tabelle_eindeutig(d, ts, args[1], (size_t)-1)) return NULL;
        if (ts->anzahl == ts->kapazitaet) {
            ts->kapazitaet = ts->kapazitaet ? ts->kapazitaet * 2 : 8;
            ts->zeilen = xrealloc(ts->zeilen, ts->kapazitaet * sizeof(Zeile));
        }
        ts->zeilen[ts->anzahl].wert = wert_kopie(args[1]);
        ts->zeilen[ts->anzahl].version = 0;
        ts->anzahl++;
        d->speicher_geaendert = true;
        return wert_kopie(args[1]);
    }
    if (strcmp(name, "speicher_aktualisieren") == 0 ||
        strcmp(name, "speicher_aktualisieren_versioniert") == 0) {
        if (n < 2 || !args[1] || args[1]->art != WERT_STRUKTUR) {
            deut_fehler(d, "datenbank.wert", "Ein Strukturwert wird erwartet.");
            return NULL;
        }
        if (!tabelle_pruefen_zeile(d, t, args[1])) return NULL;
        long long i = zeile_finden(ts, args[1]);
        if (i < 0) {
            deut_fehler(d, "datenbank.fehler",
                        "Der Datensatz existiert in „%s“ nicht.", t->name);
            return NULL;
        }
        if (!tabelle_eindeutig(d, ts, args[1], (size_t)i)) return NULL;
        if (strcmp(name, "speicher_aktualisieren_versioniert") == 0) {
            if (n < 3 || !args[2] || args[2]->art != WERT_GANZZAHL) {
                deut_fehler(d, "intern.fehler", "Erwartete Version fehlt.");
                return NULL;
            }
            if (args[2]->u.ganzzahl != ts->zeilen[i].version) {
                deut_fehler(d, "datenbank.konflikt",
                            "Der Datensatz wurde inzwischen verändert "
                            "(erwartet %lld, aktuell %lld).",
                            (long long)args[2]->u.ganzzahl,
                            (long long)ts->zeilen[i].version);
                return NULL;
            }
        }
        for (size_t k = 0; k < t->felder.anzahl; k++) {
            Tabellenfeld *f = &t->felder.daten[k];
            if (f->schluessel) continue;
            Wert *w = wert_feld(args[1], f->name);
            if (w) {
                wert_struktur_setzen(ts->zeilen[i].wert, f->name, wert_kopie(w));
            }
        }
        ts->zeilen[i].version++;
        d->speicher_geaendert = true;
        return wert_kopie(ts->zeilen[i].wert);
    }
    if (strcmp(name, "speicher_löschen") == 0) {
        if (n < 2 || !args[1]) {
            deut_fehler(d, "intern.fehler", "Schlüsselwert fehlt.");
            return NULL;
        }
        Tabellenfeld *key = NULL;
        for (size_t k = 0; k < t->felder.anzahl; k++) {
            if (t->felder.daten[k].schluessel) {
                if (key) {
                    deut_fehler(d, "datenbank.fehler",
                                "Löschen unterstützt genau einen Schlüssel.");
                    return NULL;
                }
                key = &t->felder.daten[k];
            }
        }
        if (!key) {
            deut_fehler(d, "datenbank.fehler",
                        "Tabelle „%s“ hat keinen Schlüssel.", t->name);
            return NULL;
        }
        for (size_t i = 0; i < ts->anzahl; i++) {
            if (zeile_schluessel_gleich_wert(t, ts->zeilen[i].wert, args[1], key)) {
                for (size_t k = i + 1; k < ts->anzahl; k++) {
                    ts->zeilen[k - 1] = ts->zeilen[k];
                }
                ts->anzahl--;
                d->speicher_geaendert = true;
                return wert_wahrheit(true);
            }
        }
        return wert_wahrheit(false);
    }
    if (strcmp(name, "speicher_version") == 0) {
        if (n < 2 || !args[1]) {
            deut_fehler(d, "intern.fehler", "Schlüsselwert fehlt.");
            return NULL;
        }
        Tabellenfeld *key = NULL;
        for (size_t k = 0; k < t->felder.anzahl; k++) {
            if (t->felder.daten[k].schluessel) {
                if (key) {
                    deut_fehler(d, "datenbank.fehler",
                                "Versionsabfrage unterstützt genau einen Schlüssel.");
                    return NULL;
                }
                key = &t->felder.daten[k];
            }
        }
        if (!key) {
            deut_fehler(d, "datenbank.fehler",
                        "Tabelle „%s“ hat keinen Schlüssel.", t->name);
            return NULL;
        }
        for (size_t i = 0; i < ts->anzahl; i++) {
            if (zeile_schluessel_gleich_wert(t, ts->zeilen[i].wert, args[1], key)) {
                return wert_ganzzahl(ts->zeilen[i].version);
            }
        }
        deut_fehler(d, "datenbank.fehler",
                    "Der Datensatz existiert in „%s“ nicht.", t->name);
        return NULL;
    }
    deut_fehler(d, "intern.fehler", "Unbekannte Speicheroperation „%s“.", name);
    return NULL;
}

/* ------------------------------------------------------------------ */
/* SHA-256 (nur für kennwort_hash / kennwort_prüfen)                  */
/* ------------------------------------------------------------------ */

typedef struct {
    uint32_t zustand[8];
    uint64_t bits;
    unsigned char puffer[64];
    size_t benutzt;
} Sha256;

static uint32_t sha_rotr(uint32_t x, uint32_t n) {
    return (x >> n) | (x << (32 - n));
}

static void sha_block(Sha256 *s, const unsigned char *block) {
    static const uint32_t k[64] = {
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5,
        0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
        0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
        0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5,
        0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2
    };
    uint32_t w[64];
    for (int i = 0; i < 16; i++) {
        w[i] = ((uint32_t)block[i * 4] << 24) |
               ((uint32_t)block[i * 4 + 1] << 16) |
               ((uint32_t)block[i * 4 + 2] << 8) |
               (uint32_t)block[i * 4 + 3];
    }
    for (int i = 16; i < 64; i++) {
        uint32_t s0 = sha_rotr(w[i - 15], 7) ^ sha_rotr(w[i - 15], 18) ^ (w[i - 15] >> 3);
        uint32_t s1 = sha_rotr(w[i - 2], 17) ^ sha_rotr(w[i - 2], 19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }
    uint32_t a = s->zustand[0], b = s->zustand[1], c = s->zustand[2], d0 = s->zustand[3];
    uint32_t e = s->zustand[4], f = s->zustand[5], g = s->zustand[6], h = s->zustand[7];
    for (int i = 0; i < 64; i++) {
        uint32_t s1 = sha_rotr(e, 6) ^ sha_rotr(e, 11) ^ sha_rotr(e, 25);
        uint32_t ch = (e & f) ^ (~e & g);
        uint32_t t1 = h + s1 + ch + k[i] + w[i];
        uint32_t s0 = sha_rotr(a, 2) ^ sha_rotr(a, 13) ^ sha_rotr(a, 22);
        uint32_t maj = (a & b) ^ (a & c) ^ (b & c);
        uint32_t t2 = s0 + maj;
        h = g; g = f; f = e; e = d0 + t1;
        d0 = c; c = b; b = a; a = t1 + t2;
    }
    s->zustand[0] += a; s->zustand[1] += b; s->zustand[2] += c; s->zustand[3] += d0;
    s->zustand[4] += e; s->zustand[5] += f; s->zustand[6] += g; s->zustand[7] += h;
}

static void sha_start(Sha256 *s) {
    s->zustand[0] = 0x6a09e667; s->zustand[1] = 0xbb67ae85;
    s->zustand[2] = 0x3c6ef372; s->zustand[3] = 0xa54ff53a;
    s->zustand[4] = 0x510e527f; s->zustand[5] = 0x9b05688c;
    s->zustand[6] = 0x1f83d9ab; s->zustand[7] = 0x5be0cd19;
    s->bits = 0;
    s->benutzt = 0;
}

static void sha_update(Sha256 *s, const unsigned char *daten, size_t laenge) {
    s->bits += (uint64_t)laenge * 8;
    while (laenge > 0) {
        size_t platz = 64 - s->benutzt;
        size_t n = laenge < platz ? laenge : platz;
        memcpy(s->puffer + s->benutzt, daten, n);
        s->benutzt += n;
        daten += n;
        laenge -= n;
        if (s->benutzt == 64) {
            sha_block(s, s->puffer);
            s->benutzt = 0;
        }
    }
}

static void sha_ende(Sha256 *s, unsigned char ausgabe[32]) {
    uint64_t bits = s->bits;
    unsigned char eins = 0x80;
    sha_update(s, &eins, 1);
    unsigned char null = 0;
    while (s->benutzt != 56) sha_update(s, &null, 1);
    unsigned char laenge[8];
    for (int i = 0; i < 8; i++) laenge[i] = (unsigned char)(bits >> (56 - i * 8));
    sha_update(s, laenge, 8);
    for (int i = 0; i < 8; i++) {
        ausgabe[i * 4] = (unsigned char)(s->zustand[i] >> 24);
        ausgabe[i * 4 + 1] = (unsigned char)(s->zustand[i] >> 16);
        ausgabe[i * 4 + 2] = (unsigned char)(s->zustand[i] >> 8);
        ausgabe[i * 4 + 3] = (unsigned char)(s->zustand[i]);
    }
}

static char *hex_text(const unsigned char *daten, size_t laenge) {
    static const char *ziffern = "0123456789abcdef";
    char *text = xmalloc(laenge * 2 + 1);
    for (size_t i = 0; i < laenge; i++) {
        text[i * 2] = ziffern[daten[i] >> 4];
        text[i * 2 + 1] = ziffern[daten[i] & 15];
    }
    text[laenge * 2] = '\0';
    return text;
}

static uint64_t zufallszahl(Deuter *d) {
    uint64_t x = d->zufall;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    d->zufall = x;
    return x;
}

static char *zufalls_hex(Deuter *d, size_t bytes) {
    unsigned char puffer[64];
    if (bytes > sizeof puffer) bytes = sizeof puffer;
    for (size_t i = 0; i < bytes; i++) puffer[i] = (unsigned char)(zufallszahl(d) & 0xff);
    return hex_text(puffer, bytes);
}

static char *kennwort_hashen(Deuter *d, const char *klar) {
    char *salz = zufalls_hex(d, 16);
    Sha256 s;
    sha_start(&s);
    sha_update(&s, (const unsigned char *)salz, strlen(salz));
    sha_update(&s, (const unsigned char *)klar, strlen(klar));
    unsigned char h[32];
    sha_ende(&s, h);
    char *hex = hex_text(h, 32);
    return xasprintf("%s$%s", salz, hex);
}

static bool kennwort_pruefen(const char *klar, const char *gespeichert) {
    const char *dollar = strchr(gespeichert, '$');
    if (!dollar) return false;
    size_t salz_laenge = (size_t)(dollar - gespeichert);
    Sha256 s;
    sha_start(&s);
    sha_update(&s, (const unsigned char *)gespeichert, salz_laenge);
    sha_update(&s, (const unsigned char *)klar, strlen(klar));
    unsigned char h[32];
    sha_ende(&s, h);
    char *hex = hex_text(h, 32);
    return strcmp(hex, dollar + 1) == 0;
}

/* ------------------------------------------------------------------ */
/* Dateisystem und kleine Helfer                                      */
/* ------------------------------------------------------------------ */

static void eltern_anlegen(const char *pfad) {
    char *kopie = xstrdup(pfad);
    for (char *p = kopie + 1; *p; p++) {
        if (*p == '/') {
            *p = '\0';
            if (*kopie) mkdir(kopie, 0777);
            *p = '/';
        }
    }
}

static char *datei_lesen_inhalt(const char *pfad) {
    FILE *f = fopen(pfad, "rb");
    if (!f) return NULL;
    Puffer p;
    puffer_neu(&p);
    char block[8192];
    size_t n;
    while ((n = fread(block, 1, sizeof block, f)) > 0) {
        puffer_textlaenge(&p, block, n);
    }
    fclose(f);
    return puffer_fertig(&p);
}

static bool datei_schreiben_inhalt(const char *pfad, const char *text, bool anfuegen) {
    eltern_anlegen(pfad);
    FILE *f = fopen(pfad, anfuegen ? "ab" : "wb");
    if (!f) return false;
    size_t len = strlen(text);
    bool ok = fwrite(text, 1, len, f) == len;
    fclose(f);
    return ok;
}

static int namen_vergleich(const void *a, const void *b) {
    return strcmp(*(char *const *)a, *(char *const *)b);
}

static Wert *verzeichnis_liste(const char *pfad) {
    DIR *dir = opendir(pfad);
    if (!dir) return NULL;
    char **namen = NULL;
    size_t anzahl = 0, kapazitaet = 0;
    struct dirent *eintrag;
    while ((eintrag = readdir(dir)) != NULL) {
        if (anzahl == kapazitaet) {
            kapazitaet = kapazitaet ? kapazitaet * 2 : 16;
            namen = xrealloc(namen, kapazitaet * sizeof(char *));
        }
        namen[anzahl++] = xstrdup(eintrag->d_name);
    }
    closedir(dir);
    qsort(namen, anzahl, sizeof(char *), namen_vergleich);
    Wert *folge = wert_folge();
    for (size_t i = 0; i < anzahl; i++) {
        wert_folge_anfuegen(folge, wert_schrift(namen[i]));
    }
    return folge;
}

static char *pfad_verbinden(const char *a, const char *b) {
    if (!b || !*b) return xstrdup(a);
    if (b[0] == '/') return xstrdup(b);
    size_t la = strlen(a);
    if (la == 0) return xstrdup(b);
    if (a[la - 1] == '/') return xasprintf("%s%s", a, b);
    return xasprintf("%s/%s", a, b);
}

static bool ganz_argument(Deuter *d, Wert **args, size_t n, size_t i, int64_t *ziel) {
    if (i >= n || !wert_als_ganzzahl(args[i], ziel)) {
        deut_fehler(d, "intern.fehler", "Ganzzahlargument %zu erwartet.", i + 1);
        return false;
    }
    return true;
}

static bool zahl_argument(Deuter *d, Wert **args, size_t n, size_t i, double *ziel) {
    if (i >= n) {
        deut_fehler(d, "intern.fehler", "Zahlenargument %zu erwartet.", i + 1);
        return false;
    }
    if (args[i]->art == WERT_GANZZAHL) {
        *ziel = (double)args[i]->u.ganzzahl;
        return true;
    }
    if (args[i]->art == WERT_DEZIMALZAHL) {
        *ziel = (double)args[i]->u.dezimalzahl / 10000.0;
        return true;
    }
    deut_fehler(d, "statistik.fehler", "Zahlen erwartet.");
    return false;
}

static bool folge_als_doubles(Deuter *d, Wert *w, double **daten, size_t *anzahl) {
    if (!w || w->art != WERT_FOLGE) {
        deut_fehler(d, "statistik.fehler", "Eine Folge wird erwartet.");
        return false;
    }
    double *werte = xmalloc(w->u.folge.anzahl * sizeof(double));
    for (size_t i = 0; i < w->u.folge.anzahl; i++) {
        if (!zahl_argument(d, w->u.folge.daten, w->u.folge.anzahl, i, &werte[i])) {
            return false;
        }
    }
    *daten = werte;
    *anzahl = w->u.folge.anzahl;
    return true;
}

static int double_vergleich(const void *a, const void *b) {
    double x = *(const double *)a;
    double y = *(const double *)b;
    return (x > y) - (x < y);
}

static double mittelwert_doubles(const double *x, size_t n) {
    double summe = 0;
    for (size_t i = 0; i < n; i++) summe += x[i];
    return summe / (double)n;
}

static Wert *dezimal_aus_double(double x) {
    i128 wert = (i128)llround(x * 10000.0);
    return wert_dezimal(wert);
}

/* ------------------------------------------------------------------ */
/* Standardbibliothek                                                 */
/* ------------------------------------------------------------------ */

static Wert *rufe_builtin(Deuter *d, const char *name, Wert **args, size_t n) {
    if (ist_speicher_builtin(name)) return speicher_builtin(d, name, args, n);

    if (strcmp(name, "länge") == 0) {
        if (n < 1) {
            deut_fehler(d, "intern.fehler", "länge: Argument fehlt.");
            return NULL;
        }
        if (args[0]->art == WERT_FOLGE) return wert_ganzzahl((int64_t)args[0]->u.folge.anzahl);
        if (args[0]->art == WERT_SCHRIFT) {
            return wert_ganzzahl((int64_t)utf8_zeichenzahl(args[0]->u.schrift));
        }
        deut_fehler(d, "intern.fehler", "länge: falscher Typ.");
        return NULL;
    }
    if (strcmp(name, "text") == 0) {
        return wert_schrift(n > 0 ? wert_text(args[0]) : "");
    }
    if (strcmp(name, "ganzzahl") == 0) {
        if (n < 1) return wert_ganzzahl(0);
        if (args[0]->art == WERT_GANZZAHL) return wert_ganzzahl(args[0]->u.ganzzahl);
        if (args[0]->art == WERT_DEZIMALZAHL) {
            return wert_ganzzahl((int64_t)(args[0]->u.dezimalzahl / 10000));
        }
        if (args[0]->art == WERT_SCHRIFT) {
            const char *s = args[0]->u.schrift;
            while (*s == ' ' || *s == '\t' || *s == '\n' || *s == '\r') s++;
            char *ende = NULL;
            errno = 0;
            long long wert = strtoll(s, &ende, 10);
            while (ende && (*ende == ' ' || *ende == '\t' || *ende == '\n' || *ende == '\r')) ende++;
            if (errno != 0 || !ende || *ende != '\0') {
                deut_fehler(d, "eingabe.ungueltig",
                            "„%s“ ist keine Ganzzahl.", args[0]->u.schrift);
                return NULL;
            }
            return wert_ganzzahl(wert);
        }
        deut_fehler(d, "intern.fehler", "ganzzahl: falscher Typ.");
        return NULL;
    }
    if (strcmp(name, "dezimal") == 0) {
        if (n < 1) return wert_dezimal(0);
        if (args[0]->art == WERT_DEZIMALZAHL) return wert_dezimal(args[0]->u.dezimalzahl);
        if (args[0]->art == WERT_GANZZAHL) {
            i128 x = (i128)args[0]->u.ganzzahl * 10000;
            return wert_dezimal(x);
        }
        if (args[0]->art == WERT_SCHRIFT) {
            char *text = xstrdup(args[0]->u.schrift);
            for (char *p = text; *p; p++) if (*p == '.') *p = ',';
            bool ok = false;
            i128 wert = dezimal_aus_text(text, &ok);
            if (!ok) {
                deut_fehler(d, "eingabe.ungueltig",
                            "„%s“ ist keine Dezimalzahl.", args[0]->u.schrift);
                return NULL;
            }
            return wert_dezimal(wert);
        }
        deut_fehler(d, "intern.fehler", "dezimal: falscher Typ.");
        return NULL;
    }
    if (strcmp(name, "abs") == 0) {
        if (n < 1) return wert_ganzzahl(0);
        if (args[0]->art == WERT_GANZZAHL) {
            if (args[0]->u.ganzzahl == INT64_MIN) {
                deut_fehler(d, "laufzeit.ueberlauf", "Überlauf bei abs.");
                return NULL;
            }
            return wert_ganzzahl(args[0]->u.ganzzahl < 0
                                 ? -args[0]->u.ganzzahl : args[0]->u.ganzzahl);
        }
        if (args[0]->art == WERT_DEZIMALZAHL) {
            i128 x = args[0]->u.dezimalzahl;
            return wert_dezimal(x < 0 ? -x : x);
        }
        deut_fehler(d, "intern.fehler", "abs: falscher Typ.");
        return NULL;
    }
    if (strcmp(name, "runde") == 0 || strcmp(name, "aufrunden") == 0 ||
        strcmp(name, "abrunden") == 0) {
        if (n < 1 || args[0]->art != WERT_DEZIMALZAHL) {
            deut_fehler(d, "intern.fehler", "Runden: Dezimalzahl erwartet.");
            return NULL;
        }
        i128 x = args[0]->u.dezimalzahl;
        bool negativ = x < 0;
        i128 abs = negativ ? -x : x;
        i128 ganz = abs / 10000;
        i128 rest = abs % 10000;
        i128 wert;
        if (strcmp(name, "aufrunden") == 0) {
            wert = rest > 0 ? ganz + 1 : ganz;
        } else if (strcmp(name, "abrunden") == 0) {
            wert = ganz;
        } else {
            wert = rest * 2 >= 10000 ? ganz + 1 : ganz;
        }
        return wert_ganzzahl((int64_t)(negativ ? -wert : wert));
    }
    if (strcmp(name, "wurzel") == 0) {
        double x = 0;
        if (!zahl_argument(d, args, n, 0, &x)) return NULL;
        if (x < 0) x = 0;
        return dezimal_aus_double(sqrt(x));
    }
    if (strcmp(name, "sinus") == 0) {
        double x = 0;
        if (!zahl_argument(d, args, n, 0, &x)) return NULL;
        return dezimal_aus_double(sin(x));
    }
    if (strcmp(name, "kosinus") == 0) {
        double x = 0;
        if (!zahl_argument(d, args, n, 0, &x)) return NULL;
        return dezimal_aus_double(cos(x));
    }
    if (strcmp(name, "zufall") == 0) {
        if (n == 0) return wert_ganzzahl((int64_t)(zufallszahl(d) & 0x7fffffffffffffffULL));
        int64_t a = 0, b = 1;
        if (!ganz_argument(d, args, n, 0, &a)) return NULL;
        if (n > 1 && !ganz_argument(d, args, n, 1, &b)) return NULL;
        if (b <= a) {
            deut_fehler(d, "eingabe.ungueltig",
                        "zufall: die Obergrenze muss größer als die "
                        "Untergrenze sein.");
            return NULL;
        }
        uint64_t spanne = (uint64_t)(b - a);
        return wert_ganzzahl(a + (int64_t)(zufallszahl(d) % spanne));
    }
    if (strcmp(name, "jetzt") == 0) {
        struct timespec ts;
        clock_gettime(CLOCK_REALTIME, &ts);
        return wert_zeitpunkt((int64_t)ts.tv_sec * 1000000 + ts.tv_nsec / 1000);
    }
    if (strcmp(name, "groß") == 0) {
        const char *s = text_argument(d, args, n, 0);
        if (!s) return NULL;
        return wert_schrift_uebernehmen(utf8_gross(s));
    }
    if (strcmp(name, "klein") == 0) {
        const char *s = text_argument(d, args, n, 0);
        if (!s) return NULL;
        return wert_schrift_uebernehmen(utf8_klein(s));
    }
    if (strcmp(name, "enthält") == 0) {
        const char *a = text_argument(d, args, n, 0);
        const char *b = text_argument(d, args, n, 1);
        if (!a || !b) return NULL;
        return wert_wahrheit(strstr(a, b) != NULL);
    }
    if (strcmp(name, "ersetzt") == 0) {
        const char *a = text_argument(d, args, n, 0);
        const char *b = text_argument(d, args, n, 1);
        const char *c = text_argument(d, args, n, 2);
        if (!a || !b || !c) return NULL;
        if (*b == '\0') return wert_schrift(a);
        Puffer p;
        puffer_neu(&p);
        const char *pos = a;
        size_t bl = strlen(b);
        while (*pos) {
            const char *treffer = strstr(pos, b);
            if (!treffer) {
                puffer_text(&p, pos);
                break;
            }
            puffer_textlaenge(&p, pos, (size_t)(treffer - pos));
            puffer_text(&p, c);
            pos = treffer + bl;
        }
        return wert_schrift_uebernehmen(puffer_fertig(&p));
    }
    if (strcmp(name, "teile") == 0) {
        const char *a = text_argument(d, args, n, 0);
        const char *b = text_argument(d, args, n, 1);
        if (!a || !b) return NULL;
        Wert *folge = wert_folge();
        if (*b == '\0') {
            for (size_t i = 0; i < utf8_zeichenzahl(a); i++) {
                wert_folge_anfuegen(folge, wert_schrift_uebernehmen(
                    utf8_zeichen_an(a, i)));
            }
            return folge;
        }
        size_t bl = strlen(b);
        const char *pos = a;
        for (;;) {
            const char *treffer = strstr(pos, b);
            if (!treffer) {
                wert_folge_anfuegen(folge, wert_schrift(pos));
                break;
            }
            wert_folge_anfuegen(folge, wert_schrift_uebernehmen(
                xstrndup(pos, (size_t)(treffer - pos))));
            pos = treffer + bl;
        }
        return folge;
    }
    if (strcmp(name, "teil") == 0) {
        const char *s = text_argument(d, args, n, 0);
        int64_t start = 0, len = 0;
        if (!s || !ganz_argument(d, args, n, 1, &start)) return NULL;
        if (n > 2 && !ganz_argument(d, args, n, 2, &len)) return NULL;
        if (start < 0) start = 0;
        if (len < 0) len = 0;
        Puffer p;
        puffer_neu(&p);
        size_t gesamt = utf8_zeichenzahl(s);
        for (size_t i = (size_t)start; i < gesamt && i < (size_t)(start + len); i++) {
            char *z = utf8_zeichen_an(s, i);
            puffer_text(&p, z);
        }
        return wert_schrift_uebernehmen(puffer_fertig(&p));
    }
    if (strcmp(name, "verbinde") == 0) {
        if (n < 1 || args[0]->art != WERT_FOLGE) {
            deut_fehler(d, "intern.fehler", "verbinde: Folge erwartet.");
            return NULL;
        }
        const char *sep = text_argument(d, args, n, 1);
        if (!sep) return NULL;
        Puffer p;
        puffer_neu(&p);
        for (size_t i = 0; i < args[0]->u.folge.anzahl; i++) {
            if (i) puffer_text(&p, sep);
            char *t = wert_text(args[0]->u.folge.daten[i]);
            puffer_text(&p, t);
        }
        return wert_schrift_uebernehmen(puffer_fertig(&p));
    }
    if (strcmp(name, "anfügen") == 0) {
        if (n < 1 || args[0]->art != WERT_FOLGE) {
            deut_fehler(d, "intern.fehler", "anfügen: Folge erwartet.");
            return NULL;
        }
        Wert *folge = wert_kopie(args[0]);
        if (n > 1) wert_folge_anfuegen(folge, wert_kopie(args[1]));
        return folge;
    }
    if (strcmp(name, "sortiert") == 0) {
        if (n < 1 || args[0]->art != WERT_FOLGE) {
            deut_fehler(d, "intern.fehler", "sortiert: Folge erwartet.");
            return NULL;
        }
        Wert *folge = wert_kopie(args[0]);
        /* Einfache Einfügesortierung nach Textdarstellung. */
        for (size_t i = 1; i < folge->u.folge.anzahl; i++) {
            Wert *x = folge->u.folge.daten[i];
            size_t j = i;
            while (j > 0) {
                char *a = wert_text(folge->u.folge.daten[j - 1]);
                char *b = wert_text(x);
                if (strcmp(a, b) <= 0) break;
                folge->u.folge.daten[j] = folge->u.folge.daten[j - 1];
                j--;
            }
            folge->u.folge.daten[j] = x;
        }
        return folge;
    }
    if (strcmp(name, "summe") == 0 || strcmp(name, "mittelwert") == 0 ||
        strcmp(name, "minimum") == 0 || strcmp(name, "maximum") == 0) {
        if (n < 1 || args[0]->art != WERT_FOLGE) {
            deut_fehler(d, "intern.fehler", "Statistik: Folge erwartet.");
            return NULL;
        }
        if (args[0]->u.folge.anzahl == 0) {
            deut_fehler(d, "eingabe.ungueltig", "Die Folge ist leer.");
            return NULL;
        }
        bool dezimal = false;
        for (size_t i = 0; i < args[0]->u.folge.anzahl; i++) {
            if (args[0]->u.folge.daten[i]->art == WERT_DEZIMALZAHL) dezimal = true;
        }
        if (dezimal) {
            i128 summe = 0;
            i128 min = 0, max = 0;
            bool erst = true;
            for (size_t i = 0; i < args[0]->u.folge.anzahl; i++) {
                i128 x;
                if (!als_dezimal(d, args[0]->u.folge.daten[i], &x)) return NULL;
                if (!dezimal_add(summe, x, &summe)) {
                    deut_fehler(d, "laufzeit.ueberlauf", "Dezimalüberlauf.");
                    return NULL;
                }
                if (erst) {
                    min = max = x;
                    erst = false;
                } else {
                    if (x < min) min = x;
                    if (x > max) max = x;
                }
            }
            if (strcmp(name, "summe") == 0) return wert_dezimal(summe);
            if (strcmp(name, "minimum") == 0) return wert_dezimal(min);
            if (strcmp(name, "maximum") == 0) return wert_dezimal(max);
            i128 anzahl = (i128)args[0]->u.folge.anzahl;
            i128 ergebnis;
            if (!dezimal_div(summe, anzahl * 10000, &ergebnis)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Dezimalüberlauf.");
                return NULL;
            }
            return wert_dezimal(ergebnis);
        }
        int64_t summe = 0, min = 0, max = 0;
        for (size_t i = 0; i < args[0]->u.folge.anzahl; i++) {
            int64_t x;
            if (!wert_als_ganzzahl(args[0]->u.folge.daten[i], &x)) {
                deut_fehler(d, "intern.fehler", "Statistik: Zahlen erwartet.");
                return NULL;
            }
            if (i == 0) min = max = x;
            if (x < min) min = x;
            if (x > max) max = x;
            if (__builtin_add_overflow(summe, x, &summe)) {
                deut_fehler(d, "laufzeit.ueberlauf", "Ganzzahlüberlauf.");
                return NULL;
            }
        }
        if (strcmp(name, "summe") == 0) return wert_ganzzahl(summe);
        if (strcmp(name, "minimum") == 0) return wert_ganzzahl(min);
        if (strcmp(name, "maximum") == 0) return wert_ganzzahl(max);
        return dezimal_aus_double((double)summe / (double)args[0]->u.folge.anzahl);
    }
    if (strcmp(name, "median") == 0) {
        double *x = NULL;
        size_t n2 = 0;
        if (n < 1 || !folge_als_doubles(d, args[0], &x, &n2)) return NULL;
        if (n2 == 0) {
            deut_fehler(d, "statistik.fehler", "Die Folge ist leer.");
            return NULL;
        }
        qsort(x, n2, sizeof(double), double_vergleich);
        double m = (n2 % 2 == 1) ? x[n2 / 2]
                                 : (x[n2 / 2 - 1] + x[n2 / 2]) / 2.0;
        return dezimal_aus_double(m);
    }
    if (strcmp(name, "standardabweichung") == 0) {
        double *x = NULL;
        size_t n2 = 0;
        if (n < 1 || !folge_als_doubles(d, args[0], &x, &n2)) return NULL;
        if (n2 < 2) {
            deut_fehler(d, "statistik.fehler",
                        "Die Standardabweichung benötigt mindestens zwei Werte.");
            return NULL;
        }
        double m = mittelwert_doubles(x, n2);
        double varianz = 0;
        for (size_t i = 0; i < n2; i++) varianz += (x[i] - m) * (x[i] - m);
        varianz /= (double)(n2 - 1);
        return dezimal_aus_double(sqrt(varianz));
    }
    if (strcmp(name, "korrelation") == 0 || strcmp(name, "lineare_regression") == 0) {
        double *x = NULL, *y = NULL;
        size_t nx = 0, ny = 0;
        if (n < 2 || !folge_als_doubles(d, args[0], &x, &nx) ||
            !folge_als_doubles(d, args[1], &y, &ny)) {
            return NULL;
        }
        if (nx != ny || nx < 2) {
            deut_fehler(d, "statistik.fehler",
                        "Es werden zwei gleich lange Folgen mit mindestens "
                        "zwei Werten benötigt.");
            return NULL;
        }
        double mx = mittelwert_doubles(x, nx);
        double my = mittelwert_doubles(y, ny);
        double zx = 0, zy = 0, nxy = 0;
        for (size_t i = 0; i < nx; i++) {
            zx += (x[i] - mx) * (x[i] - mx);
            zy += (y[i] - my) * (y[i] - my);
            nxy += (x[i] - mx) * (y[i] - my);
        }
        if (strcmp(name, "korrelation") == 0) {
            double nenner = sqrt(zx * zy);
            if (nenner == 0) {
                deut_fehler(d, "statistik.fehler",
                            "Die Korrelation ist für konstante Folgen nicht "
                            "definiert.");
                return NULL;
            }
            double r = nxy / nenner;
            if (r < -1) r = -1;
            if (r > 1) r = 1;
            return dezimal_aus_double(r);
        }
        if (zx == 0) {
            deut_fehler(d, "statistik.fehler",
                        "Die Regression ist für konstante x-Werte nicht definiert.");
            return NULL;
        }
        double steigung = nxy / zx;
        double achse = my - steigung * mx;
        Wert *folge = wert_folge();
        wert_folge_anfuegen(folge, dezimal_aus_double(steigung));
        wert_folge_anfuegen(folge, dezimal_aus_double(achse));
        return folge;
    }
    if (strcmp(name, "kennwort_hash") == 0) {
        const char *klar = text_argument(d, args, n, 0);
        if (!klar) return NULL;
        return wert_schrift_uebernehmen(kennwort_hashen(d, klar));
    }
    if (strcmp(name, "kennwort_prüfen") == 0) {
        const char *klar = text_argument(d, args, n, 0);
        const char *hash = text_argument(d, args, n, 1);
        if (!klar || !hash) return NULL;
        return wert_wahrheit(kennwort_pruefen(klar, hash));
    }
    if (strcmp(name, "sitzung_erzeugen") == 0) {
        const char *benutzer = text_argument(d, args, n, 0);
        const char *rolle = text_argument(d, args, n, 1);
        if (!benutzer || !rolle) return NULL;
        Sitzung s;
        s.token = zufalls_hex(d, 32);
        s.benutzer = xstrdup(benutzer);
        s.rolle = xstrdup(rolle);
        s.ablauf = jetzt_sekunden() + SITZUNG_DAUER;
        if (d->sitzungen.anzahl == d->sitzungen.kapazitaet) {
            d->sitzungen.kapazitaet = d->sitzungen.kapazitaet
                ? d->sitzungen.kapazitaet * 2 : 8;
            d->sitzungen.daten = xrealloc(d->sitzungen.daten,
                                          d->sitzungen.kapazitaet * sizeof(Sitzung));
        }
        d->sitzungen.daten[d->sitzungen.anzahl++] = s;
        return wert_schrift(s.token);
    }
    if (strcmp(name, "sitzung_prüfen") == 0 || strcmp(name, "sitzung_rolle") == 0) {
        const char *token = text_argument(d, args, n, 0);
        if (!token) return NULL;
        for (size_t i = 0; i < d->sitzungen.anzahl; i++) {
            if (d->sitzungen.daten[i].token &&
                strcmp(d->sitzungen.daten[i].token, token) == 0) {
                return wert_schrift(strcmp(name, "sitzung_rolle") == 0
                                    ? d->sitzungen.daten[i].rolle
                                    : d->sitzungen.daten[i].benutzer);
            }
        }
        deut_fehler(d, "berechtigung.sitzung",
                    "Die Sitzung ist ungültig oder abgelaufen.");
        return NULL;
    }
    if (strcmp(name, "sitzung_abmelden") == 0) {
        const char *token = text_argument(d, args, n, 0);
        if (!token) return NULL;
        for (size_t i = 0; i < d->sitzungen.anzahl; i++) {
            if (d->sitzungen.daten[i].token &&
                strcmp(d->sitzungen.daten[i].token, token) == 0) {
                d->sitzungen.daten[i].token = NULL;
            }
        }
        return wert_nichts();
    }
    if (strcmp(name, "datei_lesen") == 0) {
        const char *pfad = text_argument(d, args, n, 0);
        if (!pfad) return NULL;
        char *inhalt = datei_lesen_inhalt(pfad);
        if (!inhalt) {
            deut_fehler(d, "datei.fehler", "„%s“: %s", pfad, strerror(errno));
            return NULL;
        }
        return wert_schrift_uebernehmen(inhalt);
    }
    if (strcmp(name, "datei_schreiben") == 0 || strcmp(name, "datei_anfügen") == 0) {
        const char *pfad = text_argument(d, args, n, 0);
        const char *text = text_argument(d, args, n, 1);
        if (!pfad || !text) return NULL;
        if (!datei_schreiben_inhalt(pfad, text, strcmp(name, "datei_anfügen") == 0)) {
            deut_fehler(d, "datei.fehler", "„%s“: %s", pfad, strerror(errno));
            return NULL;
        }
        return wert_nichts();
    }
    if (strcmp(name, "datei_existiert") == 0) {
        const char *pfad = text_argument(d, args, n, 0);
        if (!pfad) return NULL;
        return wert_wahrheit(access(pfad, F_OK) == 0);
    }
    if (strcmp(name, "datei_löschen") == 0) {
        const char *pfad = text_argument(d, args, n, 0);
        if (!pfad) return NULL;
        if (remove(pfad) != 0) {
            deut_fehler(d, "datei.fehler", "„%s“: %s", pfad, strerror(errno));
            return NULL;
        }
        return wert_wahrheit(true);
    }
    if (strcmp(name, "verzeichnis_anlegen") == 0) {
        const char *pfad = text_argument(d, args, n, 0);
        if (!pfad) return NULL;
        eltern_anlegen(pfad);
        if (mkdir(pfad, 0777) != 0 && errno != EEXIST) {
            deut_fehler(d, "datei.fehler", "„%s“: %s", pfad, strerror(errno));
            return NULL;
        }
        return wert_nichts();
    }
    if (strcmp(name, "verzeichnis_liste") == 0) {
        const char *pfad = text_argument(d, args, n, 0);
        if (!pfad) return NULL;
        Wert *folge = verzeichnis_liste(pfad);
        if (!folge) {
            deut_fehler(d, "datei.fehler", "„%s“: %s", pfad, strerror(errno));
            return NULL;
        }
        return folge;
    }
    if (strcmp(name, "pfad_verbinden") == 0) {
        const char *a = text_argument(d, args, n, 0);
        const char *b = text_argument(d, args, n, 1);
        if (!a || !b) return NULL;
        return wert_schrift_uebernehmen(pfad_verbinden(a, b));
    }
    if (strcmp(name, "zustand_name") == 0) {
        if (n < 1 || args[0]->art != WERT_ZUSTAND) {
            deut_fehler(d, "intern.fehler", "zustand_name: Zustand erwartet.");
            return NULL;
        }
        return wert_schrift(args[0]->u.zustand.zustand);
    }
    if (strcmp(name, "zustand_werk") == 0) {
        if (n < 1 || args[0]->art != WERT_ZUSTAND) {
            deut_fehler(d, "intern.fehler", "zustand_werk: Zustand erwartet.");
            return NULL;
        }
        return wert_schrift(args[0]->u.zustand.werk);
    }
    if (strcmp(name, "konflikt") == 0) {
        const char *text = text_argument(d, args, n, 0);
        if (!text) return NULL;
        deut_fehler(d, "datenbank.konflikt", "%s", text);
        return NULL;
    }
    if (strcmp(name, "warte") == 0) {
        int64_t ms = 0;
        if (n > 0 && !ganz_argument(d, args, n, 0, &ms)) return NULL;
        if (ms < 0) ms = 0;
        struct timespec ts;
        ts.tv_sec = ms / 1000;
        ts.tv_nsec = (ms % 1000) * 1000000;
        nanosleep(&ts, NULL);
        return wert_nichts();
    }
    if (strcmp(name, "http_anfrage") == 0) {
        const char *url = text_argument(d, args, n, 0);
        const char *rumpf = text_argument(d, args, n, 1);
        if (!url || !rumpf) return NULL;
        Json *anfrage = NULL;
        char meldung[512];
        if (!json_parse(rumpf, &anfrage, meldung, sizeof meldung)) {
            deut_fehler(d, "netzwerk.fehler", "Aufruf-JSON ungültig: %s", meldung);
            return NULL;
        }
        Json *antwort = NULL;
        char fehlertext[512];
        int rc = http_aufruf(url, anfrage, &antwort, fehlertext, sizeof fehlertext,
                             10000);
        json_frei(anfrage);
        if (rc != 0) {
            deut_fehler(d, "netzwerk.fehler", "%s", fehlertext);
            return NULL;
        }
        char *text = json_schreiben(antwort, false);
        json_frei(antwort);
        return wert_schrift_uebernehmen(text);
    }
    if (strcmp(name, "http_anfrage_roh") == 0) {
        /* Alias ohne JSON-Prüfung: gibt die Antwort unverändert aus. */
        const char *url = text_argument(d, args, n, 0);
        const char *rumpf = text_argument(d, args, n, 1);
        if (!url || !rumpf) return NULL;
        Json *anfrage = json_string(rumpf);
        Json *antwort = NULL;
        char fehlertext[512];
        int rc = http_aufruf(url, anfrage, &antwort, fehlertext, sizeof fehlertext,
                             10000);
        if (rc != 0) {
            deut_fehler(d, "netzwerk.fehler", "%s", fehlertext);
            return NULL;
        }
        return wert_schrift_uebernehmen(json_schreiben(antwort, false));
    }
    if (strcmp(name, "modbus_lesen") == 0 ||
        strcmp(name, "modbus_schreiben") == 0 ||
        strcmp(name, "mqtt_veröffentlichen") == 0 ||
        strcmp(name, "mqtt_veroeffentlichen") == 0 ||
        strcmp(name, "mqtt_abonnieren") == 0 ||
        strcmp(name, "seriell_öffnen") == 0 || strcmp(name, "seriell_oeffnen") == 0 ||
        strcmp(name, "seriell_lesen") == 0 || strcmp(name, "seriell_schreiben") == 0 ||
        strcmp(name, "seriell_schließen") == 0 || strcmp(name, "seriell_schliessen") == 0) {
        deut_fehler(d, "schnittstelle.nicht_unterstuetzt",
                    "Die C-Ausführung enthält keinen Netzwerk-/Hardware-Client; "
                    "„%s“ ist hier nicht verfügbar.", name);
        return NULL;
    }
    deut_fehler(d, "namen.unbekannt",
                "Die eingebaute Funktion „%s“ ist nicht bekannt.", name);
    return NULL;
}

/* ------------------------------------------------------------------ */
/* Öffentliche Deuter-Schnittstelle                                   */
/* ------------------------------------------------------------------ */

static uint64_t seed_berechnen(void) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    uint64_t x = (uint64_t)ts.tv_sec * 1000000007ULL ^ (uint64_t)ts.tv_nsec;
    x ^= (uint64_t)getpid() << 32;
    if (x == 0) x = 0x9e3779b97f4a7c15ULL;
    return x;
}

Deuter *deuter_neu(Programm *programm) {
    Deuter *d = xmalloc(sizeof *d);
    memset(d, 0, sizeof *d);
    d->programm = programm;
    d->ebene = ebene_neu(NULL);
    d->still = false;
    d->zufall = seed_berechnen();
    d->tiefe = 0;
    d->speicher = xmalloc(sizeof *d->speicher);
    memset(d->speicher, 0, sizeof *d->speicher);
    return d;
}

void deuter_umgebung_zuruecksetzen(Deuter *d) {
    d->ebene = ebene_neu(NULL);
    fehler_loeschen(d);
}

void deuter_laufzeitfehler_uebernehmen(Deuter *d, Diagnose *fehler) {
    if (d->fehler.art[0]) {
        diagnose_setzen(fehler, d->programm->datei, 0, 0,
                        d->fehler.art, "%s", d->fehler.text);
    }
}

bool deuter_deute_werk_mit_neuer_umgebung(Deuter *d, const char *name,
                                          Diagnose *fehler) {
    Werk *w = programm_werk(d->programm, name);
    if (!w) {
        deut_fehler(d, "werk.unbekannt",
                    "Das Werk „%s“ ist nicht deklariert.", name);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    d->ebene = ebene_neu(NULL);
    fehler_loeschen(d);
    Wert *ergebnis = NULL;
    Fluss f = fuehre_block(d, w->rumpf, &ergebnis);
    if (f == FLUSS_FEHLER) {
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    return true;
}

bool deuter_deute_werk(Deuter *d, const char *name, Diagnose *fehler) {
    return deuter_deute_werk_mit_neuer_umgebung(d, name, fehler);
}

bool deuter_deute_erstes_werk(Deuter *d, Diagnose *fehler) {
    if (d->programm->werke_anzahl == 0) {
        deut_fehler(d, "werk.fehlt",
                    "Das Programm enthält kein Werk mit beginn-Block.");
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    return deuter_deute_werk(d, d->programm->werke[0]->name, fehler);
}

bool deuter_deute_anweisungen_offen(Deuter *d, AnweisungListe *anweisungen,
                                    Diagnose *fehler) {
    fehler_loeschen(d);
    Wert *ergebnis = NULL;
    Fluss f = fuehre_anweisungen(d, anweisungen, &ergebnis);
    if (f == FLUSS_FEHLER) {
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    return true;
}

bool deuter_deute_ausdruck(Deuter *d, Ausdruck *ausdruck, Wert **ergebnis,
                           Diagnose *fehler) {
    fehler_loeschen(d);
    if (!werte(d, ausdruck, ergebnis)) {
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    return true;
}

/* ------------------------------------------------------------------ */
/* Dienstzugang ausführen (Befehlszeile, ohne HTTP)                   */
/* ------------------------------------------------------------------ */


/* Wandelt einen Befehlszeilentext passend zum deklarierten Typ in JSON. */
static Json *json_aus_text(const char *text, const Typ *typ) {
    if (!text) return json_null();
    if (typ && typ->art == TYP_GANZZAHL) {
        char *ende = NULL;
        long long wert = strtoll(text, &ende, 10);
        if (ende && *ende == '\0' && ende != text) return json_int((int64_t)wert);
        return json_string(text);
    }
    if (typ && typ->art == TYP_DEZIMALZAHL) {
        char *kopie = xstrdup(text);
        for (char *q = kopie; *q; q++) if (*q == '.') *q = ',';
        bool ok = false;
        i128 d = dezimal_aus_text(kopie, &ok);
        if (ok) {
            char *kanonisch = dezimal_kanonisch(d);
            Json *j = json_string(kanonisch);
            return j;
        }
        return json_string(text);
    }
    if (typ && typ->art == TYP_WAHRHEITSWERT) {
        if (strcmp(text, "wahr") == 0 || strcmp(text, "true") == 0) return json_bool(true);
        if (strcmp(text, "falsch") == 0 || strcmp(text, "false") == 0) return json_bool(false);
        return json_string(text);
    }
    if (typ && typ->art == TYP_NICHTS) {
        if (strcmp(text, "nichts") == 0 || strcmp(text, "null") == 0) return json_null();
        return json_string(text);
    }
    if (text[0] == '{' || text[0] == '[') {
        Json *geparst = NULL;
        char meldung[256];
        if (json_parse(text, &geparst, meldung, sizeof meldung)) return geparst;
    }
    return json_string(text);
}

/* Direkter Zugangsaufruf aus der Befehlszeile: Parameter als Text. */
bool deuter_deute_zugang(Deuter *d, const char *dienstname, const char *zugangsname,
                         const char **namen, const char **werte, size_t anzahl,
                         Wert **ergebnis, Diagnose *fehler) {
    Dienst *dienst = programm_dienst(d->programm, dienstname);
    if (!dienst) {
        deut_fehler(d, "dienst.unbekannt",
                    "Der Dienst „%s“ ist nicht deklariert.", dienstname);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    Zugang *zugang = NULL;
    for (size_t i = 0; i < dienst->zugaenge.anzahl; i++) {
        if (strcmp(dienst->zugaenge.daten[i].name, zugangsname) == 0) {
            zugang = &dienst->zugaenge.daten[i];
            break;
        }
    }
    if (!zugang) {
        deut_fehler(d, "zugang.unbekannt",
                    "Der Zugang „%s“ ist im Dienst „%s“ nicht deklariert.",
                    zugangsname, dienstname);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    if (zugang->parameter.anzahl != anzahl) {
        deut_fehler(d, "eingabe.ungueltig",
                    "Der Zugang „%s“ erwartet %zu Argument(e), angegeben wurden %zu.",
                    zugangsname, zugang->parameter.anzahl, anzahl);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    Json *parameter = json_object();
    for (size_t i = 0; i < zugang->parameter.anzahl; i++) {
        const char *wert = NULL;
        for (size_t k = 0; k < anzahl; k++) {
            if (namen[k] && strcmp(namen[k], zugang->parameter.daten[i].name) == 0) {
                wert = werte[k];
                break;
            }
        }
        if (!wert) {
            deut_fehler(d, "eingabe.ungueltig",
                        "Für den Parameter „%s“ fehlt ein --argument.",
                        zugang->parameter.daten[i].name);
            json_frei(parameter);
            deuter_laufzeitfehler_uebernehmen(d, fehler);
            return false;
        }
        json_setzen(parameter, zugang->parameter.daten[i].name,
                    json_aus_text(wert, zugang->parameter.daten[i].typ));
    }
    /* In der Befehlszeile gilt die zuletzt erzeugte Sitzung. */
    const char *aktive_sitzung = NULL;
    for (size_t i = d->sitzungen.anzahl; i > 0; i--) {
        if (d->sitzungen.daten[i - 1].token) {
            aktive_sitzung = d->sitzungen.daten[i - 1].token;
            break;
        }
    }
    Json *ergebnis_json = NULL;
    bool ok = deuter_rufe_zugang_json(d, dienstname, zugangsname, parameter,
                                      aktive_sitzung, &ergebnis_json, fehler);
    json_frei(parameter);
    if (!ok) return false;
    Wert *wert = NULL;
    char meldung[512];
    if (!json_nach_wert(ergebnis_json, zugang->ergebnis, d->programm, &wert,
                        meldung, sizeof meldung)) {
        deut_fehler(d, "intern.fehler", "%s", meldung);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    *ergebnis = wert;
    return true;
}

/* ------------------------------------------------------------------ */
/* JSON ↔ Wert mit Typprüfung                                        */
/* ------------------------------------------------------------------ */

static const FeldListe *struktur_felder(const Programm *p, const char *name) {
    Struktur *s = programm_struktur(p, name);
    if (s) return &s->felder;
    return NULL;
}


Json *wert_nach_json(const Wert *wert, const Typ *typ, const Programm *programm) {
    if (!wert) return json_null();
    switch (wert->art) {
        case WERT_NICHTS:
            return json_null();
        case WERT_GANZZAHL:
            return json_int(wert->u.ganzzahl);
        case WERT_DEZIMALZAHL: {
            char *text = dezimal_kanonisch(wert->u.dezimalzahl);
            return json_string(text);
        }
        case WERT_WAHRHEIT:
            return json_bool(wert->u.wahrheit);
        case WERT_ZEITPUNKT:
            return json_int(wert->u.zeitpunkt);
        case WERT_SCHRIFT:
            return json_string(wert->u.schrift);
        case WERT_FOLGE: {
            Json *feld = json_array();
            const Typ *innen = typ && typ->art == TYP_FOLGE ? typ->innen : NULL;
            for (size_t i = 0; i < wert->u.folge.anzahl; i++) {
                json_anfuegen(feld, wert_nach_json(wert->u.folge.daten[i], innen,
                                                   programm));
            }
            return feld;
        }
        case WERT_PAAR: {
            Json *feld = json_array();
            json_anfuegen(feld, wert_nach_json(wert->u.paar.erstes,
                                               typ ? typ->a : NULL, programm));
            json_anfuegen(feld, wert_nach_json(wert->u.paar.zweites,
                                               typ ? typ->b : NULL, programm));
            return feld;
        }
        case WERT_STRUKTUR: {
            Json *objekt = json_object();
            const char *name = wert->u.struktur.typ;
            const FeldListe *sf = struktur_felder(programm, name);
            if (sf) {
                for (size_t i = 0; i < sf->anzahl; i++) {
                    const char *fn = sf->daten[i].name;
                    Wert *fw = wert_feld(wert, fn);
                    json_setzen(objekt, fn,
                                wert_nach_json(fw ? fw : NULL, sf->daten[i].typ,
                                               programm));
                }
            } else {
                Tabelle *t = programm_tabelle(programm, name);
                if (t) {
                    for (size_t i = 0; i < t->felder.anzahl; i++) {
                        const char *fn = t->felder.daten[i].name;
                        Wert *fw = wert_feld(wert, fn);
                        json_setzen(objekt, fn,
                                    wert_nach_json(fw ? fw : NULL,
                                                   t->felder.daten[i].typ, programm));
                    }
                } else {
                    for (size_t i = 0; i < wert->u.struktur.anzahl; i++) {
                        char *text = wert_text(wert->u.struktur.felder[i].wert);
                        json_setzen(objekt, wert->u.struktur.felder[i].name,
                                    json_string(text));
                    }
                }
            }
            return objekt;
        }
        case WERT_ZUSTAND: {
            Json *objekt = json_object();
            json_setzen(objekt, "zustand", json_string(wert->u.zustand.zustand));
            for (size_t i = 0; i < wert->u.zustand.anzahl; i++) {
                char *text = wert_text(wert->u.zustand.daten[i].wert);
                json_setzen(objekt, wert->u.zustand.daten[i].name, json_string(text));
            }
            return objekt;
        }
    }
    return json_null();
}

static bool json_fehler(char *fehler, size_t laenge, const char *format, ...) {
    if (fehler && laenge) {
        va_list ap;
        va_start(ap, format);
        vsnprintf(fehler, laenge, format, ap);
        va_end(ap);
    }
    return false;
}

static bool json_nach_wert_intern(const Json *roh, const Typ *typ,
                                  const Programm *programm, Wert **ziel,
                                  char *fehler, size_t fehler_laenge) {
    if (!roh || roh->art == J_NULL) {
        if (!typ || typ->art == TYP_NICHTS || typ->art == TYP_VIELLEICHT) {
            *ziel = wert_nichts();
            return true;
        }
        return json_fehler(fehler, fehler_laenge,
                           "null ist für diesen Typ nicht zulässig.");
    }
    if (!typ || typ->art == TYP_UNBEKANNT) {
        switch (roh->art) {
            case J_BOOL: *ziel = wert_wahrheit(roh->wahrheit); return true;
            case J_INT: *ziel = wert_ganzzahl(roh->ganz); return true;
            case J_REAL: *ziel = wert_dezimal((i128)llround(roh->real * 10000.0));
                return true;
            case J_STRING: *ziel = wert_schrift(roh->text); return true;
            case J_ARRAY: {
                Wert *f = wert_folge();
                for (size_t i = 0; i < roh->anzahl; i++) {
                    Wert *kind = NULL;
                    if (!json_nach_wert_intern(roh->elemente[i], NULL, programm,
                                               &kind, fehler, fehler_laenge)) {
                        return false;
                    }
                    wert_folge_anfuegen(f, kind);
                }
                *ziel = f;
                return true;
            }
            case J_OBJECT: {
                Wert *s = wert_struktur("");
                for (size_t i = 0; i < roh->felder_anzahl; i++) {
                    Wert *kind = NULL;
                    if (!json_nach_wert_intern(roh->werte[i], NULL, programm, &kind,
                                               fehler, fehler_laenge)) {
                        return false;
                    }
                    wert_struktur_setzen(s, roh->schluessel[i], kind);
                }
                *ziel = s;
                return true;
            }
            default:
                *ziel = wert_nichts();
                return true;
        }
    }
    switch (typ->art) {
        case TYP_GANZZAHL: {
            int64_t n;
            if (!json_als_int(roh, &n)) {
                return json_fehler(fehler, fehler_laenge, "Ganzzahl erwartet.");
            }
            *ziel = wert_ganzzahl(n);
            return true;
        }
        case TYP_DEZIMALZAHL: {
            if (roh->art == J_STRING) {
                char *text = xstrdup(roh->text);
                for (char *p = text; *p; p++) if (*p == '.') *p = ',';
                bool ok = false;
                i128 d = dezimal_aus_text(text, &ok);
                if (!ok) {
                    return json_fehler(fehler, fehler_laenge,
                                       "Dezimalzahl erwartet.");
                }
                *ziel = wert_dezimal(d);
                return true;
            }
            double x;
            if (json_als_double(roh, &x)) {
                *ziel = wert_dezimal((i128)llround(x * 10000.0));
                return true;
            }
            return json_fehler(fehler, fehler_laenge, "Dezimalzahl erwartet.");
        }
        case TYP_SCHRIFT:
            if (roh->art != J_STRING) {
                return json_fehler(fehler, fehler_laenge, "Schrift erwartet.");
            }
            *ziel = wert_schrift(roh->text);
            return true;
        case TYP_WAHRHEITSWERT:
            if (roh->art != J_BOOL) {
                return json_fehler(fehler, fehler_laenge, "Wahrheitswert erwartet.");
            }
            *ziel = wert_wahrheit(roh->wahrheit);
            return true;
        case TYP_ZEITPUNKT: {
            int64_t n;
            if (!json_als_int(roh, &n)) {
                return json_fehler(fehler, fehler_laenge, "Zeitpunkt erwartet.");
            }
            *ziel = wert_zeitpunkt(n);
            return true;
        }
        case TYP_NICHTS:
            *ziel = wert_nichts();
            return true;
        case TYP_FOLGE: {
            if (roh->art != J_ARRAY) {
                return json_fehler(fehler, fehler_laenge, "Folge erwartet.");
            }
            Wert *f = wert_folge();
            for (size_t i = 0; i < roh->anzahl; i++) {
                Wert *kind = NULL;
                if (!json_nach_wert_intern(roh->elemente[i], typ->innen, programm,
                                           &kind, fehler, fehler_laenge)) {
                    return false;
                }
                wert_folge_anfuegen(f, kind);
            }
            *ziel = f;
            return true;
        }
        case TYP_PAAR: {
            if (roh->art != J_ARRAY || roh->anzahl != 2) {
                return json_fehler(fehler, fehler_laenge,
                                   "Paar mit zwei Werten erwartet.");
            }
            Wert *a = NULL, *b = NULL;
            if (!json_nach_wert_intern(roh->elemente[0], typ->a, programm, &a,
                                       fehler, fehler_laenge) ||
                !json_nach_wert_intern(roh->elemente[1], typ->b, programm, &b,
                                       fehler, fehler_laenge)) {
                return false;
            }
            *ziel = wert_paar(a, b);
            return true;
        }
        case TYP_VIELLEICHT:
            return json_nach_wert_intern(roh, typ->innen, programm, ziel, fehler,
                                         fehler_laenge);
        case TYP_BENANNT: {
            const FeldListe *sf = struktur_felder(programm, typ->name);
            Tabelle *t = sf ? NULL : programm_tabelle(programm, typ->name);
            if (!sf && !t) {
                if (roh->art == J_OBJECT) {
                    Wert *s = wert_struktur(typ->name);
                    for (size_t i = 0; i < roh->felder_anzahl; i++) {
                        Wert *kind = NULL;
                        if (!json_nach_wert_intern(roh->werte[i], NULL, programm,
                                                   &kind, fehler, fehler_laenge)) {
                            return false;
                        }
                        wert_struktur_setzen(s, roh->schluessel[i], kind);
                    }
                    *ziel = s;
                    return true;
                }
                return json_fehler(fehler, fehler_laenge,
                                   "Objekt für „%s“ erwartet.", typ->name);
            }
            if (roh->art != J_OBJECT) {
                return json_fehler(fehler, fehler_laenge,
                                   "Objekt für „%s“ erwartet.", typ->name);
            }
            Wert *s = wert_struktur(typ->name);
            if (sf) {
                for (size_t i = 0; i < sf->anzahl; i++) {
                    const Feld *f = &sf->daten[i];
                    Json *kind = json_holen(roh, f->name);
                    Wert *w = NULL;
                    if (!kind) {
                        if (f->typ->art == TYP_VIELLEICHT) {
                            w = wert_nichts();
                        } else {
                            return json_fehler(fehler, fehler_laenge,
                                               "Feld „%s“ fehlt.", f->name);
                        }
                    } else if (!json_nach_wert_intern(kind, f->typ, programm, &w,
                                                      fehler, fehler_laenge)) {
                        return false;
                    }
                    wert_struktur_setzen(s, f->name, w);
                }
            } else {
                for (size_t i = 0; i < t->felder.anzahl; i++) {
                    Tabellenfeld *f = &t->felder.daten[i];
                    Json *kind = json_holen(roh, f->name);
                    Wert *w = NULL;
                    if (!kind) {
                        if (f->optional || f->typ->art == TYP_VIELLEICHT) {
                            w = wert_nichts();
                        } else {
                            return json_fehler(fehler, fehler_laenge,
                                               "Feld „%s“ fehlt.", f->name);
                        }
                    } else if (!json_nach_wert_intern(kind, f->typ, programm, &w,
                                                      fehler, fehler_laenge)) {
                        return false;
                    }
                    wert_struktur_setzen(s, f->name, w);
                }
            }
            *ziel = s;
            return true;
        }
        case TYP_ZUSTAND:
        case TYP_DATENBANK:
        case TYP_UNBEKANNT:
        default:
            return json_nach_wert_intern(roh, NULL, programm, ziel, fehler,
                                         fehler_laenge);
    }
}

bool json_nach_wert(const Json *roh, const Typ *typ, const Programm *programm,
                    Wert **ziel, char *fehler, size_t fehler_laenge) {
    if (fehler && fehler_laenge) fehler[0] = '\0';
    return json_nach_wert_intern(roh, typ, programm, ziel, fehler, fehler_laenge);
}

/* ------------------------------------------------------------------ */
/* Sitzungen mit Ablaufzeit                                           */
/* ------------------------------------------------------------------ */

static double jetzt_sekunden(void) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    return (double)ts.tv_sec + (double)ts.tv_nsec / 1e9;
}

void deuter_sitzung_setzen(Deuter *d, const char *token, const char *benutzer,
                           const char *rolle) {
    if (d->sitzungen.anzahl == d->sitzungen.kapazitaet) {
        d->sitzungen.kapazitaet = d->sitzungen.kapazitaet
            ? d->sitzungen.kapazitaet * 2 : 8;
        d->sitzungen.daten = xrealloc(d->sitzungen.daten,
                                      d->sitzungen.kapazitaet * sizeof(Sitzung));
    }
    d->sitzungen.daten[d->sitzungen.anzahl].token = xstrdup(token);
    d->sitzungen.daten[d->sitzungen.anzahl].benutzer = xstrdup(benutzer);
    d->sitzungen.daten[d->sitzungen.anzahl].rolle = xstrdup(rolle);
    d->sitzungen.daten[d->sitzungen.anzahl].ablauf = jetzt_sekunden() + SITZUNG_DAUER;
    d->sitzungen.anzahl++;
}

static Sitzung *sitzung_finden(Deuter *d, const char *token) {
    if (!token) return NULL;
    double jetzt = jetzt_sekunden();
    for (size_t i = 0; i < d->sitzungen.anzahl; i++) {
        if (d->sitzungen.daten[i].token &&
            strcmp(d->sitzungen.daten[i].token, token) == 0) {
            if (d->sitzungen.daten[i].ablauf < jetzt) return NULL;
            return &d->sitzungen.daten[i];
        }
    }
    return NULL;
}

bool deuter_sitzung_rolle(Deuter *d, const char *token, char *benutzer,
                          size_t benutzer_laenge, char *rolle,
                          size_t rolle_laenge) {
    Sitzung *s = sitzung_finden(d, token);
    if (!s) return false;
    if (benutzer && benutzer_laenge) snprintf(benutzer, benutzer_laenge, "%s", s->benutzer);
    if (rolle && rolle_laenge) snprintf(rolle, rolle_laenge, "%s", s->rolle);
    return true;
}

int deuter_sitzungszahl(Deuter *d) {
    return (int)d->sitzungen.anzahl;
}

/* ------------------------------------------------------------------ */
/* Zugang über JSON: Anmeldung, Rollen, Parameter, Rumpf              */
/* ------------------------------------------------------------------ */

bool deuter_rufe_zugang_json(Deuter *d, const char *dienstname, const char *zugangsname,
                             Json *parameter, const char *sitzung,
                             Json **ergebnis, Diagnose *fehler) {
    /* Ein vorheriger Fehler darf den nächsten Aufruf nicht vergiften:
     * deut_fehler() setzt nur, wenn noch nichts gesetzt ist. */
    fehler_loeschen(d);
    if (fehler) fehler->gesetzt = false;
    Dienst *dienst = programm_dienst(d->programm, dienstname);
    if (!dienst) {
        deut_fehler(d, "dienst.unbekannt",
                    "Der Dienst „%s“ ist nicht deklariert.", dienstname);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    Zugang *zugang = NULL;
    for (size_t i = 0; i < dienst->zugaenge.anzahl; i++) {
        if (strcmp(dienst->zugaenge.daten[i].name, zugangsname) == 0) {
            zugang = &dienst->zugaenge.daten[i];
            break;
        }
    }
    if (!zugang) {
        deut_fehler(d, "zugang.unbekannt",
                    "Der Zugang „%s“ ist im Dienst „%s“ nicht deklariert.",
                    zugangsname, dienstname);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }

    char benutzer[256] = "";
    char rolle[256] = "";
    bool braucht_anmeldung = zugang->anmeldung || zugang->rollen_anzahl > 0;
    if (braucht_anmeldung) {
        if (!sitzung || !*sitzung) {
            deut_fehler(d, "berechtigung.anmeldung",
                        "Für diesen Zugang ist eine Anmeldung erforderlich.");
            deuter_laufzeitfehler_uebernehmen(d, fehler);
            return false;
        }
        if (!deuter_sitzung_rolle(d, sitzung, benutzer, sizeof benutzer,
                                  rolle, sizeof rolle)) {
            deut_fehler(d, "berechtigung.sitzung",
                        "Die Sitzung ist ungültig oder abgelaufen.");
            deuter_laufzeitfehler_uebernehmen(d, fehler);
            return false;
        }
        bool erlaubt = zugang->rollen_anzahl == 0;
        for (size_t i = 0; i < zugang->rollen_anzahl; i++) {
            if (strcmp(zugang->rollen[i], rolle) == 0) {
                erlaubt = true;
                break;
            }
        }
        if (!erlaubt) {
            deut_fehler(d, "berechtigung.verweigert",
                        "Die Sitzung besitzt nicht die erforderliche Rolle.");
            deuter_laufzeitfehler_uebernehmen(d, fehler);
            return false;
        }
    }

    if (!zugang->rumpf) {
        deut_fehler(d, "intern.fehler",
                    "Der Zugang „%s“ hat keinen Rumpf.", zugangsname);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }

    Ebene *alte = d->ebene;
    d->ebene = ebene_neu(NULL);
    for (size_t i = 0; i < zugang->parameter.anzahl; i++) {
        Parameter *p = &zugang->parameter.daten[i];
        Json *roh = json_holen(parameter, p->name);
        if (!roh) {
            deut_fehler(d, "eingabe.ungueltig",
                        "Der Parameter „%s“ fehlt.", p->name);
            d->ebene = alte;
            deuter_laufzeitfehler_uebernehmen(d, fehler);
            return false;
        }
        Wert *wert = NULL;
        char meldung[512];
        if (!json_nach_wert(roh, p->typ, d->programm, &wert, meldung,
                            sizeof meldung)) {
            deut_fehler(d, "eingabe.ungueltig",
                        "Parameter „%s“: %s", p->name, meldung);
            d->ebene = alte;
            deuter_laufzeitfehler_uebernehmen(d, fehler);
            return false;
        }
        if (!binden(d, p->name, wert, p->typ, true)) {
            d->ebene = alte;
            deuter_laufzeitfehler_uebernehmen(d, fehler);
            return false;
        }
    }
    if (sitzung && *sitzung) {
        binden(d, "sitzung", wert_schrift(sitzung), typ_neu(TYP_SCHRIFT), true);
        if (benutzer[0]) {
            binden(d, "sitzung_benutzer", wert_schrift(benutzer),
                   typ_neu(TYP_SCHRIFT), true);
        }
        if (rolle[0]) {
            binden(d, "sitzung_rolle", wert_schrift(rolle),
                   typ_neu(TYP_SCHRIFT), true);
        }
    }

    Wert *resultat = NULL;
    Fluss f = fuehre_block(d, zugang->rumpf, &resultat);
    d->ebene = alte;
    if (f == FLUSS_FEHLER) {
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    if (f == FLUSS_WEITER) {
        deut_fehler(d, "laufzeit.ergebnis_fehlt",
                    "Der Zugang „%s“ hat kein Ergebnis geliefert.", zugangsname);
        deuter_laufzeitfehler_uebernehmen(d, fehler);
        return false;
    }
    *ergebnis = wert_nach_json(resultat, zugang->ergebnis, d->programm);
    return true;
}

/* ------------------------------------------------------------------ */
/* Persistenz: Tabellen als JSON-Datei (Ersatz für SQLite)            */
/* ------------------------------------------------------------------ */

bool deuter_speicher_laden(Deuter *d, const char *pfad, char *fehler,
                           size_t fehler_laenge) {
    if (fehler && fehler_laenge) fehler[0] = '\0';
    FILE *f = fopen(pfad, "rb");
    if (!f) {
        if (errno == ENOENT) return true; /* frische Datenbank */
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "„%s“: %s", pfad, strerror(errno));
        }
        return false;
    }
    Puffer p;
    puffer_neu(&p);
    char block[8192];
    size_t n;
    while ((n = fread(block, 1, sizeof block, f)) > 0) puffer_textlaenge(&p, block, n);
    fclose(f);
    char *inhalt = puffer_fertig(&p);
    if (!*inhalt) {
        deuter_speicher_leeren(d);
        return true;
    }
    Json *wurzel = NULL;
    char meldung[512];
    if (!json_parse(inhalt, &wurzel, meldung, sizeof meldung)) {
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "„%s“ ist kein gültiges Datenarchiv: %s",
                     pfad, meldung);
        }
        return false;
    }
    if (wurzel->art != J_OBJECT) {
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge,
                     "„%s“ enthält kein Tabellenobjekt.", pfad);
        }
        return false;
    }
    deuter_speicher_leeren(d);
    for (size_t i = 0; i < wurzel->felder_anzahl; i++) {
        const char *name = wurzel->schluessel[i];
        Json *zeilen = wurzel->werte[i];
        Tabelle *t = programm_tabelle(d->programm, name);
        if (!t || zeilen->art != J_ARRAY) continue;
        TabelleSpeicher *ts = tabellen_speicher_finden(d, t);
        for (size_t k = 0; k < zeilen->anzahl; k++) {
            Json *zeile = zeilen->elemente[k];
            if (zeile->art != J_OBJECT) continue;
            Json *daten = json_holen(zeile, "_daten");
            Json *version = json_holen(zeile, "_version");
            if (!daten || daten->art != J_OBJECT) continue;
            Wert *wert = NULL;
            if (!json_nach_wert(daten, typ_benannt(name), d->programm, &wert,
                                meldung, sizeof meldung)) {
                if (fehler && fehler_laenge) {
                    snprintf(fehler, fehler_laenge,
                             "Tabelle „%s“, Zeile %zu: %s", name, k, meldung);
                }
                return false;
            }
            if (ts->anzahl == ts->kapazitaet) {
                ts->kapazitaet = ts->kapazitaet ? ts->kapazitaet * 2 : 8;
                ts->zeilen = xrealloc(ts->zeilen, ts->kapazitaet * sizeof(Zeile));
            }
            int64_t v = 0;
            json_als_int(version, &v);
            ts->zeilen[ts->anzahl].wert = wert;
            ts->zeilen[ts->anzahl].version = v;
            ts->anzahl++;
        }
    }
    d->speicher_geaendert = false;
    return true;
}

bool deuter_speicher_sichern(Deuter *d, const char *pfad, char *fehler,
                             size_t fehler_laenge) {
    if (fehler && fehler_laenge) fehler[0] = '\0';
    Json *wurzel = json_object();
    for (size_t i = 0; i < d->speicher->anzahl; i++) {
        TabelleSpeicher *ts = &d->speicher->daten[i];
        Json *zeilen = json_array();
        for (size_t k = 0; k < ts->anzahl; k++) {
            Json *eintrag = json_object();
            json_setzen(eintrag, "_version", json_int(ts->zeilen[k].version));
            json_setzen(eintrag, "_daten",
                        wert_nach_json(ts->zeilen[k].wert,
                                       typ_benannt(ts->tabelle->name),
                                       d->programm));
            json_anfuegen(zeilen, eintrag);
        }
        json_setzen(wurzel, ts->tabelle->name, zeilen);
    }
    Puffer p;
    puffer_neu(&p);
    char *text = json_schreiben(wurzel, true);
    puffer_text(&p, text);
    /* Elternverzeichnisse rekursiv anlegen – ohne Shell, nur mkdir(2). */
    char *pfad_kopie = xstrdup(pfad);
    for (char *q = pfad_kopie + 1; *q; q++) {
        if (*q == '/') {
            *q = '\0';
            if (*pfad_kopie) mkdir(pfad_kopie, 0777);
            *q = '/';
        }
    }
    free(pfad_kopie);
    char *temp = xasprintf("%s.tmp", pfad);
    FILE *f = fopen(temp, "wb");
    if (!f) {
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "„%s“: %s", temp, strerror(errno));
        }
        return false;
    }
    size_t laenge = strlen(text);
    bool ok = fwrite(text, 1, laenge, f) == laenge;
    if (ok) ok = fflush(f) == 0;
    if (ok) ok = fsync(fileno(f)) == 0;
    fclose(f);
    if (!ok) {
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "„%s“ konnte nicht geschrieben werden.",
                     temp);
        }
        remove(temp);
        return false;
    }
    if (rename(temp, pfad) != 0) {
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "„%s“: %s", pfad, strerror(errno));
        }
        remove(temp);
        return false;
    }
    d->speicher_geaendert = false;
    return true;
}

bool deuter_speicher_geaendert(const Deuter *d) {
    return d->speicher_geaendert;
}

void deuter_speicher_zuruecksetzen(Deuter *d) {
    d->speicher_geaendert = false;
}

/* ------------------------------------------------------------------ */
/* Dateisperre für die JSON-Ablage                                   */
/* ------------------------------------------------------------------ */


int deuter_speicher_sperren(const char *pfad, char *fehler, size_t fehler_laenge) {
    if (fehler && fehler_laenge) fehler[0] = '\0';
    if (!pfad) return -1;
    char *sperrpfad = xasprintf("%s.lock", pfad);
    int fd = open(sperrpfad, O_CREAT | O_RDWR, 0666);
    if (fd < 0) {
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "„%s“: %s", sperrpfad, strerror(errno));
        }
        free(sperrpfad);
        return -1;
    }
    /* POSIX-Record-Sperre: blockierend, prozessübergreifend.
     * flock() ist unter _POSIX_C_SOURCE nicht sichtbar, fcntl schon. */
    struct flock sperre;
    memset(&sperre, 0, sizeof sperre);
    sperre.l_type = F_WRLCK;
    sperre.l_whence = SEEK_SET;
    sperre.l_start = 0;
    sperre.l_len = 0;
    for (;;) {
        if (fcntl(fd, F_SETLKW, &sperre) == 0) break;
        if (errno == EINTR) continue;
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "Sperre „%s“: %s", sperrpfad,
                     strerror(errno));
        }
        close(fd);
        free(sperrpfad);
        return -1;
    }
    free(sperrpfad);
    return fd;
}

void deuter_speicher_entsperren(int sperre) {
    if (sperre < 0) return;
    struct flock freigabe;
    memset(&freigabe, 0, sizeof freigabe);
    freigabe.l_type = F_UNLCK;
    freigabe.l_whence = SEEK_SET;
    fcntl(sperre, F_SETLK, &freigabe);
    close(sperre);
}



void deuter_speicher_leeren(Deuter *d) {
    for (size_t i = 0; i < d->speicher->anzahl; i++) {
        d->speicher->daten[i].anzahl = 0;
    }
    d->speicher_geaendert = false;
}
