/*
 * Laufzeitwerte, Typen und ihre Textdarstellung.
 */
#define _POSIX_C_SOURCE 200809L

#include "gefuege.h"

#include <stdlib.h>
#include <string.h>

/* ------------------------------------------------------------------ */
/* Typen                                                              */
/* ------------------------------------------------------------------ */

Typ *typ_neu(Typart art) {
    Typ *t = xmalloc(sizeof *t);
    memset(t, 0, sizeof *t);
    t->art = art;
    return t;
}

Typ *typ_folge(Typ *innen) {
    Typ *t = typ_neu(TYP_FOLGE);
    t->innen = innen;
    return t;
}

Typ *typ_paar(Typ *a, Typ *b) {
    Typ *t = typ_neu(TYP_PAAR);
    t->a = a;
    t->b = b;
    return t;
}

Typ *typ_vielleicht(Typ *innen) {
    Typ *t = typ_neu(TYP_VIELLEICHT);
    t->innen = innen;
    return t;
}

Typ *typ_benannt(const char *name) {
    Typ *t = typ_neu(TYP_BENANNT);
    t->name = xstrdup(name);
    return t;
}

Typ *typ_zustand(const char *werk, const char *zustand) {
    Typ *t = typ_neu(TYP_ZUSTAND);
    t->name = xstrdup(werk);
    t->a = typ_benannt(zustand);
    return t;
}

bool typ_ist_zustand(const Typ *t) {
    return t && t->art == TYP_ZUSTAND;
}

char *typ_text(const Typ *t) {
    if (!t) return xstrdup("Unbekannt");
    switch (t->art) {
        case TYP_GANZZAHL: return xstrdup("Ganzzahl");
        case TYP_DEZIMALZAHL: return xstrdup("Dezimalzahl");
        case TYP_SCHRIFT: return xstrdup("Schrift");
        case TYP_WAHRHEITSWERT: return xstrdup("Wahrheitswert");
        case TYP_NICHTS: return xstrdup("Nichts");
        case TYP_ZEITPUNKT: return xstrdup("Zeitpunkt");
        case TYP_DATENBANK: return xstrdup("Datenbank");
        case TYP_FOLGE: {
            char *i = typ_text(t->innen);
            char *r = xasprintf("Folge[%s]", i);
            return r;
        }
        case TYP_PAAR: {
            char *a = typ_text(t->a);
            char *b = typ_text(t->b);
            return xasprintf("Paar[%s, %s]", a, b);
        }
        case TYP_VIELLEICHT: {
            char *i = typ_text(t->innen);
            return xasprintf("Vielleicht[%s]", i);
        }
        case TYP_BENANNT:
            return xstrdup(t->name ? t->name : "Unbekannt");
        case TYP_ZUSTAND: {
            char *z = t->a ? typ_text(t->a) : xstrdup("?");
            return xasprintf("%s@%s", t->name ? t->name : "?", z);
        }
        case TYP_UNBEKANNT:
        default:
            return xstrdup("Unbekannt");
    }
}

/* ------------------------------------------------------------------ */
/* Werte                                                              */
/* ------------------------------------------------------------------ */

static Wert *wert_neu(Wertart art) {
    Wert *w = xmalloc(sizeof *w);
    memset(w, 0, sizeof *w);
    w->art = art;
    return w;
}

Wert *wert_nichts(void) {
    return wert_neu(WERT_NICHTS);
}

Wert *wert_wahrheit(bool wahr) {
    Wert *w = wert_neu(WERT_WAHRHEIT);
    w->u.wahrheit = wahr;
    return w;
}

Wert *wert_ganzzahl(int64_t n) {
    Wert *w = wert_neu(WERT_GANZZAHL);
    w->u.ganzzahl = n;
    return w;
}

Wert *wert_dezimal(i128 n) {
    Wert *w = wert_neu(WERT_DEZIMALZAHL);
    w->u.dezimalzahl = n;
    return w;
}

Wert *wert_schrift_uebernehmen(char *text) {
    Wert *w = wert_neu(WERT_SCHRIFT);
    w->u.schrift = text ? text : xstrdup("");
    return w;
}

