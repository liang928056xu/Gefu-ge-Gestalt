use gemeinsam::{
    PROTOKOLLVERSION, Schnittstellenvertrag, Strukturvertrag, VERTRAGSVERSION, Vertragsparameter,
    Vertragstyp, Vertragszugang,
};

use crate::satz::{Programm, Typ};

pub fn vertragstyp(typ: &Typ) -> Vertragstyp {
    match typ {
        Typ::Ganzzahl => Vertragstyp::Ganzzahl,
        Typ::Dezimalzahl => Vertragstyp::Dezimalzahl,
        Typ::Schrift => Vertragstyp::Schrift,
        Typ::Wahrheitswert => Vertragstyp::Wahrheitswert,
        Typ::Nichts => Vertragstyp::Nichts,
        Typ::Zeitpunkt => Vertragstyp::Zeitpunkt,
        Typ::Datenbank => Vertragstyp::Schrift,
        Typ::Folge(t) => Vertragstyp::Folge {
            element: Box::new(vertragstyp(t)),
        },
        Typ::Paar(a, b) => Vertragstyp::Paar {
            erstes: Box::new(vertragstyp(a)),
            zweites: Box::new(vertragstyp(b)),
        },
        Typ::Vielleicht(t) => Vertragstyp::Vielleicht {
            innen: Box::new(vertragstyp(t)),
        },
        Typ::Benannt(n) => Vertragstyp::Struktur { name: n.clone() },
        Typ::Zustandlich(w, z) => Vertragstyp::Zustand {
            werk: w.clone(),
            zustand: z.clone(),
        },
        Typ::Unbekannt => Vertragstyp::Schrift,
    }
}

fn strukturen(programm: &Programm) -> Vec<Strukturvertrag> {
    let mut out = Vec::new();
    for s in &programm.strukturen {
        out.push(Strukturvertrag {
            name: s.name.clone(),
            felder: s
                .felder
                .iter()
                .map(|f| Vertragsparameter {
                    name: f.name.clone(),
                    typ: vertragstyp(&f.typ),
                    optional: matches!(f.typ, Typ::Vielleicht(_)),
                })
                .collect(),
        });
    }
    for t in &programm.tabellen {
        out.push(Strukturvertrag {
            name: t.name.clone(),
            felder: t
                .felder
                .iter()
                .map(|f| Vertragsparameter {
                    name: f.name.clone(),
                    typ: vertragstyp(&f.typ),
                    optional: f.optional || matches!(f.typ, Typ::Vielleicht(_)),
                })
                .collect(),
        });
    }
    out
}

pub fn vertraege(programm: &Programm) -> Vec<Schnittstellenvertrag> {
    let strukturen = strukturen(programm);
    programm
        .schnittstellen
        .iter()
        .map(|s| Schnittstellenvertrag {
            vertragsversion: VERTRAGSVERSION,
            protokollversion: PROTOKOLLVERSION,
            name: s.name.clone(),
            zugang: s
                .zugaenge
                .iter()
                .map(|z| Vertragszugang {
                    name: z.name.clone(),
                    parameter: z
                        .parameter
                        .iter()
                        .map(|p| Vertragsparameter {
                            name: p.name.clone(),
                            typ: vertragstyp(&p.typ),
                            optional: matches!(p.typ, Typ::Vielleicht(_)),
                        })
                        .collect(),
                    ergebnis: vertragstyp(&z.ergebnis),
                    anmeldung: z.anmeldung,
                    rollen: z.rollen.clone(),
                    zeitlimit_ms: z.zeitlimit_ms,
                    fehler: vec![
                        "eingabe.ungueltig".into(),
                        "berechtigung.verweigert".into(),
                        "datenbank.fehler".into(),
                        "anwendung.fehler".into(),
                    ],
                })
                .collect(),
            strukturen: strukturen.clone(),
        })
        .collect()
}

pub fn vertrag_json(vertrag: &Schnittstellenvertrag) -> Result<String, String> {
    serde_json::to_string_pretty(vertrag).map_err(|e| e.to_string())
}
