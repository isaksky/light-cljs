use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::time::Instant;

use light_cljs::analyzer::{
    analyze, ExprId, ExprKind, FnMethod, MethodDispatch, Program,
};
use light_cljs::assoc_in_fusion;
use light_cljs::call_shapes;
use light_cljs::compiler_data::CompilerLiteralKind;
use light_cljs::cond_edit_fusion;
use light_cljs::edit_analysis::{self, Dispatch, EditAnalysis, Origin};
use light_cljs::generated_names;
use light_cljs::inference::{Inference, ProgramFacts};
use light_cljs::mixed_edit_fusion::{self, RepeatedUpdates};

fn decode_hex(hex: &str) -> String {
    let bytes = hex.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i + 1 < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16).unwrap_or(0) as u8;
        let lo = (bytes[i + 1] as char).to_digit(16).unwrap_or(0) as u8;
        out.push((hi << 4) | lo);
        i += 2;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn sanitize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\\' => out.push_str("\\\\"),
            _ => out.push(ch),
        }
    }
    out
}

fn b01(v: bool) -> u64 {
    if v { 1 } else { 0 }
}

fn origin_name(o: Origin) -> &'static str {
    match o {
        Origin::Unknown => "Unknown",
        Origin::Nil => "Nil",
        Origin::ArrayMap => "ArrayMap",
        Origin::HashMap => "HashMap",
        Origin::Map => "Map",
        Origin::Vector => "Vector",
        Origin::Set => "Set",
    }
}

fn dispatch_name(d: Dispatch) -> &'static str {
    match d {
        Dispatch::Native => "Native",
        Dispatch::NeedsGuard => "NeedsGuard",
        Dispatch::Unknown => "Unknown",
    }
}

fn flatten_top(p: &Program, id: ExprId, out: &mut Vec<ExprId>) {
    if let ExprKind::Do(items) = &p.exprs[id.0].kind {
        for &item in items {
            flatten_top(p, item, out);
        }
    } else {
        out.push(id);
    }
}

fn push_u16_vec(out: &mut String, units: &[u16]) {
    out.push('[');
    for (i, u) in units.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{u}");
    }
    out.push(']');
}

fn push_string_id(out: &mut String, p: &Program, sid: light_cljs::analyzer::StringId) {
    out.push_str("utf16");
    push_u16_vec(out, &p.strings[sid.0]);
}

fn push_named_lit(out: &mut String, p: &Program, nid: light_cljs::analyzer::NamedLiteralId) {
    let nl = &p.named_literals[nid.0];
    match nl.namespace {
        Some(ns_id) => push_u16_vec(out, &p.strings[ns_id.0]),
        None => out.push('-'),
    }
    out.push('/');
    push_u16_vec(out, &p.strings[nl.name.0]);
}

fn push_lit_kind(out: &mut String, kind: CompilerLiteralKind) {
    match kind {
        CompilerLiteralKind::BigInteger => out.push_str("BigInteger"),
        CompilerLiteralKind::Regex => out.push_str("Regex"),
        CompilerLiteralKind::Instant => out.push_str("Instant"),
        CompilerLiteralKind::Uuid => out.push_str("Uuid"),
        CompilerLiteralKind::JsArray => out.push_str("JsArray"),
        CompilerLiteralKind::JsObject => out.push_str("JsObject"),
        CompilerLiteralKind::Queue => out.push_str("Queue"),
    }
}

fn push_opt_u64(out: &mut String, v: Option<usize>) {
    match v {
        Some(x) => {
            let _ = write!(out, "{x}");
        }
        None => out.push('-'),
    }
}

fn push_eid_list(out: &mut String, items: &[ExprId]) {
    out.push('[');
    for (i, e) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}", e.0);
    }
    out.push(']');
}

fn push_lid_list(out: &mut String, items: &[light_cljs::analyzer::LocalId]) {
    out.push('[');
    for (i, l) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}", l.0);
    }
    out.push(']');
}

fn push_fn_method(out: &mut String, m: &FnMethod) {
    out.push_str("M(params=");
    push_lid_list(out, &m.params);
    out.push_str(",rest=");
    push_opt_u64(out, m.rest.map(|r| r.0));
    let _ = write!(out, ",body={},target={},caps=", m.body.0, m.target.0);
    push_lid_list(out, &m.captures);
    let _ = write!(out, ",async={})", if m.asynchronous { 1 } else { 0 });
}