Wert *wert_schrift(const char *text) {
    return wert_schrift_uebernehmen(xstrdup(text ? text : ""));
}

Wert *wert_zeitpunkt(int64_t mikros) {
    Wert *w = wert_neu(WERT_ZEITPUNKT);
    w->u.zeitpunkt = mikros;
    return w;
}

Wert *wert_folge(void) {
    return wert_neu(WERT_FOLGE);
}

void wert_folge_anfuegen(Wert *folge, Wert *wert) {
    if (!folge || folge->art != WERT_FOLGE) return;
    if (folge->u.folge.anzahl == folge->u.folge.kapazitaet) {
        folge->u.folge.kapazitaet = folge->u.folge.kapazitaet
            ? folge->u.folge.kapazitaet * 2 : 8;
        folge->u.folge.daten = xrealloc(
            folge->u.folge.daten,
            folge->u.folge.kapazitaet * sizeof(Wert *));
    }
    folge->u.folge.daten[folge->u.folge.anzahl++] = wert;
}

Wert *wert_paar(Wert *a, Wert *b) {
    Wert *w = wert_neu(WERT_PAAR);
    w->u.paar.erstes = a;
    w->u.paar.zweites = b;
    return w;
}

Wert *wert_struktur(const char *typ) {
    Wert *w = wert_neu(WERT_STRUKTUR);
    w->u.struktur.typ = xstrdup(typ ? typ : "");
    return w;
}

void wert_struktur_setzen(Wert *struktur, const char *name, Wert *wert) {
    if (!struktur || struktur->art != WERT_STRUKTUR) return;
    for (size_t i = 0; i < struktur->u.struktur.anzahl; i++) {
        if (strcmp(struktur->u.struktur.felder[i].name, name) == 0) {
            struktur->u.struktur.felder[i].wert = wert;
            return;
        }
    }
    if (struktur->u.struktur.anzahl == struktur->u.struktur.kapazitaet) {
        struktur->u.struktur.kapazitaet = struktur->u.struktur.kapazitaet
            ? struktur->u.struktur.kapazitaet * 2 : 8;
        struktur->u.struktur.felder = xrealloc(
            struktur->u.struktur.felder,
            struktur->u.struktur.kapazitaet * sizeof(Wertfeld));
    }
    Wertfeld *f = &struktur->u.struktur.felder[struktur->u.struktur.anzahl++];
    f->name = xstrdup(name);
    f->wert = wert;
}

Wert *wert_zustand(const char *werk, const char *zustand) {
    Wert *w = wert_neu(WERT_ZUSTAND);
    w->u.zustand.werk = xstrdup(werk ? werk : "");
    w->u.zustand.zustand = xstrdup(zustand ? zustand : "");
    return w;
}

void wert_zustand_setzen(Wert *zustand, const char *name, Wert *wert) {
    if (!zustand || zustand->art != WERT_ZUSTAND) return;
    for (size_t i = 0; i < zustand->u.zustand.anzahl; i++) {
        if (strcmp(zustand->u.zustand.daten[i].name, name) == 0) {
            zustand->u.zustand.daten[i].wert = wert;
            return;
        }
    }
    if (zustand->u.zustand.anzahl == zustand->u.zustand.kapazitaet) {
        zustand->u.zustand.kapazitaet = zustand->u.zustand.kapazitaet
            ? zustand->u.zustand.kapazitaet * 2 : 8;
        zustand->u.zustand.daten = xrealloc(
            zustand->u.zustand.daten,
            zustand->u.zustand.kapazitaet * sizeof(Wertfeld));
    }
    Wertfeld *f = &zustand->u.zustand.daten[zustand->u.zustand.anzahl++];
    f->name = xstrdup(name);
    f->wert = wert;
}

