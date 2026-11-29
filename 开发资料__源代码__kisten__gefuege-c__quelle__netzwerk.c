/*
 * HTTP/1.1: reiner C-Dienst und -Client auf POSIX-Sockets.
 *
 * Der Dienst spricht dasselbe Protokoll wie der Rust-Dienst:
 *   GET  /gesundheit
 *   GET  /
 *   POST /aufruf   {"protokoll":1,"schnittstelle":…,"zugang":…,
 *                    "parameter":{…},"sitzung":…}
 * Antwort: {"ok":true,"daten":…} oder
 *          {"ok":false,"fehler":{"art":…,"text":…}}
 *
 * Jede Verbindung erhält einen eigenen Faden; der Deuter ist durch einen
 * Mutex geschützt. Tabellen werden nach jedem verändernden Aufruf als
 * JSON-Datei gesichert.
 */
#define _POSIX_C_SOURCE 200809L

#include "gefuege.h"

#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <netdb.h>
#include <netinet/in.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/socket.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>

#define MAX_ANFRAGE (4 * 1024 * 1024)
#define MAX_KOPFZEILEN 64
#define ZEITLIMIT_SEKUNDEN 30

typedef struct {
    Deuter *deuter;
    Programm *programm;
    char *datenpfad;
    bool still;
    pthread_mutex_t mutex;
} Dienstzustand;

static Dienstzustand ZUSTAND;

/* ------------------------------------------------------------------ */
/* Hilfsfunktionen                                                    */
/* ------------------------------------------------------------------ */

static void http_antwort_schreiben(int fd, int status, const char *rumpf) {
    const char *grund = "OK";
    switch (status) {
        case 200: grund = "OK"; break;
        case 400: grund = "Bad Request"; break;
        case 404: grund = "Not Found"; break;
        case 405: grund = "Method Not Allowed"; break;
        case 413: grund = "Payload Too Large"; break;
        case 500: grund = "Internal Server Error"; break;
        default: grund = "Error"; break;
    }
    char kopf[512];
    int n = snprintf(kopf, sizeof kopf,
                     "HTTP/1.1 %d %s\r\n"
                     "Content-Type: application/json; charset=utf-8\r\n"
                     "Content-Length: %zu\r\n"
                     "Connection: close\r\n"
                     "Cache-Control: no-store\r\n\r\n",
                     status, grund, strlen(rumpf));
    if (n > 0) {
        size_t rest = (size_t)n;
        const char *p = kopf;
        while (rest > 0) {
            ssize_t w = write(fd, p, rest);
            if (w <= 0) return;
            p += w;
            rest -= (size_t)w;
        }
    }
    size_t rest = strlen(rumpf);
    const char *p = rumpf;
    while (rest > 0) {
        ssize_t w = write(fd, p, rest);
        if (w <= 0) return;
        p += w;
        rest -= (size_t)w;
    }
}

static void antworte_fehler(int fd, int status, const char *art, const char *text) {
    Json *antwort = json_object();
    json_setzen(antwort, "ok", json_bool(false));
    Json *fehler = json_object();
    json_setzen(fehler, "art", json_string(art));
    json_setzen(fehler, "text", json_string(text));
    json_setzen(antwort, "fehler", fehler);
    char *text_json = json_schreiben(antwort, false);
    http_antwort_schreiben(fd, status, text_json);
    free(text_json);
    json_frei(antwort);
}

static void antworte_ok(int fd, Json *daten) {
    Json *antwort = json_object();
    json_setzen(antwort, "ok", json_bool(true));
    json_setzen(antwort, "daten", daten);
    char *text_json = json_schreiben(antwort, false);
    http_antwort_schreiben(fd, 200, text_json);
    free(text_json);
    json_frei(antwort);
}

