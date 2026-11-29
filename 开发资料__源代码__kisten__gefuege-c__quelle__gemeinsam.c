/*
 * Gemeinsame Grundlagen: Diagnose, Speicher, UTF-8, Puffer, Dezimalzahlen.
 */
#define _POSIX_C_SOURCE 200809L

#include "gefuege.h"

#include <errno.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>

/* ------------------------------------------------------------------ */
/* Speicher                                                           */
/* ------------------------------------------------------------------ */

static void speicher_fehler(const char *was) {
    fprintf(stderr, "gefuege-c: schwerer Fehler: %s (Speicher erschöpft)\n", was);
    exit(70);
}

void *xmalloc(size_t groesse) {
    void *p = malloc(groesse == 0 ? 1 : groesse);
    if (!p) speicher_fehler("malloc");
    return p;
}

void *xrealloc(void *zeiger, size_t groesse) {
    void *p = realloc(zeiger, groesse == 0 ? 1 : groesse);
    if (!p) speicher_fehler("realloc");
    return p;
}

char *xstrdup(const char *text) {
    if (!text) text = "";
    size_t n = strlen(text);
    char *p = xmalloc(n + 1);
    memcpy(p, text, n + 1);
    return p;
}

char *xstrndup(const char *text, size_t laenge) {
    char *p = xmalloc(laenge + 1);
    memcpy(p, text, laenge);
    p[laenge] = '\0';
    return p;
}

char *xasprintf(const char *format, ...) {
    va_list ap;
    va_start(ap, format);
    va_list kopie;
    va_copy(kopie, ap);
    int n = vsnprintf(NULL, 0, format, kopie);
    va_end(kopie);
    if (n < 0) {
        va_end(ap);
        return xstrdup("");
    }
    char *p = xmalloc((size_t)n + 1);
    vsnprintf(p, (size_t)n + 1, format, ap);
    va_end(ap);
    return p;
}

/* ------------------------------------------------------------------ */
/* Diagnose                                                           */
/* ------------------------------------------------------------------ */

void diagnose_setzen(Diagnose *d, const char *datei, int zeile, int spalte,
                     const char *code, const char *format, ...) {
    if (!d) return;
    d->gesetzt = true;
    snprintf(d->datei, sizeof d->datei, "%s", datei ? datei : "<eingabe>");
    d->zeile = zeile > 0 ? zeile : 1;
    d->spalte = spalte > 0 ? spalte : 1;
    snprintf(d->code, sizeof d->code, "%s", code ? code : "fehler");
    va_list ap;
    va_start(ap, format);
    vsnprintf(d->text, sizeof d->text, format, ap);
    va_end(ap);
}

void diagnose_drucken(const Diagnose *d) {
    if (!d || !d->gesetzt) return;
    fprintf(stderr, "%s:%d:%d: fehler[%s]: %s\n",
            d->datei, d->zeile, d->spalte, d->code, d->text);
}

/* ------------------------------------------------------------------ */
/* Puffer                                                             */
/* ------------------------------------------------------------------ */

void puffer_neu(Puffer *p) {
    p->daten = NULL;
    p->laenge = 0;
    p->kapazitaet = 0;
}

static void puffer_reservieren(Puffer *p, size_t zusaetzlich) {
    size_t noetig = p->laenge + zusaetzlich + 1;
    if (noetig <= p->kapazitaet) return;
    size_t neu = p->kapazitaet ? p->kapazitaet : 64;
    while (neu < noetig) neu *= 2;
    p->daten = xrealloc(p->daten, neu);
    p->kapazitaet = neu;
}

void puffer_zeichen(Puffer *p, char c) {
    puffer_reservieren(p, 1);
    p->daten[p->laenge++] = c;
    p->daten[p->laenge] = '\0';
}

void puffer_textlaenge(Puffer *p, const char *text, size_t laenge) {
    puffer_reservieren(p, laenge);
    memcpy(p->daten + p->laenge, text, laenge);
    p->laenge += laenge;
    p->daten[p->laenge] = '\0';
}

void puffer_text(Puffer *p, const char *text) {
    if (!text) return;
    puffer_textlaenge(p, text, strlen(text));
}

void puffer_format(Puffer *p, const char *format, ...) {
    va_list ap;
    va_start(ap, format);
    va_list kopie;
    va_copy(kopie, ap);
    int n = vsnprintf(NULL, 0, format, kopie);
    va_end(kopie);
    if (n > 0) {
        puffer_reservieren(p, (size_t)n);
        vsnprintf(p->daten + p->laenge, (size_t)n + 1, format, ap);
        p->laenge += (size_t)n;
    }
    va_end(ap);
}

char *puffer_fertig(Puffer *p) {
    if (!p->daten) return xstrdup("");
    char *text = p->daten;
    p->daten = NULL;
    p->laenge = 0;
    p->kapazitaet = 0;
    return text;
}

