use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use cranelift_codegen::entity::EntityRef;
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{
    AbiParam, BlockArg, Function, InstBuilder, MemFlagsData, Signature, StackSlotData,
    StackSlotKind, UserFuncName, Value, types,
};
use cranelift_codegen::isa::CallConv;
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{DataDescription, FuncId, Linkage, Module};
use cranelift_object::{ObjectBuilder, ObjectModule};

use crate::satz::*;
use crate::stelle::{Diagnose, Ergebnis, Stelle, fehler};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ntyp {
    Ganz,
    Wahrheit,
    Schrift,
    Nichts,
}

struct NVor {
    var: Variable,
    typ: Ntyp,
    fest: bool,
}

struct Nativ<'a> {
    programm: &'a Programm,
    module: ObjectModule,
    funktionen: HashMap<String, (FuncId, Ntyp, Vec<Ntyp>)>,
    extern_printf: Option<FuncId>,
    extern_write: Option<FuncId>,
    format_daten: Option<cranelift_module::DataId>,
    text_neu: Option<FuncId>,
    text_verkettung: Option<FuncId>,
    text_gleich: Option<FuncId>,
    text_daten: HashMap<String, cranelift_module::DataId>,
    datei: String,
    zaehler: usize,
    format_macos: bool,
}

impl<'a> Nativ<'a> {
    fn neu(programm: &'a Programm) -> Ergebnis<Self> {
        let mut flag_builder = settings::builder();
        flag_builder.set("is_pic", "true").map_err(|e| {
            Diagnose::neu(
                &programm.datei,
                Stelle::default(),
                "nativ.einstellung",
                e.to_string(),
            )
        })?;
        let isa_builder = cranelift_native::builder().map_err(|e| {
            Diagnose::neu(
                &programm.datei,
                Stelle::default(),
                "nativ.isa",
                e.to_string(),
            )
        })?;
        let isa = isa_builder
            .finish(settings::Flags::new(flag_builder))
            .map_err(|e| {
                Diagnose::neu(
                    &programm.datei,
                    Stelle::default(),
                    "nativ.isa",
                    e.to_string(),
                )
            })?;
        let module = ObjectModule::new(
            ObjectBuilder::new(
                isa,
                "gefuege_programm",
                cranelift_module::default_libcall_names(),
            )
            .map_err(|e| {
                Diagnose::neu(
                    &programm.datei,
                    Stelle::default(),
                    "nativ.objekt",
                    e.to_string(),
                )
            })?,
        );
        Ok(Self {
            programm,
            module,
            funktionen: HashMap::new(),
            extern_printf: None,
            extern_write: None,
            format_daten: None,
            text_neu: None,
            text_verkettung: None,
            text_gleich: None,
            text_daten: HashMap::new(),
            datei: programm.datei.clone(),
            zaehler: 0,
            format_macos: cfg!(target_os = "macos"),
        })
    }

    fn fehler<T>(&self, stelle: Stelle, text: impl Into<String>) -> Ergebnis<T> {
        fehler(&self.datei, stelle, "nativ.nicht_unterstuetzt", text)
    }

    fn symbol(&self, name: &str) -> String {
        let _ = self.format_macos;
        name.to_string()
    }

    fn signatur(&self, parameter: &[Ntyp], ergebnis: Ntyp) -> Signature {
        let mut sig = Signature::new(self.module.isa().default_call_conv());
        for p in parameter {
            sig.params.push(AbiParam::new(types::I64));
            let _ = p;
        }
        if ergebnis != Ntyp::Nichts {
            sig.returns.push(AbiParam::new(types::I64));
        }
        sig
    }

    fn ntyp(&self, typ: &Typ, stelle: Stelle) -> Ergebnis<Ntyp> {
        match typ {
            Typ::Ganzzahl => Ok(Ntyp::Ganz),
            Typ::Wahrheitswert => Ok(Ntyp::Wahrheit),
            Typ::Schrift => Ok(Ntyp::Schrift),
            Typ::Nichts => Ok(Ntyp::Nichts),
            other => self.fehler(
                stelle,
                format!(
                    "Der native Kern unterstützt den Typ „{}“ noch nicht. Nutze den Deuter oder warte auf Stufe 2.",
                    other.anzeige()
                ),
            ),
        }
    }

    fn vorbereiten(&mut self, werk: &Werk) -> Ergebnis<()> {
        self.deklariere_prozeduren()?;
        let main_name = self.symbol("main");
        let mut sig = Signature::new(self.module.isa().default_call_conv());
        sig.returns.push(AbiParam::new(types::I32));
        let id = self
            .module
            .declare_function(&main_name, Linkage::Export, &sig)
            .map_err(|e| Diagnose::neu(&self.datei, werk.stelle, "nativ.main", e.to_string()))?;
        self.funktionen
            .insert("__main__".into(), (id, Ntyp::Nichts, Vec::new()));
        let printf_name = self.symbol("printf");
        let printf_id = self
            .module
            .declare_function(
                &printf_name,
                Linkage::Import,
                &Signature {
                    params: vec![AbiParam::new(types::I64), AbiParam::new(types::I64)],
                    returns: vec![AbiParam::new(types::I32)],
                    call_conv: self.module.isa().default_call_conv(),
                },
            )
            .map_err(|e| {
                Diagnose::neu(
                    &self.datei,
                    Stelle::default(),
                    "nativ.printf",
                    e.to_string(),
                )
            })?;
        self.extern_printf = Some(printf_id);
        let write_name = self.symbol("write");
        let write_id = self
            .module
            .declare_function(
                &write_name,
                Linkage::Import,
                &Signature {
                    params: vec![
                        AbiParam::new(types::I32),
                        AbiParam::new(types::I64),
                        AbiParam::new(types::I64),
                    ],
                    returns: vec![AbiParam::new(types::I64)],
                    call_conv: self.module.isa().default_call_conv(),
                },
            )
            .map_err(|e| {
                Diagnose::neu(&self.datei, Stelle::default(), "nativ.write", e.to_string())
            })?;
        self.extern_write = Some(write_id);
        let data_name = "gefuege_format_ganzzahl";
        let data_id = self
            .module
            .declare_data(data_name, Linkage::Local, false, false)
            .map_err(|e| {
                Diagnose::neu(&self.datei, Stelle::default(), "nativ.daten", e.to_string())
            })?;
        let mut beschreibung = DataDescription::new();
        beschreibung.define(Box::from(b"%ld\n\0".as_slice()));
        self.module
            .define_data(data_id, &beschreibung)
            .map_err(|e| {
                Diagnose::neu(&self.datei, Stelle::default(), "nativ.daten", e.to_string())
            })?;
        self.format_daten = Some(data_id);
        Ok(())
    }

