use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::time::Instant;

use light_cljs::analyzer::{
    analyze_named_with_macro_warnings, analyze_namespaces_prepared_with_warnings,
    analyze_with_macro_warnings, AnalysisError, AnalysisErrorKind, AnalysisOptions,
    AnalysisWarning, CheckedArrays, ExprContext, ExprId, ExprKind, FnMethod, JsRefer,
    MethodDispatch, NamespaceInput, NamespaceResolution, Program,
};
use light_cljs::compiler_data::CompilerLiteralKind;
use light_cljs::generated_names;
use light_cljs::MacroHost;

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

fn err_tag(kind: &AnalysisErrorKind) -> &'static str {
    match kind {
        AnalysisErrorKind::UnresolvedSymbol(_) => "UnresolvedSymbol",
        AnalysisErrorKind::Unsupported(_) => "Unsupported",
        AnalysisErrorKind::InvalidForm(_) => "InvalidForm",
        AnalysisErrorKind::InvalidBinding => "InvalidBinding",
        AnalysisErrorKind::DuplicateParameter(_) => "DuplicateParameter",
        AnalysisErrorKind::NumberOutOfRange(_) => "NumberOutOfRange",
        AnalysisErrorKind::MacroExpansion(_) => "MacroExpansion",
        AnalysisErrorKind::LazyTarget(_) => "LazyTarget",
        AnalysisErrorKind::DuplicateDefinition(_) => "DuplicateDefinition",
    }
}

fn dump_error(out: &mut String, err: &AnalysisError) {
    let _ = writeln!(
        out,
        "ERR {} {}..{} {}",
        err_tag(&err.kind),
        err.span.start,
        err.span.end,
        sanitize(&err.to_string())
    );
}

