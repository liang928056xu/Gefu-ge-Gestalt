use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{Connection, params_from_iter, types::Value as SqlWert};

use crate::dezimal::Dezimal;
use crate::satz::{Programm, Tabelle, Typ};
use crate::wert::{Strukturwert, Wert};

#[derive(Debug)]
pub struct Datenbankfehler {
    pub text: String,
    pub art: &'static str,
}

impl Datenbankfehler {
    fn neu(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            art: "datenbank.fehler",
        }
    }

    fn konflikt(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            art: "datenbank.konflikt",
        }
    }
}

impl std::fmt::Display for Datenbankfehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Datenbankfehler {}

type DbErgebnis<T> = Result<T, Datenbankfehler>;

pub struct Datenbank {
    verbindung: Connection,
}

fn quote(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn sql_typ(typ: &Typ) -> &'static str {
    match typ {
        Typ::Ganzzahl | Typ::Wahrheitswert => "INTEGER",
        Typ::Dezimalzahl | Typ::Zeitpunkt => "TEXT",
        _ => "TEXT",
    }
}

impl Datenbank {
    pub fn oeffnen(pfad: impl AsRef<Path>) -> DbErgebnis<Self> {
        let pfad = pfad.as_ref();
        if let Some(eltern) = pfad.parent() {
            if !eltern.as_os_str().is_empty() {
                std::fs::create_dir_all(eltern).map_err(|e| {
                    Datenbankfehler::neu(format!(
                        "Das Datenverzeichnis „{}“ konnte nicht angelegt werden: {e}",
                        eltern.display()
                    ))
                })?;
            }
        }
        let verbindung = Connection::open(pfad).map_err(|e| {
            Datenbankfehler::neu(format!("SQLite konnte nicht geöffnet werden: {e}"))
        })?;
        verbindung
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| Datenbankfehler::neu(format!("WAL-Modus nicht verfügbar: {e}")))?;
        verbindung
            .pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| Datenbankfehler::neu(format!("Fremdschlüssel nicht aktivierbar: {e}")))?;
        Ok(Self { verbindung })
    }

    pub fn schema_anlegen(&self, programm: &Programm) -> DbErgebnis<()> {
        for tabelle in &programm.tabellen {
            self.tabelle_anlegen(tabelle)?;
        }
        Ok(())
    }

    fn tabelle_anlegen(&self, tabelle: &Tabelle) -> DbErgebnis<()> {
        let mut spalten = Vec::new();
        for feld in &tabelle.felder {
            let mut s = format!("{} {}", quote(&feld.name), sql_typ(&feld.typ));
            if !feld.optional && !matches!(feld.typ, Typ::Vielleicht(_)) {
                s.push_str(" NOT NULL");
            }
            if feld.eindeutig {
                s.push_str(" UNIQUE");
            }
            spalten.push(s);
        }
        let schluessel: Vec<String> = tabelle
            .felder
            .iter()
            .filter(|f| f.schluessel)
            .map(|f| quote(&f.name))
            .collect();
        if schluessel.is_empty() {
            return Err(Datenbankfehler::neu(format!(
                "Tabelle „{}“ hat keinen Schlüssel.",
                tabelle.name
            )));
        }
        spalten.push("_version INTEGER NOT NULL DEFAULT 0".to_string());
        spalten.push(format!("PRIMARY KEY ({})", schluessel.join(", ")));
        let sql = format!(
            "CREATE TABLE IF NOT EXISTS {} ({})",
            quote(&tabelle.name),
            spalten.join(", ")
        );
        self.verbindung
            .execute_batch(&sql)
            .map_err(|e| Datenbankfehler::neu(format!("Tabelle „{}“: {e}", tabelle.name)))?;
        Ok(())
    }

    pub fn alle(&self, tabelle: &Tabelle) -> DbErgebnis<Vec<Wert>> {
        let felder = tabelle
            .felder
            .iter()
            .map(|f| quote(&f.name))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("SELECT {felder} FROM {} ORDER BY 1", quote(&tabelle.name));
        let mut stmt = self
            .verbindung
            .prepare(&sql)
            .map_err(|e| Datenbankfehler::neu(format!("Abfrage für „{}“: {e}", tabelle.name)))?;
        let spalten = stmt.column_count();
        let mut zeilen = stmt
            .query([])
            .map_err(|e| Datenbankfehler::neu(format!("Abfrage für „{}“: {e}", tabelle.name)))?;
        let mut ergebnis = Vec::new();
        while let Some(zeile) = zeilen
            .next()
            .map_err(|e| Datenbankfehler::neu(format!("Zeile in „{}“: {e}", tabelle.name)))?
        {
            let mut werte = BTreeMap::new();
            for (i, feld) in tabelle.felder.iter().enumerate().take(spalten) {
                let roh: SqlWert = zeile
                    .get(i)
                    .map_err(|e| Datenbankfehler::neu(format!("Spalte „{}“: {e}", feld.name)))?;
                werte.insert(feld.name.clone(), aus_sql(roh, &feld.typ, &feld.name)?);
            }
            ergebnis.push(Wert::Struktur(Strukturwert {
                typ: tabelle.name.clone(),
                felder: werte,
            }));
        }
        Ok(ergebnis)
    }

    pub fn suchen(&self, tabelle: &Tabelle, begriff: &str) -> DbErgebnis<Vec<Wert>> {
        let felder = tabelle
            .felder
            .iter()
            .map(|f| quote(&f.name))
            .collect::<Vec<_>>()
            .join(", ");
        let text_spalten: Vec<String> = tabelle
            .felder
            .iter()
            .filter(|f| matches!(f.typ, Typ::Schrift | Typ::Ganzzahl | Typ::Dezimalzahl))
            .map(|f| format!("CAST({} AS TEXT) LIKE ? ESCAPE '\\'", quote(&f.name)))
            .collect();
        if text_spalten.is_empty() {
            return self.alle(tabelle);
        }
        let sql = format!(
            "SELECT {felder} FROM {} WHERE {} ORDER BY 1",
            quote(&tabelle.name),
            text_spalten.join(" OR ")
        );
        // LIKE 通配符需转义，且必须声明 ESCAPE，否则含下划线的键（如 yanshi_yujing）永远匹配不到。
        let muster = format!(
            "%{}%",
            begriff
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let mut stmt = self
            .verbindung
            .prepare(&sql)
            .map_err(|e| Datenbankfehler::neu(format!("Suche in „{}“: {e}", tabelle.name)))?;
        let anzahl = text_spalten.len();
        let parameter = vec![SqlWert::Text(muster); anzahl];
        let mut zeilen = stmt
            .query(params_from_iter(parameter))
            .map_err(|e| Datenbankfehler::neu(format!("Suche in „{}“: {e}", tabelle.name)))?;
        let mut ergebnis = Vec::new();
        while let Some(zeile) = zeilen
            .next()
            .map_err(|e| Datenbankfehler::neu(format!("Zeile in „{}“: {e}", tabelle.name)))?
        {
            let mut werte = BTreeMap::new();
            for (i, feld) in tabelle.felder.iter().enumerate() {
                let roh: SqlWert = zeile
                    .get(i)
                    .map_err(|e| Datenbankfehler::neu(format!("Spalte „{}“: {e}", feld.name)))?;
                werte.insert(feld.name.clone(), aus_sql(roh, &feld.typ, &feld.name)?);
            }
            ergebnis.push(Wert::Struktur(Strukturwert {
                typ: tabelle.name.clone(),
                felder: werte,
            }));
        }
        Ok(ergebnis)
    }

    pub fn anlegen(&self, tabelle: &Tabelle, wert: &Strukturwert) -> DbErgebnis<Wert> {
        let felder: Vec<String> = tabelle.felder.iter().map(|f| quote(&f.name)).collect();
        let platzhalter: Vec<&str> = (0..felder.len()).map(|_| "?").collect();
        let sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            quote(&tabelle.name),
            felder.join(", "),
            platzhalter.join(", ")
        );
        let mut parameter = Vec::new();
        for feld in &tabelle.felder {
            let w = wert.felder.get(&feld.name).cloned().unwrap_or(Wert::Nichts);
            parameter.push(nach_sql(&w, &feld.typ, &feld.name)?);
        }
        self.verbindung
            .execute(&sql, params_from_iter(parameter))
            .map_err(|e| {
                let text = e.to_string();
                if text.contains("UNIQUE") {
                    Datenbankfehler::neu(format!(
                        "Ein Datensatz mit diesem Schlüssel ist in „{}“ bereits vorhanden.",
                        tabelle.name
                    ))
                } else {
                    Datenbankfehler::neu(format!("Anlegen in „{}“: {e}", tabelle.name))
                }
            })?;
        Ok(Wert::Struktur(wert.clone()))
    }

    pub fn aktualisieren(&self, tabelle: &Tabelle, wert: &Strukturwert) -> DbErgebnis<Wert> {
        let schluessel: Vec<&crate::satz::Tabellenfeld> =
            tabelle.felder.iter().filter(|f| f.schluessel).collect();
        if schluessel.is_empty() {
            return Err(Datenbankfehler::neu(format!(
                "Tabelle „{}“ hat keinen Schlüssel.",
                tabelle.name
            )));
        }
        let set: Vec<String> = tabelle
            .felder
            .iter()
            .filter(|f| !f.schluessel)
            .map(|f| format!("{} = ?", quote(&f.name)))
            .collect();
        let wo: Vec<String> = schluessel
            .iter()
            .map(|f| format!("{} = ?", quote(&f.name)))
            .collect();
        let sql = format!(
            "UPDATE {} SET {}, _version = _version + 1 WHERE {}",
            quote(&tabelle.name),
            set.join(", "),
            wo.join(" AND ")
        );
        let mut parameter = Vec::new();
        for feld in tabelle.felder.iter().filter(|f| !f.schluessel) {
            let w = wert.felder.get(&feld.name).cloned().unwrap_or(Wert::Nichts);
            parameter.push(nach_sql(&w, &feld.typ, &feld.name)?);
        }
        for feld in schluessel {
            let w = wert.felder.get(&feld.name).cloned().unwrap_or(Wert::Nichts);
            parameter.push(nach_sql(&w, &feld.typ, &feld.name)?);
        }
        let geaendert = self
            .verbindung
            .execute(&sql, params_from_iter(parameter))
            .map_err(|e| {
                Datenbankfehler::neu(format!("Aktualisieren in „{}“: {e}", tabelle.name))
            })?;
        if geaendert == 0 {
            return Err(Datenbankfehler::neu(format!(
                "Der Datensatz existiert in „{}“ nicht.",
                tabelle.name
            )));
        }
        Ok(Wert::Struktur(wert.clone()))
    }

    pub fn loeschen(&self, tabelle: &Tabelle, schluessel: &Wert) -> DbErgebnis<bool> {
        let schluessel_felder: Vec<&crate::satz::Tabellenfeld> =
            tabelle.felder.iter().filter(|f| f.schluessel).collect();
        if schluessel_felder.len() != 1 {
            return Err(Datenbankfehler::neu(
                "Löschen unterstützt in Stufe 1 genau einen Schlüssel.",
            ));
        }
        let feld = schluessel_felder[0];
        let sql = format!(
            "DELETE FROM {} WHERE {} = ?",
            quote(&tabelle.name),
            quote(&feld.name)
        );
        let param = nach_sql(schluessel, &feld.typ, &feld.name)?;
        let n = self
            .verbindung
            .execute(&sql, [param])
            .map_err(|e| Datenbankfehler::neu(format!("Löschen in „{}“: {e}", tabelle.name)))?;
        Ok(n > 0)
    }

    pub fn zaehlen(&self, tabelle: &Tabelle) -> DbErgebnis<i64> {
        let sql = format!("SELECT COUNT(*) FROM {}", quote(&tabelle.name));
        self.verbindung
            .query_row(&sql, [], |z| z.get(0))
            .map_err(|e| Datenbankfehler::neu(format!("Zählen in „{}“: {e}", tabelle.name)))
    }

        pub fn version(&self, tabelle: &Tabelle, schluessel: &Wert) -> DbErgebnis<i64> {
        let schluessel_felder: Vec<&crate::satz::Tabellenfeld> =
            tabelle.felder.iter().filter(|f| f.schluessel).collect();
        if schluessel_felder.len() != 1 {
            return Err(Datenbankfehler::neu(
                "Versionsabfrage unterstützt in Stufe 1 genau einen Schlüssel.",
            ));
        }
        let feld = schluessel_felder[0];
        let sql = format!(
            "SELECT _version FROM {} WHERE {} = ?",
            quote(&tabelle.name),
            quote(&feld.name)
        );
        let param = nach_sql(schluessel, &feld.typ, &feld.name)?;
        self.verbindung
            .query_row(&sql, [param], |z| z.get(0))
            .map_err(|e| Datenbankfehler::neu(format!("Version in „{}“: {e}", tabelle.name)))
    }

    pub fn aktualisieren_versioniert(
        &self,
        tabelle: &Tabelle,
        wert: &Strukturwert,
        erwartete_version: i64,
    ) -> DbErgebnis<Wert> {
        let schluessel: Vec<&crate::satz::Tabellenfeld> =
            tabelle.felder.iter().filter(|f| f.schluessel).collect();
        if schluessel.is_empty() {
            return Err(Datenbankfehler::neu(format!(
                "Tabelle „{}“ hat keinen Schlüssel.",
                tabelle.name
            )));
        }
        let set: Vec<String> = tabelle
            .felder
            .iter()
            .filter(|f| !f.schluessel)
            .map(|f| format!("{} = ?", quote(&f.name)))
            .collect();
        let wo: Vec<String> = schluessel
            .iter()
            .map(|f| format!("{} = ?", quote(&f.name)))
            .collect();
        let sql = format!(
            "UPDATE {} SET {}, _version = _version + 1 WHERE {} AND _version = ?",
            quote(&tabelle.name),
            set.join(", "),
            wo.join(" AND ")
        );
        let mut parameter = Vec::new();
        for feld in tabelle.felder.iter().filter(|f| !f.schluessel) {
            let w = wert.felder.get(&feld.name).cloned().unwrap_or(Wert::Nichts);
            parameter.push(nach_sql(&w, &feld.typ, &feld.name)?);
        }
        for feld in &schluessel {
            let w = wert.felder.get(&feld.name).cloned().unwrap_or(Wert::Nichts);
            parameter.push(nach_sql(&w, &feld.typ, &feld.name)?);
        }
        parameter.push(rusqlite::types::Value::Integer(erwartete_version));
        let geaendert = self
            .verbindung
            .execute(&sql, params_from_iter(parameter))
            .map_err(|e| Datenbankfehler::neu(format!("Aktualisieren in „{}“: {e}", tabelle.name)))?;
        if geaendert == 0 {
            let schluessel_wert = schluessel
                .first()
                .and_then(|f| wert.felder.get(&f.name))
                .cloned()
                .unwrap_or(Wert::Nichts);
            return match self.version(tabelle, &schluessel_wert) {
                Ok(version) => Err(Datenbankfehler::konflikt(format!(
                    "Konflikt in „{}“: erwartete Version {erwartete_version}, aktuell {version}.",
                    tabelle.name
                ))),
                Err(_) => Err(Datenbankfehler::neu(format!(
                    "Der Datensatz in „{}“ wurde nicht gefunden.",
                    tabelle.name
                ))),
            };
        }
        Ok(Wert::Struktur(wert.clone()))
    }

    pub fn transaktion_starten(&self) -> DbErgebnis<()> {
        self.ausfuehren("BEGIN IMMEDIATE")
    }

    pub fn transaktion_bestaetigen(&self) -> DbErgebnis<()> {
        self.ausfuehren("COMMIT")
    }

    pub fn transaktion_zurueckrollen(&self) -> DbErgebnis<()> {
        self.ausfuehren("ROLLBACK")
    }

    pub fn ausfuehren(&self, sql: &str) -> DbErgebnis<()> {
        self.verbindung
            .execute_batch(sql)
            .map_err(|e| Datenbankfehler::neu(format!("SQLite: {e}")))
    }
}

