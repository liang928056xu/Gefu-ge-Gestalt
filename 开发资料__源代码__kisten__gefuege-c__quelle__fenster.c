/*
 * Gefüge C — natives macOS-Fenster für die interaktive Sitzung.
 *
 * Reines C: AppKit wird über die Objective-C-Laufzeit (objc_msgSend)
 * angesprochen, es gibt keine .m-Datei und kein Hostskript. Der Deuter selbst
 * läuft als Kindprozess (gefuege-c --interaktiv) an einer PTY; dieses Fenster
 * ist nur die Anzeige- und Eingabeschicht.
 */
#define _POSIX_C_SOURCE 200809L

#include <fcntl.h>
#include <limits.h>
#include <signal.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

#ifdef __APPLE__
#include <mach-o/dyld.h>
#include <objc/message.h>
#include <objc/objc.h>
#include <objc/runtime.h>
#endif

typedef id Id;

typedef struct {
    double x;
    double y;
    double breite;
    double hoehe;
} NSRect;

#define NS_FENSTER_STIL (1UL | 2UL | 4UL | 8UL)
#define NS_PUFFER 2UL
#define NS_UTF8 4UL
#define NS_BREITE_FLEXIBEL 2UL
#define NS_HOEHE_FLEXIBEL 16UL
#define NS_UNTEN_FLEXIBEL 8UL

static Id app;
static Id fenster;
static Id textansicht;
static Id eingabefeld;
static Id ausgabe;
static int master = -1;
static int eingabe_fd = -1;
static char startbefehl[PATH_MAX * 2];
static bool hat_startbefehl = false;
static pid_t kind = -1;
static int laeuft = 1;

static SEL sel(const char *name) {
    return (SEL)sel_registerName(name);
}

static Id klasse(const char *name) {
    return (Id)objc_getClass(name);
}

static Id m0(Id objekt, const char *name) {
    return ((Id (*)(Id, SEL))objc_msgSend)(objekt, sel(name));
}

static Id m1(Id objekt, const char *name, Id argument) {
    return ((Id (*)(Id, SEL, Id))objc_msgSend)(objekt, sel(name), argument);
}

static void mv0(Id objekt, const char *name) {
    ((void (*)(Id, SEL))objc_msgSend)(objekt, sel(name));
}

static void mv1(Id objekt, const char *name, Id argument) {
    ((void (*)(Id, SEL, Id))objc_msgSend)(objekt, sel(name), argument);
}

static void mv_bool(Id objekt, const char *name, signed char wert) {
    ((void (*)(Id, SEL, signed char))objc_msgSend)(objekt, sel(name), wert);
}

static void mv_ulong(Id objekt, const char *name, unsigned long wert) {
    ((void (*)(Id, SEL, unsigned long))objc_msgSend)(objekt, sel(name), wert);
}

static void mv_sel(Id objekt, const char *name, SEL wert) {
    ((void (*)(Id, SEL, SEL))objc_msgSend)(objekt, sel(name), wert);
}

static void mv_str(Id objekt, const char *name, const char *wert) {
    m1(objekt, name, m1(klasse("NSString"), "stringWithUTF8String:", (Id)wert));
}

static NSRect rect(double x, double y, double breite, double hoehe) {
    NSRect r;
    r.x = x;
    r.y = y;
    r.breite = breite;
    r.hoehe = hoehe;
    return r;
}

static Id init_rect(Id objekt, const char *name, NSRect r) {
    return ((Id (*)(Id, SEL, NSRect))objc_msgSend)(objekt, sel(name), r);
}

static const char *utf8(Id string) {
    if (!string) return "";
    const char *p = ((const char *(*)(Id, SEL))objc_msgSend)(string, sel("UTF8String"));
    return p ? p : "";
}

/* ------------------------------------------------------------------ */
/* PTY und Kindprozess                                                */
/* ------------------------------------------------------------------ */

