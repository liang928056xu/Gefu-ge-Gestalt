/*
 * Gefüge C — eigenständiger Deuter in C11.
 *
 * Diese Überschrift ist die einzige gemeinsame Schnittstelle der Übersetzer-
 * einheiten. Es gibt keine Hostsprache, keine Hostdatei und keine
 * Laufzeitabhängigkeit außer der C-Standardbibliothek und POSIX.
 */
#ifndef GEFUEGE_H
#define GEFUEGE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#if !defined(__SIZEOF_INT128__)
#error "Gefüge C benötigt einen C11-Compiler mit __int128 (clang/gcc)."
#endif

typedef __int128 i128;

/* ------------------------------------------------------------------ */
/* Diagnose und Speicher                                              */
/* ------------------------------------------------------------------ */

typedef struct {
    char datei[1024];
    int zeile;
    int spalte;
    char code[80];
    char text[2048];
    bool gesetzt;
} Diagnose;

void diagnose_setzen(Diagnose *d, const char *datei, int zeile, int spalte,
                     const char *code, const char *format, ...);
void diagnose_drucken(const Diagnose *d);

void *xmalloc(size_t groesse);
void *xrealloc(void *zeiger, size_t groesse);
char *xstrdup(const char *text);
char *xstrndup(const char *text, size_t laenge);
char *xasprintf(const char *format, ...);

typedef struct {
    char *daten;
    size_t laenge;
    size_t kapazitaet;
} Puffer;

void puffer_neu(Puffer *p);
void puffer_zeichen(Puffer *p, char c);
void puffer_text(Puffer *p, const char *text);
void puffer_textlaenge(Puffer *p, const char *text, size_t laenge);
void puffer_format(Puffer *p, const char *format, ...);
char *puffer_fertig(Puffer *p);

/* UTF-8 */
size_t utf8_zeichenzahl(const char *text);
size_t utf8_zeichenlaenge(const char *text, size_t byte_index);
char *utf8_zeichen_an(const char *text, size_t zeichen_index);
char *utf8_aus_codepoint(uint32_t codepoint);
bool utf8_dekodieren(const char *text, size_t *position, uint32_t *codepoint);
char *utf8_gross(const char *text);
char *utf8_klein(const char *text);

/* ------------------------------------------------------------------ */
/* Dezimalzahlen (Festkomma, vier Nachkommastellen)                   */
/* ------------------------------------------------------------------ */

i128 dezimal_aus_text(const char *text, bool *ok);
char *dezimal_kanonisch(i128 wert);
char *dezimal_text(i128 wert);
bool dezimal_add(i128 a, i128 b, i128 *ziel);
bool dezimal_sub(i128 a, i128 b, i128 *ziel);
bool dezimal_mul(i128 a, i128 b, i128 *ziel);
bool dezimal_div(i128 a, i128 b, i128 *ziel);

/* ------------------------------------------------------------------ */
/* Typen                                                              */
/* ------------------------------------------------------------------ */

typedef enum {
    TYP_GANZZAHL,
    TYP_DEZIMALZAHL,
    TYP_SCHRIFT,
    TYP_WAHRHEITSWERT,
    TYP_NICHTS,
    TYP_ZEITPUNKT,
    TYP_DATENBANK,
    TYP_FOLGE,
    TYP_PAAR,
    TYP_VIELLEICHT,
    TYP_BENANNT,
    TYP_ZUSTAND,
    TYP_UNBEKANNT
} Typart;

typedef struct Typ Typ;
struct Typ {
    Typart art;
    char *name;
    Typ *innen;
    Typ *a;
    Typ *b;
};

Typ *typ_neu(Typart art);
Typ *typ_folge(Typ *innen);
Typ *typ_paar(Typ *a, Typ *b);
Typ *typ_vielleicht(Typ *innen);
Typ *typ_benannt(const char *name);
Typ *typ_zustand(const char *werk, const char *zustand);
char *typ_text(const Typ *t);
bool typ_ist_zustand(const Typ *t);

/* ------------------------------------------------------------------ */
/* Werte                                                              */
/* ------------------------------------------------------------------ */