/* ------------------------------------------------------------------ */
/* UTF-8                                                              */
/* ------------------------------------------------------------------ */

bool utf8_dekodieren(const char *text, size_t *position, uint32_t *codepoint) {
    const unsigned char *s = (const unsigned char *)text;
    size_t i = *position;
    unsigned char c = s[i];
    if (c == 0) return false;
    uint32_t cp;
    size_t n;
    if (c < 0x80) {
        cp = c;
        n = 1;
    } else if ((c & 0xE0) == 0xC0) {
        cp = c & 0x1F;
        n = 2;
    } else if ((c & 0xF0) == 0xE0) {
        cp = c & 0x0F;
        n = 3;
    } else if ((c & 0xF8) == 0xF0) {
        cp = c & 0x07;
        n = 4;
    } else {
        *codepoint = 0xFFFD;
        *position = i + 1;
        return true;
    }
    for (size_t k = 1; k < n; k++) {
        unsigned char b = s[i + k];
        if ((b & 0xC0) != 0x80) {
            *codepoint = 0xFFFD;
            *position = i + 1;
            return true;
        }
        cp = (cp << 6) | (b & 0x3F);
    }
    *codepoint = cp;
    *position = i + n;
    return true;
}

size_t utf8_zeichenlaenge(const char *text, size_t byte_index) {
    if (!text) return 0;
    size_t i = byte_index;
    if (utf8_dekodieren(text, &i, &(uint32_t){0})) return i - byte_index;
    return 0;
}

size_t utf8_zeichenzahl(const char *text) {
    if (!text) return 0;
    size_t anzahl = 0;
    size_t pos = 0;
    uint32_t cp;
    while (utf8_dekodieren(text, &pos, &cp)) anzahl++;
    return anzahl;
}

char *utf8_zeichen_an(const char *text, size_t zeichen_index) {
    if (!text) return xstrdup("");
    size_t pos = 0;
    size_t i = 0;
    while (text[pos] != '\0') {
        size_t start = pos;
        uint32_t cp;
        if (!utf8_dekodieren(text, &pos, &cp)) break;
        if (i == zeichen_index) {
            return xstrndup(text + start, pos - start);
        }
        i++;
    }
    return xstrdup("");
}

char *utf8_aus_codepoint(uint32_t cp) {
    char puffer[5];
    size_t n = 0;
    if (cp <= 0x7F) {
        puffer[n++] = (char)cp;
    } else if (cp <= 0x7FF) {
        puffer[n++] = (char)(0xC0 | (cp >> 6));
        puffer[n++] = (char)(0x80 | (cp & 0x3F));
    } else if (cp <= 0xFFFF) {
        puffer[n++] = (char)(0xE0 | (cp >> 12));
        puffer[n++] = (char)(0x80 | ((cp >> 6) & 0x3F));
        puffer[n++] = (char)(0x80 | (cp & 0x3F));
    } else {
        puffer[n++] = (char)(0xF0 | (cp >> 18));
        puffer[n++] = (char)(0x80 | ((cp >> 12) & 0x3F));
        puffer[n++] = (char)(0x80 | ((cp >> 6) & 0x3F));
        puffer[n++] = (char)(0x80 | (cp & 0x3F));
    }
    puffer[n] = '\0';
    return xstrdup(puffer);
}

static char *utf8_ersetze(const char *text, const char *const *von,
                          const char *const *nach, size_t anzahl) {
    Puffer p;
    puffer_neu(&p);
    size_t pos = 0;
    while (text[pos] != '\0') {
        bool ersetzt = false;
        for (size_t i = 0; i < anzahl; i++) {
            size_t n = strlen(von[i]);
            if (strncmp(text + pos, von[i], n) == 0) {
                puffer_text(&p, nach[i]);
                pos += n;
                ersetzt = true;
                break;
            }
        }
        if (!ersetzt) {
            size_t start = pos;
            uint32_t cp;
            if (!utf8_dekodieren(text, &pos, &cp)) break;
            puffer_textlaenge(&p, text + start, pos - start);
        }
    }
    return puffer_fertig(&p);
}

char *utf8_gross(const char *text) {
    static const char *const von[] = {"ä", "ö", "ü", "ß", "é", "è", "ê", "á", "à", "â", "í", "ó", "ú", "ñ"};
    static const char *const nach[] = {"Ä", "Ö", "Ü", "SS", "É", "È", "Ê", "Á", "À", "Â", "Í", "Ó", "Ú", "Ñ"};
    char *zwischen = utf8_ersetze(text, von, nach, sizeof von / sizeof von[0]);
    for (char *p = zwischen; *p; p++) {
        if (*p >= 'a' && *p <= 'z') *p = (char)(*p - 'a' + 'A');
    }
    return zwischen;
}