Wert *wert_kopie(const Wert *w) {
    if (!w) return wert_nichts();
    switch (w->art) {
        case WERT_NICHTS: return wert_nichts();
        case WERT_WAHRHEIT: return wert_wahrheit(w->u.wahrheit);
        case WERT_GANZZAHL: return wert_ganzzahl(w->u.ganzzahl);
        case WERT_DEZIMALZAHL: return wert_dezimal(w->u.dezimalzahl);
        case WERT_SCHRIFT: return wert_schrift(w->u.schrift);
        case WERT_ZEITPUNKT: return wert_zeitpunkt(w->u.zeitpunkt);
        case WERT_FOLGE: {
            Wert *f = wert_folge();
            for (size_t i = 0; i < w->u.folge.anzahl; i++) {
                wert_folge_anfuegen(f, wert_kopie(w->u.folge.daten[i]));
            }
            return f;
        }
        case WERT_PAAR:
            return wert_paar(wert_kopie(w->u.paar.erstes),
                             wert_kopie(w->u.paar.zweites));
        case WERT_STRUKTUR: {
            Wert *s = wert_struktur(w->u.struktur.typ);
            for (size_t i = 0; i < w->u.struktur.anzahl; i++) {
                wert_struktur_setzen(s, w->u.struktur.felder[i].name,
                                     wert_kopie(w->u.struktur.felder[i].wert));
            }
            return s;
        }
        case WERT_ZUSTAND: {
            Wert *z = wert_zustand(w->u.zustand.werk, w->u.zustand.zustand);
            for (size_t i = 0; i < w->u.zustand.anzahl; i++) {
                wert_zustand_setzen(z, w->u.zustand.daten[i].name,
                                    wert_kopie(w->u.zustand.daten[i].wert));
            }
            return z;
        }
    }
    return wert_nichts();
}

static int wertfeld_vergleich(const void *a, const void *b) {
    const Wertfeld *x = a;
    const Wertfeld *y = b;
    return strcmp(x->name, y->name);
}

char *wert_text(const Wert *w) {
    if (!w) return xstrdup("nichts");
    switch (w->art) {
        case WERT_NICHTS: return xstrdup("nichts");
        case WERT_WAHRHEIT: return xstrdup(w->u.wahrheit ? "wahr" : "falsch");
        case WERT_GANZZAHL: return xasprintf("%lld", (long long)w->u.ganzzahl);
        case WERT_DEZIMALZAHL: return dezimal_text(w->u.dezimalzahl);
        case WERT_SCHRIFT: return xstrdup(w->u.schrift ? w->u.schrift : "");
        case WERT_ZEITPUNKT: return xasprintf("%lld", (long long)w->u.zeitpunkt);
        case WERT_FOLGE: {
            Puffer p;
            puffer_neu(&p);
            puffer_zeichen(&p, '[');
            for (size_t i = 0; i < w->u.folge.anzahl; i++) {
                if (i) puffer_text(&p, "; ");
                char *t = wert_text(w->u.folge.daten[i]);
                puffer_text(&p, t);
            }
            puffer_zeichen(&p, ']');
            return puffer_fertig(&p);
        }
        case WERT_PAAR: {
            char *a = wert_text(w->u.paar.erstes);
            char *b = wert_text(w->u.paar.zweites);
            return xasprintf("(%s, %s)", a, b);
        }
        case WERT_STRUKTUR: {
            size_t n = w->u.struktur.anzahl;
            Wertfeld *kopie = xmalloc(n * sizeof(Wertfeld));
            memcpy(kopie, w->u.struktur.felder, n * sizeof(Wertfeld));
            qsort(kopie, n, sizeof(Wertfeld), wertfeld_vergleich);
            Puffer p;
            puffer_neu(&p);
            puffer_text(&p, w->u.struktur.typ);
            puffer_zeichen(&p, '{');
            for (size_t i = 0; i < n; i++) {
                if (i) puffer_text(&p, ", ");
                char *t = wert_text(kopie[i].wert);
                puffer_format(&p, "%s: %s", kopie[i].name, t);
            }
            puffer_zeichen(&p, '}');
            return puffer_fertig(&p);
        }
        case WERT_ZUSTAND:
            return xasprintf("%s@%s", w->u.zustand.werk, w->u.zustand.zustand);
    }
    return xstrdup("nichts");
}