typedef enum {
    WERT_NICHTS,
    WERT_WAHRHEIT,
    WERT_GANZZAHL,
    WERT_DEZIMALZAHL,
    WERT_SCHRIFT,
    WERT_FOLGE,
    WERT_PAAR,
    WERT_STRUKTUR,
    WERT_ZUSTAND,
    WERT_ZEITPUNKT
} Wertart;

typedef struct Wert Wert;

typedef struct {
    char *name;
    Wert *wert;
} Wertfeld;

struct Wert {
    Wertart art;
    union {
        bool wahrheit;
        int64_t ganzzahl;
        i128 dezimalzahl;
        char *schrift;
        struct {
            Wert **daten;
            size_t anzahl;
            size_t kapazitaet;
        } folge;
        struct {
            Wert *erstes;
            Wert *zweites;
        } paar;
        struct {
            char *typ;
            Wertfeld *felder;
            size_t anzahl;
            size_t kapazitaet;
        } struktur;
        struct {
            char *werk;
            char *zustand;
            Wertfeld *daten;
            size_t anzahl;
            size_t kapazitaet;
        } zustand;
        int64_t zeitpunkt;
    } u;
};

Wert *wert_nichts(void);
Wert *wert_wahrheit(bool wahr);
Wert *wert_ganzzahl(int64_t n);
Wert *wert_dezimal(i128 n);
Wert *wert_schrift(const char *text);
Wert *wert_schrift_uebernehmen(char *text);
Wert *wert_zeitpunkt(int64_t mikros);
Wert *wert_folge(void);
void wert_folge_anfuegen(Wert *folge, Wert *wert);
Wert *wert_paar(Wert *a, Wert *b);
Wert *wert_struktur(const char *typ);
void wert_struktur_setzen(Wert *struktur, const char *name, Wert *wert);
Wert *wert_zustand(const char *werk, const char *zustand);
void wert_zustand_setzen(Wert *zustand, const char *name, Wert *wert);
Wert *wert_kopie(const Wert *wert);
char *wert_text(const Wert *wert);
char *wert_typname(const Wert *wert);
bool wert_als_wahrheit(const Wert *wert, bool *ziel);
bool wert_als_ganzzahl(const Wert *wert, int64_t *ziel);
Wert *wert_feld(const Wert *wert, const char *name);
bool wert_gleich(const Wert *a, const Wert *b);

/* ------------------------------------------------------------------ */
/* Satzbaum                                                           */
/* ------------------------------------------------------------------ */

typedef enum {
    A_GANZZAHL,
    A_DEZIMALZAHL,
    A_SCHRIFT,
    A_WAHRHEIT,
    A_NICHTS,
    A_FOLGE,
    A_NAME,
    A_AUFRUF,
    A_FELD,
    A_INDEX,
    A_STRUKTUR,
    A_ZUSTANDSBAU,
    A_NEGATION,
    A_NICHT,
    A_RECHNUNG
} Ausdruckart;

typedef enum {
    R_PLUS,
    R_MINUS,
    R_MAL,
    R_GETEILT,
    R_REST,
    R_GLEICH,
    R_UNGLEICH,
    R_KLEINER,
    R_KLEINER_GLEICH,
    R_GROESSER,
    R_GROESSER_GLEICH,
    R_UND,
    R_ODER
} Rechenart;

typedef struct Ausdruck Ausdruck;

typedef struct {
    char *name;
    Ausdruck *wert;
} Feldbau;

typedef struct {
    Ausdruck **daten;
    size_t anzahl;
    size_t kapazitaet;
} AusdruckListe;

typedef struct {
    Feldbau *daten;
    size_t anzahl;
    size_t kapazitaet;
} FeldbauListe;

struct Ausdruck {
    Ausdruckart art;
    int zeile;
    int spalte;
    union {
        int64_t ganzzahl;
        char *dezimal;
        char *schrift;
        bool wahrheit;
        AusdruckListe folge;
        char *name;
        struct {
            char *name;
            AusdruckListe argumente;
        } aufruf;
        struct {
            Ausdruck *basis;
            char *name;
        } feld;
        struct {
            Ausdruck *basis;
            Ausdruck *index;
        } index;
        struct {
            char *name;
            FeldbauListe felder;
        } struktur;
        struct {
            char *werk;
            char *zustand;
            FeldbauListe felder;
        } zustandsbau;
        struct {
            Ausdruck *innen;
        } negation;
        struct {
            Ausdruck *innen;
        } nicht;
        struct {
            Rechenart art;
            Ausdruck *links;
            Ausdruck *rechts;
        } rechnung;
    } u;
};

