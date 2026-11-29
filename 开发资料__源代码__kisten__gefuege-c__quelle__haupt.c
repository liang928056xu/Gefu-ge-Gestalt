/*
 * Gefüge C — Befehlszeile, Projektlader und interaktive Sitzung.
 *
 * Das Programm ist ein eigenständiger Deuter. Es liest .gef-Quellen, prüft
 * die Syntax, führt ein Werk aus und bietet ohne Datei eine REPL. Für den
 * Doppelklick auf macOS liegt zusätzlich ein App-Bündel bei (eigenes,
 * natives Fenster); die gesamte Programmlogik bleibt in C.
 */
#define _POSIX_C_SOURCE 200809L

#include "gefuege.h"

#include <dirent.h>
#include <errno.h>
#include <limits.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

#ifdef __APPLE__
#include <mach-o/dyld.h>
#endif

#define VERSION "0.3.0"

static const char *HILFE =
    "Gefüge C " VERSION " — eigenständiger Deuter in C (ohne Rust, ohne Hostskript)\n"
    "\n"
    "Aufruf:\n"
    "  gefuege-c <datei.gef> [--werk Name] [--stumm]\n"
    "  gefuege-c prüfen <datei.gef>        Syntax und Importe prüfen\n"
    "  gefuege-c ausführen <datei.gef>     Programm ausführen\n"
    "  gefuege-c testen <verzeichnis>      alle .gef-Dateien eines Verzeichnisses prüfen\n"
    "  gefuege-c --code \"…\"              Quelltext direkt ausführen\n"
    "  gefuege-c <datei> --dienst <d> --zugang <z> --argument n=wert …\n"
    "                                     Dienstzugang direkt aufrufen\n"
    "  gefuege-c dienst <datei.gef> [--adresse host:port] [--daten datei.json]\n"
    "                                     HTTP-Dienst starten (reines C)\n"
    "  gefuege-c [--interaktiv]            interaktive Sitzung (REPL)\n"
    "  gefuege-c hilfe | version\n"
    "\n"
    "Optionen:\n"
    "  --werk <name>     Werk auswählen; bei --dienst vorher ausführen\n"
    "  --stumm           Programmausgaben unterdrücken\n"
    "  --dienst <name>   Dienst für einen direkten Zugangsaufruf\n"
    "  --zugang <name>   Zugang des Dienstes\n"
    "  --argument n=w    Argument; mehrfach angebbar\n"
    "  --anmelden u:p    vor dem Zugangsaufruf „Anmelden“ ausführen\n"
    "  --adresse h:p     Bindeadresse des HTTP-Dienstes (Standard 127.0.0.1:7878)\n"
    "  --daten <pfad>    JSON-Datei für Tabellen; ohne Angabe nur im Speicher\n"
    "  -h, --hilfe       diese Hilfe\n"
    "  -V, --version     Version ausgeben\n"
    "\n"
    "In der Sitzung: :hilfe  :laden <datei>  :werk <name>  :werke\n"
    "                :variablen  :zuruecksetzen  :beenden\n";

/* ------------------------------------------------------------------ */
/* Projektlader                                                       */
/* ------------------------------------------------------------------ */

typedef struct {
    char **daten;
    size_t anzahl;
    size_t kapazitaet;
} PfadListe;

static bool pfadliste_enthaelt(PfadListe *l, const char *pfad) {
    for (size_t i = 0; i < l->anzahl; i++) {
        if (strcmp(l->daten[i], pfad) == 0) return true;
    }
    return false;
}

static void pfadliste_anfuegen(PfadListe *l, const char *pfad) {
    if (l->anzahl == l->kapazitaet) {
        l->kapazitaet = l->kapazitaet ? l->kapazitaet * 2 : 8;
        l->daten = xrealloc(l->daten, l->kapazitaet * sizeof(char *));
    }
    l->daten[l->anzahl++] = xstrdup(pfad);
}