fn aus_sql(roh: SqlWert, typ: &Typ, feld: &str) -> DbErgebnis<Wert> {
    if matches!(roh, SqlWert::Null) {
        return Ok(Wert::Nichts);
    }
    match typ {
        Typ::Vielleicht(inner) => aus_sql(roh, inner, feld),
        Typ::Ganzzahl => Ok(Wert::Ganz(als_i64(roh, feld)?)),
        Typ::Wahrheitswert => Ok(Wert::Wahrheit(als_i64(roh, feld)? != 0)),
        Typ::Dezimalzahl => {
            let text = als_text(roh, feld)?;
            let d = Dezimal::aus_text(&text, "datenbank", crate::stelle::Stelle::default())
                .map_err(|e| Datenbankfehler::neu(e.text))?;
            Ok(Wert::Dezimal(d))
        }
        Typ::Zeitpunkt => Ok(Wert::Zeitpunkt(als_i64(roh, feld)?)),
        _ => Ok(Wert::Schrift(als_text(roh, feld)?)),
    }
}

fn nach_sql(wert: &Wert, typ: &Typ, feld: &str) -> DbErgebnis<SqlWert> {
    if matches!(wert, Wert::Nichts) {
        return Ok(SqlWert::Null);
    }
    match typ {
        Typ::Vielleicht(inner) => nach_sql(wert, inner, feld),
        Typ::Ganzzahl => match wert {
            Wert::Ganz(n) => Ok(SqlWert::Integer(*n)),
            _ => Err(Datenbankfehler::neu(format!(
                "Spalte „{feld}“: Ganzzahl erwartet."
            ))),
        },
        Typ::Wahrheitswert => match wert {
            Wert::Wahrheit(b) => Ok(SqlWert::Integer(if *b { 1 } else { 0 })),
            _ => Err(Datenbankfehler::neu(format!(
                "Spalte „{feld}“: Wahrheitswert erwartet."
            ))),
        },
        Typ::Dezimalzahl => match wert {
            Wert::Dezimal(d) => Ok(SqlWert::Text(d.kanonisch())),
            _ => Err(Datenbankfehler::neu(format!(
                "Spalte „{feld}“: Dezimalzahl erwartet."
            ))),
        },
        Typ::Zeitpunkt => match wert {
            Wert::Zeitpunkt(t) => Ok(SqlWert::Integer(*t)),
            _ => Err(Datenbankfehler::neu(format!(
                "Spalte „{feld}“: Zeitpunkt erwartet."
            ))),
        },
        _ => Ok(SqlWert::Text(wert.als_text())),
    }
}