typedef struct Block Block;

typedef enum {
    S_DEKLARATION,
    S_ZUWEISUNG,
    S_AUSGABE,
    S_ERGEBNIS,
    S_WENN,
    S_SOLANGE,
    S_FUER,
    S_VERSUCHE,
    S_WIRF,
    S_UEBERFUEHREN,
    S_AUSDRUCK
} Anweisungsart;

typedef struct {
    Ausdruck *bedingung;
    Block *rumpf;
} Wennzweig;

typedef struct Anweisung Anweisung;

struct Anweisung {
    Anweisungsart art;
    int zeile;
    int spalte;
    union {
        struct {
            char *name;
            Typ *typ;
            Ausdruck *wert;
            bool fest;
        } deklaration;
        struct {
            char *name;
            Ausdruck *wert;
        } zuweisung;
        Ausdruck *ausgabe;
        Ausdruck *ergebnis;
        struct {
            Wennzweig *zweige;
            size_t zweige_anzahl;
            size_t zweige_kapazitaet;
            Block *sonst;
        } wenn;
        struct {
            Ausdruck *bedingung;
            Block *rumpf;
        } solange;
        struct {
            char *name;
            Ausdruck *quelle;
            Block *rumpf;
        } fuer;
        struct {
            Block *rumpf;
            char *fehlername;
            Block *fang;
        } versuche;
        Ausdruck *wirf;
        struct {
            char *name;
            char *nach;
        } uebergang;
        Ausdruck *ausdruck;
    } u;
};

typedef struct {
    Anweisung **daten;
    size_t anzahl;
    size_t kapazitaet;
} AnweisungListe;

struct Block {
    AnweisungListe anweisungen;
    int zeile;
    int spalte;
};

typedef struct {
    char *name;
    Typ *typ;
    int zeile;
    int spalte;
} Feld;

typedef struct {
    Feld *daten;
    size_t anzahl;
    size_t kapazitaet;
} FeldListe;

typedef struct {
    char *name;
    Typ *typ;
    bool schluessel;
    bool eindeutig;
    bool optional;
    int zeile;
    int spalte;
} Tabellenfeld;

typedef struct {
    Tabellenfeld *daten;
    size_t anzahl;
    size_t kapazitaet;
} TabellenfeldListe;

typedef struct {
    char *name;
    FeldListe felder;
    AusdruckListe bedingungen;
    int zeile;
    int spalte;
} Struktur;

typedef struct {
    char *name;
    TabellenfeldListe felder;
    int zeile;
    int spalte;
} Tabelle;

typedef struct {
    char *name;
    Typ *typ;
    int zeile;
    int spalte;
} Parameter;

typedef struct {
    Parameter *daten;
    size_t anzahl;
    size_t kapazitaet;
} ParameterListe;

typedef enum {
    VORBEDINGUNG,
    NACHBEDINGUNG,
    INVARIANTE
} Vertragsart;

typedef struct {
    Vertragsart art;
    Ausdruck *ausdruck;
    int zeile;
    int spalte;
} Vertragsregel;

typedef struct {
    Vertragsregel *daten;
    size_t anzahl;
    size_t kapazitaet;
} VertragsListe;

typedef struct {
    char *name;
    ParameterListe parameter;
    Typ *ergebnis;
    VertragsListe vertrag;
    Block *rumpf;
    int zeile;
    int spalte;
} Prozedur;

typedef struct {
    char *name;
    Block *rumpf;
    int zeile;
    int spalte;
} Werk;

typedef struct {
    char *von;
    char *nach;
    char *voraussetzung;
    char *ausfuehren;
    Block *eintritt;
    Block *austritt;
    int zeile;
    int spalte;
} Wechsel;