fn push_dispatch_methods(out: &mut String, methods: &[(MethodDispatch, FnMethod)]) {
    out.push('[');
    for (i, (d, m)) in methods.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        match d {
            MethodDispatch::Protocol(s) => {
                out.push_str("P:");
                out.push_str(&sanitize(s));
            }
            MethodDispatch::Builtin(s) => {
                out.push_str("B:");
                out.push_str(&sanitize(s));
            }
        }
        out.push('=');
        push_fn_method(out, m);
    }
    out.push(']');
}

fn push_protocol_methods(out: &mut String, methods: &[light_cljs::analyzer::ProtocolMethod]) {
    out.push('[');
    for (i, m) in methods.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "PM(g={},k={},a=[", m.global.0, sanitize(&m.key));
        for (ai, a) in m.arities.iter().enumerate() {
            if ai > 0 {
                out.push(',');
            }
            let _ = write!(out, "{a}");
        }
        out.push_str("],v=");
        push_opt_u64(out, m.variadic);
        out.push(')');
    }
    out.push(']');
}

fn push_expr_kind(out: &mut String, p: &Program, kind: &ExprKind) {
    match kind {
        ExprKind::Nil => out.push_str("Nil"),
        ExprKind::Bool(b) => out.push_str(if *b { "Bool(true)" } else { "Bool(false)" }),
        ExprKind::Number(v) => {
            let bits = if v.is_nan() {
                0x7ff8_0000_0000_0000u64
            } else {
                v.to_bits()
            };
            let _ = write!(out, "Num({bits:016x})");
        }
        ExprKind::String(sid) => {
            out.push_str("Str(");
            push_string_id(out, p, *sid);
            out.push(')');
        }
        ExprKind::ReaderLiteral {
            kind,
            items,
            quoted,
        } => {
            out.push_str("ReaderLit(");
            push_lit_kind(out, *kind);
            out.push_str(",q=");
            out.push(if *quoted { '1' } else { '0' });
            out.push(',');
            push_eid_list(out, items);
            out.push(')');
        }
        ExprKind::DefinitionTest { value, unit } => {
            let _ = write!(out, "DefTest(v={},u={unit})", value.0);
        }
        ExprKind::NamespaceView { namespace, value } => {
            out.push_str("NsView(");
            push_string_id(out, p, *namespace);
            let _ = write!(out, ",v={})", value.0);
        }
        ExprKind::WithMeta { value, metadata } => {
            let _ = write!(out, "WithMeta(v={},m={})", value.0, metadata.0);
        }
        ExprKind::Var {
            definition,
            value,
            symbol,
            metadata,
        } => {
            let _ = write!(
                out,
                "Var(def={},v={},sym=",
                if *definition { 1 } else { 0 },
                value.0
            );
            push_named_lit(out, p, *symbol);
            out.push_str(",meta=");
            push_opt_u64(out, metadata.map(|m| m.0));
            out.push(')');
        }
        ExprKind::Keyword(nid) => {
            out.push_str("Kw(");
            push_named_lit(out, p, *nid);
            out.push(')');
        }
        ExprKind::Symbol(nid) => {
            out.push_str("Sym(");
            push_named_lit(out, p, *nid);
            out.push(')');
        }
        ExprKind::List(items) => {
            out.push_str("List");
            push_eid_list(out, items);
        }
        ExprKind::Vector(items) => {
            out.push_str("Vec");
            push_eid_list(out, items);
        }
        ExprKind::Map(items) => {
            out.push_str("Map");
            push_eid_list(out, items);
        }
        ExprKind::Set(items) => {
            out.push_str("Set");
            push_eid_list(out, items);
        }
        ExprKind::LiteralMap(items) => {
            out.push_str("LitMap");
            push_eid_list(out, items);
        }
        ExprKind::LiteralSet(items) => {
            out.push_str("LitSet");
            push_eid_list(out, items);
        }
        ExprKind::CoreFn(cid) => {
            let _ = write!(out, "CoreFn({})", cid.runtime_name());
        }
        ExprKind::Local(lid) => {
            let _ = write!(out, "Local({})", lid.0);
        }
        ExprKind::Global(gid) => {
            let _ = write!(out, "Global({})", gid.0);
        }
        ExprKind::JsGlobal(jid) => {
            let _ = write!(out, "JsGlobal({})", jid.0);
        }
        ExprKind::ThisAs { binding, body } => {
            let _ = write!(out, "ThisAs(b={},body={})", binding.0, body.0);
        }
        ExprKind::JsArguments => out.push_str("JsArgs"),
        ExprKind::JsTemplate { segments, args } => {
            out.push_str("JsTmpl([");
            for (i, s) in segments.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "\"{}\"", sanitize(s));
            }
            out.push_str("],");
            push_eid_list(out, args);
            out.push(')');
        }
        ExprKind::JsIndex { receiver, indices } => {
            let _ = write!(out, "JsIdx(r={},", receiver.0);
            push_eid_list(out, indices);
            out.push(')');
        }
        ExprKind::JsDelete { receiver, key } => {
            let _ = write!(out, "JsDel(r={},k={})", receiver.0, key.0);
        }
        ExprKind::QualifiedMethod { class, method } => {
            let _ = write!(out, "QualMethod(c={},m=", class.0);
            match method {
                Some(m) => out.push_str(&sanitize(m)),
                None => out.push('-'),
            }
            out.push(')');
        }
        ExprKind::CopyArguments(e) => {
            let _ = write!(out, "CopyArgs({})", e.0);
        }
        ExprKind::DefProtocol {
            global,
            methods,
            via_metadata,
        } => {
            let _ = write!(
                out,
                "DefProto(g={},via={},",
                global.0,
                if *via_metadata { 1 } else { 0 }
            );
            push_protocol_methods(out, methods);
            out.push(')');
        }
        ExprKind::ProtocolPredicate {
            protocol,
            value,
            key,
            direct,
        } => {
            let _ = write!(
                out,
                "ProtoPred(p={},v={},k={},d={})",
                protocol.0,
                value.0,
                sanitize(key),
                if *direct { 1 } else { 0 }
            );
        }
        ExprKind::ExtendType {
            instance,
            return_target,
            target,
            methods,
        } => {
            let _ = write!(
                out,
                "ExtendType(inst={},ret={},t={},",
                if *instance { 1 } else { 0 },
                if *return_target { 1 } else { 0 },
                target.0
            );
            push_dispatch_methods(out, methods);
            out.push(')');
        }
        ExprKind::Reify {
            metadata,
            captures,
            methods,
        } => {
            out.push_str("Reify(meta=");
            push_opt_u64(out, metadata.map(|m| m.0));
            out.push_str(",caps=");
            push_lid_list(out, captures);
            out.push(',');
            push_dispatch_methods(out, methods);
            out.push(')');
        }
        ExprKind::DefType {
            record,
            global,
            methods,
            layout,
        } => {
            let _ = write!(
                out,
                "DefType(rec={},g={},ctor=",
                if *record { 1 } else { 0 },
                global.0
            );
            push_opt_u64(out, layout.constructor.map(|c| c.0));
            out.push_str(",body=");
            push_opt_u64(out, layout.body.map(|b| b.0));
            out.push_str(",masks=");
            push_opt_u64(out, layout.masks.map(|m| m.0));
            out.push_str(",map_ctor=");
            push_opt_u64(out, layout.map_constructor.map(|m| m.0));
            out.push_str(",fields=[");
            for (i, f) in layout.fields.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&sanitize(f));
            }
            let _ = write!(out, "],mut={},", if layout.mutable { 1 } else { 0 });
            push_dispatch_methods(out, methods);
            out.push(')');
        }
        ExprKind::Construct { callee, args } => {
            let _ = write!(out, "Construct(c={},", callee.0);
            push_eid_list(out, args);
            out.push(')');
        }
        ExprKind::Assert {
            test,
            message,
            form,
        } => {
            let _ = write!(out, "Assert(t={},m=", test.0);
            push_opt_u64(out, message.map(|m| m.0));
            out.push_str(",f=");
            push_string_id(out, p, *form);
            out.push(')');
        }
        ExprKind::Def {
            global,
            init,
            test,
            once,
        } => {
            let _ = write!(out, "Def(g={},init=", global.0);
            push_opt_u64(out, init.map(|i| i.0));
            out.push_str(",test=");
            push_opt_u64(out, test.map(|t| t.0));
            let _ = write!(out, ",once={})", if *once { 1 } else { 0 });
        }
        ExprKind::SetGlobal { target, value } => {
            let _ = write!(out, "SetGlobal(t={},v={})", target.0, value.0);
        }
        ExprKind::Binding { bindings, body } => {
            out.push_str("Binding([");
            for (i, (k, v)) in bindings.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}={}", k.0, v.0);
            }
            let _ = write!(out, "],body={})", body.0);
        }
        ExprKind::WithOutStr(e) => {
            let _ = write!(out, "WithOutStr({})", e.0);
        }
        ExprKind::Exists(e) => {
            let _ = write!(out, "Exists({})", e.0);
        }
        ExprKind::Loadable { target, class } => {
            let _ = write!(out, "Loadable(t={},c={})", target.0, class.0);
        }
        ExprKind::LoadableType => out.push_str("LoadableType"),
        ExprKind::BindingExists(e) => {
            let _ = write!(out, "BindingExists({})", e.0);
        }
        ExprKind::BooleanHint(e) => {
            let _ = write!(out, "BoolHint({})", e.0);
        }
        ExprKind::Property { receiver, property } => {
            let _ = write!(out, "Prop(r={},p={})", receiver.0, sanitize(property));
        }
        ExprKind::MethodCall {
            receiver,
            method,
            args,
        } => {
            let _ = write!(out, "MethodCall(r={},m={},", receiver.0, sanitize(method));
            push_eid_list(out, args);
            out.push(')');
        }
        ExprKind::If { test, yes, no } => {
            let _ = write!(out, "If(t={},y={},n={})", test.0, yes.0, no.0);
        }
        ExprKind::Do(items) => {
            out.push_str("Do");
            push_eid_list(out, items);
        }
        ExprKind::Let { bindings, body } => {
            out.push_str("Let([");
            for (i, (l, e)) in bindings.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}={}", l.0, e.0);
            }
            let _ = write!(out, "],body={})", body.0);
        }
        ExprKind::LetFn { bindings, body } => {
            out.push_str("LetFn([");
            for (i, (l, e)) in bindings.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}={}", l.0, e.0);
            }
            let _ = write!(out, "],body={})", body.0);
        }
        ExprKind::Loop {
            target,
            bindings,
            body,
        } => {
            let _ = write!(out, "Loop(t={},[", target.0);
            for (i, (l, e)) in bindings.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}={}", l.0, e.0);
            }
            let _ = write!(out, "],body={})", body.0);
        }
        ExprKind::Recur { target, args } => {
            let _ = write!(out, "Recur(t={},", target.0);
            push_eid_list(out, args);
            out.push(')');
        }
        ExprKind::Throw(e) => {
            let _ = write!(out, "Throw({})", e.0);
        }
        ExprKind::Await(e) => {
            let _ = write!(out, "Await({})", e.0);
        }
        ExprKind::Try {
            body,
            catches,
            finally,
        } => {
            let _ = write!(out, "Try(body={},catches=[", body.0);
            for (i, c) in catches.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str("C(cls=");
                push_opt_u64(out, c.class.map(|x| x.0));
                let _ = write!(out, ",b={},body={})", c.binding.0, c.body.0);
            }
            out.push_str("],fin=");
            push_opt_u64(out, finally.map(|f| f.0));
            out.push(')');
        }
        ExprKind::Case {
            strict,
            keyword_tests,
            test,
            branches,
            default,
        } => {
            let _ = write!(
                out,
                "Case(strict={},kw={},t={},branches=[",
                if *strict { 1 } else { 0 },
                if *keyword_tests { 1 } else { 0 },
                test.0
            );
            for (i, (k, v)) in branches.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}={}", k.0, v.0);
            }
            out.push_str("],def=");
            push_opt_u64(out, default.map(|d| d.0));
            out.push(')');
        }
        ExprKind::Fn { name, methods } => {
            out.push_str("Fn(name=");
            push_opt_u64(out, name.map(|n| n.0));
            out.push_str(",methods=[");
            for (i, m) in methods.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                push_fn_method(out, m);
            }
            out.push_str("])");
        }
        ExprKind::Call { callee, args } => {
            let _ = write!(out, "Call(c={},", callee.0);
            push_eid_list(out, args);
            out.push(')');
        }
        ExprKind::InstanceOf { class, value } => {
            let _ = write!(out, "InstanceOf(c={},v={})", class.0, value.0);
        }
    }
}