            fn deklariere_text_runtime(&mut self) -> Ergebnis<()> {
        let sig = Signature {
            params: vec![AbiParam::new(types::I64), AbiParam::new(types::I64)],
            returns: vec![AbiParam::new(types::I64)],
            call_conv: self.module.isa().default_call_conv(),
        };
        let neu = self
            .module
            .declare_function("gefuege_text_neu", Linkage::Import, &sig)
            .map_err(|e| Diagnose::neu(&self.datei, Stelle::default(), "nativ.text", e.to_string()))?;
        let sig2 = Signature {
            params: vec![AbiParam::new(types::I64), AbiParam::new(types::I64)],
            returns: vec![AbiParam::new(types::I64)],
            call_conv: self.module.isa().default_call_conv(),
        };
        let verkettung = self
            .module
            .declare_function("gefuege_text_verketten", Linkage::Import, &sig2)
            .map_err(|e| Diagnose::neu(&self.datei, Stelle::default(), "nativ.text", e.to_string()))?;
        self.text_neu = Some(neu);
        self.text_verkettung = Some(verkettung);
        let gleich = self
            .module
            .declare_function("gefuege_text_gleich", Linkage::Import, &sig)
            .map_err(|e| Diagnose::neu(&self.datei, Stelle::default(), "nativ.text", e.to_string()))?;
        self.text_gleich = Some(gleich);
        Ok(())
    }

    fn emit_text(&mut self, bcx: &mut FunctionBuilder, text: &str) -> Ergebnis<Value> {
        let data = if let Some(id) = self.text_daten.get(text) {
            *id
        } else {
            let name = format!("gefuege_text_daten_{}", self.text_daten.len());
            let id = self
                .module
                .declare_data(&name, Linkage::Local, false, false)
                .map_err(|e| Diagnose::neu(&self.datei, Stelle::default(), "nativ.text", e.to_string()))?;
            let mut beschreibung = DataDescription::new();
            beschreibung.define(Box::from(text.as_bytes()));
            self.module
                .define_data(id, &beschreibung)
                .map_err(|e| Diagnose::neu(&self.datei, Stelle::default(), "nativ.text", e.to_string()))?;
            self.text_daten.insert(text.to_string(), id);
            id
        };
        let gv = self.module.declare_data_in_func(data, bcx.func);
        let ptr_typ = self.module.target_config().pointer_type();
        let ptr = bcx.ins().symbol_value(ptr_typ, gv);
        let len = bcx.ins().iconst(types::I64, text.len() as i64);
        let fref = self.module.declare_func_in_func(self.text_neu.unwrap(), bcx.func);
        let call = bcx.ins().call(fref, &[ptr, len]);
        Ok(bcx.inst_results(call)[0])
    }

    fn deklariere_prozeduren(&mut self) -> Ergebnis<()> {
        for (i, p) in self.programm.prozeduren.iter().enumerate() {
            let parameter = p
                .parameter
                .iter()
                .map(|x| self.ntyp(&x.typ, x.stelle))
                .collect::<Ergebnis<Vec<_>>>()?;
            let ergebnis = match &p.ergebnis {
                Some(t) => self.ntyp(t, p.stelle)?,
                None => Ntyp::Nichts,
            };
            let name = format!("gefuege_proc_{i}");
            let sig = self.signatur(&parameter, ergebnis);
            let id = self
                .module
                .declare_function(&name, Linkage::Local, &sig)
                .map_err(|e| {
                    Diagnose::neu(&self.datei, p.stelle, "nativ.deklaration", e.to_string())
                })?;
            self.funktionen
                .insert(p.name.clone(), (id, ergebnis, parameter));
        }
        Ok(())
    }

    fn kompiliere(
        &mut self,
        id: FuncId,
        parameter: &[String],
        parameter_typen: &[Ntyp],
        block: &Block,
        ergebnis: Ntyp,
        name: &str,
    ) -> Ergebnis<()> {
        let sig = if name == "__main__" {
            let mut s = Signature::new(self.module.isa().default_call_conv());
            s.returns.push(AbiParam::new(types::I32));
            s
        } else {
            self.signatur(parameter_typen, ergebnis)
        };
        let mut ctx = self.module.make_context();
        ctx.func = Function::with_name_signature(UserFuncName::user(0, id.as_u32()), sig);
        let mut fbctx = FunctionBuilderContext::new();
        {
            let mut bcx = FunctionBuilder::new(&mut ctx.func, &mut fbctx);
            let start = bcx.create_block();
            bcx.switch_to_block(start);
            bcx.seal_block(start);
            let mut vor = HashMap::new();
            let mut variablen = 0usize;
            for (i, p) in parameter.iter().enumerate() {
                let var = Variable::new(variablen);
                variablen += 1;
                bcx.declare_var(types::I64);
                let block_param = bcx.append_block_param(start, types::I64);
                bcx.def_var(var, block_param);
                vor.insert(
                    p.clone(),
                    NVor {
                        var,
                        typ: parameter_typen[i],
                        fest: false,
                    },
                );
            }
            let mut zustand = EmitZustand {
                vor,
                variablen,
                naechste_var: variablen,
            };
            let _ = zustand.naechste_var;
            let faellt = self.emit_block(&mut bcx, block, &mut zustand, ergebnis)?;
            if faellt {
                if ergebnis == Ntyp::Nichts {
                    if name == "__main__" {
                        let null = bcx.ins().iconst(types::I32, 0);
                        bcx.ins().return_(&[null]);
                    } else {
                        bcx.ins().return_(&[]);
                    }
                } else {
                    let null = bcx.ins().iconst(types::I64, 0);
                    bcx.ins().return_(&[null]);
                }
            }
            bcx.seal_all_blocks();
            bcx.finalize(self.module.target_config());
        }
        self.module.define_function(id, &mut ctx).map_err(|e| {
            Diagnose::neu(
                &self.datei,
                Stelle::default(),
                "nativ.funktion",
                format!("{name}: {e:?}"),
            )
        })
    }

