/*
 * JSON: eigener Parser und Schreiber in C, ohne Fremdbibliothek.
 *
 * Unterstützt die volle RFC-8259-Syntax, einschließlich Unicode-Fluchten,
 * Zahlen mit Exponent und verschachtelter Objekte/Felder. Der Schreiber
 * erzeugt UTF-8 direkt; Steuerzeichen werden als \uXXXX maskiert.
 */
#define _POSIX_C_SOURCE 200809L

#include "gefuege.h"

#include <errno.h>
#include <math.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>

static Json *json_neu(Jsonart art) {
    Json *j = xmalloc(sizeof *j);
    memset(j, 0, sizeof *j);
    j->art = art;
    return j;
}

Json *json_null(void) {
    return json_neu(J_NULL);
}

Json *json_bool(bool wahr) {
    Json *j = json_neu(J_BOOL);
    j->wahrheit = wahr;
    return j;
}

Json *json_int(int64_t wert) {
    Json *j = json_neu(J_INT);
    j->ganz = wert;
    j->real = (double)wert;
    return j;
}

Json *json_real(double wert) {
    Json *j = json_neu(J_REAL);
    j->real = wert;
    j->ganz = (int64_t)wert;
    return j;
}

Json *json_string_uebernehmen(char *text) {
    Json *j = json_neu(J_STRING);
    j->text = text ? text : xstrdup("");
    return j;
}

Json *json_string(const char *text) {
    return json_string_uebernehmen(xstrdup(text ? text : ""));
}

Json *json_array(void) {
    return json_neu(J_ARRAY);
}

void json_anfuegen(Json *array, Json *wert) {
    if (!array || array->art != J_ARRAY) return;
    if (array->anzahl == array->kapazitaet) {
        array->kapazitaet = array->kapazitaet ? array->kapazitaet * 2 : 8;
        array->elemente = xrealloc(array->elemente,
                                   array->kapazitaet * sizeof(Json *));
    }
    array->elemente[array->anzahl++] = wert;
}

Json *json_object(void) {
    return json_neu(J_OBJECT);
}

void json_setzen(Json *object, const char *name, Json *wert) {
    if (!object || object->art != J_OBJECT) return;
    for (size_t i = 0; i < object->felder_anzahl; i++) {
        if (strcmp(object->schluessel[i], name) == 0) {
            object->werte[i] = wert;
            return;
        }
    }
    if (object->felder_anzahl == object->felder_kapazitaet) {
        object->felder_kapazitaet = object->felder_kapazitaet
            ? object->felder_kapazitaet * 2 : 8;
        object->schluessel = xrealloc(object->schluessel,
                                      object->felder_kapazitaet * sizeof(char *));
        object->werte = xrealloc(object->werte,
                                 object->felder_kapazitaet * sizeof(Json *));
    }
    object->schluessel[object->felder_anzahl] = xstrdup(name);
    object->werte[object->felder_anzahl] = wert;
    object->felder_anzahl++;
}

Json *json_holen(const Json *object, const char *name) {
    if (!object || object->art != J_OBJECT) return NULL;
    for (size_t i = 0; i < object->felder_anzahl; i++) {
        if (strcmp(object->schluessel[i], name) == 0) return object->werte[i];
    }
    return NULL;
}

bool json_ist_zahl(const Json *wert) {
    return wert && (wert->art == J_INT || wert->art == J_REAL);
}

bool json_als_int(const Json *wert, int64_t *ziel) {
    if (!wert) return false;
    if (wert->art == J_INT) {
        *ziel = wert->ganz;
        return true;
    }
    if (wert->art == J_REAL && wert->real == floor(wert->real) &&
        wert->real >= -9.2e18 && wert->real <= 9.2e18) {
        *ziel = (int64_t)wert->real;
        return true;
    }
    return false;
}

bool json_als_double(const Json *wert, double *ziel) {
    if (!wert) return false;
    if (wert->art == J_INT) {
        *ziel = (double)wert->ganz;
        return true;
    }
    if (wert->art == J_REAL) {
        *ziel = wert->real;
        return true;
    }
    return false;
}

/* ------------------------------------------------------------------ */
/* Parser                                                             */
/* ------------------------------------------------------------------ */

typedef struct {
    const char *text;
    size_t pos;
    char *fehler;
    size_t fehler_laenge;
    int tiefe;
} JsonLeser;

static void jfehler(JsonLeser *l, const char *format, ...) {
    if (l->fehler && l->fehler_laenge > 0 && l->fehler[0] == '\0') {
        va_list ap;
        va_start(ap, format);
        vsnprintf(l->fehler, l->fehler_laenge, format, ap);
        va_end(ap);
    }
}