static bool cli_pfad(char *ziel, size_t groesse) {
    char exe[PATH_MAX];
    uint32_t n = sizeof exe;
    if (_NSGetExecutablePath(exe, &n) != 0) return false;
    char echt[PATH_MAX];
    const char *pfad = realpath(exe, echt) ? echt : exe;
    char *slash = strrchr(pfad, '/');
    if (!slash) return false;
    *slash = '\0';
    const char *kandidaten[] = {
        "/gefuege-c",
        "/../Resources/gefuege-c",
        "/../../../../gefuege-c"
    };
    for (size_t i = 0; i < sizeof kandidaten / sizeof kandidaten[0]; i++) {
        snprintf(ziel, groesse, "%s%s", pfad, kandidaten[i]);
        if (access(ziel, X_OK) == 0) return true;
    }
    return false;
}

static void arbeitsverzeichnis_setzen(const char *cli) {
    char verzeichnis[PATH_MAX];
    snprintf(verzeichnis, sizeof verzeichnis, "%s", cli);
    for (int i = 0; i < 6; i++) {
        char *slash = strrchr(verzeichnis, '/');
        if (!slash) break;
        *slash = '\0';
        char probe[PATH_MAX];
        snprintf(probe, sizeof probe, "%s/beispiele", verzeichnis);
        if (access(probe, F_OK) == 0) {
            chdir(verzeichnis);
            return;
        }
    }
    const char *home = getenv("HOME");
    if (home) chdir(home);
}

static bool starte_sitzung(void) {
    int eingang[2];
    int ausgang[2];
    if (pipe(eingang) != 0) return false;
    if (pipe(ausgang) != 0) {
        close(eingang[0]);
        close(eingang[1]);
        return false;
    }

    char cli[PATH_MAX];
    if (!cli_pfad(cli, sizeof cli)) {
        const char *alternativ = getenv("GEFUEGE_CLI");
        if (alternativ && access(alternativ, X_OK) == 0) {
            snprintf(cli, sizeof cli, "%s", alternativ);
        } else {
            close(eingang[0]);
            close(eingang[1]);
            close(ausgang[0]);
            close(ausgang[1]);
            return false;
        }
    }

    kind = fork();
    if (kind == 0) {
        dup2(eingang[0], STDIN_FILENO);
        dup2(ausgang[1], STDOUT_FILENO);
        dup2(ausgang[1], STDERR_FILENO);
        close(eingang[0]);
        close(eingang[1]);
        close(ausgang[0]);
        close(ausgang[1]);
        setenv("GEFUEGE_GUI", "1", 1);
        arbeitsverzeichnis_setzen(cli);
        execl(cli, "gefuege-c", "--interaktiv", (char *)NULL);
        _exit(127);
    }
    close(eingang[0]);
    close(ausgang[1]);
    if (kind < 0) {
        close(eingang[1]);
        close(ausgang[0]);
        return false;
    }
    master = ausgang[0];
    eingabe_fd = eingang[1];
    fcntl(master, F_SETFL, fcntl(master, F_GETFL) | O_NONBLOCK);
    return true;
}

/* ------------------------------------------------------------------ */
/* Anzeige                                                           */
/* ------------------------------------------------------------------ */

static void ausgabe_anfuegen(const char *daten, size_t laenge) {
    if (!laenge) return;
    Id text = ((Id (*)(Id, SEL, const void *, unsigned long, unsigned long))objc_msgSend)(
        m0(klasse("NSString"), "alloc"),
        sel("initWithBytes:length:encoding:"),
        daten, (unsigned long)laenge, (unsigned long)NS_UTF8);
    if (!text) return;
    mv1(ausgabe, "appendString:", text);
    mv1(textansicht, "setString:", ausgabe);
    mv0(textansicht, "scrollToEndOfDocument:");
}