/* Liest einen HTTP-Kopf bis zur Leerzeile. Gibt die Content-Length zurück. */
static bool lese_anfrage(int fd, char **koerper, size_t *koerper_laenge,
                         char *methode, size_t methode_laenge, char *pfad,
                         size_t pfad_laenge) {
    Puffer p;
    puffer_neu(&p);
    char block[4096];
    size_t kopf_ende = (size_t)-1;
    size_t such_pos = 0;
    *koerper = NULL;
    *koerper_laenge = 0;
    for (;;) {
        if (p.laenge > (size_t)MAX_ANFRAGE + 65536) return false;
        if (kopf_ende == (size_t)-1) {
            /* nach "\r\n\r\n" oder "\n\n" suchen, ab der letzten Position */
            for (size_t i = such_pos; i < p.laenge; i++) {
                if (p.daten[i] == '\n') {
                    if (i + 1 < p.laenge && p.daten[i + 1] == '\n') {
                        kopf_ende = i + 2;
                        break;
                    }
                    if (i + 2 < p.laenge && p.daten[i + 1] == '\r' &&
                        p.daten[i + 2] == '\n') {
                        kopf_ende = i + 3;
                        break;
                    }
                }
            }
            such_pos = p.laenge > 3 ? p.laenge - 3 : 0;
        }
        if (kopf_ende != (size_t)-1) {
            /* Content-Length ermitteln */
            char *kopf = xstrndup(p.daten, kopf_ende);
            long inhalt = 0;
            char *zeile = kopf;
            int zeilennummer = 0;
            while (*zeile) {
                char *ende = strchr(zeile, '\n');
                if (ende) *ende = '\0';
                size_t len = strlen(zeile);
                if (len && zeile[len - 1] == '\r') zeile[len - 1] = '\0';
                if (zeilennummer == 0) {
                    char *a = strchr(zeile, ' ');
                    if (a) {
                        size_t ml = (size_t)(a - zeile);
                        if (ml >= methode_laenge) ml = methode_laenge - 1;
                        memcpy(methode, zeile, ml);
                        methode[ml] = '\0';
                        char *b = strchr(a + 1, ' ');
                        size_t pl = b ? (size_t)(b - (a + 1)) : strlen(a + 1);
                        if (pl >= pfad_laenge) pl = pfad_laenge - 1;
                        memcpy(pfad, a + 1, pl);
                        pfad[pl] = '\0';
                    }
                } else if (strncasecmp(zeile, "content-length:", 15) == 0) {
                    inhalt = strtol(zeile + 15, NULL, 10);
                }
                zeilennummer++;
                if (!ende) break;
                zeile = ende + 1;
            }
            free(kopf);
            if (inhalt < 0 || inhalt > MAX_ANFRAGE) {
                http_antwort_schreiben(fd, 413,
                                       "{\"ok\":false,\"fehler\":{\"art\":\"netzwerk.zu_gross\","
                                       "\"text\":\"Die Anfrage ist zu groß.\"}}");
                return false;
            }
            while (p.laenge < kopf_ende + (size_t)inhalt) {
                ssize_t n = read(fd, block, sizeof block);
                if (n <= 0) return false;
                puffer_textlaenge(&p, block, (size_t)n);
            }
            *koerper = xstrndup(p.daten + kopf_ende, (size_t)inhalt);
            *koerper_laenge = (size_t)inhalt;
            return true;
        }
        ssize_t n = read(fd, block, sizeof block);
        if (n <= 0) return false;
        puffer_textlaenge(&p, block, (size_t)n);
    }
}

/* ------------------------------------------------------------------ */
/* Aufruf verarbeiten                                                 */
/* ------------------------------------------------------------------ */