fn als_i64(wert: SqlWert, feld: &str) -> DbErgebnis<i64> {
    match wert {
        SqlWert::Integer(n) => Ok(n),
        SqlWert::Real(f) => Ok(f as i64),
        SqlWert::Text(t) => t
            .parse()
            .map_err(|_| Datenbankfehler::neu(format!("Spalte „{feld}“ enthält keine Ganzzahl."))),
        _ => Err(Datenbankfehler::neu(format!(
            "Spalte „{feld}“: unerwarteter Wert."
        ))),
    }
}

fn als_text(wert: SqlWert, feld: &str) -> DbErgebnis<String> {
    match wert {
        SqlWert::Text(t) => Ok(t),
        SqlWert::Integer(n) => Ok(n.to_string()),
        SqlWert::Real(f) => Ok(f.to_string()),
        _ => Err(Datenbankfehler::neu(format!(
            "Spalte „{feld}“: Text erwartet."
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transaktion_rollt_zurueck() {
        let db = Datenbank::oeffnen(":memory:").unwrap();
        db.ausfuehren("CREATE TABLE probe (id INTEGER PRIMARY KEY, wert TEXT NOT NULL)")
            .unwrap();
        db.transaktion_starten().unwrap();
        db.ausfuehren("INSERT INTO probe (wert) VALUES ('x')").unwrap();
        db.transaktion_zurueckrollen().unwrap();
        let anzahl: i64 = db
            .verbindung
            .query_row("SELECT COUNT(*) FROM probe", [], |z| z.get(0))
            .unwrap();
        assert_eq!(anzahl, 0);
        db.transaktion_starten().unwrap();
        db.ausfuehren("INSERT INTO probe (wert) VALUES ('y')").unwrap();
        db.transaktion_bestaetigen().unwrap();
        let anzahl: i64 = db
            .verbindung
            .query_row("SELECT COUNT(*) FROM probe", [], |z| z.get(0))
            .unwrap();
        assert_eq!(anzahl, 1);
    }
}