typedef struct {
    Wechsel *daten;
    size_t anzahl;
    size_t kapazitaet;
} WechselListe;

typedef struct {
    char *zustand;
    FeldListe felder;
} Zustandsdaten;

typedef struct {
    char *name;
    char **zustaende;
    size_t zustaende_anzahl;
    size_t zustaende_kapazitaet;
    Zustandsdaten *daten;
    size_t daten_anzahl;
    size_t daten_kapazitaet;
    char *anfang;
    char *ende;
    WechselListe wechsel;
    int zeile;
    int spalte;
} Zustandswerk;

typedef struct Zugang Zugang;

struct Zugang {
    char *name;
    ParameterListe parameter;
    Typ *ergebnis;
    bool anmeldung;
    char **rollen;
    size_t rollen_anzahl;
    size_t rollen_kapazitaet;
    long zeitlimit_ms;
    Block *rumpf;
    int zeile;
    int spalte;
};

typedef struct {
    Zugang *daten;
    size_t anzahl;
    size_t kapazitaet;
} ZugangListe;

typedef struct {
    char *name;
    ZugangListe zugaenge;
    int zeile;
    int spalte;
} Schnittstelle;

typedef struct {
    char *name;
    ZugangListe zugaenge;
    int zeile;
    int spalte;
} Dienst;

typedef struct {
    char *pfad;
    char *name;
    int zeile;
    int spalte;
} Import;

typedef struct {
    Import *daten;
    size_t anzahl;
    size_t kapazitaet;
} ImportListe;

typedef struct {
    char *datei;
    ImportListe importe;
    Struktur **strukturen;
    size_t strukturen_anzahl;
    size_t strukturen_kapazitaet;
    Tabelle **tabellen;
    size_t tabellen_anzahl;
    size_t tabellen_kapazitaet;
    Prozedur **prozeduren;
    size_t prozeduren_anzahl;
    size_t prozeduren_kapazitaet;
    Werk **werke;
    size_t werke_anzahl;
    size_t werke_kapazitaet;
    Zustandswerk **zustandswerke;
    size_t zustandswerke_anzahl;
    size_t zustandswerke_kapazitaet;
    Schnittstelle **schnittstellen;
    size_t schnittstellen_anzahl;
    size_t schnittstellen_kapazitaet;
    Dienst **dienste;
    size_t dienste_anzahl;
    size_t dienste_kapazitaet;
} Programm;

Programm *programm_neu(const char *datei);
void programm_verschmelzen(Programm *ziel, const Programm *teil);
Struktur *programm_struktur(const Programm *p, const char *name);
Tabelle *programm_tabelle(const Programm *p, const char *name);
Prozedur *programm_prozedur(const Programm *p, const char *name);
Werk *programm_werk(const Programm *p, const char *name);
Zustandswerk *programm_zustandswerk(const Programm *p, const char *name);
Dienst *programm_dienst(const Programm *p, const char *name);
Schnittstelle *programm_schnittstelle(const Programm *p, const char *name);

/* ------------------------------------------------------------------ */
/* Wörter (Lexer)                                                     */
/* ------------------------------------------------------------------ */

typedef enum {
    K_WERK,
    K_BEGINN,
    K_WERT,
    K_FEST,
    K_AUSGEBEN,
    K_VERFAHREN,
    K_ERGIBT,
    K_ERGEBNIS,
    K_GEFUEGE,
    K_BEDINGUNG,
    K_ZUSTANDSWERK,
    K_ZUSTAND,
    K_ANFANG,
    K_ENDE,
    K_WECHSEL,
    K_VORAUSSETZUNG,
    K_AUSFUEHREN,
    K_UEBERFUEHREN,
    K_NACH,
    K_WENN,
    K_SONST,
    K_SOLANGE,
    K_FUER,
    K_IN,
    K_NICHT,
    K_WAHR,
    K_FALSCH,
    K_UND,
    K_ODER,
    K_SETZE,
    K_VERSUCHE,
    K_FANGE,
    K_WIRF,
    K_DIENST,
    K_ZUGANG,
    K_SCHNITTSTELLE,
    K_TABELLE,
    K_SCHLUESSEL,
    K_EINDEUTIG,
    K_OPTIONAL,
    K_IMPORTIERE,
    K_ALS,
    K_BENOETIGT,
    K_SPEICHERT,
    K_GILT,
    K_BESITZT,
    K_LEIHT,
    K_TEILT,
    K_VON,
    K_IST,
    K_LEER,
    K_PRUEFE,
    K_BEI,
    K_EINTRITT,
    K_AUSTRITT
} Schluessel;