char *wert_typname(const Wert *w) {
    if (!w) return xstrdup("Unbekannt");
    switch (w->art) {
        case WERT_NICHTS: return xstrdup("Nichts");
        case WERT_WAHRHEIT: return xstrdup("Wahrheitswert");
        case WERT_GANZZAHL: return xstrdup("Ganzzahl");
        case WERT_DEZIMALZAHL: return xstrdup("Dezimalzahl");
        case WERT_SCHRIFT: return xstrdup("Schrift");
        case WERT_ZEITPUNKT: return xstrdup("Zeitpunkt");
        case WERT_FOLGE: return xstrdup("Folge");
        case WERT_PAAR: return xstrdup("Paar");
        case WERT_STRUKTUR: return xstrdup(w->u.struktur.typ);
        case WERT_ZUSTAND:
            return xasprintf("%s@%s", w->u.zustand.werk, w->u.zustand.zustand);
    }
    return xstrdup("Unbekannt");
}

bool wert_als_wahrheit(const Wert *w, bool *ziel) {
    if (w && w->art == WERT_WAHRHEIT) {
        *ziel = w->u.wahrheit;
        return true;
    }
    return false;
}

bool wert_als_ganzzahl(const Wert *w, int64_t *ziel) {
    if (w && w->art == WERT_GANZZAHL) {
        *ziel = w->u.ganzzahl;
        return true;
    }
    return false;
}

Wert *wert_feld(const Wert *w, const char *name) {
    if (!w) return NULL;
    if (w->art == WERT_STRUKTUR) {
        for (size_t i = 0; i < w->u.struktur.anzahl; i++) {
            if (strcmp(w->u.struktur.felder[i].name, name) == 0) {
                return w->u.struktur.felder[i].wert;
            }
        }
    } else if (w->art == WERT_ZUSTAND) {
        for (size_t i = 0; i < w->u.zustand.anzahl; i++) {
            if (strcmp(w->u.zustand.daten[i].name, name) == 0) {
                return w->u.zustand.daten[i].wert;
            }
        }
    }
    return NULL;
}

bool wert_gleich(const Wert *a, const Wert *b) {
    if (!a || !b) return false;
    if (a->art != b->art) {
        if ((a->art == WERT_GANZZAHL && b->art == WERT_DEZIMALZAHL) ||
            (a->art == WERT_DEZIMALZAHL && b->art == WERT_GANZZAHL)) {
            i128 x = a->art == WERT_GANZZAHL
                ? (i128)a->u.ganzzahl * 10000 : a->u.dezimalzahl;
            i128 y = b->art == WERT_GANZZAHL
                ? (i128)b->u.ganzzahl * 10000 : b->u.dezimalzahl;
            return x == y;
        }
        return false;
    }
    switch (a->art) {
        case WERT_NICHTS: return true;
        case WERT_WAHRHEIT: return a->u.wahrheit == b->u.wahrheit;
        case WERT_GANZZAHL: return a->u.ganzzahl == b->u.ganzzahl;
        case WERT_DEZIMALZAHL: return a->u.dezimalzahl == b->u.dezimalzahl;
        case WERT_SCHRIFT: return strcmp(a->u.schrift, b->u.schrift) == 0;
        case WERT_ZEITPUNKT: return a->u.zeitpunkt == b->u.zeitpunkt;
        case WERT_FOLGE:
            if (a->u.folge.anzahl != b->u.folge.anzahl) return false;
            for (size_t i = 0; i < a->u.folge.anzahl; i++) {
                if (!wert_gleich(a->u.folge.daten[i], b->u.folge.daten[i])) {
                    return false;
                }
            }
            return true;
        case WERT_STRUKTUR:
            if (strcmp(a->u.struktur.typ, b->u.struktur.typ) != 0) return false;
            if (a->u.struktur.anzahl != b->u.struktur.anzahl) return false;
            for (size_t i = 0; i < a->u.struktur.anzahl; i++) {
                Wert *x = wert_feld(a, a->u.struktur.felder[i].name);
                Wert *y = wert_feld(b, a->u.struktur.felder[i].name);
                if (!x || !y || !wert_gleich(x, y)) return false;
            }
            return true;
        case WERT_ZUSTAND:
            return strcmp(a->u.zustand.werk, b->u.zustand.werk) == 0 &&
                   strcmp(a->u.zustand.zustand, b->u.zustand.zustand) == 0;
        default:
            return false;
    }
}