    fn emit_block(
        &mut self,
        bcx: &mut FunctionBuilder,
        block: &Block,
        zustand: &mut EmitZustand,
        ergebnis: Ntyp,
    ) -> Ergebnis<bool> {
        let mut faellt = true;
        for a in &block.anweisungen {
            if !faellt {
                break;
            }
            faellt = self.emit_anweisung(bcx, a, zustand, ergebnis)?;
        }
        Ok(faellt)
    }

    fn emit_anweisung(
        &mut self,
        bcx: &mut FunctionBuilder,
        a: &Anweisung,
        zustand: &mut EmitZustand,
        ergebnis: Ntyp,
    ) -> Ergebnis<bool> {
        match &a.art {
            Anweisungsart::Deklaration {
                name,
                typ,
                wert,
                fest,
            } => {
                let (wert, t) = self.emit_ausdruck(bcx, wert, zustand)?;
                let t = if let Some(typ) = typ {
                    self.ntyp(typ, a.stelle)?
                } else {
                    t
                };
                if zustand.vor.contains_key(name) {
                    return self.fehler(
                        a.stelle,
                        format!("Der native Kern unterstützt keine Namensüberdeckung („{name}“)."),
                    );
                }
                let var = Variable::new(zustand.naechste_var);
                zustand.naechste_var += 1;
                bcx.declare_var(types::I64);
                bcx.def_var(var, wert);
                zustand.vor.insert(
                    name.clone(),
                    NVor {
                        var,
                        typ: t,
                        fest: *fest,
                    },
                );
                Ok(true)
            }
            Anweisungsart::Zuweisung { name, wert } => {
                let (w, _) = self.emit_ausdruck(bcx, wert, zustand)?;
                let v = zustand.vor.get(name).ok_or_else(|| {
                    Diagnose::neu(
                        &self.datei,
                        a.stelle,
                        "nativ.variable",
                        format!("Die Variable „{name}“ ist nicht deklariert."),
                    )
                })?;
                if v.fest {
                    return self.fehler(
                        a.stelle,
                        format!("Die Konstante „{name}“ ist unveränderlich."),
                    );
                }
                bcx.def_var(v.var, w);
                Ok(true)
            }
            Anweisungsart::Ausgabe(e) => {
                let (w, t) = self.emit_ausdruck(bcx, e, zustand)?;
                if t == Ntyp::Ganz {
                    self.emit_ganzzahl_ausgabe(bcx, w, zustand)?;
                } else {
                    return self.fehler(
                        a.stelle,
                        "Der native Kern kann derzeit nur Ganzzahlen ausgeben.",
                    );
                }
                Ok(true)
            }
            Anweisungsart::Ergebnis(e) => {
                let wert = match e {
                    Some(e) => {
                        let (w, _) = self.emit_ausdruck(bcx, e, zustand)?;
                        w
                    }
                    None => bcx.ins().iconst(types::I64, 0),
                };
                if ergebnis == Ntyp::Nichts {
                    if e.is_some() {
                        return self.fehler(
                            a.stelle,
                            "Ein Werk ohne Rückgabetyp kann keinen Wert liefern.",
                        );
                    }
                    bcx.ins().return_(&[]);
                } else {
                    bcx.ins().return_(&[wert]);
                }
                Ok(false)
            }
            Anweisungsart::Wenn { zweige, sonst } => {
                let mut fertig = false;
                let merge = bcx.create_block();
                let mut naechster = bcx.create_block();
                for (i, (bedingung, rumpf)) in zweige.iter().enumerate() {
                    if i > 0 {
                        bcx.switch_to_block(naechster);
                    }
                    let (cond, _) = self.emit_ausdruck(bcx, bedingung, zustand)?;
                    let dann = bcx.create_block();
                    let naechste_bedingung = if i + 1 < zweige.len() {
                        bcx.create_block()
                    } else {
                        bcx.create_block()
                    };
                    bcx.ins().brif(cond, dann, &[], naechste_bedingung, &[]);
                    bcx.switch_to_block(dann);
                    let f = self.emit_block(bcx, rumpf, zustand, ergebnis)?;
                    if f {
                        bcx.ins().jump(merge, &[]);
                    }
                    naechster = naechste_bedingung;
                }
                bcx.switch_to_block(naechster);
                if let Some(block) = sonst {
                    let f = self.emit_block(bcx, block, zustand, ergebnis)?;
                    if f {
                        bcx.ins().jump(merge, &[]);
                    }
                } else {
                    bcx.ins().jump(merge, &[]);
                }
                bcx.switch_to_block(merge);
                let _ = fertig;
                fertig = true;
                Ok(fertig)
            }
            Anweisungsart::Solange { bedingung, rumpf } => {
                let header = bcx.create_block();
                let body = bcx.create_block();
                let exit = bcx.create_block();
                bcx.ins().jump(header, &[]);
                bcx.switch_to_block(header);
                let (cond, _) = self.emit_ausdruck(bcx, bedingung, zustand)?;
                bcx.ins().brif(cond, body, &[], exit, &[]);
                bcx.switch_to_block(body);
                let f = self.emit_block(bcx, rumpf, zustand, ergebnis)?;
                if f {
                    bcx.ins().jump(header, &[]);
                }
                bcx.switch_to_block(exit);
                Ok(true)
            }
            Anweisungsart::Ausdruck(e) => {
                self.emit_ausdruck(bcx, e, zustand)?;
                Ok(true)
            }
            other => self.fehler(
                a.stelle,
                format!(
                    "Diese Anweisung wird vom nativen Kern noch nicht unterstützt: {}.",
                    anweisungsname(other)
                ),
            ),
        }
    }