typedef enum {
    T_ENDE,
    T_BEZEICHNER,
    T_SCHLUESSEL,
    T_GANZZAHL,
    T_DEZIMALZAHL,
    T_SCHRIFT,
    T_LGESCHWEIFT,
    T_RGESCHWEIFT,
    T_LKLAMMER,
    T_RKLAMMER,
    T_LECK,
    T_RECK,
    T_DOPPELPUNKT,
    T_DOPPELPUNKT_EINFACH,
    T_ZUWEISUNG,
    T_SEMIKOLON,
    T_KOMMA,
    T_PUNKT,
    T_AT,
    T_PFEIL,
    T_PLUS,
    T_MINUS,
    T_STERN,
    T_SCHRAEGSTRICH,
    T_PROZENT,
    T_GLEICH,
    T_UNGLEICH,
    T_KLEINER,
    T_GROESSER,
    T_KLEINER_GLEICH,
    T_GROESSER_GLEICH
} Tokenart;

typedef struct {
    Tokenart art;
    Schluessel schluessel;
    char *text;
    int zeile;
    int spalte;
} Token;

typedef struct {
    Token *daten;
    size_t anzahl;
    size_t kapazitaet;
} TokenListe;

const char *schluessel_text(Schluessel s);
const char *token_beschreibung(const Token *t);
bool wort_analysiere(const char *quelle, const char *datei, TokenListe *liste,
                     Diagnose *fehler);

/* ------------------------------------------------------------------ */
/* Parser                                                             */
/* ------------------------------------------------------------------ */

bool satz_analysiere(const char *quelle, const char *datei, Programm **programm,
                     Diagnose *fehler);
bool satz_analysiere_ausdruck(const char *quelle, const char *datei,
                              Ausdruck **ausdruck, Diagnose *fehler);

/* Nur für den Parser und die interaktive Sitzung. */
Ausdruck *satz_ausdruck_parse(void);
Block *satz_block_parse(void);
Block *satz_block_weiter_parse(void);
Anweisung *satz_anweisung_parse(void);

/* ------------------------------------------------------------------ */
/* JSON                                                               */
/* ------------------------------------------------------------------ */

typedef enum {
    J_NULL,
    J_BOOL,
    J_INT,
    J_REAL,
    J_STRING,
    J_ARRAY,
    J_OBJECT
} Jsonart;

typedef struct Json Json;

struct Json {
    Jsonart art;
    bool wahrheit;
    int64_t ganz;
    double real;
    char *text;
    Json **elemente;
    size_t anzahl;
    size_t kapazitaet;
    char **schluessel;
    Json **werte;
    size_t felder_anzahl;
    size_t felder_kapazitaet;
};

Json *json_null(void);
Json *json_bool(bool wahr);
Json *json_int(int64_t wert);
Json *json_real(double wert);
Json *json_string(const char *text);
Json *json_string_uebernehmen(char *text);
Json *json_array(void);
void json_anfuegen(Json *array, Json *wert);
Json *json_object(void);
void json_setzen(Json *object, const char *name, Json *wert);
Json *json_holen(const Json *object, const char *name);
bool json_parse(const char *text, Json **ziel, char *fehler, size_t fehler_laenge);
char *json_schreiben(const Json *wert, bool huebsch);
void json_frei(Json *wert);
const char *json_text_darstellung(const Json *wert);
bool json_ist_zahl(const Json *wert);
bool json_als_int(const Json *wert, int64_t *ziel);
bool json_als_double(const Json *wert, double *ziel);

/* ------------------------------------------------------------------ */
/* Deuter                                                             */
/* ------------------------------------------------------------------ */

typedef struct {
    char art[80];
    char text[2048];
} Laufzeitfehler;