static void jleerraum(JsonLeser *l) {
    for (;;) {
        char c = l->text[l->pos];
        if (c == ' ' || c == '\t' || c == '\r' || c == '\n') {
            l->pos++;
        } else {
            break;
        }
    }
}

static Json *jwert(JsonLeser *l);

static bool jhex4(JsonLeser *l, uint32_t *ziel) {
    uint32_t wert = 0;
    for (int i = 0; i < 4; i++) {
        char c = l->text[l->pos];
        uint32_t z;
        if (c >= '0' && c <= '9') z = (uint32_t)(c - '0');
        else if (c >= 'a' && c <= 'f') z = (uint32_t)(c - 'a' + 10);
        else if (c >= 'A' && c <= 'F') z = (uint32_t)(c - 'A' + 10);
        else return false;
        wert = wert * 16 + z;
        l->pos++;
    }
    *ziel = wert;
    return true;
}

static char *jstring(JsonLeser *l) {
    if (l->text[l->pos] != '"') {
        jfehler(l, "Zeichenkette erwartet an Position %zu.", l->pos);
        return NULL;
    }
    l->pos++;
    Puffer p;
    puffer_neu(&p);
    for (;;) {
        char c = l->text[l->pos];
        if (c == '\0') {
            jfehler(l, "Die Zeichenkette wurde nicht geschlossen.");
            return NULL;
        }
        if (c == '"') {
            l->pos++;
            break;
        }
        if ((unsigned char)c < 0x20) {
            jfehler(l, "Steuerzeichen in der Zeichenkette an Position %zu.", l->pos);
            return NULL;
        }
        if (c == '\\') {
            l->pos++;
            char f = l->text[l->pos];
            switch (f) {
                case '"': puffer_zeichen(&p, '"'); l->pos++; break;
                case '\\': puffer_zeichen(&p, '\\'); l->pos++; break;
                case '/': puffer_zeichen(&p, '/'); l->pos++; break;
                case 'b': puffer_zeichen(&p, '\b'); l->pos++; break;
                case 'f': puffer_zeichen(&p, '\f'); l->pos++; break;
                case 'n': puffer_zeichen(&p, '\n'); l->pos++; break;
                case 'r': puffer_zeichen(&p, '\r'); l->pos++; break;
                case 't': puffer_zeichen(&p, '\t'); l->pos++; break;
                case 'u': {
                    l->pos++;
                    uint32_t cp;
                    if (!jhex4(l, &cp)) {
                        jfehler(l, "Ungültige Unicode-Flucht.");
                        return NULL;
                    }
                    if (cp >= 0xD800 && cp <= 0xDBFF) {
                        if (l->text[l->pos] != '\\' || l->text[l->pos + 1] != 'u') {
                            jfehler(l, "Ersatzpaar unvollständig.");
                            return NULL;
                        }
                        l->pos += 2;
                        uint32_t unten;
                        if (!jhex4(l, &unten) || unten < 0xDC00 || unten > 0xDFFF) {
                            jfehler(l, "Ungültiges unteres Ersatzzeichen.");
                            return NULL;
                        }
                        cp = 0x10000 + ((cp - 0xD800) << 10) + (unten - 0xDC00);
                    }
                    char *utf8 = utf8_aus_codepoint(cp);
                    puffer_text(&p, utf8);
                    break;
                }
                default:
                    jfehler(l, "Unbekannte Fluchtsequenz „\\%c“.", f);
                    return NULL;
            }
            continue;
        }
        size_t start = l->pos;
        uint32_t cp;
        if (!utf8_dekodieren(l->text, &l->pos, &cp)) break;
        puffer_textlaenge(&p, l->text + start, l->pos - start);
    }
    return puffer_fertig(&p);
}