    fn emit_ausdruck(
        &mut self,
        bcx: &mut FunctionBuilder,
        a: &Ausdruck,
        zustand: &mut EmitZustand,
    ) -> Ergebnis<(Value, Ntyp)> {
        match &a.art {
            Ausdruckart::Ganzzahl(n) => Ok((bcx.ins().iconst(types::I64, *n), Ntyp::Ganz)),
            Ausdruckart::Schrift(text) => {
                let wert = self.emit_text(bcx, text)?;
                Ok((wert, Ntyp::Schrift))
            }
            Ausdruckart::Wahrheit(b) => Ok((
                bcx.ins().iconst(types::I64, if *b { 1 } else { 0 }),
                Ntyp::Wahrheit,
            )),
            Ausdruckart::Name(name) => {
                let v = zustand.vor.get(name).ok_or_else(|| {
                    Diagnose::neu(
                        &self.datei,
                        a.stelle,
                        "nativ.variable",
                        format!("Die Variable „{name}“ ist für den nativen Kern unbekannt."),
                    )
                })?;
                Ok((bcx.use_var(v.var), v.typ))
            }
            Ausdruckart::Negation(inner) => {
                let (w, t) = self.emit_ausdruck(bcx, inner, zustand)?;
                if t != Ntyp::Ganz {
                    return self.fehler(
                        a.stelle,
                        "Negation ist im nativen Kern nur für Ganzzahlen verfügbar.",
                    );
                }
                Ok((bcx.ins().ineg(w), Ntyp::Ganz))
            }
            Ausdruckart::Nicht(inner) => {
                let (w, _) = self.emit_ausdruck(bcx, inner, zustand)?;
                let null = bcx.ins().iconst(types::I64, 0);
                let cmp = bcx.ins().icmp(IntCC::Equal, w, null);
                let wert = bcx.ins().uextend(types::I64, cmp);
                Ok((wert, Ntyp::Wahrheit))
            }
            Ausdruckart::Rechnung { art, links, rechts } => {
                if matches!(art, Rechenart::Und | Rechenart::Oder) {
                    let (l, lt) = self.emit_ausdruck(bcx, links, zustand)?;
                    if lt != Ntyp::Wahrheit {
                        return self.fehler(a.stelle, "Kurzschluss erwartet Wahrheitswerte.");
                    }
                    let rechts_block = bcx.create_block();
                    let kurz_block = bcx.create_block();
                    let merge = bcx.create_block();
                    let ergebnis = bcx.append_block_param(merge, types::I64);
                    if *art == Rechenart::Und {
                        bcx.ins().brif(l, rechts_block, &[], kurz_block, &[]);
                    } else {
                        bcx.ins().brif(l, kurz_block, &[], rechts_block, &[]);
                    }
                    bcx.switch_to_block(rechts_block);
                    let (r, _) = self.emit_ausdruck(bcx, rechts, zustand)?;
                    bcx.ins().jump(merge, &[BlockArg::Value(r)]);
                    bcx.switch_to_block(kurz_block);
                    let wert = bcx
                        .ins()
                        .iconst(types::I64, if *art == Rechenart::Und { 0 } else { 1 });
                    bcx.ins().jump(merge, &[BlockArg::Value(wert)]);
                    bcx.switch_to_block(merge);
                    return Ok((ergebnis, Ntyp::Wahrheit));
                }

                let (l, lt) = self.emit_ausdruck(bcx, links, zustand)?;
                let (r, rt) = self.emit_ausdruck(bcx, rechts, zustand)?;
                use Rechenart::*;
                if matches!(art, Rechenart::Gleich | Rechenart::Ungleich)
                    && lt == Ntyp::Schrift
                    && rt == Ntyp::Schrift
                {
                    let fref = self
                        .module
                        .declare_func_in_func(self.text_gleich.unwrap(), bcx.func);
                    let call = bcx.ins().call(fref, &[l, r]);
                    let roh = bcx.inst_results(call)[0];
                    let wert = if *art == Rechenart::Gleich {
                        roh
                    } else {
                        let eins = bcx.ins().iconst(types::I64, 1);
                        bcx.ins().bxor(roh, eins)
                    };
                    return Ok((wert, Ntyp::Wahrheit));
                }
                if *art == Rechenart::Plus && lt == Ntyp::Schrift && rt == Ntyp::Schrift {
                    let fref = self.module.declare_func_in_func(self.text_verkettung.unwrap(), bcx.func);
                    let call = bcx.ins().call(fref, &[l, r]);
                    return Ok((bcx.inst_results(call)[0], Ntyp::Schrift));
                }
                if lt == Ntyp::Schrift || rt == Ntyp::Schrift {
                    return self.fehler(
                        a.stelle,
                        "Vergleiche von Schrift sind im nativen Kern nur auf Gleichheit unterstützt.",
                    );
                }
                match art {
                    Plus | Minus | Mal | Geteilt | Rest => {
                        if lt != Ntyp::Ganz || rt != Ntyp::Ganz {
                            return self.fehler(
                                a.stelle,
                                "Arithmetik im nativen Kern erwartet Ganzzahlen.",
                            );
                        }
                        let w = match art {
                            Plus => bcx.ins().iadd(l, r),
                            Minus => bcx.ins().isub(l, r),
                            Mal => bcx.ins().imul(l, r),
                            Geteilt => bcx.ins().sdiv(l, r),
                            Rest => bcx.ins().srem(l, r),
                            _ => unreachable!(),
                        };
                        Ok((w, Ntyp::Ganz))
                    }
                    Gleich | Ungleich | Kleiner | KleinerGleich | Groesser | GroesserGleich => {
                        if lt != rt {
                            return self
                                .fehler(a.stelle, "Vergleich operiert auf ungleichen Typen.");
                        }
                        let cc = match art {
                            Gleich => IntCC::Equal,
                            Ungleich => IntCC::NotEqual,
                            Kleiner => IntCC::SignedLessThan,
                            KleinerGleich => IntCC::SignedLessThanOrEqual,
                            Groesser => IntCC::SignedGreaterThan,
                            GroesserGleich => IntCC::SignedGreaterThanOrEqual,
                            _ => unreachable!(),
                        };
                        let cmp = bcx.ins().icmp(cc, l, r);
                        Ok((bcx.ins().uextend(types::I64, cmp), Ntyp::Wahrheit))
                    }
                    Und | Oder => unreachable!(),
                }
            }
            Ausdruckart::Aufruf { name, argumente } => {
                let Some((id, ret, parameter)) = self.funktionen.get(name).cloned() else {
                    return self.fehler(
                        a.stelle,
                        format!("Der native Kern kann „{name}“ nicht aufrufen."),
                    );
                };
                if parameter.len() != argumente.len() {
                    return self.fehler(a.stelle, "Falsche Argumentzahl im nativen Aufruf.");
                }
                let mut werte = Vec::new();
                for (arg, typ) in argumente.iter().zip(&parameter) {
                    let (w, t) = self.emit_ausdruck(bcx, arg, zustand)?;
                    if t != *typ {
                        return self.fehler(arg.stelle, "Argumenttyp passt nicht zur Prozedur.");
                    }
                    werte.push(w);
                }
                let fref = self.module.declare_func_in_func(id, bcx.func);
                let inst = bcx.ins().call(fref, &werte);
                if ret == Ntyp::Nichts {
                    return self.fehler(
                        a.stelle,
                        "Eine Prozedur ohne Rückgabe kann nicht als Wert dienen.",
                    );
                }
                let results = bcx.inst_results(inst).to_vec();
                Ok((results[0], ret))
            }
            _ => self.fehler(
                a.stelle,
                "Dieser Ausdruck wird vom nativen Kern der Stufe 1 noch nicht unterstützt.",
            ),
        }
    }