typedef struct Bindung Bindung;
typedef struct Ebene Ebene;

struct Bindung {
    char *name;
    Wert *wert;
    Typ *typ;
    bool fest;
    Bindung *naechste;
};

struct Ebene {
    Bindung *bindungen;
    Ebene *eltern;
};

typedef struct TabellenSpeicher TabellenSpeicher;

typedef struct {
    char *token;
    char *benutzer;
    char *rolle;
    double ablauf;
} Sitzung;

typedef struct {
    Sitzung *daten;
    size_t anzahl;
    size_t kapazitaet;
} SitzungsListe;

typedef struct Deuter {
    Programm *programm;
    Ebene *ebene;
    bool still;
    Laufzeitfehler fehler;
    TabellenSpeicher *speicher;
    SitzungsListe sitzungen;
    uint64_t zufall;
    int tiefe;
    bool speicher_geaendert;
} Deuter;

Deuter *deuter_neu(Programm *programm);
void deuter_umgebung_zuruecksetzen(Deuter *d);
bool deuter_deute_werk(Deuter *d, const char *name, Diagnose *fehler);
bool deuter_deute_erstes_werk(Deuter *d, Diagnose *fehler);
bool deuter_deute_werk_mit_neuer_umgebung(Deuter *d, const char *name,
                                           Diagnose *fehler);
bool deuter_deute_anweisungen_offen(Deuter *d, AnweisungListe *anweisungen,
                                    Diagnose *fehler);
bool deuter_deute_ausdruck(Deuter *d, Ausdruck *ausdruck, Wert **ergebnis,
                           Diagnose *fehler);
bool deuter_rufe_zugang_json(Deuter *d, const char *dienst, const char *zugang,
                             Json *parameter, const char *sitzung,
                             Json **ergebnis, Diagnose *fehler);
bool deuter_deute_zugang(Deuter *d, const char *dienst, const char *zugang,
                         const char **namen, const char **werte, size_t anzahl,
                         Wert **ergebnis, Diagnose *fehler);
Json *wert_nach_json(const Wert *wert, const Typ *typ, const Programm *programm);
bool json_nach_wert(const Json *roh, const Typ *typ, const Programm *programm,
                    Wert **ziel, char *fehler, size_t fehler_laenge);
/* Sitzungstoken einer laufenden Sitzung setzen/abbauen. */
void deuter_sitzung_setzen(Deuter *d, const char *token, const char *benutzer,
                           const char *rolle);
bool deuter_sitzung_rolle(Deuter *d, const char *token, char *benutzer,
                          size_t benutzer_laenge, char *rolle,
                          size_t rolle_laenge);
int deuter_sitzungszahl(Deuter *d);
bool deuter_speicher_laden(Deuter *d, const char *pfad, char *fehler,
                           size_t fehler_laenge);
bool deuter_speicher_sichern(Deuter *d, const char *pfad, char *fehler,
                             size_t fehler_laenge);
bool deuter_speicher_geaendert(const Deuter *d);
void deuter_speicher_zuruecksetzen(Deuter *d);

/*
 * Dateisperre für Lade-Ändere-Schreibe-Zyklen. Mehrere Prozesse, die dieselbe
 * JSON-Datei benutzen, verlieren sonst gegenseitig ihre Änderungen
 * (letzter Schreiber gewinnt). Die Sperre ist exklusiv und blockierend.
 */
int deuter_speicher_sperren(const char *pfad, char *fehler, size_t fehler_laenge);
void deuter_speicher_entsperren(int sperre);
/* Verwirft alle Tabellenzeilen im Speicher (vor dem Neuladen). */
void deuter_speicher_leeren(Deuter *d);

/* HTTP-Dienst und HTTP-Client (reines C, POSIX-Sockets). */
int http_dienst_starten(Programm *programm, const char *adresse,
                        const char *datenpfad, bool still);
int http_aufruf(const char *adresse, Json *aufruf, Json **antwort,
                char *fehler, size_t fehler_laenge, int zeitlimit_ms);
void deuter_laufzeitfehler_uebernehmen(Deuter *d, Diagnose *fehler);

#endif /* GEFUEGE_H */