fn dump_program(out: &mut String, p: &Program, warnings: &[AnalysisWarning]) {
    let _ = writeln!(out, "ROOT {}", p.root.0);
    let _ = write!(out, "NAMESPACES {} [", p.namespaces.len());
    for (i, ns) in p.namespaces.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&sanitize(ns));
    }
    out.push_str("]\n");
    let _ = writeln!(out, "JS_GLOBALS {}", p.js_globals.len());
    for (i, jg) in p.js_globals.iter().enumerate() {
        let _ = writeln!(out, "J{i} {}", sanitize(&jg.path.join(".")));
    }
    let _ = writeln!(out, "LOCALS {}", p.locals.len());
    for (i, l) in p.locals.iter().enumerate() {
        let _ = writeln!(
            out,
            "L{i} {} {}..{} src={}",
            sanitize(&l.name),
            l.span.start,
            l.span.end,
            l.source_index
        );
    }
    let _ = writeln!(out, "GLOBALS {}", p.globals.len());
    for (i, g) in p.globals.iter().enumerate() {
        let _ = write!(
            out,
            "G{i} {}/{} {}..{} src={} td={} decl={} unb={} const={} def={} bool={} meta=",
            sanitize(&g.namespace),
            sanitize(&g.name),
            g.span.start,
            g.span.end,
            g.source_index,
            if g.type_descriptor { 1 } else { 0 },
            if g.declared { 1 } else { 0 },
            if g.unbound { 1 } else { 0 },
            if g.constant { 1 } else { 0 },
            if g.define { 1 } else { 0 },
            if g.boolean_tag { 1 } else { 0 }
        );
        push_opt_u64(out, g.metadata.map(|m| m.0));
        out.push('\n');
    }
    let _ = writeln!(out, "RECUR_TARGETS {}", p.recur_targets.len());
    for (i, r) in p.recur_targets.iter().enumerate() {
        let _ = write!(
            out,
            "R{i} proto={} recv={} used={} params=",
            if r.protocol_impl { 1 } else { 0 },
            if r.receiver_from_this { 1 } else { 0 },
            if r.used { 1 } else { 0 }
        );
        push_lid_list(out, &r.params);
        out.push_str(" slots=[");
        for (si, s) in r.argument_slots.iter().enumerate() {
            if si > 0 {
                out.push(',');
            }
            push_opt_u64(out, *s);
        }
        out.push_str("]\n");
    }
    let _ = writeln!(out, "LAZY_NAMESPACES {}", p.lazy_namespaces.len());
    for (i, ns) in p.lazy_namespaces.iter().enumerate() {
        let _ = writeln!(out, "LN{i} {}", sanitize(ns));
    }
    let _ = writeln!(out, "LAZY_TARGETS {}", p.lazy_targets.len());
    for (i, lt) in p.lazy_targets.iter().enumerate() {
        let _ = write!(out, "LT{i} site={} ns={} global=", lt.site.0, lt.namespace);
        push_opt_u64(out, lt.global.map(|g| g.0));
        out.push('\n');
    }
    let mut protos: Vec<_> = p.protocols.iter().collect();
    protos.sort_by_key(|(gid, _)| gid.0);
    let _ = writeln!(out, "PROTOCOLS {}", protos.len());
    for (gid, ms) in protos {
        let _ = write!(out, "P{} ", gid.0);
        push_protocol_methods(out, ms);
        out.push('\n');
    }
    let mut rctors: Vec<_> = p.record_constructors.iter().map(|g| g.0).collect();
    rctors.sort_unstable();
    let _ = write!(out, "RECORD_CTORS [");
    for (i, g) in rctors.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{g}");
    }
    out.push_str("]\n");
    let mut fbs: Vec<_> = p.field_bindings.iter().collect();
    fbs.sort_by_key(|(lid, _)| lid.0);
    let _ = writeln!(out, "FIELD_BINDINGS {}", fbs.len());
    for (lid, (rt, m)) in fbs {
        let _ = writeln!(
            out,
            "FB{} target={} mut={}",
            lid.0,
            rt.0,
            if *m { 1 } else { 0 }
        );
    }
    let mut tms: Vec<_> = p.type_methods.iter().map(|r| r.0).collect();
    tms.sort_unstable();
    let _ = write!(out, "TYPE_METHODS [");
    for (i, r) in tms.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{r}");
    }
    out.push_str("]\n");
    let mut mfs: Vec<_> = p.macro_functions.iter().map(|e| e.0).collect();
    mfs.sort_unstable();
    let _ = write!(out, "MACRO_FUNCTIONS [");
    for (i, e) in mfs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{e}");
    }
    out.push_str("]\n");
    let mut rcs: Vec<_> = p.reader_contexts.iter().collect();
    rcs.sort_by_key(|(k, _)| *k);
    let _ = writeln!(out, "READER_CONTEXTS {}", rcs.len());
    for (ns, ctx) in rcs {
        let _ = write!(out, "RC {} aliases=[", sanitize(ns));
        for (i, (a, t)) in ctx.aliases.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}={}", sanitize(a), sanitize(t));
        }
        out.push_str("] refers=[");
        for (i, (l, rns, orig)) in ctx.refers.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}={}/{}", sanitize(l), sanitize(rns), sanitize(orig));
        }
        out.push_str("] excludes=[");
        for (i, e) in ctx.excludes.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&sanitize(e));
        }
        out.push_str("] macros=[");
        for (i, m) in ctx.macros.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&sanitize(m));
        }
        out.push_str("]\n");
    }
    let mut nes: Vec<_> = p.namespace_entries.iter().collect();
    nes.sort_by_key(|(e, _)| e.0);
    let _ = writeln!(out, "NAMESPACE_ENTRIES {}", nes.len());
    for (eid, ns) in nes {
        let _ = writeln!(out, "NE{} {}", eid.0, sanitize(ns));
    }
    let _ = writeln!(out, "EXPRS {}", p.exprs.len());
    for (i, e) in p.exprs.iter().enumerate() {
        let ctx_ch = match e.context {
            ExprContext::Value => 'V',
            ExprContext::Discard => 'D',
            ExprContext::Return => 'R',
        };
        let _ = write!(
            out,
            "E{i} {}..{} {ctx_ch} src={} ",
            e.span.start, e.span.end, e.source_index
        );
        push_expr_kind(out, p, &e.kind);
        out.push('\n');
    }
    let _ = writeln!(out, "WARNINGS {}", warnings.len());
    for (i, w) in warnings.iter().enumerate() {
        let _ = write!(
            out,
            "W{i} {} {}..{} src={} file=",
            w.kind, w.span.start, w.span.end, w.source_index
        );
        match &w.file {
            Some(f) => out.push_str(&sanitize(f)),
            None => out.push('-'),
        }
        out.push_str(" lc=");
        match w.line_column {
            Some((l, c)) => {
                let _ = write!(out, "{l}:{c}");
            }
            None => out.push('-'),
        }
        let _ = writeln!(out, " msg={}", sanitize(&w.message));
    }
}