    fn emit_ganzzahl_ausgabe(
        &mut self,
        bcx: &mut FunctionBuilder,
        wert: Value,
        zustand: &mut EmitZustand,
    ) -> Ergebnis<()> {
        let write_id = self.extern_write.ok_or_else(|| {
            Diagnose::neu(
                &self.datei,
                Stelle::default(),
                "nativ.write",
                "write fehlt.",
            )
        })?;
        let slot =
            bcx.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 48, 0));
        let ptr_typ = self.module.target_config().pointer_type();
        let basis = bcx.ins().stack_addr(ptr_typ, slot, 0);
        let puffer = bcx.ins().iadd_imm(basis, 40);
        let n_var = Variable::new(zustand.naechste_var);
        zustand.naechste_var += 1;
        bcx.declare_var(types::I64);
        let ptr_var = Variable::new(zustand.naechste_var);
        zustand.naechste_var += 1;
        bcx.declare_var(types::I64);
        let len_var = Variable::new(zustand.naechste_var);
        zustand.naechste_var += 1;
        bcx.declare_var(types::I64);
        let null_i64 = bcx.ins().iconst(types::I64, 0);
        let neg = bcx.ins().icmp(IntCC::SignedLessThan, wert, null_i64);
        let negiert = bcx.ins().ineg(wert);
        let betrag = bcx.ins().select(neg, negiert, wert);
        bcx.def_var(n_var, betrag);
        bcx.def_var(ptr_var, puffer);
        let eins = bcx.ins().iconst(types::I64, 1);
        bcx.def_var(len_var, eins);
        let zehn = bcx.ins().iconst(types::I64, 10);
        let nl = bcx.ins().iconst(types::I64, 10);
        let p_minus = bcx.ins().iadd_imm(puffer, -1);
        bcx.ins().istore8(MemFlagsData::new(), nl, p_minus, 0);
        bcx.def_var(ptr_var, p_minus);
        let null_pruefen = bcx.create_block();
        let null_block = bcx.create_block();
        let schleife = bcx.create_block();
        let koerper = bcx.create_block();
        let nach_schleife = bcx.create_block();
        bcx.ins().jump(null_pruefen, &[]);
        bcx.switch_to_block(null_pruefen);
        let n = bcx.use_var(n_var);
        let ist_null = bcx.ins().icmp(IntCC::Equal, n, null_i64);
        bcx.ins().brif(ist_null, null_block, &[], schleife, &[]);
        bcx.switch_to_block(null_block);
        let ziffer_null = bcx.ins().iconst(types::I64, 48);
        let p = bcx.use_var(ptr_var);
        bcx.ins().istore8(MemFlagsData::new(), ziffer_null, p, 0);
        bcx.ins().jump(nach_schleife, &[]);
        bcx.switch_to_block(schleife);
        let n = bcx.use_var(n_var);
        let fertig = bcx.ins().icmp(IntCC::Equal, n, null_i64);
        bcx.ins().brif(fertig, nach_schleife, &[], koerper, &[]);
        bcx.switch_to_block(koerper);
        let q = bcx.ins().sdiv(n, zehn);
        let r = bcx.ins().srem(n, zehn);
        let ziffer = bcx.ins().iadd_imm(r, 48);
        let p = bcx.use_var(ptr_var);
        let p_neu = bcx.ins().iadd_imm(p, -1);
        bcx.ins().istore8(MemFlagsData::new(), ziffer, p_neu, 0);
        bcx.def_var(ptr_var, p_neu);
        let len = bcx.use_var(len_var);
        let len_neu = bcx.ins().iadd_imm(len, 1);
        bcx.def_var(len_var, len_neu);
        bcx.def_var(n_var, q);
        bcx.ins().jump(schleife, &[]);
        bcx.switch_to_block(nach_schleife);
        let minus_block = bcx.create_block();
        let schreiben = bcx.create_block();
        bcx.ins().brif(neg, minus_block, &[], schreiben, &[]);
        bcx.switch_to_block(minus_block);
        let p = bcx.use_var(ptr_var);
        let p_neu = bcx.ins().iadd_imm(p, -1);
        let minus = bcx.ins().iconst(types::I64, 45);
        bcx.ins().istore8(MemFlagsData::new(), minus, p_neu, 0);
        bcx.def_var(ptr_var, p_neu);
        let len = bcx.use_var(len_var);
        let len_neu = bcx.ins().iadd_imm(len, 1);
        bcx.def_var(len_var, len_neu);
        bcx.ins().jump(schreiben, &[]);
        bcx.switch_to_block(schreiben);
        let fd = bcx.ins().iconst(types::I32, 1);
        let p = bcx.use_var(ptr_var);
        let len = bcx.use_var(len_var);
        let fref = self.module.declare_func_in_func(write_id, bcx.func);
        bcx.ins().call(fref, &[fd, p, len]);
        Ok(())
    }

            fn kompiliere_dispatcher(&mut self, id: FuncId, routes: &[FuncId]) -> Ergebnis<()> {
        let mut sig = Signature::new(self.module.isa().default_call_conv());
        sig.params = vec![
            AbiParam::new(types::I64),
            AbiParam::new(types::I64),
            AbiParam::new(types::I64),
        ];
        sig.returns.push(AbiParam::new(types::I64));
        let mut ctx = self.module.make_context();
        ctx.func = Function::with_name_signature(UserFuncName::user(0, id.as_u32()), sig);
        let mut fbctx = FunctionBuilderContext::new();
        {
            let mut bcx = FunctionBuilder::new(&mut ctx.func, &mut fbctx);
            let start = bcx.create_block();
            bcx.switch_to_block(start);
            let route = bcx.append_block_param(start, types::I64);
            let a = bcx.append_block_param(start, types::I64);
            let b = bcx.append_block_param(start, types::I64);
            bcx.seal_block(start);
            let out = Variable::new(0);
            bcx.declare_var(types::I64);
            let null = bcx.ins().iconst(types::I64, 0);
            bcx.def_var(out, null);
            let done = bcx.create_block();
            for (i, f) in routes.iter().enumerate() {
                let hit = bcx.create_block();
                let next = bcx.create_block();
                let idx = bcx.ins().iconst(types::I64, i as i64);
                let gleich = bcx.ins().icmp(IntCC::Equal, route, idx);
                bcx.ins().brif(gleich, hit, &[], next, &[]);
                bcx.switch_to_block(hit);
                let fref = self.module.declare_func_in_func(*f, bcx.func);
                let call = bcx.ins().call(fref, &[a, b]);
                let result = bcx.inst_results(call)[0];
                bcx.def_var(out, result);
                bcx.ins().jump(done, &[]);
                bcx.switch_to_block(next);
            }
            bcx.ins().jump(done, &[]);
            bcx.switch_to_block(done);
            let ergebnis = bcx.use_var(out);
            bcx.ins().return_(&[ergebnis]);
            bcx.seal_all_blocks();
            bcx.finalize(self.module.target_config());
        }
        self.module
            .define_function(id, &mut ctx)
            .map_err(|e| Diagnose::neu(&self.datei, Stelle::default(), "nativ.dienst", format!("{e:?}")))
    }

    fn kompiliere_dienst_main(
        &mut self,
        id: FuncId,
        runtime: FuncId,
        dispatcher: FuncId,
        port: i64,
        metadaten: cranelift_module::DataId,
        metadaten_laenge: i64,
    ) -> Ergebnis<()> {
        let mut sig = Signature::new(self.module.isa().default_call_conv());
        sig.returns.push(AbiParam::new(types::I32));
        let mut ctx = self.module.make_context();
        ctx.func = Function::with_name_signature(UserFuncName::user(0, id.as_u32()), sig);
        let mut fbctx = FunctionBuilderContext::new();
        {
            let mut bcx = FunctionBuilder::new(&mut ctx.func, &mut fbctx);
            let start = bcx.create_block();
            bcx.switch_to_block(start);
            bcx.seal_block(start);
            let ptr_typ = self.module.target_config().pointer_type();
            let disp = self.module.declare_func_in_func(dispatcher, bcx.func);
            let adresse = bcx.ins().func_addr(ptr_typ, disp);
            let p = bcx.ins().iconst(types::I64, port);
            let meta_gv = self.module.declare_data_in_func(metadaten, bcx.func);
            let meta_ptr = bcx.ins().symbol_value(ptr_typ, meta_gv);
            let meta_len = bcx.ins().iconst(types::I64, metadaten_laenge);
            let rt = self.module.declare_func_in_func(runtime, bcx.func);
            bcx.ins().call(rt, &[p, adresse, meta_ptr, meta_len]);
            let null = bcx.ins().iconst(types::I32, 0);
            bcx.ins().return_(&[null]);
            bcx.seal_all_blocks();
            bcx.finalize(self.module.target_config());
        }
        self.module
            .define_function(id, &mut ctx)
            .map_err(|e| Diagnose::neu(&self.datei, Stelle::default(), "nativ.dienst", format!("{e:?}")))
    }

    fn abschliessen(self) -> Result<Vec<u8>, String> {
        self.module.finish().emit().map_err(|e| e.to_string())
    }
}