static void takt(Id self, SEL cmd, Id timer) {
    (void)self;
    (void)cmd;
    (void)timer;
    Id pool = m0(klasse("NSAutoreleasePool"), "new");
    if (master >= 0) {
        char puffer[4096];
        for (;;) {
            ssize_t n = read(master, puffer, sizeof puffer);
            if (n > 0) {
                ausgabe_anfuegen(puffer, (size_t)n);
                continue;
            }
            if (n == 0) {
                if (laeuft) {
                    ausgabe_anfuegen("\n[会话已结束]\n", strlen("\n[会话已结束]\n"));
                    laeuft = 0;
                    close(master);
                    master = -1;
                }
            }
            break;
        }
    }
    mv0(pool, "drain");
}

static void eingabe_gesendet(Id self, SEL cmd, Id sender) {
    (void)self;
    (void)cmd;
    Id pool = m0(klasse("NSAutoreleasePool"), "new");
    const char *text = utf8(m0(sender, "stringValue"));
    if (eingabe_fd >= 0) {
        char *zeile = malloc(strlen(text) + 2);
        if (zeile) {
            strcpy(zeile, text);
            strcat(zeile, "\n");
            size_t laenge = strlen(zeile);
            size_t geschrieben = 0;
            while (geschrieben < laenge) {
                ssize_t n = write(eingabe_fd, zeile + geschrieben, laenge - geschrieben);
                if (n <= 0) break;
                geschrieben += (size_t)n;
            }
            /* Lokale Wiedergabe, da der PTY-Slave kein Echo macht. */
            ausgabe_anfuegen(text, strlen(text));
            ausgabe_anfuegen("\n", 1);
            free(zeile);
        }
    }
    mv_str(sender, "setStringValue:", "");
    mv0(pool, "drain");
}

/* Schreibt ":laden <pfad>" in die Sitzung, sobald sie bereit ist. */
static void lade_datei(const char *pfad) {
    if (!pfad || !*pfad) return;
    char echt[PATH_MAX];
    const char *ziel = realpath(pfad, echt) ? echt : pfad;
    snprintf(startbefehl, sizeof startbefehl, "%s", ziel);
    hat_startbefehl = true;
    if (eingabe_fd >= 0 && laeuft) {
        char zeile[PATH_MAX * 2 + 16];
        snprintf(zeile, sizeof zeile, ":laden %s\n", ziel);
        size_t laenge = strlen(zeile);
        size_t geschrieben = 0;
        while (geschrieben < laenge) {
            ssize_t n = write(eingabe_fd, zeile + geschrieben, laenge - geschrieben);
            if (n <= 0) break;
            geschrieben += (size_t)n;
        }
    }
}

/* Finder übergibt geöffnete Dateien als Apple-Event, nicht als argv. */
static signed char datei_geoeffnet(Id self, SEL cmd, Id sender, Id dateiname) {
    (void)self;
    (void)cmd;
    (void)sender;
    lade_datei(utf8(dateiname));
    return 1;
}

static void fenster_schliessen(Id self, SEL cmd, Id notification) {
    (void)self;
    (void)cmd;
    (void)notification;
    if (master >= 0) {
        close(master);
        master = -1;
    }
    if (eingabe_fd >= 0) {
        close(eingabe_fd);
        eingabe_fd = -1;
    }
    if (kind > 0) {
        kill(kind, SIGTERM);
        kind = -1;
    }
}

static signed char nach_letztem_fenster(Id self, SEL cmd, Id sender) {
    (void)self;
    (void)cmd;
    (void)sender;
    return 1;
}

/*
 * Aktivierung nach dem ersten Durchlauf des Run-Loops nachholen.
 * Während applicationDidFinishLaunching ist die App noch nicht bereit,
 * macOS ignoriert den Wunsch dann häufig — und Tastatureingaben landen
 * beim vorher aktiven Programm.
 */
static void spaeter_aktivieren(Id self, SEL cmd, Id argument) {
    (void)self;
    (void)cmd;
    (void)argument;
    Id pool = m0(klasse("NSAutoreleasePool"), "new");
    mv_bool(app, "activateIgnoringOtherApps:", 1);
    if (fenster) {
        mv0(fenster, "makeKeyAndOrderFront:");
        mv1(fenster, "makeFirstResponder:", eingabefeld);
    }
    mv0(pool, "drain");
}