static void aufruf_behandeln(int fd, const char *rumpf) {
    Json *anfrage = NULL;
    char meldung[512];
    if (!json_parse(rumpf, &anfrage, meldung, sizeof meldung)) {
        char text[600];
        snprintf(text, sizeof text,
                 "Die Anfrage ist kein gültiges Aufruf-JSON: %s", meldung);
        antworte_fehler(fd, 400, "netzwerk.json", text);
        return;
    }
    if (anfrage->art != J_OBJECT) {
        antworte_fehler(fd, 400, "netzwerk.json",
                        "Die Anfrage muss ein JSON-Objekt sein.");
        return;
    }
    int64_t protokoll = 0;
    Json *p = json_holen(anfrage, "protokoll");
    if (!p || !json_als_int(p, &protokoll) || protokoll != 1) {
        antworte_fehler(fd, 200, "netzwerk.protokoll",
                        "Es wird Protokollversion 1 erwartet.");
        return;
    }
    Json *schnittstelle = json_holen(anfrage, "schnittstelle");
    Json *zugang = json_holen(anfrage, "zugang");
    if (!schnittstelle || schnittstelle->art != J_STRING ||
        !zugang || zugang->art != J_STRING) {
        antworte_fehler(fd, 400, "netzwerk.json",
                        "„schnittstelle“ und „zugang“ müssen Zeichenketten sein.");
        return;
    }
    Json *parameter = json_holen(anfrage, "parameter");
    if (!parameter) parameter = json_object();
    Json *sitzung = json_holen(anfrage, "sitzung");
    const char *sitzung_text = (sitzung && sitzung->art == J_STRING) ? sitzung->text : NULL;

    /*
     * Der Dienst und eigenständige Programme können dieselbe Ablagedatei
     * benutzen. Damit keiner die Änderungen des anderen überschreibt, wird
     * jede Anfrage unter der Dateisperre ausgeführt: sperren → neu laden →
     * ausführen → sichern → entsperren. Innerhalb des Prozesses sorgt der
     * Mutex dafür, dass nur ein Faden gleichzeitig arbeitet.
     */
    pthread_mutex_lock(&ZUSTAND.mutex);
    int sperre = -1;
    char sperrfehler[512];
    bool sperr_ok = true;
    if (ZUSTAND.datenpfad) {
        sperre = deuter_speicher_sperren(ZUSTAND.datenpfad, sperrfehler,
                                         sizeof sperrfehler);
        if (sperre < 0) {
            sperr_ok = false;
        }
    }

    Json *ergebnis = NULL;
    Diagnose fehler;
    memset(&fehler, 0, sizeof fehler);
    bool ok = false;
    char art[128];
    char text[2048];
    art[0] = '\0';
    text[0] = '\0';

    if (!sperr_ok) {
        snprintf(art, sizeof art, "%s", "datenbank.sperre");
        snprintf(text, sizeof text, "%s", sperrfehler);
    } else {
        if (ZUSTAND.datenpfad) {
            char ladefehler[512];
            if (!deuter_speicher_laden(ZUSTAND.deuter, ZUSTAND.datenpfad,
                                       ladefehler, sizeof ladefehler)) {
                fprintf(stderr, "warnung[daten.laden]: %s\n", ladefehler);
            }
        }
        ok = deuter_rufe_zugang_json(ZUSTAND.deuter, schnittstelle->text,
                                     zugang->text, parameter, sitzung_text,
                                     &ergebnis, &fehler);
        if (ok && ZUSTAND.datenpfad && deuter_speicher_geaendert(ZUSTAND.deuter)) {
            char speicherfehler[512];
            if (!deuter_speicher_sichern(ZUSTAND.deuter, ZUSTAND.datenpfad,
                                         speicherfehler, sizeof speicherfehler)) {
                fprintf(stderr, "warnung[daten.sichern]: %s\n", speicherfehler);
            }
        }
        snprintf(art, sizeof art, "%s",
                 fehler.gesetzt ? fehler.code : "intern.fehler");
        snprintf(text, sizeof text, "%s", fehler.gesetzt ? fehler.text : "");
    }
    bool ergebnis_ok = ok;
    deuter_speicher_entsperren(sperre);
    pthread_mutex_unlock(&ZUSTAND.mutex);

    if (ergebnis_ok) {
        antworte_ok(fd, ergebnis);
    } else {
        antworte_fehler(fd, 200, art, text);
    }
    json_frei(anfrage);
}

/* ------------------------------------------------------------------ */
/* Verbindung                                                         */
/* ------------------------------------------------------------------ */

