/*
 * Hilfsprogramm für die Fensterprüfung (T8): findet das Gefüge-C-Fenster,
 * liest seine Geometrie, klickt und tippt per CoreGraphics.
 *
 * Reines C gegen die ApplicationServices-Frameworks; wird von t8_gui.sh
 * beim ersten Lauf gebaut.
 *
 *   fensterhilfe find      -> Fensternummer
 *   fensterhilfe bounds    -> "x y w h"
 *   fensterhilfe klick X Y
 *   fensterhilfe tippen X Y "Text"
 */
#include <ApplicationServices/ApplicationServices.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static int fenster_nummer(void) {
    CFArrayRef liste = CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly,
                                                  kCGNullWindowID);
    if (!liste) return 0;
    int nummer = 0;
    for (CFIndex i = 0; i < CFArrayGetCount(liste); i++) {
        CFDictionaryRef d = CFArrayGetValueAtIndex(liste, i);
        CFStringRef besitzer = CFDictionaryGetValue(d, kCGWindowOwnerName);
        char name[256] = "";
        if (besitzer) {
            CFStringGetCString(besitzer, name, sizeof name, kCFStringEncodingUTF8);
        }
        if (strstr(name, "Gefüge C")) {
            CFNumberRef n = CFDictionaryGetValue(d, kCGWindowNumber);
            if (n) CFNumberGetValue(n, kCFNumberIntType, &nummer);
            break;
        }
    }
    CFRelease(liste);
    return nummer;
}

static int fenster_geometrie(double *x, double *y, double *w, double *h) {
    CFArrayRef liste = CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly,
                                                  kCGNullWindowID);
    if (!liste) return 0;
    int gefunden = 0;
    for (CFIndex i = 0; i < CFArrayGetCount(liste); i++) {
        CFDictionaryRef d = CFArrayGetValueAtIndex(liste, i);
        CFStringRef besitzer = CFDictionaryGetValue(d, kCGWindowOwnerName);
        char name[256] = "";
        if (besitzer) {
            CFStringGetCString(besitzer, name, sizeof name, kCFStringEncodingUTF8);
        }
        if (strstr(name, "Gefüge C")) {
            CFDictionaryRef b = CFDictionaryGetValue(d, kCGWindowBounds);
            CGRect r;
            if (b && CGRectMakeWithDictionaryRepresentation(b, &r)) {
                *x = r.origin.x;
                *y = r.origin.y;
                *w = r.size.width;
                *h = r.size.height;
                gefunden = 1;
            }
            break;
        }
    }
    CFRelease(liste);
    return gefunden;
}

static void klicke(double x, double y) {
    CGPoint p = CGPointMake(x, y);
    CGEventRef e = CGEventCreateMouseEvent(NULL, kCGEventLeftMouseDown, p,
                                           kCGMouseButtonLeft);
    CGEventPost(kCGHIDEventTap, e);
    CFRelease(e);
    usleep(50000);
    e = CGEventCreateMouseEvent(NULL, kCGEventLeftMouseUp, p, kCGMouseButtonLeft);
    CGEventPost(kCGHIDEventTap, e);
    CFRelease(e);
    usleep(120000);
}

static void tippe(const char *text) {
    CFStringRef s = CFStringCreateWithCString(NULL, text, kCFStringEncodingUTF8);
    CFIndex n = CFStringGetLength(s);
    UniChar *puffer = malloc((size_t)n * sizeof(UniChar));
    CFStringGetCharacters(s, CFRangeMake(0, n), puffer);
    CGEventRef e = CGEventCreateKeyboardEvent(NULL, 0, true);
    CGEventKeyboardSetUnicodeString(e, (CFIndex)n, puffer);
    CGEventPost(kCGHIDEventTap, e);
    CFRelease(e);
    usleep(20000);
    e = CGEventCreateKeyboardEvent(NULL, 0, false);
    CGEventPost(kCGHIDEventTap, e);
    CFRelease(e);
    usleep(20000);
    free(puffer);
    CFRelease(s);
    /* Eingabetaste (virtueller Code 36). */
    e = CGEventCreateKeyboardEvent(NULL, 36, true);
    CGEventPost(kCGHIDEventTap, e);
    CFRelease(e);
    usleep(30000);
    e = CGEventCreateKeyboardEvent(NULL, 36, false);
    CGEventPost(kCGHIDEventTap, e);
    CFRelease(e);
}

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "Aufruf: fensterhilfe find|bounds|klick|tippen …\n");
        return 2;
    }
    if (strcmp(argv[1], "find") == 0) {
        int n = fenster_nummer();
        if (n == 0) return 1;
        printf("%d\n", n);
        return 0;
    }
    if (strcmp(argv[1], "bounds") == 0) {
        double x, y, w, h;
        if (!fenster_geometrie(&x, &y, &w, &h)) return 1;
        printf("%.0f %.0f %.0f %.0f\n", x, y, w, h);
        return 0;
    }
    if (strcmp(argv[1], "klick") == 0 && argc >= 4) {
        klicke(atof(argv[2]), atof(argv[3]));
        return 0;
    }
    if (strcmp(argv[1], "tippen") == 0 && argc >= 5) {
        klicke(atof(argv[2]), atof(argv[3]));
        tippe(argv[4]);
        return 0;
    }
    fprintf(stderr, "Unbekannter Aufruf.\n");
    return 2;
}