fn dump_program_mutated(out: &mut String, p: &Program) {
    let _ = writeln!(out, "ROOT {}", p.root.0);
    let _ = writeln!(out, "LOCALS {}", p.locals.len());
    for (i, l) in p.locals.iter().enumerate() {
        let _ = writeln!(out, "L{i} {}", sanitize(&l.name));
    }
    let _ = writeln!(out, "EXPRS {}", p.exprs.len());
    for (i, e) in p.exprs.iter().enumerate() {
        let _ = write!(out, "E{i} ");
        push_expr_kind(out, p, &e.kind);
        out.push('\n');
    }
}

fn dump_program_stage4d(out: &mut String, prog: &mut Program) {
    let mut top = Vec::new();
    flatten_top(prog, prog.root, &mut top);
    let mut facts = ProgramFacts::new(prog, &top);

    let assoc_in_groups = assoc_in_fusion::share_assoc_in_ancestors(prog, &facts);
    if assoc_in_groups > 0 {
        facts.extend_exprs_keeping_vary_meta(prog.exprs.len());
    }

    let mut repeats: RepeatedUpdates = HashMap::new();
    let mixed_rewrites = mixed_edit_fusion::fuse_mixed_map_edits(prog, &facts, &mut repeats);
    if mixed_rewrites > 0 {
        facts.extend_exprs_keeping_vary_meta(prog.exprs.len());
    }

    let closed = call_shapes::closed_functions(prog, &[]);
    let inf = Inference::new(prog, facts, &closed);
    let ea = EditAnalysis::new(prog, &inf);
    let kw = edit_analysis::keyword_assocs(prog, &inf);
    let ce = cond_edit_fusion::analyze(prog, inf.facts());

    let _ = writeln!(
        out,
        "STAGE4D assoc_in={assoc_in_groups} mixed={mixed_rewrites} repeats={} kw={} cond={}",
        repeats.len(),
        kw.len(),
        ce.len()
    );

    let mut rkeys: Vec<usize> = repeats.keys().map(|k| k.0).collect();
    rkeys.sort_unstable();
    out.push_str("REPEATS [");
    for (i, k) in rkeys.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let r = repeats[&ExprId(*k)];
        let _ = write!(out, "{k}={},{},{},{}", r.base.0, r.slot, r.updater.0, r.count);
    }
    out.push_str("]\n");

    let mut kkeys: Vec<usize> = kw.keys().map(|k| k.0).collect();
    kkeys.sort_unstable();
    out.push_str("KW_ASSOCS [");
    for (i, k) in kkeys.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let vals = &kw[&ExprId(*k)];
        let _ = write!(out, "{k}=[");
        for (vi, v) in vals.iter().enumerate() {
            if vi > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}", v.0);
        }
        out.push(']');
    }
    out.push_str("]\n");

    let mut ckeys: Vec<usize> = ce.keys().map(|k| k.0).collect();
    ckeys.sort_unstable();
    out.push_str("COND_EDITS [");
    for (i, k) in ckeys.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{k}={}", ce[&ExprId(*k)]);
    }
    out.push_str("]\n");

    let _ = writeln!(out, "EA_EXPRS {}", prog.exprs.len());
    for i in 0..prog.exprs.len() {
        let f = ea.get(ExprId(i));
        let _ = write!(
            out,
            "{i} {} eff={} al=",
            origin_name(f.origin),
            b01(f.may_have_effects)
        );
        push_opt_u64(out, f.alias_of.map(|e| e.0));
        let _ = write!(
            out,
            " u={},{},{},{},{},",
            f.uses.count,
            b01(f.uses.captured),
            b01(f.uses.stored),
            b01(f.uses.multiple_reads),
            b01(f.uses.crosses_boundary)
        );
        push_opt_u64(out, f.uses.sole_receiver().map(|e| e.0));
        out.push_str(" e=");
        match f.edit {
            None => out.push('-'),
            Some(ed) => {
                let _ = write!(
                    out,
                    "{},{},{},{},{}",
                    ed.core.runtime_name(),
                    dispatch_name(ed.dispatch),
                    b01(ed.may_alias_input),
                    b01(ed.unobserved),
                    b01(ed.can_delay)
                );
            }
        }
        out.push('\n');
    }

    let _ = writeln!(out, "EA_LOCALS {}", prog.locals.len());
    for i in 0..prog.locals.len() {
        let lf = ea.local(light_cljs::analyzer::LocalId(i));
        let _ = write!(out, "{i} init=");
        push_opt_u64(out, lf.init.map(|e| e.0));
        let _ = writeln!(
            out,
            " r={} c={} s={} l={}",
            lf.reads,
            b01(lf.captured),
            b01(lf.stored),
            b01(lf.loop_binding)
        );
    }

    if assoc_in_groups > 0 || mixed_rewrites > 0 {
        dump_program_mutated(out, prog);
    }
}