typedef struct {
    int fd;
} Verbindung;

static void *verbindung_bearbeiten(void *argument) {
    Verbindung *v = argument;
    int fd = v->fd;
    free(v);
    struct timeval tv;
    tv.tv_sec = ZEITLIMIT_SEKUNDEN;
    tv.tv_usec = 0;
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv);
    setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &tv, sizeof tv);

    char methode[16];
    char pfad[1024];
    char *koerper = NULL;
    size_t koerper_laenge = 0;
    if (!lese_anfrage(fd, &koerper, &koerper_laenge, methode, sizeof methode,
                      pfad, sizeof pfad)) {
        close(fd);
        return NULL;
    }

    if (strcmp(methode, "GET") == 0 && strcmp(pfad, "/gesundheit") == 0) {
        Json *daten = json_object();
        json_setzen(daten, "ok", json_bool(true));
        json_setzen(daten, "dienst", json_string("gefuege-c"));
        json_setzen(daten, "dienste", json_int((int64_t)ZUSTAND.programm->dienste_anzahl));
        json_setzen(daten, "protokoll", json_int(1));
        pthread_mutex_lock(&ZUSTAND.mutex);
        json_setzen(daten, "sitzungen",
                    json_int((int64_t)deuter_sitzungszahl(ZUSTAND.deuter)));
        pthread_mutex_unlock(&ZUSTAND.mutex);
        char *text = json_schreiben(daten, false);
        http_antwort_schreiben(fd, 200, text);
        free(text);
        json_frei(daten);
    } else if (strcmp(methode, "GET") == 0 &&
               (strcmp(pfad, "/") == 0 || strcmp(pfad, "/index.html") == 0)) {
        Json *daten = json_object();
        json_setzen(daten, "ok", json_bool(true));
        json_setzen(daten, "dienst", json_string("gefuege-c"));
        json_setzen(daten, "protokoll", json_int(1));
        json_setzen(daten, "aufruf", json_string("POST /aufruf"));
        json_setzen(daten, "gesundheit", json_string("GET /gesundheit"));
        char *text = json_schreiben(daten, false);
        http_antwort_schreiben(fd, 200, text);
        free(text);
        json_frei(daten);
    } else if (strcmp(methode, "POST") == 0 &&
               strncmp(pfad, "/aufruf", 7) == 0) {
        aufruf_behandeln(fd, koerper ? koerper : "");
    } else if (strcmp(methode, "POST") == 0) {
        antworte_fehler(fd, 404, "netzwerk.pfad",
                        "Unbekannter Pfad. Nutze POST /aufruf oder GET /gesundheit.");
    } else {
        antworte_fehler(fd, 404, "netzwerk.pfad",
                        "Unbekannter Pfad. Nutze POST /aufruf oder GET /gesundheit.");
    }
    free(koerper);
    close(fd);
    return NULL;
}

/* ------------------------------------------------------------------ */
/* Dienststart                                                        */
/* ------------------------------------------------------------------ */