fn parse_opts(flags: &str) -> (AnalysisOptions, bool, Option<String>) {
    let mut opts = AnalysisOptions::default();
    let mut assertions = true;
    let mut name = None;
    if flags == "-" || flags.is_empty() {
        return (opts, assertions, name);
    }
    for part in flags.split(',') {
        if part == "warn" {
            opts.warning_mode = true;
        } else if part == "ca" {
            opts.checked_arrays = true;
        } else if part == "ca-warn" {
            opts.checked_arrays = true;
            opts.array_checks = CheckedArrays::Warn;
        } else if part == "ca-err" {
            opts.checked_arrays = true;
            opts.array_checks = CheckedArrays::Error;
        } else if part == "no-assert" {
            assertions = false;
        } else if let Some(n) = part.strip_prefix("name=") {
            name = Some(n.to_owned());
        }
    }
    (opts, assertions, name)
}

fn run_single(scope: u64, flags: &str, source: &str, out: &mut String) {
    let (opts, assertions, name_opt) = parse_opts(flags);
    let tree = match light_cljs::parse(source) {
        Ok(t) => t,
        Err(e) => {
            let _ = writeln!(
                out,
                "PARSE_ERR {}..{} {}",
                e.span.start,
                e.span.end,
                sanitize(&e.to_string())
            );
            return;
        }
    };
    let mut run = || {
        let mut host = MacroHost::new();
        host.set_assertions(assertions);
        let mut warnings = Vec::new();
        let res = match &name_opt {
            Some(n) => {
                analyze_named_with_macro_warnings(n, source, &tree, &mut host, opts, &mut warnings)
            }
            None => analyze_with_macro_warnings(source, &tree, &mut host, opts, &mut warnings),
        };
        match res {
            Ok(p) => dump_program(out, &p, &warnings),
            Err(e) => dump_error(out, &e),
        }
    };
    if scope != 0 {
        generated_names::with_namespace_scope(scope, run);
    } else {
        run();
    }
}

fn cmd_dump_analyze_hex() {
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin).unwrap();
    let mut out = String::new();
    for line in stdin.lines() {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(4, '\t');
        let label = parts.next().unwrap_or("");
        let scope: u64 = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let flags = parts.next().unwrap_or("-");
        let hex = parts.next().unwrap_or("");
        let source = decode_hex(hex);
        let _ = writeln!(out, "=== CASE {label} ===");
        run_single(scope, flags, &source, &mut out);
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}