struct EmitZustand {
    vor: HashMap<String, NVor>,
    variablen: usize,
    naechste_var: usize,
}

fn anweisungsname(a: &Anweisungsart) -> &'static str {
    match a {
        Anweisungsart::Deklaration { .. } => "Deklaration",
        Anweisungsart::Zuweisung { .. } => "Zuweisung",
        Anweisungsart::Ausgabe(_) => "ausgeben",
        Anweisungsart::Ergebnis(_) => "ergebnis",
        Anweisungsart::Wenn { .. } => "wenn",
        Anweisungsart::Solange { .. } => "solange",
        Anweisungsart::Fuer { .. } => "für",
        Anweisungsart::Versuch { .. } => "versuche",
        Anweisungsart::Wirf(_) => "wirf",
        Anweisungsart::Uebergang { .. } => "überführen",
        Anweisungsart::Ausdruck(_) => "Ausdruck",
    }
}

pub fn uebersetze(programm: &Programm, werkname: &str, ausgabe: &Path) -> Ergebnis<PathBuf> {
    let werk = programm.werk(werkname).cloned().ok_or_else(|| {
        Diagnose::neu(
            &programm.datei,
            Stelle::default(),
            "nativ.werk",
            format!("Das Werk „{werkname}“ ist nicht vorhanden."),
        )
    })?;
    let mut n = Nativ::neu(programm)?;
    n.vorbereiten(&werk)?;
    let main_id = n.funktionen.get("__main__").unwrap().0;
    n.kompiliere(main_id, &[], &[], &werk.rumpf, Ntyp::Nichts, "__main__")?;
    for p in programm.prozeduren.clone() {
        let (id, ret, parameter) = n.funktionen.get(&p.name).unwrap().clone();
        let parameter_namen: Vec<String> = p.parameter.iter().map(|x| x.name.clone()).collect();
        n.kompiliere(id, &parameter_namen, &parameter, &p.rumpf, ret, &p.name)?;
    }
    let objekte = n
        .abschliessen()
        .map_err(|e| Diagnose::neu(&programm.datei, Stelle::default(), "nativ.objekt", e))?;
    let ausgabe = ausgabe.to_path_buf();
    let objekt = ausgabe.with_extension("obj");
    std::fs::write(&objekt, objekte).map_err(|e| {
        Diagnose::neu(
            &programm.datei,
            Stelle::default(),
            "nativ.schreiben",
            format!("Objektdatei konnte nicht geschrieben werden: {e}"),
        )
    })?;
    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let mut cmd = Command::new(cc);
    cmd.arg(&objekt).arg("-o").arg(&ausgabe);
    if cfg!(target_os = "linux") {
        cmd.arg("-no-pie");
    }
    let ergebnis = cmd.output().map_err(|e| {
        Diagnose::neu(
            &programm.datei,
            Stelle::default(),
            "nativ.linker",
            format!("Der Systemlinker konnte nicht gestartet werden: {e}"),
        )
    })?;
    let _ = std::fs::remove_file(&objekt);
    if !ergebnis.status.success() {
        return fehler(
            &programm.datei,
            Stelle::default(),
            "nativ.linker",
            format!(
                "Der Linker ist fehlgeschlagen:\n{}",
                String::from_utf8_lossy(&ergebnis.stderr)
            ),
        );
    }
    Ok(ausgabe)
}