int http_dienst_starten(Programm *programm, const char *adresse,
                        const char *datenpfad, bool still) {
    signal(SIGPIPE, SIG_IGN);

    char host[256] = "127.0.0.1";
    int port = 7878;
    const char *doppelpunkt = strrchr(adresse, ':');
    if (doppelpunkt) {
        size_t hl = (size_t)(doppelpunkt - adresse);
        if (hl >= sizeof host) hl = sizeof host - 1;
        memcpy(host, adresse, hl);
        host[hl] = '\0';
        port = atoi(doppelpunkt + 1);
    } else {
        port = atoi(adresse);
    }

    ZUSTAND.programm = programm;
    ZUSTAND.deuter = deuter_neu(programm);
    ZUSTAND.deuter->still = still;
    ZUSTAND.datenpfad = datenpfad ? xstrdup(datenpfad) : NULL;
    ZUSTAND.still = still;
    pthread_mutex_init(&ZUSTAND.mutex, NULL);

    if (datenpfad) {
        char fehler[512];
        if (!deuter_speicher_laden(ZUSTAND.deuter, datenpfad, fehler,
                                   sizeof fehler)) {
            fprintf(stderr, "fehler[daten.laden]: %s\n", fehler);
            return 1;
        }
    }
    /* Ein vorhandenes Initialisierungswerk wird beim Start einmal ausgeführt;
     * leere Tabellen (Erststart) werden so mit Standarddaten gefüllt. */
    if (programm_werk(programm, "Initialisieren")) {
        Diagnose fehler;
        memset(&fehler, 0, sizeof fehler);
        if (!deuter_deute_werk(ZUSTAND.deuter, "Initialisieren", &fehler)) {
            diagnose_drucken(&fehler);
            return 1;
        }
        if (datenpfad && deuter_speicher_geaendert(ZUSTAND.deuter)) {
            char meldung[512];
            if (!deuter_speicher_sichern(ZUSTAND.deuter, datenpfad, meldung,
                                         sizeof meldung)) {
                fprintf(stderr, "fehler[daten.sichern]: %s\n", meldung);
            }
        }
    }

    int listener = socket(AF_INET, SOCK_STREAM, 0);
    if (listener < 0) {
        fprintf(stderr, "fehler[netzwerk.socket]: %s\n", strerror(errno));
        return 1;
    }
    int eins = 1;
    setsockopt(listener, SOL_SOCKET, SO_REUSEADDR, &eins, sizeof eins);
    struct sockaddr_in adr;
    memset(&adr, 0, sizeof adr);
    adr.sin_family = AF_INET;
    adr.sin_port = htons((uint16_t)port);
    if (inet_pton(AF_INET, host, &adr.sin_addr) != 1) {
        struct addrinfo hinweise;
        memset(&hinweise, 0, sizeof hinweise);
        hinweise.ai_family = AF_INET;
        hinweise.ai_socktype = SOCK_STREAM;
        struct addrinfo *ergebnis = NULL;
        if (getaddrinfo(host, NULL, &hinweise, &ergebnis) != 0 || !ergebnis) {
            fprintf(stderr, "fehler[netzwerk.adresse]: „%s“ ist nicht auflösbar.\n",
                    host);
            close(listener);
            return 1;
        }
        adr.sin_addr = ((struct sockaddr_in *)ergebnis->ai_addr)->sin_addr;
        freeaddrinfo(ergebnis);
    }
    if (bind(listener, (struct sockaddr *)&adr, sizeof adr) != 0) {
        fprintf(stderr, "fehler[netzwerk.bind]: Der Dienst konnte nicht an %s:%d "
                        "gebunden werden: %s\n", host, port, strerror(errno));
        close(listener);
        return 1;
    }
    if (listen(listener, 64) != 0) {
        fprintf(stderr, "fehler[netzwerk.listen]: %s\n", strerror(errno));
        close(listener);
        return 1;
    }

    if (!still) {
        printf("Gefüge-C-Dienst lauscht auf http://%s:%d/aufruf\n", host, port);
        printf("Protokollversion: 1 · Tabellen: %s\n",
               datenpfad ? datenpfad : "(nur im Speicher)");
        fflush(stdout);
    }

    for (;;) {
        struct sockaddr_in gegen;
        socklen_t laenge = sizeof gegen;
        int fd = accept(listener, (struct sockaddr *)&gegen, &laenge);
        if (fd < 0) {
            if (errno == EINTR) continue;
            fprintf(stderr, "fehler[netzwerk.annahme]: %s\n", strerror(errno));
            continue;
        }
        Verbindung *v = xmalloc(sizeof *v);
        v->fd = fd;
        pthread_t faden;
        if (pthread_create(&faden, NULL, verbindung_bearbeiten, v) != 0) {
            close(fd);
            free(v);
            continue;
        }
        pthread_detach(faden);
    }
    return 0;
}

/* ------------------------------------------------------------------ */
/* Client                                                             */
/* ------------------------------------------------------------------ */