static Json *jzahl(JsonLeser *l) {
    size_t start = l->pos;
    if (l->text[l->pos] == '-') l->pos++;
    if (l->text[l->pos] == '0') {
        l->pos++;
    } else if (l->text[l->pos] >= '1' && l->text[l->pos] <= '9') {
        while (l->text[l->pos] >= '0' && l->text[l->pos] <= '9') l->pos++;
    } else {
        jfehler(l, "Ungültige Zahl an Position %zu.", start);
        return NULL;
    }
    bool ganz = true;
    if (l->text[l->pos] == '.') {
        ganz = false;
        l->pos++;
        if (!(l->text[l->pos] >= '0' && l->text[l->pos] <= '9')) {
            jfehler(l, "Nachkommastellen fehlen.");
            return NULL;
        }
        while (l->text[l->pos] >= '0' && l->text[l->pos] <= '9') l->pos++;
    }
    if (l->text[l->pos] == 'e' || l->text[l->pos] == 'E') {
        ganz = false;
        l->pos++;
        if (l->text[l->pos] == '+' || l->text[l->pos] == '-') l->pos++;
        if (!(l->text[l->pos] >= '0' && l->text[l->pos] <= '9')) {
            jfehler(l, "Exponent fehlt.");
            return NULL;
        }
        while (l->text[l->pos] >= '0' && l->text[l->pos] <= '9') l->pos++;
    }
    char *roh = xstrndup(l->text + start, l->pos - start);
    if (ganz) {
        errno = 0;
        char *ende = NULL;
        long long wert = strtoll(roh, &ende, 10);
        if (errno != ERANGE && ende && *ende == '\0') {
            return json_int((int64_t)wert);
        }
    }
    errno = 0;
    char *ende = NULL;
    double wert = strtod(roh, &ende);
    if (errno == ERANGE || !ende || *ende != '\0') {
        jfehler(l, "Zahl außerhalb des Bereichs.");
        return NULL;
    }
    return json_real(wert);
}

static Json *jwert(JsonLeser *l) {
    if (++l->tiefe > 512) {
        jfehler(l, "Die JSON-Struktur ist zu tief verschachtelt.");
        return NULL;
    }
    jleerraum(l);
    char c = l->text[l->pos];
    Json *wert = NULL;
    if (c == '{') {
        l->pos++;
        wert = json_object();
        jleerraum(l);
        if (l->text[l->pos] == '}') {
            l->pos++;
        } else {
            for (;;) {
                jleerraum(l);
                char *name = jstring(l);
                if (!name) return NULL;
                jleerraum(l);
                if (l->text[l->pos] != ':') {
                    jfehler(l, "„:“ nach dem Feldnamen erwartet.");
                    return NULL;
                }
                l->pos++;
                Json *kind = jwert(l);
                if (!kind) return NULL;
                json_setzen(wert, name, kind);
                jleerraum(l);
                if (l->text[l->pos] == ',') {
                    l->pos++;
                    continue;
                }
                if (l->text[l->pos] == '}') {
                    l->pos++;
                    break;
                }
                jfehler(l, "„,“ oder „}“ im Objekt erwartet.");
                return NULL;
            }
        }
    } else if (c == '[') {
        l->pos++;
        wert = json_array();
        jleerraum(l);
        if (l->text[l->pos] == ']') {
            l->pos++;
        } else {
            for (;;) {
                Json *kind = jwert(l);
                if (!kind) return NULL;
                json_anfuegen(wert, kind);
                jleerraum(l);
                if (l->text[l->pos] == ',') {
                    l->pos++;
                    continue;
                }
                if (l->text[l->pos] == ']') {
                    l->pos++;
                    break;
                }
                jfehler(l, "„,“ oder „]“ im Feld erwartet.");
                return NULL;
            }
        }
    } else if (c == '"') {
        char *text = jstring(l);
        if (!text) return NULL;
        wert = json_string_uebernehmen(text);
    } else if (strncmp(l->text + l->pos, "wahr", 4) == 0) {
        l->pos += 4;
        wert = json_bool(true);
    } else if (strncmp(l->text + l->pos, "falsch", 6) == 0) {
        l->pos += 6;
        wert = json_bool(false);
    } else if (strncmp(l->text + l->pos, "true", 4) == 0) {
        l->pos += 4;
        wert = json_bool(true);
    } else if (strncmp(l->text + l->pos, "false", 5) == 0) {
        l->pos += 5;
        wert = json_bool(false);
    } else if (strncmp(l->text + l->pos, "null", 4) == 0) {
        l->pos += 4;
        wert = json_null();
    } else if (strncmp(l->text + l->pos, "nichts", 6) == 0) {
        l->pos += 6;
        wert = json_null();
    } else if (c == '-' || (c >= '0' && c <= '9')) {
        wert = jzahl(l);
    } else {
        jfehler(l, "Unerwartetes Zeichen „%c“ an Position %zu.", c ? c : ' ', l->pos);
        return NULL;
    }
    l->tiefe--;
    return wert;
}

bool json_parse(const char *text, Json **ziel, char *fehler, size_t fehler_laenge) {
    if (fehler && fehler_laenge) fehler[0] = '\0';
    *ziel = NULL;
    if (!text) {
        if (fehler && fehler_laenge) snprintf(fehler, fehler_laenge, "Leerer Text.");
        return false;
    }
    JsonLeser l;
    l.text = text;
    l.pos = 0;
    l.fehler = fehler;
    l.fehler_laenge = fehler_laenge;
    l.tiefe = 0;
    Json *wert = jwert(&l);
    if (!wert) return false;
    jleerraum(&l);
    if (l.text[l.pos] != '\0') {
        jfehler(&l, "Überschüssiger Text ab Position %zu.", l.pos);
        json_frei(wert);
        return false;
    }
    *ziel = wert;
    return true;
}