static char *datei_inhalt(const char *pfad, Diagnose *fehler) {
    FILE *f = fopen(pfad, "rb");
    if (!f) {
        diagnose_setzen(fehler, pfad, 1, 1, "cli.datei_lesen",
                        "Die Datei konnte nicht gelesen werden: %s",
                        strerror(errno));
        return NULL;
    }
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

static char *verzeichnis_von(const char *pfad) {
    const char *slash = strrchr(pfad, '/');
    if (!slash) return xstrdup(".");
    if (slash == pfad) return xstrdup("/");
    return xstrndup(pfad, (size_t)(slash - pfad));
}

static bool lade_rekursiv(const char *pfad, PfadListe *geladen,
                          PfadListe *stapel, Programm **ziel, Diagnose *fehler) {
    char aufloesung[PATH_MAX];
    if (!realpath(pfad, aufloesung)) {
        diagnose_setzen(fehler, pfad, 1, 1, "modul.nicht_gefunden",
                        "Die Datei „%s“ existiert nicht: %s", pfad, strerror(errno));
        return false;
    }
    if (pfadliste_enthaelt(stapel, aufloesung)) {
        diagnose_setzen(fehler, pfad, 1, 1, "modul.zyklus",
                        "Der Importzyklus über „%s“ ist nicht zulässig.", pfad);
        return false;
    }
    if (pfadliste_enthaelt(geladen, aufloesung)) {
        *ziel = programm_neu(pfad);
        return true;
    }
    char *quelle = datei_inhalt(aufloesung, fehler);
    if (!quelle) return false;
    Programm *p = NULL;
    if (!satz_analysiere(quelle, aufloesung, &p, fehler)) return false;
    pfadliste_anfuegen(stapel, aufloesung);
    for (size_t i = 0; i < p->importe.anzahl; i++) {
        Import *im = &p->importe.daten[i];
        char *basis = verzeichnis_von(aufloesung);
        char *zielpfad = im->pfad[0] == '/' ? xstrdup(im->pfad)
                                           : xasprintf("%s/%s", basis, im->pfad);
        if (access(zielpfad, R_OK) != 0) {
            diagnose_setzen(fehler, aufloesung, im->zeile, im->spalte,
                            "modul.nicht_gefunden",
                            "Die importierte Datei „%s“ existiert nicht.", zielpfad);
            return false;
        }
        Programm *teil = NULL;
        if (!lade_rekursiv(zielpfad, geladen, stapel, &teil, fehler)) return false;
        programm_verschmelzen(p, teil);
    }
    if (stapel->anzahl > 0) stapel->anzahl--;
    pfadliste_anfuegen(geladen, aufloesung);
    *ziel = p;
    return true;
}

static Programm *programm_laden(const char *pfad, Diagnose *fehler) {
    PfadListe geladen = {0};
    PfadListe stapel = {0};
    Programm *p = NULL;
    if (!lade_rekursiv(pfad, &geladen, &stapel, &p, fehler)) return NULL;
    return p;
}

/* ------------------------------------------------------------------ */
/* Ausführen                                                          */
/* ------------------------------------------------------------------ */

static int fuehre_programm_aus(Programm *p, const char *werk, bool still) {
    Deuter *d = deuter_neu(p);
    d->still = still;
    Diagnose fehler;
    memset(&fehler, 0, sizeof fehler);
    bool ok;
    if (werk) {
        ok = deuter_deute_werk(d, werk, &fehler);
    } else {
        ok = deuter_deute_erstes_werk(d, &fehler);
    }
    if (!ok) {
        diagnose_drucken(&fehler);
        return 1;
    }
    return 0;
}

static int befehl_ausfuehren(const char *pfad, const char *werk, bool still,
                             const char *daten) {
    Diagnose fehler;
    memset(&fehler, 0, sizeof fehler);
    Programm *p = programm_laden(pfad, &fehler);
    if (!p) {
        diagnose_drucken(&fehler);
        return 2;
    }
    Deuter *d = deuter_neu(p);
    d->still = still;
    /* Sperre über den ganzen Lade-Ändere-Schreibe-Zyklus: ohne sie verlieren
     * parallel gestartete Programme gegenseitig ihre Änderungen. */
    int sperre = -1;
    char meldung[512];
    if (daten) {
        sperre = deuter_speicher_sperren(daten, meldung, sizeof meldung);
        if (sperre < 0) {
            fprintf(stderr, "fehler[daten.sperre]: %s\n", meldung);
            return 2;
        }
        if (!deuter_speicher_laden(d, daten, meldung, sizeof meldung)) {
            fprintf(stderr, "fehler[daten.laden]: %s\n", meldung);
            deuter_speicher_entsperren(sperre);
            return 2;
        }
    }
    bool ok = werk ? deuter_deute_werk(d, werk, &fehler)
                   : deuter_deute_erstes_werk(d, &fehler);
    if (!ok) {
        diagnose_drucken(&fehler);
        deuter_speicher_entsperren(sperre);
        return 1;
    }
    if (daten) {
        if (!deuter_speicher_sichern(d, daten, meldung, sizeof meldung)) {
            fprintf(stderr, "fehler[daten.sichern]: %s\n", meldung);
            deuter_speicher_entsperren(sperre);
            return 1;
        }
        deuter_speicher_entsperren(sperre);
    }
    return 0;
}

static int befehl_pruefen(const char *pfad) {
    Diagnose fehler;
    memset(&fehler, 0, sizeof fehler);
    Programm *p = programm_laden(pfad, &fehler);
    if (!p) {
        diagnose_drucken(&fehler);
        return 2;
    }
    printf("prüfung erfolgreich: %s (%zu Strukturen, %zu Tabellen, "
           "%zu Prozeduren, %zu Dienste)\n",
           pfad, p->strukturen_anzahl, p->tabellen_anzahl,
           p->prozeduren_anzahl, p->dienste_anzahl);
    return 0;
}

/* Ruft den Zugang „Anmelden“ auf und liefert das Sitzungstoken. */
static bool anmelden_fuer_cli(Deuter *d, const char *dienst, const char *benutzer,
                              const char *kennwort, char **token, Diagnose *fehler) {
    const char *namen[] = {"benutzer", "kennwort"};
    const char *werte[] = {benutzer, kennwort};
    Wert *erg = NULL;
    if (!deuter_deute_zugang(d, dienst, "Anmelden", namen, werte, 2, &erg, fehler)) {
        return false;
    }
    if (!erg || erg->art != WERT_SCHRIFT) {
        diagnose_setzen(fehler, d->programm->datei, 1, 1, "berechtigung.anmeldung",
                        "Der Zugang „Anmelden“ hat kein Sitzungstoken geliefert.");
        return false;
    }
    *token = xstrdup(erg->u.schrift);
    deuter_sitzung_setzen(d, *token, benutzer, "");
    return true;
}

static int befehl_dienst(const char *pfad, const char *werk, const char *dienst,
                         const char *zugang, const char **namen,
                         const char **werte, size_t anzahl, bool still,
                         const char *datenpfad, const char *anmelden) {
    Diagnose fehler;
    memset(&fehler, 0, sizeof fehler);
    Programm *p = programm_laden(pfad, &fehler);
    if (!p) {
        diagnose_drucken(&fehler);
        return 2;
    }
    Deuter *d = deuter_neu(p);
    d->still = still;
    int sperre = -1;
    if (datenpfad) {
        char meldung[512];
        sperre = deuter_speicher_sperren(datenpfad, meldung, sizeof meldung);
        if (sperre < 0) {
            fprintf(stderr, "fehler[daten.sperre]: %s\n", meldung);
            return 2;
        }
        if (!deuter_speicher_laden(d, datenpfad, meldung, sizeof meldung)) {
            fprintf(stderr, "fehler[daten.laden]: %s\n", meldung);
            deuter_speicher_entsperren(sperre);
            return 2;
        }
    }
    if (werk) {
        if (!deuter_deute_werk(d, werk, &fehler)) {
            diagnose_drucken(&fehler);
            return 1;
        }
    } else if (programm_werk(p, "Initialisieren")) {
        /*
         * Wie der HTTP-Dienst: ein vorhandenes Initialisierungswerk läuft
         * einmal, damit ein Zugangsaufruf auf leeren Tabellen nicht an
         * fehlenden Stammdaten scheitert. Dessen Ausgaben sind unterdrückt,
         * damit die Antwort des eigentlichen Aufrufs klar bleibt.
         */
        bool vorher = d->still;
        d->still = true;
        bool ok = deuter_deute_werk(d, "Initialisieren", &fehler);
        d->still = vorher;
        if (!ok) {
            diagnose_drucken(&fehler);
            return 1;
        }
    }
    if (anmelden) {
        char *doppelpunkt = strchr(anmelden, ':');
        char *benutzer = doppelpunkt ? xstrndup(anmelden,
                                                (size_t)(doppelpunkt - anmelden))
                                     : xstrdup(anmelden);
        char *kennwort = doppelpunkt ? xstrdup(doppelpunkt + 1) : xstrdup("");
        char *token = NULL;
        if (!anmelden_fuer_cli(d, dienst, benutzer, kennwort, &token, &fehler)) {
            diagnose_drucken(&fehler);
            return 1;
        }
    }
    Wert *erg = NULL;
    if (!deuter_deute_zugang(d, dienst, zugang, namen, werte, anzahl, &erg, &fehler)) {
        diagnose_drucken(&fehler);
        return 1;
    }
    if (datenpfad) {
        char meldung[512];
        if (!deuter_speicher_sichern(d, datenpfad, meldung, sizeof meldung)) {
            fprintf(stderr, "fehler[daten.sichern]: %s\n", meldung);
            deuter_speicher_entsperren(sperre);
            return 1;
        }
        deuter_speicher_entsperren(sperre);
    }
    char *text = wert_text(erg);
    if (!still) printf("%s\n", text);
    return 0;
}

static int befehl_code(const char *quelle, const char *werk, bool still) {
    Diagnose fehler;
    memset(&fehler, 0, sizeof fehler);
    Programm *p = NULL;
    if (!satz_analysiere(quelle, "<code>", &p, &fehler)) {
        diagnose_drucken(&fehler);
        return 2;
    }
    return fuehre_programm_aus(p, werk, still);
}

static int namen_vergleich(const void *a, const void *b) {
    return strcmp(*(char *const *)a, *(char *const *)b);
}

static int befehl_testen(const char *verzeichnis) {
    DIR *dir = opendir(verzeichnis);
    if (!dir) {
        fprintf(stderr, "gefuege-c: das Verzeichnis „%s“ ist nicht lesbar: %s\n",
                verzeichnis, strerror(errno));
        return 2;
    }
    char **dateien = NULL;
    size_t anzahl = 0, kapazitaet = 0;
    struct dirent *e;
    while ((e = readdir(dir)) != NULL) {
        size_t len = strlen(e->d_name);
        if (len < 4 || strcmp(e->d_name + len - 4, ".gef") != 0) continue;
        if (anzahl == kapazitaet) {
            kapazitaet = kapazitaet ? kapazitaet * 2 : 16;
            dateien = xrealloc(dateien, kapazitaet * sizeof(char *));
        }
        dateien[anzahl++] = xstrdup(e->d_name);
    }
    closedir(dir);
    qsort(dateien, anzahl, sizeof(char *), namen_vergleich);
    int fehlerzahl = 0;
    for (size_t i = 0; i < anzahl; i++) {
        char *pfad = xasprintf("%s/%s", verzeichnis, dateien[i]);
        Diagnose fehler;
        memset(&fehler, 0, sizeof fehler);
        Programm *p = programm_laden(pfad, &fehler);
        if (!p) {
            diagnose_drucken(&fehler);
            fehlerzahl++;
        } else {
            printf("ok  %s\n", dateien[i]);
        }
    }
    printf("%zu Datei(en), %d Fehler\n", anzahl, fehlerzahl);
    return fehlerzahl == 0 ? 0 : 1;
}

/* ------------------------------------------------------------------ */
/* Interaktive Sitzung                                                */
/* ------------------------------------------------------------------ */

static bool ausdruck_vollstaendig(const char * quelle) {
    int geschweift = 0, eckig = 0, klammer = 0;
    bool in_schrift = false;
    bool in_zeile = false;
    bool in_block = false;
    bool schliesser_deutsch = false;
    for (size_t i = 0; quelle[i]; i++) {
        char c = quelle[i];
        if (in_zeile) {
            if (c == '\n') in_zeile = false;
            continue;
        }
        if (in_block) {
            if (c == '*' && quelle[i + 1] == '/') {
                in_block = false;
                i++;
            }
            continue;
        }
        if (in_schrift) {
            if (c == '\\') {
                i++;
            } else if (schliesser_deutsch) {
                if ((unsigned char)c == 0xE2 &&
                    (unsigned char)quelle[i + 1] == 0x80 &&
                    (unsigned char)quelle[i + 2] == 0x9C) {
                    in_schrift = false;
                    i += 2;
                }
            } else if (c == '"') {
                in_schrift = false;
            }
            continue;
        }
        if (c == '/' && quelle[i + 1] == '/') {
            in_zeile = true;
            i++;
            continue;
        }
        if (c == '/' && quelle[i + 1] == '*') {
            in_block = true;
            i++;
            continue;
        }
        if ((unsigned char)c == 0xE2 &&
            (unsigned char)quelle[i + 1] == 0x80 &&
            (unsigned char)quelle[i + 2] == 0x9E) {
            in_schrift = true;
            schliesser_deutsch = true;
            i += 2;
            continue;
        }
        if (c == '"') {
            in_schrift = true;
            schliesser_deutsch = false;
            continue;
        }
        if (c == '{') geschweift++;
        else if (c == '}') geschweift--;
        else if (c == '[') eckig++;
        else if (c == ']') eckig--;
        else if (c == '(') klammer++;
        else if (c == ')') klammer--;
    }
    return !in_schrift && !in_block && geschweift <= 0 && eckig <= 0 && klammer <= 0;
}

static void repl_hilfe(void) {
    printf(
        "会话命令：\n"
        "  :hilfe                 显示本帮助\n"
        "  :laden <文件.gef>      载入一个项目，替换当前程序\n"
        "  :werk <名称>           执行 werk\n"
        "  :werke                 列出所有 werk\n"
        "  :variablen             列出当前变量\n"
        "  :zuruecksetzen        清空环境\n"
        "  :version               显示版本\n"
        "  :beenden               退出会话\n"
        "\n"
        "直接输入表达式会求值并打印；输入 gefüge、tabelle、verfahren、werk、\n"
        "zustandswerk、schnittstelle、dienst 会被并入当前会话。\n");
}

static void repl_variablen(Deuter *d) {
    bool gefunden = false;
    for (Bindung *b = d->ebene ? d->ebene->bindungen : NULL; b; b = b->naechste) {
        char *text = wert_text(b->wert);
        printf("  %s = %s\n", b->name, text);
        gefunden = true;
    }
    if (!gefunden) printf("  (keine Variablen)\n");
}

static int repl_start(Programm *programm);

static void repl_verarbeite(Deuter **deuter, Programm **programm, const char *quelle) {
    /* 1. Vollständige Deklarationen? */
    Diagnose fehler;
    memset(&fehler, 0, sizeof fehler);
    Programm *p = NULL;
    if (satz_analysiere(quelle, "<sitzung>", &p, &fehler)) {
        programm_verschmelzen(*programm, p);
        if (p->strukturen_anzahl || p->tabellen_anzahl || p->prozeduren_anzahl ||
            p->werke_anzahl || p->zustandswerke_anzahl || p->schnittstellen_anzahl ||
            p->dienste_anzahl) {
            printf("übernommen (%zu Strukturen, %zu Tabellen, %zu Prozeduren, "
                   "%zu Werke)\n", p->strukturen_anzahl, p->tabellen_anzahl,
                   p->prozeduren_anzahl, p->werke_anzahl);
        }
        (*deuter)->programm = *programm;
        return;
    }

    /* 2. Einzelner Ausdruck? */
    Ausdruck *a = NULL;
    memset(&fehler, 0, sizeof fehler);
    if (satz_analysiere_ausdruck(quelle, "<sitzung>", &a, &fehler)) {
        Wert *w = NULL;
        if (deuter_deute_ausdruck(*deuter, a, &w, &fehler)) {
            char *text = wert_text(w);
            printf("%s\n", text);
        } else {
            diagnose_drucken(&fehler);
        }
        return;
    }

    /* 3. Anweisungsfolge in ein Werk einbetten. */
    char *eingebettet = xasprintf("werk __Sitzung { beginn {\n%s\n} }", quelle);
    memset(&fehler, 0, sizeof fehler);
    Programm *wrapper = NULL;
    if (!satz_analysiere(eingebettet, "<sitzung>", &wrapper, &fehler)) {
        diagnose_drucken(&fehler);
        return;
    }
    Werk *w = programm_werk(wrapper, "__Sitzung");
    if (!w) return;
    if (!deuter_deute_anweisungen_offen(*deuter, &w->rumpf->anweisungen, &fehler)) {
        diagnose_drucken(&fehler);
    }
}

static int repl_start(Programm *programm) {
    Deuter *deuter = deuter_neu(programm);
    bool tty = isatty(STDIN_FILENO) != 0 || getenv("GEFUEGE_GUI") != NULL;
    if (tty) {
        printf("Gefüge C %s — Gefüge 交互式解释器\n", VERSION);
        printf("输入 :hilfe 查看命令，:beenden 退出。\n\n");
        fflush(stdout);
    }

    Puffer puffer;
    puffer_neu(&puffer);
    bool weiter = true;
    int fehlerzahl = 0;
    char *zeile = NULL;
    size_t groesse = 0;
    while (weiter) {
        if (tty) {
            if (puffer.laenge == 0) {
                fputs("gefüge> ", stdout);
            } else {
                fputs("       … ", stdout);
            }
            fflush(stdout);
        }
        ssize_t n = getline(&zeile, &groesse, stdin);
        if (n < 0) {
            if (tty) putchar('\n');
            /* Unvollständige Eingabe darf am Dateiende nicht stumm verschwinden. */
            if (puffer.laenge > 0) {
                Diagnose f;
                memset(&f, 0, sizeof f);
                diagnose_setzen(&f, "<sitzung>", 1, 1, "eingabe.unvollstaendig",
                                "Die Eingabe ist am Dateiende unvollständig "
                                "(Block, Klammer oder Zeichenkette nicht "
                                "geschlossen).");
                diagnose_drucken(&f);
                fehlerzahl++;
            }
            break;
        }
        if (puffer.laenge == 0 && zeile[0] == ':') {
            char *befehl = zeile;
            befehl[strcspn(befehl, "\r\n")] = '\0';
            if (strcmp(befehl, ":beenden") == 0 || strcmp(befehl, ":quit") == 0 ||
                strcmp(befehl, ":exit") == 0) {
                weiter = false;
            } else if (strcmp(befehl, ":hilfe") == 0 || strcmp(befehl, ":h") == 0) {
                repl_hilfe();
            } else if (strcmp(befehl, ":version") == 0) {
                printf("Gefüge C %s\n", VERSION);
            } else if (strcmp(befehl, ":variablen") == 0) {
                repl_variablen(deuter);
            } else if (strcmp(befehl, ":zuruecksetzen") == 0) {
                deuter_umgebung_zuruecksetzen(deuter);
                printf("Umgebung geleert.\n");
            } else if (strcmp(befehl, ":werke") == 0) {
                if (programm->werke_anzahl == 0) printf("(keine Werke)\n");
                for (size_t i = 0; i < programm->werke_anzahl; i++) {
                    printf("  %s\n", programm->werke[i]->name);
                }
            } else if (strncmp(befehl, ":werk ", 6) == 0) {
                const char *name = befehl + 6;
                Diagnose f;
                memset(&f, 0, sizeof f);
                if (!deuter_deute_werk(deuter, name, &f)) diagnose_drucken(&f);
            } else if (strncmp(befehl, ":laden ", 7) == 0) {
                const char *pfad = befehl + 7;
                while (*pfad == ' ') pfad++;
                Diagnose f;
                memset(&f, 0, sizeof f);
                Programm *neu = programm_laden(pfad, &f);
                if (!neu) {
                    diagnose_drucken(&f);
                } else {
                    programm = neu;
                    deuter->programm = programm;
                    deuter_umgebung_zuruecksetzen(deuter);
                    printf("geladen: %s (%zu Werke, %zu Prozeduren)\n", pfad,
                           programm->werke_anzahl, programm->prozeduren_anzahl);
                }
            } else {
                printf("Unbekannter Befehl. :hilfe zeigt die Auswahl.\n");
            }
            continue;
        }
        /* getline liefert die Zeile inklusive „\n“. Nur dann eine Trennung
         * einfügen, wenn die letzte Zeile ohne Zeilenende endete – sonst
         * entsteht in mehrzeiligen Zeichenketten eine Leerzeile. */
        if (puffer.laenge > 0 && puffer.daten[puffer.laenge - 1] != '\n') {
            puffer_zeichen(&puffer, '\n');
        }
        puffer_text(&puffer, zeile);
        if (!ausdruck_vollstaendig(puffer.daten)) continue;
        char *quelle = xstrdup(puffer.daten);
        puffer.laenge = 0;
        if (puffer.daten) puffer.daten[0] = '\0';
        if (*quelle != '\0') repl_verarbeite(&deuter, &programm, quelle);
    }
    free(zeile);
    if (fehlerzahl > 0) {
        printf("%d Eingabe(n) unvollständig.\n", fehlerzahl);
        /* Im Skriptbetrieb ist unvollständige Eingabe ein Fehler;
         * interaktiv bleibt der Exitcode 0. */
        return tty ? 0 : 1;
    }
    return 0;
}

/* ------------------------------------------------------------------ */
/* Doppelklick: sichtbare Sitzung starten                             */
/* ------------------------------------------------------------------ */

/*
 * Wichtig: Wenn dieses Programm im Hintergrund (ohne Terminal) gestartet wird,
 * darf es NICHT versuchen, Terminal per Apple-Event zu öffnen. macOS wertet das
 * als Automatisierung und blockiert es mit „… 无法打开，因为不允许 … 在终端中
 * 打开文稿“. Stattdessen starten wir das beiliegende App-Bündel; das ist ein
 * normaler Programmstart ohne Berechtigungsdialog.
 */

static bool eigener_pfad(char *ziel, size_t groesse) {
#ifdef __APPLE__
    char roh[PATH_MAX];
    uint32_t n = sizeof roh;
    if (_NSGetExecutablePath(roh, &n) != 0) return false;
    char echt[PATH_MAX];
    const char *p = realpath(roh, echt) ? echt : roh;
    snprintf(ziel, groesse, "%s", p);
    return true;
#else
    ssize_t n = readlink("/proc/self/exe", ziel, groesse - 1);
    if (n <= 0) return false;
    ziel[n] = '\0';
    return true;
#endif
}

/* Sucht „Gefüge C.app“ neben dem Programm oder eine Ebene darüber. */
static bool app_buendel_finden(char *ziel, size_t groesse) {
    char exe[PATH_MAX];
    if (!eigener_pfad(exe, sizeof exe)) return false;
    char *slash = strrchr(exe, '/');
    if (!slash) return false;
    *slash = '\0';
    const char *kandidaten[] = {
        "/Gefüge C.app",
        "/../Gefüge C.app",
        "/../../Gefüge C.app"
    };
    for (size_t i = 0; i < sizeof kandidaten / sizeof kandidaten[0]; i++) {
        char pfad[PATH_MAX * 2];
        snprintf(pfad, sizeof pfad, "%s%s", exe, kandidaten[i]);
        if (access(pfad, F_OK) == 0) {
            snprintf(ziel, groesse, "%s", pfad);
            return true;
        }
    }
    return false;
}

/* Öffnet das App-Bündel ohne Apple-Event an ein fremdes Programm. */
static bool app_buendel_starten(char *fehlertext, size_t fehlerlaenge) {
#ifdef __APPLE__
    char pfad[PATH_MAX * 2];
    if (!app_buendel_finden(pfad, sizeof pfad)) {
        snprintf(fehlertext, fehlerlaenge,
                 "Das App-Bündel „Gefüge C.app“ wurde nicht gefunden.");
        return false;
    }
    pid_t pid = fork();
    if (pid == 0) {
        execl("/usr/bin/open", "open", pfad, (char *)NULL);
        execl("/usr/bin/open", "open", "-b", "de.gefuege.c-deuter",
              (char *)NULL);
        _exit(127);
    }
    if (pid < 0) {
        snprintf(fehlertext, fehlerlaenge, "open konnte nicht gestartet werden.");
        return false;
    }
    int status = 0;
    waitpid(pid, &status, 0);
    if (WIFEXITED(status) && WEXITSTATUS(status) == 0) return true;
    snprintf(fehlertext, fehlerlaenge,
             "macOS hat das Öffnen von „%s“ abgelehnt.", pfad);
    return false;
#else
    (void)fehlertext;
    (void)fehlerlaenge;
    return false;
#endif
}

/* Wird ohne TTY gestartet (Finder-Doppelklick). */
static int sitzung_sichtbar_starten(void) {
    char fehlertext[1024];
    fehlertext[0] = '\0';
    if (app_buendel_starten(fehlertext, sizeof fehlertext)) {
        printf("Gefüge C wurde in „Gefüge C.app“ geöffnet.\n");
        return 0;
    }
    /*
     * Kein Terminal-Aufruf: Das würde macOS als Automatisierung blockieren.
     * Stattdessen eine klare Meldung mit dem einen Befehl, der immer geht.
     */
    char exe[PATH_MAX];
    const char *pfad = eigener_pfad(exe, sizeof exe) ? exe : "gefuege-c";
    fprintf(stderr,
        "Gefüge C konnte die grafische Sitzung nicht selbst öffnen.\n"
        "%s\n"
        "\n"
        "So startest du es trotzdem:\n"
        "  1) Finder → „Gefüge C.app“ doppelklicken, oder\n"
        "  2) Terminal öffnen und eingeben:\n"
        "       \"%s\"\n"
        "\n"
        "Beim allerersten Start fragt macOS eventuell nach Zugriff auf\n"
        "„Schreibtisch“. Bitte „允许 / Erlauben“ wählen.\n",
        fehlertext[0] ? fehlertext : "", pfad);
    return 1;
}

/* ------------------------------------------------------------------ */
/* Hauptprogramm                                                      */
/* ------------------------------------------------------------------ */

int main(int argc, char **argv) {
    /* Ohne Argumente: Terminal → REPL, Pipe/Datei → Skript aus stdin,
     * Gerät ohne TTY (Finder-Doppelklick) → sichtbare Sitzung öffnen. */
    if (argc == 1 && !isatty(STDIN_FILENO)) {
        struct stat st;
        bool eingabe_vorhanden = fstat(STDIN_FILENO, &st) == 0 &&
                                 (S_ISFIFO(st.st_mode) || S_ISREG(st.st_mode));
        if (!eingabe_vorhanden) {
            return sitzung_sichtbar_starten();
        }
    }

    if (argc == 1) {
        Programm *p = programm_neu("<sitzung>");
        return repl_start(p);
    }

    const char *befehl = argv[1];
    if (strcmp(befehl, "hilfe") == 0 || strcmp(befehl, "--hilfe") == 0 ||
        strcmp(befehl, "-h") == 0) {
        fputs(HILFE, stdout);
        return 0;
    }
    if (strcmp(befehl, "version") == 0 || strcmp(befehl, "--version") == 0 ||
        strcmp(befehl, "-V") == 0) {
        printf("gefuege-c %s (Gefüge-Sprachversion 0.1, C-Deuter)\n", VERSION);
        return 0;
    }
    if (strcmp(befehl, "--interaktiv") == 0 || strcmp(befehl, "-i") == 0) {
        Programm *p = programm_neu("<sitzung>");
        return repl_start(p);
    }
    if (strcmp(befehl, "--code") == 0 || strcmp(befehl, "-c") == 0) {
        if (argc < 3) {
            fprintf(stderr, "gefuege-c: nach --code wird Quelltext erwartet.\n");
            return 2;
        }
        return befehl_code(argv[2], NULL, false);
    }
    if (strcmp(befehl, "prüfen") == 0 || strcmp(befehl, "pruefen") == 0) {
        if (argc < 3) {
            fprintf(stderr, "gefuege-c: nach „prüfen“ wird eine .gef-Datei erwartet.\n");
            return 2;
        }
        return befehl_pruefen(argv[2]);
    }
    if (strcmp(befehl, "dienst") == 0) {
        const char *pfad = argc >= 3 ? argv[2] : NULL;
        const char *adresse = "127.0.0.1:7878";
        const char *daten = NULL;
        bool still = false;
        for (int i = 2; i < argc; i++) {
            if (strcmp(argv[i], "--adresse") == 0 && i + 1 < argc) {
                adresse = argv[++i];
            } else if (strcmp(argv[i], "--daten") == 0 && i + 1 < argc) {
                daten = argv[++i];
            } else if (strcmp(argv[i], "--stumm") == 0) {
                still = true;
            }
        }
        if (!pfad) {
            fprintf(stderr, "gefuege-c: nach „dienst“ wird eine .gef-Datei "
                            "erwartet.\n");
            return 2;
        }
        Diagnose fehler;
        memset(&fehler, 0, sizeof fehler);
        Programm *p = programm_laden(pfad, &fehler);
        if (!p) {
            diagnose_drucken(&fehler);
            return 2;
        }
        return http_dienst_starten(p, adresse, daten, still);
    }
    if (strcmp(befehl, "testen") == 0) {
        const char *verzeichnis = argc >= 3 ? argv[2] : ".";
        return befehl_testen(verzeichnis);
    }

    const char *pfad = NULL;
    const char *werk = NULL;
    const char *datenpfad = NULL;
    const char *dienst = NULL;
    const char *zugang = NULL;
    const char *anmelden = NULL;
    const char **arg_namen = NULL;
    const char **arg_werte = NULL;
    size_t arg_anzahl = 0;
    bool still = false;
    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "--werk") == 0 && i + 1 < argc) {
            werk = argv[++i];
        } else if (strcmp(argv[i], "--stumm") == 0) {
            still = true;
        } else if (strcmp(argv[i], "ausführen") == 0 ||
                   strcmp(argv[i], "ausfuehren") == 0) {
            /* Unterbefehl; die Datei folgt als nächstes Argument. */
        } else if (strcmp(argv[i], "--dienst") == 0 && i + 1 < argc) {
            dienst = argv[++i];
        } else if (strcmp(argv[i], "--daten") == 0 && i + 1 < argc) {
            datenpfad = argv[++i];
        } else if (strcmp(argv[i], "--anmelden") == 0 && i + 1 < argc) {
            anmelden = argv[++i];
        } else if (strcmp(argv[i], "--zugang") == 0 && i + 1 < argc) {
            zugang = argv[++i];
        } else if (strcmp(argv[i], "--argument") == 0 && i + 1 < argc) {
            char *paar = xstrdup(argv[++i]);
            char *gleich = strchr(paar, '=');
            if (!gleich) {
                fprintf(stderr, "gefuege-c: --argument erwartet name=wert.\n");
                return 2;
            }
            *gleich = '\0';
            arg_namen = xrealloc(arg_namen, (arg_anzahl + 1) * sizeof(char *));
            arg_werte = xrealloc(arg_werte, (arg_anzahl + 1) * sizeof(char *));
            arg_namen[arg_anzahl] = paar;
            arg_werte[arg_anzahl] = gleich + 1;
            arg_anzahl++;
        } else if (argv[i][0] != '-') {
            if (!pfad) pfad = argv[i];
        } else {
            fprintf(stderr, "gefuege-c: unbekannte Option „%s“.\n", argv[i]);
            return 2;
        }
    }
    if (!pfad) {
        fputs(HILFE, stderr);
        return 2;
    }
    if (dienst || zugang) {
        if (!dienst || !zugang) {
            fprintf(stderr, "gefuege-c: --dienst und --zugang gehören zusammen.\n");
            return 2;
        }
        return befehl_dienst(pfad, werk, dienst, zugang, arg_namen, arg_werte,
                             arg_anzahl, still, datenpfad, anmelden);
    }
    return befehl_ausfuehren(pfad, werk, still, datenpfad);
}