int http_aufruf(const char *adresse, Json *aufruf, Json **antwort, char *fehler,
                size_t fehler_laenge, int zeitlimit_ms) {
    if (fehler && fehler_laenge) fehler[0] = '\0';
    *antwort = NULL;
    char host[256] = "127.0.0.1";
    int port = 80;
    const char *rest = adresse;
    if (strncmp(rest, "http://", 7) == 0) rest += 7;
    char kopie[512];
    snprintf(kopie, sizeof kopie, "%s", rest);
    char *slash = strchr(kopie, '/');
    if (slash) *slash = '\0';
    char *doppelpunkt = strrchr(kopie, ':');
    if (doppelpunkt) {
        *doppelpunkt = '\0';
        port = atoi(doppelpunkt + 1);
    }
    snprintf(host, sizeof host, "%s", kopie);

    struct addrinfo hinweise;
    memset(&hinweise, 0, sizeof hinweise);
    hinweise.ai_family = AF_INET;
    hinweise.ai_socktype = SOCK_STREAM;
    struct addrinfo *ergebnis = NULL;
    char port_text[16];
    snprintf(port_text, sizeof port_text, "%d", port);
    if (getaddrinfo(host, port_text, &hinweise, &ergebnis) != 0 || !ergebnis) {
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "Die Dienstadresse „%s“ ist nicht "
                                            "auflösbar.", adresse);
        }
        return 1;
    }
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) {
        freeaddrinfo(ergebnis);
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "Socket: %s", strerror(errno));
        }
        return 1;
    }
    if (connect(fd, ergebnis->ai_addr, ergebnis->ai_addrlen) != 0) {
        freeaddrinfo(ergebnis);
        close(fd);
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "Keine Verbindung zu „%s“: %s",
                     adresse, strerror(errno));
        }
        return 1;
    }
    freeaddrinfo(ergebnis);
    if (zeitlimit_ms > 0) {
        struct timeval tv;
        tv.tv_sec = zeitlimit_ms / 1000;
        tv.tv_usec = (zeitlimit_ms % 1000) * 1000;
        setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv);
        setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &tv, sizeof tv);
    }

    char *rumpf = json_schreiben(aufruf, false);
    char kopf[1024];
    snprintf(kopf, sizeof kopf,
             "POST /aufruf HTTP/1.1\r\nHost: %s:%d\r\n"
             "Content-Type: application/json; charset=utf-8\r\n"
             "Content-Length: %zu\r\nConnection: close\r\n\r\n",
             host, port, strlen(rumpf));
    if (write(fd, kopf, strlen(kopf)) < 0 || write(fd, rumpf, strlen(rumpf)) < 0) {
        free(rumpf);
        close(fd);
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "Senden fehlgeschlagen: %s",
                     strerror(errno));
        }
        return 1;
    }
    free(rumpf);

    Puffer p;
    puffer_neu(&p);
    char block[4096];
    for (;;) {
        ssize_t n = read(fd, block, sizeof block);
        if (n < 0) {
            close(fd);
            if (fehler && fehler_laenge) {
                snprintf(fehler, fehler_laenge, "Lesen fehlgeschlagen: %s",
                         strerror(errno));
            }
            return 1;
        }
        if (n == 0) break;
        puffer_textlaenge(&p, block, (size_t)n);
    }
    close(fd);
    char *antwort_text = puffer_fertig(&p);
    char *trenner = strstr(antwort_text, "\r\n\r\n");
    size_t kopf_laenge = trenner ? (size_t)(trenner - antwort_text) + 4 : 0;
    int status = 0;
    sscanf(antwort_text, "HTTP/%*s %d", &status);
    char *koerper = antwort_text + kopf_laenge;
    char meldung[512];
    if (!json_parse(koerper, antwort, meldung, sizeof meldung)) {
        if (fehler && fehler_laenge) {
            snprintf(fehler, fehler_laenge, "Ungültige Antwort (HTTP %d): %s",
                     status, meldung);
        }
        free(antwort_text);
        return 1;
    }
    free(antwort_text);
    return 0;
}