#[allow(dead_code)]
fn call_conv_text(_: CallConv) -> &'static str {
    "System"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{satzbau, typpruefung, wortanalyse};

    fn native_ausfuehren(q: &str) -> String {
        let mut a = wortanalyse::Wortanalyse::neu(q, "test.gef");
        let t = a.analysieren().unwrap();
        let p = satzbau::analysiere(t, "test.gef").unwrap();
        typpruefung::pruefe(&p).unwrap();
        static ZAEHLER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = ZAEHLER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("gefuege-nativ-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("programm");
        uebersetze(&p, &p.werke[0].name, &exe).unwrap();
        let out = std::process::Command::new(&exe).output().unwrap();
        assert!(
            out.status.success(),
            "Status: {:?}\n{}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).to_string()
    }

    #[test]
    fn erzeugt_echtes_maschinenprogramm() {
        let q = "werk Haupt { beginn { wert a :: Ganzzahl := 6 wert b :: Ganzzahl := 7 wert c :: Ganzzahl := a * b ausgeben c } }";
        assert_eq!(native_ausfuehren(q), "42\n");
    }

    #[test]
    fn kompiliert_prozedur_und_rekursion() {
        let q = "verfahren Fakultaet [n :: Ganzzahl] ergibt Ganzzahl { wenn n <= 1 { ergebnis 1 } ergebnis n * Fakultaet[n - 1] } werk Haupt { beginn { ausgeben Fakultaet[5] } }";
        assert_eq!(native_ausfuehren(q), "120\n");
    }
}

#[cfg(test)]
mod kurzschluss_tests {
    use super::*;
    use crate::{satzbau, typpruefung, wortanalyse};

    #[test]
    fn kurzschluss_verhindert_division_durch_null() {
        let q = "werk Haupt { beginn { wert links :: Wahrheitswert := falsch wert x :: Wahrheitswert := links und (1 / 0 = 0) wert y :: Wahrheitswert := wahr oder (1 / 0 = 0) ausgeben 7 } }";
        let mut a = wortanalyse::Wortanalyse::neu(q, "kurz.gef");
        let t = a.analysieren().unwrap();
        let p = satzbau::analysiere(t, "kurz.gef").unwrap();
        typpruefung::pruefe(&p).unwrap();
        let exe = std::env::temp_dir().join(format!("gefuege-kurz-{}", std::process::id()));
        uebersetze(&p, "Haupt", &exe).unwrap();
        let out = std::process::Command::new(&exe).output().unwrap();
        assert!(out.status.success());
        assert_eq!(String::from_utf8_lossy(&out.stdout), "7\n");
    }
}

pub fn uebersetze_nativ_dienst(
    programm: &Programm,
    dienstname: &str,
    port: u16,
    ausgabe: &Path,
) -> Ergebnis<PathBuf> {
    let dienst = programm
        .dienst(dienstname)
        .ok_or_else(|| {
            Diagnose::neu(
                &programm.datei,
                Stelle::default(),
                "nativ.dienst",
                format!("Der Dienst „{dienstname}“ ist nicht deklariert."),
            )
        })?
        .clone();
    if dienst.zugaenge.is_empty() {
        return fehler(
            &programm.datei,
            dienst.stelle,
            "nativ.dienst",
            "Der native Dienst benötigt mindestens einen Zugang.",
        );
    }
        for zugang in &dienst.zugaenge {
        if zugang.parameter.len() != 2 {
            return fehler(
                &programm.datei,
                zugang.stelle,
                "nativ.dienst",
                "Der native Dienst unterstützt derzeit genau zwei Parameter je Zugang.",
            );
        }
        for p in &zugang.parameter {
            if !matches!(p.typ, Typ::Ganzzahl | Typ::Schrift) {
                return fehler(
                    &programm.datei,
                    p.stelle,
                    "nativ.dienst",
                    "Der native Dienst unterstützt nur Ganzzahl und Schrift.",
                );
            }
        }
        if !matches!(zugang.ergebnis, Typ::Ganzzahl | Typ::Schrift) {
            return fehler(
                &programm.datei,
                zugang.stelle,
                "nativ.dienst",
                "Der native Dienst unterstützt nur Ganzzahl und Schrift als Ergebnis.",
            );
        }
    }

    let mut n = Nativ::neu(programm)?;
    n.deklariere_text_runtime()?;
    n.deklariere_prozeduren()?;
    let mut routen_ids = Vec::new();
    let mut metadaten = Vec::new();
    for (i, zugang) in dienst.zugaenge.iter().enumerate() {
        let rumpf = zugang.rumpf.clone().ok_or_else(|| {
            Diagnose::neu(
                &programm.datei,
                zugang.stelle,
                "nativ.dienst",
                "Der Zugang hat keinen Rumpf.",
            )
        })?;
        let parameter_typen: Vec<Ntyp> = zugang
            .parameter
            .iter()
            .map(|p| match p.typ {
                Typ::Ganzzahl => Ntyp::Ganz,
                Typ::Schrift => Ntyp::Schrift,
                _ => Ntyp::Ganz,
            })
            .collect();
        let ergebnis_typ = match zugang.ergebnis {
            Typ::Ganzzahl => Ntyp::Ganz,
            Typ::Schrift => Ntyp::Schrift,
            _ => Ntyp::Ganz,
        };
        let routen_sig = n.signatur(&parameter_typen, ergebnis_typ);
        let routen_id = n
            .module
            .declare_function(&format!("gefuege_route_{i}"), Linkage::Local, &routen_sig)
            .map_err(|e| {
                Diagnose::neu(&programm.datei, zugang.stelle, "nativ.dienst", e.to_string())
            })?;
        let parameter_namen: Vec<String> =
            zugang.parameter.iter().map(|p| p.name.clone()).collect();
        n.kompiliere(
            routen_id,
            &parameter_namen,
            &parameter_typen,
            &rumpf,
            ergebnis_typ,
            "route",
        )?;
        routen_ids.push(routen_id);
        let typ_namen: Vec<&str> = parameter_typen
            .iter()
            .map(|t| match t {
                Ntyp::Schrift => "schrift",
                _ => "ganzzahl",
            })
            .collect();
        let ergebnis_name = match ergebnis_typ {
            Ntyp::Schrift => "schrift",
            _ => "ganzzahl",
        };
        metadaten.push(serde_json::json!({
            "n": zugang.name,
            "p": parameter_namen,
            "t": typ_namen,
            "r": ergebnis_name,
        }));
    }
    let metadaten_text =
        serde_json::to_vec(&metadaten).map_err(|e| Diagnose::neu(&programm.datei, Stelle::default(), "nativ.dienst", e.to_string()))?;
    let metadaten_id = n
        .module
        .declare_data("gefuege_routen", Linkage::Local, false, false)
        .map_err(|e| Diagnose::neu(&programm.datei, Stelle::default(), "nativ.dienst", e.to_string()))?;
    let mut metadaten_desc = DataDescription::new();
    metadaten_desc.define(metadaten_text.clone().into_boxed_slice());
    n.module
        .define_data(metadaten_id, &metadaten_desc)
        .map_err(|e| Diagnose::neu(&programm.datei, Stelle::default(), "nativ.dienst", e.to_string()))?;
    let mut disp_sig = Signature::new(n.module.isa().default_call_conv());
    disp_sig.params = vec![
        AbiParam::new(types::I64),
        AbiParam::new(types::I64),
        AbiParam::new(types::I64),
    ];
    disp_sig.returns.push(AbiParam::new(types::I64));
    let disp_id = n
        .module
        .declare_function("gefuege_dispatcher", Linkage::Local, &disp_sig)
        .map_err(|e| Diagnose::neu(&programm.datei, Stelle::default(), "nativ.dienst", e.to_string()))?;
    n.kompiliere_dispatcher(disp_id, &routen_ids)?;
    let ptr_typ = n.module.target_config().pointer_type();
    let runtime_sig = Signature {
        params: vec![
            AbiParam::new(types::I64),
            AbiParam::new(ptr_typ),
            AbiParam::new(ptr_typ),
            AbiParam::new(types::I64),
        ],
        returns: vec![AbiParam::new(types::I32)],
        call_conv: n.module.isa().default_call_conv(),
    };
    let runtime_id = n
        .module
        .declare_function("gefuege_dienst_starten", Linkage::Import, &runtime_sig)
        .map_err(|e| Diagnose::neu(&programm.datei, Stelle::default(), "nativ.dienst", e.to_string()))?;
    let mut main_sig = Signature::new(n.module.isa().default_call_conv());
    main_sig.returns.push(AbiParam::new(types::I32));
    let main_id = n
        .module
        .declare_function("main", Linkage::Export, &main_sig)
        .map_err(|e| Diagnose::neu(&programm.datei, Stelle::default(), "nativ.dienst", e.to_string()))?;
    n.kompiliere_dienst_main(
        main_id,
        runtime_id,
        disp_id,
        port as i64,
        metadaten_id,
        metadaten_text.len() as i64,
    )?;
    let objekte = n
        .abschliessen()
        .map_err(|e| Diagnose::neu(&programm.datei, Stelle::default(), "nativ.dienst", e))?;
    let ausgabe = ausgabe.to_path_buf();
    let objekt = ausgabe.with_extension("obj");
    std::fs::write(&objekt, objekte).map_err(|e| {
        Diagnose::neu(
            &programm.datei,
            Stelle::default(),
            "nativ.dienst",
            format!("Objektdatei konnte nicht geschrieben werden: {e}"),
        )
    })?;
    let laufzeit = finde_laufzeitbibliothek()?;
    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let mut cmd = Command::new(cc);
    cmd.arg(&objekt)
        .arg("-L")
        .arg(&laufzeit)
        .arg("-lgefuege_laufzeit")
        .arg("-o")
        .arg(&ausgabe);
    let ergebnis = cmd.output().map_err(|e| {
        Diagnose::neu(
            &programm.datei,
            Stelle::default(),
            "nativ.dienst",
            format!("Der Systemlinker konnte nicht gestartet werden: {e}"),
        )
    })?;
    let _ = std::fs::remove_file(&objekt);
    if !ergebnis.status.success() {
        return fehler(
            &programm.datei,
            Stelle::default(),
            "nativ.dienst",
            format!(
                "Der Linker ist fehlgeschlagen:\n{}",
                String::from_utf8_lossy(&ergebnis.stderr)
            ),
        );
    }
    Ok(ausgabe)
}

fn finde_laufzeitbibliothek() -> Ergebnis<PathBuf> {
    if let Ok(p) = std::env::var("GEFUEGE_LAUFZEIT") {
        return Ok(PathBuf::from(p));
    }
    let exe = std::env::current_exe().map_err(|e| {
        Diagnose::neu("nativ", Stelle::default(), "nativ.dienst", e.to_string())
    })?;
    let mut kandidaten = Vec::new();
    if let Some(dir) = exe.parent() {
        kandidaten.push(dir.join("libgefuege_laufzeit.a"));
        kandidaten.push(dir.parent().unwrap_or(dir).join("release/libgefuege_laufzeit.a"));
    }
    kandidaten.push(PathBuf::from("ziel/release/libgefuege_laufzeit.a"));
    for p in kandidaten {
        if p.exists() {
            return Ok(p.parent().unwrap_or(Path::new(".")).to_path_buf());
        }
    }
    fehler(
        "nativ",
        Stelle::default(),
        "nativ.laufzeit",
        "libgefuege_laufzeit.a wurde nicht gefunden. Baue die Laufzeit mit ./werkzeuge/bauen.sh.",
    )
}