char *utf8_klein(const char *text) {
    static const char *const von[] = {"Ä", "Ö", "Ü", "É", "È", "Ê", "Á", "À", "Â", "Í", "Ó", "Ú", "Ñ"};
    static const char *const nach[] = {"ä", "ö", "ü", "é", "è", "ê", "á", "à", "â", "í", "ó", "ú", "ñ"};
    char *zwischen = utf8_ersetze(text, von, nach, sizeof von / sizeof von[0]);
    for (char *p = zwischen; *p; p++) {
        if (*p >= 'A' && *p <= 'Z') *p = (char)(*p - 'A' + 'a');
    }
    return zwischen;
}

/* ------------------------------------------------------------------ */
/* Dezimalzahlen                                                      */
/* ------------------------------------------------------------------ */

#define DEZIMAL_SKALA ((i128)10000)

static bool ziffernfolge(const char *text) {
    if (!*text) return false;
    for (const char *p = text; *p; p++) {
        if (*p < '0' || *p > '9') return false;
    }
    return true;
}

i128 dezimal_aus_text(const char *text, bool *ok) {
    *ok = false;
    if (!text) return 0;
    Puffer rein;
    puffer_neu(&rein);
    for (const char *p = text; *p; p++) {
        if (*p != '_') puffer_zeichen(&rein, *p);
    }
    char *s = puffer_fertig(&rein);
    bool negativ = false;
    if (*s == '-') {
        negativ = true;
        s++;
    } else if (*s == '+') {
        s++;
    }
    char *komma = strchr(s, ',');
    char *ganz = s;
    char *nach = NULL;
    if (komma) {
        *komma = '\0';
        nach = komma + 1;
    }
    if (!ziffernfolge(ganz)) return 0;
    if (nach && strlen(nach) > 4) return 0;
    if (nach && !ziffernfolge(nach) && *nach != '\0') return 0;
    errno = 0;
    char *ende = NULL;
    unsigned long long ganz_wert = strtoull(ganz, &ende, 10);
    if (errno == ERANGE || (ende && *ende)) return 0;
    i128 nach_wert = 0;
    size_t n = nach ? strlen(nach) : 0;
    for (size_t i = 0; i < n; i++) nach_wert = nach_wert * 10 + (nach[i] - '0');
    for (size_t i = n; i < 4; i++) nach_wert *= 10;
    i128 roh = (i128)ganz_wert * DEZIMAL_SKALA + nach_wert;
    if (negativ) roh = -roh;
    *ok = true;
    return roh;
}

char *dezimal_text(i128 wert) {
    bool negativ = wert < 0;
    i128 abs = negativ ? -wert : wert;
    i128 ganz = abs / DEZIMAL_SKALA;
    i128 nach = abs % DEZIMAL_SKALA;
    char *ganz_text = xasprintf("%lld", (long long)ganz);
    if (nach == 0) {
        char *r = xasprintf("%s%s", negativ ? "-" : "", ganz_text);
        return r;
    }
    char nach_text[5];
    snprintf(nach_text, sizeof nach_text, "%04lld", (long long)nach);
    size_t n = 4;
    while (n > 2 && nach_text[n - 1] == '0') {
        nach_text[--n] = '\0';
    }
    return xasprintf("%s%s,%s", negativ ? "-" : "", ganz_text, nach_text);
}

char *dezimal_kanonisch(i128 wert) {
    bool negativ = wert < 0;
    i128 abs = negativ ? -wert : wert;
    return xasprintf("%s%lld,%04lld", negativ ? "-" : "",
                     (long long)(abs / DEZIMAL_SKALA),
                     (long long)(abs % DEZIMAL_SKALA));
}

static i128 runden(i128 roh, i128 divisor) {
    if (divisor == 0) return roh;
    bool negativ = (roh < 0) != (divisor < 0);
    i128 a = roh < 0 ? -roh : roh;
    i128 b = divisor < 0 ? -divisor : divisor;
    i128 q = a / b;
    i128 r = a % b;
    if (r * 2 >= b) q++;
    return negativ ? -q : q;
}

bool dezimal_add(i128 a, i128 b, i128 *ziel) {
    i128 r;
    if (__builtin_add_overflow(a, b, &r)) return false;
    *ziel = r;
    return true;
}

bool dezimal_sub(i128 a, i128 b, i128 *ziel) {
    i128 r;
    if (__builtin_sub_overflow(a, b, &r)) return false;
    *ziel = r;
    return true;
}

bool dezimal_mul(i128 a, i128 b, i128 *ziel) {
    i128 roh;
    if (__builtin_mul_overflow(a, b, &roh)) return false;
    *ziel = runden(roh, DEZIMAL_SKALA);
    return true;
}

bool dezimal_div(i128 a, i128 b, i128 *ziel) {
    if (b == 0) return false;
    i128 roh;
    if (__builtin_mul_overflow(a, DEZIMAL_SKALA, &roh)) return false;
    *ziel = runden(roh, b);
    return true;
}