/* ------------------------------------------------------------------ */
/* Schreiber                                                          */
/* ------------------------------------------------------------------ */

static void schreibe_string(Puffer *p, const char *text) {
    puffer_zeichen(p, '"');
    for (size_t i = 0; text[i]; i++) {
        unsigned char c = (unsigned char)text[i];
        switch (c) {
            case '"': puffer_text(p, "\\\""); break;
            case '\\': puffer_text(p, "\\\\"); break;
            case '\b': puffer_text(p, "\\b"); break;
            case '\f': puffer_text(p, "\\f"); break;
            case '\n': puffer_text(p, "\\n"); break;
            case '\r': puffer_text(p, "\\r"); break;
            case '\t': puffer_text(p, "\\t"); break;
            default:
                if (c < 0x20) {
                    puffer_format(p, "\\u%04x", c);
                } else {
                    puffer_zeichen(p, (char)c);
                }
        }
    }
    puffer_zeichen(p, '"');
}

static void schreibe(Puffer *p, const Json *wert, bool huebsch, int tiefe) {
    if (!wert) {
        puffer_text(p, "null");
        return;
    }
    switch (wert->art) {
        case J_NULL:
            puffer_text(p, "null");
            break;
        case J_BOOL:
            puffer_text(p, wert->wahrheit ? "true" : "false");
            break;
        case J_INT:
            puffer_format(p, "%lld", (long long)wert->ganz);
            break;
        case J_REAL: {
            if (wert->real == floor(wert->real) && fabs(wert->real) < 1e15) {
                puffer_format(p, "%.0f", wert->real);
            } else {
                puffer_format(p, "%.17g", wert->real);
            }
            break;
        }
        case J_STRING:
            schreibe_string(p, wert->text);
            break;
        case J_ARRAY:
            puffer_zeichen(p, '[');
            for (size_t i = 0; i < wert->anzahl; i++) {
                if (i) puffer_zeichen(p, ',');
                if (huebsch) {
                    puffer_zeichen(p, '\n');
                    for (int k = 0; k <= tiefe; k++) puffer_text(p, "  ");
                }
                schreibe(p, wert->elemente[i], huebsch, tiefe + 1);
            }
            if (huebsch && wert->anzahl) {
                puffer_zeichen(p, '\n');
                for (int k = 0; k < tiefe; k++) puffer_text(p, "  ");
            }
            puffer_zeichen(p, ']');
            break;
        case J_OBJECT:
            puffer_zeichen(p, '{');
            for (size_t i = 0; i < wert->felder_anzahl; i++) {
                if (i) puffer_zeichen(p, ',');
                if (huebsch) {
                    puffer_zeichen(p, '\n');
                    for (int k = 0; k <= tiefe; k++) puffer_text(p, "  ");
                }
                schreibe_string(p, wert->schluessel[i]);
                puffer_zeichen(p, ':');
                if (huebsch) puffer_zeichen(p, ' ');
                schreibe(p, wert->werte[i], huebsch, tiefe + 1);
            }
            if (huebsch && wert->felder_anzahl) {
                puffer_zeichen(p, '\n');
                for (int k = 0; k < tiefe; k++) puffer_text(p, "  ");
            }
            puffer_zeichen(p, '}');
            break;
    }
}

char *json_schreiben(const Json *wert, bool huebsch) {
    Puffer p;
    puffer_neu(&p);
    schreibe(&p, wert, huebsch, 0);
    return puffer_fertig(&p);
}

void json_frei(Json *wert) {
    /* Bewusst rekursiv freigebend: nur beim Herunterfahren und für kleine
     * Kurzlebigkeiten nötig; der Deuter lebt ohnehin prozesslang. */
    if (!wert) return;
    switch (wert->art) {
        case J_STRING:
            free(wert->text);
            break;
        case J_ARRAY:
            for (size_t i = 0; i < wert->anzahl; i++) json_frei(wert->elemente[i]);
            free(wert->elemente);
            break;
        case J_OBJECT:
            for (size_t i = 0; i < wert->felder_anzahl; i++) {
                free(wert->schluessel[i]);
                json_frei(wert->werte[i]);
            }
            free(wert->schluessel);
            free(wert->werte);
            break;
        default:
            break;
    }
    free(wert);
}

const char *json_text_darstellung(const Json *wert) {
    static char *zwischenspeicher;
    free(zwischenspeicher);
    zwischenspeicher = json_schreiben(wert, false);
    return zwischenspeicher;
}