static void fenster_aktiv(Id self, SEL cmd, Id notification) {
    (void)self;
    (void)cmd;
    (void)notification;
    if (eingabefeld) {
        Id pool = m0(klasse("NSAutoreleasePool"), "new");
        mv1(fenster, "makeFirstResponder:", eingabefeld);
        mv0(pool, "drain");
    }
}

static void app_gestartet(Id self, SEL cmd, Id notification) {
    (void)self;
    (void)cmd;
    (void)notification;
    Id pool = m0(klasse("NSAutoreleasePool"), "new");

    fenster = m0(klasse("NSWindow"), "alloc");
    fenster = ((Id (*)(Id, SEL, NSRect, unsigned long, unsigned long, signed char))objc_msgSend)(
        fenster, sel("initWithContentRect:styleMask:backing:defer:"),
        rect(0, 0, 920, 640), NS_FENSTER_STIL, NS_PUFFER, 0);
    mv1(fenster, "setDelegate:", m0(app, "delegate"));
    mv_str(fenster, "setTitle:", "Gefüge C — 交互式会话");
    mv_bool(fenster, "setReleasedWhenClosed:", 0);
    mv0(fenster, "center");

    Id inhalt = m0(fenster, "contentView");
    Id schrift = ((Id (*)(Id, SEL, double))objc_msgSend)(
        klasse("NSFont"), sel("userFixedPitchFontOfSize:"), 13.0);

    textansicht = m0(klasse("NSTextView"), "alloc");
    textansicht = init_rect(textansicht, "initWithFrame:", rect(0, 0, 900, 565));
    mv_bool(textansicht, "setEditable:", 0);
    mv_bool(textansicht, "setSelectable:", 1);
    mv_bool(textansicht, "setRichText:", 0);
    mv_bool(textansicht, "setDrawsBackground:", 1);
    mv1(textansicht, "setFont:", schrift);
    mv1(textansicht, "setTextColor:", m0(klasse("NSColor"), "whiteColor"));
    mv1(textansicht, "setInsertionPointColor:", m0(klasse("NSColor"), "whiteColor"));
    mv1(textansicht, "setBackgroundColor:", m0(klasse("NSColor"), "blackColor"));
    mv1(textansicht, "setString:", m1(klasse("NSString"), "stringWithUTF8String:", (Id)""));
    mv_ulong(textansicht, "setAutoresizingMask:", NS_BREITE_FLEXIBEL | NS_HOEHE_FLEXIBEL);

    Id scroll = m0(klasse("NSScrollView"), "alloc");
    scroll = init_rect(scroll, "initWithFrame:", rect(10, 60, 900, 570));
    mv_bool(scroll, "setHasVerticalScroller:", 1);
    mv1(scroll, "setDocumentView:", textansicht);
    mv_ulong(scroll, "setAutoresizingMask:", NS_BREITE_FLEXIBEL | NS_HOEHE_FLEXIBEL);
    mv1(inhalt, "addSubview:", scroll);

    eingabefeld = m0(klasse("NSTextField"), "alloc");
    eingabefeld = init_rect(eingabefeld, "initWithFrame:", rect(10, 15, 830, 30));
    mv_bool(eingabefeld, "setBezeled:", 1);
    mv_bool(eingabefeld, "setEditable:", 1);
    mv1(eingabefeld, "setFont:", schrift);
    mv_str(eingabefeld, "setPlaceholderString:", "输入命令或表达式，按回车发送");
    mv1(eingabefeld, "setTarget:", m0(app, "delegate"));
    mv_sel(eingabefeld, "setAction:", sel("eingabeGesendet:"));
    mv_ulong(eingabefeld, "setAutoresizingMask:", NS_BREITE_FLEXIBEL | NS_UNTEN_FLEXIBEL);
    mv1(inhalt, "addSubview:", eingabefeld);

    Id taste = m0(klasse("NSButton"), "alloc");
    taste = init_rect(taste, "initWithFrame:", rect(850, 15, 60, 30));
    mv_str(taste, "setTitle:", "发送");
    mv1(taste, "setTarget:", m0(app, "delegate"));
    mv_sel(taste, "setAction:", sel("eingabeGesendet:"));
    mv_ulong(taste, "setAutoresizingMask:", NS_BREITE_FLEXIBEL | NS_UNTEN_FLEXIBEL);
    mv1(inhalt, "addSubview:", taste);

    ausgabe = m0(m0(klasse("NSMutableString"), "alloc"), "init");

    mv1(fenster, "makeFirstResponder:", eingabefeld);
    mv1(fenster, "makeKeyAndOrderFront:", (Id)0);
    mv_ulong(app, "setActivationPolicy:", 0);
    mv_bool(app, "activateIgnoringOtherApps:", 1);
    mv0(fenster, "makeKeyWindow");
    /* Zweiter Versuch, nachdem der Run-Loop läuft. */
    ((void (*)(Id, SEL, SEL, Id, double))objc_msgSend)(
        m0(app, "delegate"), sel("performSelector:withObject:afterDelay:"),
        sel("spaeterAktivieren:"), (Id)0, 0.15);

    if (!starte_sitzung()) {
        ausgabe_anfuegen("无法启动解释器进程。\n", strlen("无法启动解释器进程。\n"));
    } else {
        if (hat_startbefehl) lade_datei(startbefehl);
        ((Id (*)(Id, SEL, double, Id, SEL, Id, signed char))objc_msgSend)(
            klasse("NSTimer"),
            sel("scheduledTimerWithTimeInterval:target:selector:userInfo:repeats:"),
            0.05, m0(app, "delegate"), sel("takt:"), (Id)0, 1);
    }

    mv0(pool, "drain");
}