fn process_source(out: &mut String, src: &str) {
    match light_cljs::parse(src) {
        Err(e) => {
            let _ = writeln!(out, "PARSE_ERR {:?}", e.kind);
        }
        Ok(tree) => {
            generated_names::with_namespace_scope(7, || match analyze(src, &tree) {
                Err(e) => {
                    let _ = writeln!(out, "ERR {}", sanitize(&e.to_string()));
                }
                Ok(mut prog) => dump_program_stage4d(out, &mut prog),
            });
        }
    }
}

fn bench_once(programs: &[Program]) -> u64 {
    let mut sum: u64 = 0;
    for p in programs {
        let mut prog = p.clone();
        let mut top = Vec::new();
        flatten_top(&prog, prog.root, &mut top);
        let mut facts = ProgramFacts::new(&prog, &top);
        let ag = assoc_in_fusion::share_assoc_in_ancestors(&mut prog, &facts);
        if ag > 0 {
            facts.extend_exprs_keeping_vary_meta(prog.exprs.len());
        }
        let mut repeats: RepeatedUpdates = HashMap::new();
        let mr = mixed_edit_fusion::fuse_mixed_map_edits(&mut prog, &facts, &mut repeats);
        if mr > 0 {
            facts.extend_exprs_keeping_vary_meta(prog.exprs.len());
        }
        let closed = call_shapes::closed_functions(&prog, &[]);
        let inf = Inference::new(&prog, facts, &closed);
        let ea = EditAnalysis::new(&prog, &inf);
        let kw = edit_analysis::keyword_assocs(&prog, &inf);
        let ce = cond_edit_fusion::analyze(&prog, inf.facts());
        let root_f = ea.get(prog.root);
        sum = sum
            .wrapping_add(ag as u64)
            .wrapping_add(mr as u64)
            .wrapping_add(repeats.len() as u64)
            .wrapping_add(kw.len() as u64)
            .wrapping_add(ce.len() as u64)
            .wrapping_add(root_f.uses.count as u64)
            .wrapping_add(prog.exprs.len() as u64);
    }
    sum
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut out = String::new();

    match cmd {
        "dump-hex" => {
            let mut stdin = String::new();
            io::stdin().read_to_string(&mut stdin).unwrap();
            for line in stdin.lines() {
                if line.is_empty() {
                    continue;
                }
                let Some((name, hex)) = line.split_once('\t') else {
                    continue;
                };
                let _ = writeln!(out, "=== CASE {name} ===");
                process_source(&mut out, &decode_hex(hex));
            }
        }
        "dump-files" => {
            let mut stdin = String::new();
            io::stdin().read_to_string(&mut stdin).unwrap();
            for line in stdin.lines() {
                let path = line.trim();
                if path.is_empty() {
                    continue;
                }
                let _ = writeln!(out, "=== FILE {path} ===");
                match fs::read_to_string(path) {
                    Ok(src) => process_source(&mut out, &src),
                    Err(_) => out.push_str("READ_ERR\n"),
                }
            }
        }
        "bench-stage4d" => {
            let mut stdin = String::new();
            io::stdin().read_to_string(&mut stdin).unwrap();
            let mut programs = Vec::new();
            for line in stdin.lines() {
                let path = line.trim();
                if path.is_empty() {
                    continue;
                }
                let Ok(src) = fs::read_to_string(path) else {
                    continue;
                };
                let Ok(tree) = light_cljs::parse(&src) else {
                    continue;
                };
                let Ok(prog) = analyze(&src, &tree) else {
                    continue;
                };
                programs.push(prog);
            }
            let _ = bench_once(&programs);
            let iters = 5usize;
            let t0 = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                checksum = bench_once(&programs);
            }
            let avg_ms = t0.elapsed().as_secs_f64() * 1000.0 / (iters as f64);
            let _ = writeln!(
                out,
                "RUST_STAGE4D  avg_ms={avg_ms:.3} checksum={checksum} files={}",
                programs.len()
            );
        }
        _ => {
            eprintln!("usage: blood_stage4d_oracle <dump-hex|dump-files|bench-stage4d>");
            std::process::exit(2);
        }
    }

    let _ = io::stdout().write_all(out.as_bytes());
}