fn cmd_dump_analyze_files(files: &[String]) {
    let mut out = String::new();
    for path in files {
        let source = fs::read_to_string(path).unwrap();
        let _ = writeln!(out, "=== FILE {path} ===");
        run_single(7, "-", &source, &mut out);
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}

struct OwnedNsSpec {
    name: String,
    source: String,
    tree: light_cljs::SyntaxTree,
    aliases: Vec<(String, String)>,
    requires: Vec<String>,
    resolution: NamespaceResolution,
}

fn cmd_dump_analyze_ns_hex() {
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin).unwrap();
    let lines: Vec<&str> = stdin.lines().collect();
    let mut out = String::new();
    let mut idx = 0;
    while idx < lines.len() {
        let line = lines[idx];
        idx += 1;
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 3 || parts[0] != "NS_CASE" {
            continue;
        }
        let label = parts[1];
        let count: usize = parts[2].parse().unwrap_or(0);
        let mut flags = "-";
        if parts.len() >= 4 {
            flags = parts[3];
        }
        let (opts, assertions, _) = parse_opts(flags);
        let _ = writeln!(out, "=== CASE {label} ===");
        let mut specs: Vec<OwnedNsSpec> = Vec::with_capacity(count);
        let mut parse_failed = false;
        for _ in 0..count {
            if idx >= lines.len() {
                break;
            }
            let rline = lines[idx];
            idx += 1;
            let f: Vec<&str> = rline.split('\t').collect();
            let ns_name = f[0].to_owned();
            let mut aliases = Vec::new();
            if f.len() > 1 && !f[1].is_empty() && f[1] != "-" {
                for kv in f[1].split(',') {
                    if let Some((a, t)) = kv.split_once('=') {
                        aliases.push((a.to_owned(), t.to_owned()));
                    }
                }
            }
            let mut requires = Vec::new();
            if f.len() > 2 && !f[2].is_empty() && f[2] != "-" {
                for r in f[2].split(',') {
                    requires.push(r.to_owned());
                }
            }
            let mut res = NamespaceResolution::default();
            if f.len() > 3 && !f[3].is_empty() && f[3] != "-" {
                for r in f[3].split(',') {
                    if let Some((loc, rest)) = r.split_once('=') {
                        if let Some((rns, orig)) = rest.split_once('/') {
                            res.refers
                                .push((loc.to_owned(), rns.to_owned(), orig.to_owned()));
                        }
                    }
                }
            }
            if f.len() > 4 && !f[4].is_empty() && f[4] != "-" {
                for e in f[4].split(',') {
                    res.excludes.push(e.to_owned());
                }
            }
            if f.len() > 5 && !f[5].is_empty() && f[5] != "-" {
                for jr in f[5].split(',') {
                    if let Some((loc, target)) = jr.split_once('=') {
                        if let Some(g) = target.strip_prefix("G:") {
                            res.js_refers
                                .push((loc.to_owned(), JsRefer::Global(g.to_owned())));
                        } else if let Some(pk) = target.strip_prefix("P:") {
                            if let Some((pn, mem)) = pk.split_once(':') {
                                res.js_refers.push((
                                    loc.to_owned(),
                                    JsRefer::Package(pn.to_owned(), Some(mem.to_owned())),
                                ));
                            } else {
                                res.js_refers.push((
                                    loc.to_owned(),
                                    JsRefer::Package(pk.to_owned(), None),
                                ));
                            }
                        }
                    }
                }
            }
            if f.len() > 6 && f[6] == "1" {
                res.reader_conditionals = true;
            }
            let source = if f.len() > 7 {
                decode_hex(f[7])
            } else {
                String::new()
            };
            let tree = match light_cljs::parse(&source) {
                Ok(t) => t,
                Err(e) => {
                    let _ = writeln!(
                        out,
                        "PARSE_ERR {}..{} {}",
                        e.span.start,
                        e.span.end,
                        sanitize(&e.to_string())
                    );
                    parse_failed = true;
                    continue;
                }
            };
            specs.push(OwnedNsSpec {
                name: ns_name,
                source,
                tree,
                aliases,
                requires,
                resolution: res,
            });
        }
        if parse_failed {
            continue;
        }
        let inputs: Vec<NamespaceInput<'_>> = specs
            .iter()
            .map(|s| NamespaceInput {
                name: &s.name,
                source: &s.source,
                syntax: &s.tree,
                aliases: &s.aliases,
                requires: &s.requires,
            })
            .collect();
        generated_names::with_namespace_scope(7, || {
            let mut host = MacroHost::new();
            host.set_assertions(assertions);
            let mut warnings = Vec::new();
            let res = analyze_namespaces_prepared_with_warnings(
                &inputs,
                &mut host,
                opts,
                &mut warnings,
                |_, i| Ok(specs[i].resolution.clone()),
            );
            match res {
                Ok(p) => dump_program(&mut out, &p, &warnings),
                Err((_, e)) => dump_error(&mut out, &e),
            }
        });
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}

fn bench_once(sources: &[String]) -> u64 {
    let mut sum: u64 = 0;
    for src in sources {
        generated_names::with_namespace_scope(7, || {
            if let Ok(tree) = light_cljs::parse(src) {
                let mut host = MacroHost::new();
                let mut warnings = Vec::new();
                if let Ok(p) = analyze_with_macro_warnings(
                    src,
                    &tree,
                    &mut host,
                    AnalysisOptions::default(),
                    &mut warnings,
                ) {
                    sum = sum
                        .wrapping_add(p.exprs.len() as u64)
                        .wrapping_add(p.globals.len() as u64)
                        .wrapping_add(p.locals.len() as u64)
                        .wrapping_add(warnings.len() as u64);
                }
            }
        });
    }
    sum
}

fn cmd_bench(files: &[String]) {
    let mut sources = Vec::with_capacity(files.len());
    for path in files {
        sources.push(fs::read_to_string(path).unwrap());
    }
    let _w = bench_once(&sources);
    let iters = 5usize;
    let t0 = Instant::now();
    let mut last = 0u64;
    for _ in 0..iters {
        last = bench_once(&sources);
    }
    let avg_ms = t0.elapsed().as_secs_f64() * 1000.0 / (iters as f64);
    println!(
        "RUST_STAGE3B avg_ms={avg_ms:.3} checksum={last} files={}",
        sources.len()
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!(
            "usage: blood_stage3b_oracle <dump-analyze-hex|dump-analyze-files|dump-analyze-ns-hex|bench-stage3b> [files...]"
        );
        std::process::exit(2);
    }
    match args[1].as_str() {
        "dump-analyze-hex" => cmd_dump_analyze_hex(),
        "dump-analyze-files" => cmd_dump_analyze_files(&args[2..]),
        "dump-analyze-ns-hex" => cmd_dump_analyze_ns_hex(),
        "bench-stage3b" => cmd_bench(&args[2..]),
        other => {
            eprintln!("unknown subcommand: {other}");
            std::process::exit(2);
        }
    }
}
