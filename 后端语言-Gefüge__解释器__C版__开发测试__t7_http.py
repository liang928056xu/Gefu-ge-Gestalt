#!/usr/bin/env python3
"""T7: HTTP-Dienst — Interaktion über das Drahtprotokoll."""
import json, os, signal, subprocess, sys, time, urllib.request, urllib.error
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))))
PORT = 7899
BASE = f"http://127.0.0.1:{PORT}"
HAUPT = "示例/lagerverwaltung/hintergrund/hauptwerk.gef"
DATEN = "/tmp/gefuege-itest/http.json"

pass_n = fail_n = 0
def check(name, expected, actual):
    global pass_n, fail_n
    if isinstance(actual, bool):
        actual = 1 if actual else 0
    if str(expected) == str(actual):
        print(f"  PASS  {name}"); pass_n += 1
    else:
        print(f"  FAIL  {name}  (erwartet: [{expected}], erhalten: [{actual}])"); fail_n += 1

def post(url, obj, raw=None):
    data = raw if raw is not None else json.dumps(obj, ensure_ascii=False).encode()
    req = urllib.request.Request(url, data=data, headers={"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=10) as r:
            return r.status, r.read().decode()
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode()

def get(url):
    try:
        with urllib.request.urlopen(url, timeout=10) as r:
            return r.status, r.read().decode()
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode()

def call(zugang, parameter, sitzung=None, schnittstelle="Lagerdienst", protokoll=1):
    body = {"protokoll": protokoll, "schnittstelle": schnittstelle,
            "zugang": zugang, "parameter": parameter}
    if sitzung is not None:
        body["sitzung"] = sitzung
    return post(f"{BASE}/aufruf", body)

def login(user, pw):
    _, t = call("Anmelden", {"benutzer": user, "kennwort": pw})
    return json.loads(t).get("daten", "")

def starte(loeschen=True):
    if loeschen and os.path.exists(DATEN):
        os.remove(DATEN)
    p = subprocess.Popen(["可执行程序/gefuege-c", "dienst", HAUPT, "--adresse", f"127.0.0.1:{PORT}",
                          "--daten", DATEN], cwd=ROOT,
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1.3)
    return p

os.chdir(ROOT)
svc = starte()

st, body = get(f"{BASE}/gesundheit"); check("GET /gesundheit", 1, '"ok":true' in body)
st, body = get(f"{BASE}/");           check("GET /", 1, "POST /aufruf" in body)
st, body = get(f"{BASE}/nix");        check("未知路径提示", 1, "netzwerk.pfad" in body)

T = login("admin", "gefuege2026");    check("POST 登录返回令牌", 64, len(T))
L = login("lager", "lager2026");      check("普通用户令牌", 64, len(L))

_, b = call("Warenliste", {"suchwort": ""})
check("无令牌被拒", 1, "berechtigung.anmeldung" in b)
_, b = call("Warenliste", {"suchwort": ""}, "xxx")
check("坏令牌被拒", 1, "berechtigung.sitzung" in b)
_, b = call("WareAnlegen", {"nummer": "R-1", "bezeichnung": "x", "bestand": 1,
                            "mindestbestand": 0, "preis": "1,0"}, L)
check("普通用户角色拒绝", 1, "berechtigung.verweigert" in b)
_, b = call("WareAnlegen", {"nummer": "R-2", "bezeichnung": "x", "bestand": 1,
                            "mindestbestand": 0, "preis": "1,0"}, T)
check("管理员可写", 1, '"ok":true' in b)
_, b = call("WareAnlegen", {"nummer": "", "bezeichnung": "x", "bestand": 1,
                            "mindestbestand": 0, "preis": "1,0"}, T)
check("业务错误传播", 1, "Artikelnummer" in b)
_, b = call("Warenliste", {}, protokoll=9)
check("协议版本拒绝", 1, "netzwerk.protokoll" in b)
_, b = post(f"{BASE}/aufruf", None, raw=b"{kaputt")
check("坏 JSON 拒绝", 1, "netzwerk.json" in b)
_, b = call("A", {}, schnittstelle="Nix")
check("未知服务", 1, "dienst.unbekannt" in b)
_, b = call("Nix", {})
check("未知访问", 1, "zugang.unbekannt" in b)
_, b = call("Warenliste", {"suchwort": "M6"}, T)
check("错误后仍可正常工作", 1, "Schraube M6" in b)

def einer(_):
    return call("Warenliste", {"suchwort": ""}, T)[0]
with ThreadPoolExecutor(max_workers=15) as ex:
    codes = list(ex.map(einer, range(15)))
check("15 并发全部 200", 1, all(c == 200 for c in codes))

# Neustart
svc.send_signal(signal.SIGTERM); svc.wait(timeout=10); time.sleep(0.4)
svc = starte(loeschen=False)   # Datenbank bewusst behalten
_, b = call("Warenliste", {"suchwort": ""}, T)
check("重启后旧令牌失效", 1, "berechtigung.sitzung" in b)
T2 = login("admin", "gefuege2026"); check("重启后可重新登录", 64, len(T2))
_, b = call("Warenliste", {"suchwort": "R-2"}, T2)
check("重启后数据保留", 1, "R-2" in b)

svc.send_signal(signal.SIGTERM); svc.wait(timeout=10)
print(f"T7: {pass_n} bestanden, {fail_n} fehlgeschlagen")
sys.exit(0 if fail_n == 0 else 1)