int main(int argc, char **argv) {
    for (int i = 1; i < argc; i++) {
        if (argv[i][0] == '-') continue;
        snprintf(startbefehl, sizeof startbefehl, "%s", argv[i]);
        hat_startbefehl = true;
        break;
    }
    Id pool = m0(klasse("NSAutoreleasePool"), "new");
    app = m0(klasse("NSApplication"), "sharedApplication");
    mv_ulong(app, "setActivationPolicy:", 0);
    mv_bool(app, "activateIgnoringOtherApps:", 1);

    Class delegatklasse = (Class)objc_allocateClassPair(
        (Class)objc_getClass("NSObject"), "GefuegeDelegat", 0);
    class_addMethod(delegatklasse, sel("applicationDidFinishLaunching:"),
                    (IMP)app_gestartet, "v@:@");
    class_addMethod(delegatklasse, sel("eingabeGesendet:"),
                    (IMP)eingabe_gesendet, "v@:@");
    class_addMethod(delegatklasse, sel("takt:"),
                    (IMP)takt, "v@:@");
    class_addMethod(delegatklasse, sel("application:openFile:"),
                    (IMP)datei_geoeffnet, "c@:@@");
    class_addMethod(delegatklasse, sel("spaeterAktivieren:"),
                    (IMP)spaeter_aktivieren, "v@:@");
    class_addMethod(delegatklasse, sel("windowDidBecomeKey:"),
                    (IMP)fenster_aktiv, "v@:@");
    class_addMethod(delegatklasse, sel("windowWillClose:"),
                    (IMP)fenster_schliessen, "v@:@");
    class_addMethod(delegatklasse, sel("applicationShouldTerminateAfterLastWindowClosed:"),
                    (IMP)nach_letztem_fenster, "c@:@");
    objc_registerClassPair(delegatklasse);

    Id delegat = m0(m0((Id)delegatklasse, "alloc"), "init");
    mv1(app, "setDelegate:", delegat);
    mv0(app, "run");
    mv0(pool, "drain");
    return 0;
}
