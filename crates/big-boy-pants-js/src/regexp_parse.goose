import std;
import .export_schema;
import .regexp_properties;
import .regexp_sets;
import .js_lexer;

namespace regexp;

// A compilation owns its input, group names, member rows and syntax.
// The list of alternatives, every concatenation and nested group parsing
// are iterative, bounded by the compilation work allowance and size caps.
enum Atom { Char, Dot, Assert, Class, Set, Group, Look, Behind, Backreference, Alternative }
struct Term {
    kind:        Atom, a: i64 = 0, b: i64 = 0, flags: i64 = 0, next: i64 = 0,
    first_group: i64          = 0, last_group: i64 = 0,
    min_count:   i64          = -1, max_count: i64 = 0, greedy: bool = true,
}
struct Op { kind: i64, flags: i64 = 0, a: i64 = 0, b: i64 = 0, c: i64 = 0, d: i64 = 0 }
struct Name { start: i64 = 0, count: i64 = 0 }
inline fn max_compile_steps() -> i64 { return 1000000; }
root struct Parser {
    input:        u16[>..]  = [], pos: i64 = 0, flags: i64 = 0, modifiers: i64 = 0,
    unicode:      bool      = false, failure: i64 = regexp_failure::None, message: u16[>..] = [],
    terms:        Term[>..] = [], groups: Name[>..] = [], names: u16[>..] = [],
    members:      Op[>..]   = [], ops: Op[>..] = [], repeats: i64 = 0,
    work:         i64       = 0, allowance: i64 = max_compile_steps(),
    total_groups: i64       = 0, named: bool = false, set_size: i64 = 0,
}
fn problem(p: Parser&, reason: const u8[:], kind: i64 = regexp_failure::Syntax) {
    if p.failure != regexp_failure::None { return; }
    p.failure = kind;
    for c in reason { p.message.push(c); }
    if kind == regexp_failure::Syntax { let offset = str(" at UTF-16 offset ", p.pos); for c in offset { p.message.push(c); } }
}
fn peek(p: const Parser&, delta: i64 = 0) -> i64 {
    return if p.pos + delta < p.input.len { p.input[p.pos + delta] } else { -1 };
}
fn take(p: Parser&) -> i64 {
    if p.pos >= p.input.len { return -1; }
    let ch = p.input[p.pos]; p.pos += 1; return ch;
}
fn eat(p: Parser&, c: i64) -> bool { if peek(p) != c { return false; } p.pos += 1; return true; }
fn point(p: Parser&) -> i64 {
    let c = take(p);
    if p.unicode && c >= 0xd800 && c <= 0xdbff && peek(p) >= 0xdc00 && peek(p) <= 0xdfff {
        let trail = take(p); return 0x10000 + ((c - 0xd800) << 10) + trail - 0xdc00;
    }
    return c;
}
fn parse_flags(p: Parser&, flags: const u16[:]) {
    for c in flags {
        let bit: i64 = match c {
            'd' => regexp_flag::HasIndices, 'g' => regexp_flag::Global, 'i' => regexp_flag::IgnoreCase,
            'm' => regexp_flag::Multiline, 's' => regexp_flag::DotAll, 'u' => regexp_flag::Unicode,
            'v' => regexp_flag::UnicodeSets, 'y' => regexp_flag::Sticky, _ => 0,
        };
        if bit == 0 || p.flags & bit != 0 { p.flags = 0; problem(p, "Invalid regular expression flags"); return; }
        p.flags |= bit;
    }
    let both = regexp_flag::Unicode | regexp_flag::UnicodeSets;
    if p.flags & both == both { problem(p, "Incompatible regular expression flags"); p.flags = 0; return; }
    p.unicode = p.flags & both != 0;
    if p.flags & regexp_flag::IgnoreCase != 0 { p.modifiers |= regexp_op_flag::IgnoreCase; }
    if p.flags & regexp_flag::DotAll != 0 { p.modifiers |= regexp_op_flag::DotAll; }
    if p.flags & regexp_flag::Multiline != 0 { p.modifiers |= regexp_op_flag::Multiline; }
}
fn count_groups(p: Parser&) {
    var bracket = false; var i: i64 = 0;
    while i < p.input.len {
        let ch = p.input[i]; i += 1;
        if ch == '\\' { i += 1; continue; }
        if ch == '[' { bracket = true; }
        if ch == ']' { bracket = false; }
        if ch != '(' || bracket { continue; }
        if i < p.input.len && p.input[i] == '?' {
            if i + 2 >= p.input.len || p.input[i + 1] != '<' || p.input[i + 2] == '=' || p.input[i + 2] == '!' { continue; }
            p.named = true;
        }
        p.total_groups += 1;
    }
}
fn number(p: Parser&) -> i64 {
    let start = p.pos; var n: i64 = 0;
    while js::digit(peek(p)) < 10 { n = min(regexp_repeat::Unbounded - 1, n * 10 + take(p) - '0'); }
    return if start == p.pos { -1 } else { n };
}
fn hex(p: Parser&, length: i64) -> i64 {
    let start = p.pos; let brace = length == 4 && p.unicode && eat(p, '{');
    let digits = p.pos; var code: i64 = 0;
    while (brace || p.pos - digits < length) && js::digit(peek(p)) < 16 {
        code = min(0x110000, code * 16 + js::digit(take(p)));
    }
    if (brace && (digits == p.pos || !eat(p, '}'))) || (!brace && p.pos - digits != length) || code > 0x10ffff {
        p.pos = start; if p.unicode { problem(p, "Invalid escape"); } return -1;
    }
    return code;
}
fn unicode_escape(p: Parser&) -> i64 {
    let brace = peek(p) == '{';
    let c = hex(p, 4);
    if c < 0 { return 'u'; }
    if p.unicode && !brace && c >= 0xd800 && c <= 0xdbff && peek(p) == '\\' && peek(p, 1) == 'u' && peek(p, 2) != '{' {
        let saved = p.pos; p.pos += 2; let d = hex(p, 4);
        if d >= 0xdc00 && d <= 0xdfff { return 0x10000 + ((c - 0xd800) << 10) + d - 0xdc00; }
        p.pos = saved;
    }
    return c;
}
fn read_name(p: Parser&) -> Name {
    let start = p.names.len;
    while peek(p) != -1 && peek(p) != '>' {
        var c = point(p);
        if c == '\\' && eat(p, 'u') { c = unicode_escape(p); }
        if !js::identifier_char(c, p.names.len == start) { problem(p, "Invalid capture group name"); return Name {}; }
        js::append_point(p.names, c);
    }
    if !eat(p, '>') || p.names.len == start { problem(p, "Invalid capture group name"); }
    return Name { start: start, count: p.names.len - start };
}
fn alias(list: const u8[:], key: const u8[:]) -> bool {
    var start: i64 = 0;
    for i in (list.len + 1) {
        if i == list.len || list[i] == ',' { if list[start..i] == key { return true; } start = i + 1; }
    }
    return false;
}
fn member(p: Parser&, kind: i64, a: i64, b: i64 = 0) {
    if !spend(p) { return; }
    if p.members.len >= 1048576 { problem(p, "Regular expression member limit exceeded", regexp_failure::Limit); return; }
    p.members.push(Op { kind: kind, a: a, b: b });
}
fn property(p: Parser&, invert: bool) {
    if !eat(p, '{') { problem(p, "Invalid Unicode property escape"); return; }
    var key: u8[>..] = [];
    while peek(p) != '}' && peek(p) >= 0 {
        let c = take(p); if c > 127 { problem(p, "Invalid Unicode property name"); return; }
        key.push(c as u8);
    }
    if !eat(p, '}') { problem(p, "Unterminated Unicode property escape"); return; }
    let sets = p.flags & regexp_flag::UnicodeSets != 0;
    if sets && string_property(p, key, invert) { return; }
    var group = Group.Binary; var start: i64 = 0;
    for c, i in key {
        if c != '=' { continue; }
        let prefix = key[..i]; start = i + 1;
        if prefix == "gc" || prefix == "General_Category" { group = Group.Category; }
        else if prefix == "sc" || prefix == "Script" { group = Group.Script; }
        else if prefix == "scx" || prefix == "Script_Extensions" { group = Group.ScriptExtensions; }
        else { problem(p, "Unknown Unicode property"); return; }
        break;
    }
    for row in PROPERTIES {
        if row.group != group && !(start == 0 && row.group == Group.Category) { continue; }
        if !alias(row.aliases, key[start..]) { continue; }
        if sets {
            if !set_budget(p, row.count) { return; }
            member(p, regexp_op::SetRanges, row.count / 2);
        }
        var next: i64 = 0;
        for i in (row.count / 2) {
            let j = row.start + 2 * i; let a = RANGES[j]; let b = RANGES[j + 1];
            if sets || !invert { member(p, regexp_op::Range, a, b); }
            else if next < a { member(p, regexp_op::Range, next, a - 1); }
            if p.failure != regexp_failure::None { return; }
            next = (b as i64) + 1;
        }
        if sets && invert { member(p, regexp_op::SetComplement, 0); }
        else if invert && next <= 0x10ffff { member(p, regexp_op::Range, next, 0x10ffff); }
        return;
    }
    problem(p, "Unknown Unicode property");
}
// A nonnegative result is one character. A class escape appends its
// member rows and returns -1, so it can never be a range endpoint.
fn escape(p: Parser&, bracket: bool) -> i64 {
    let c = point(p);
    if c < 0 { problem(p, "Trailing backslash"); return -1; }
    let kind: i64 = match c {
        'd' => regexp_escape::Digit, 'D' => regexp_escape::NotDigit, 'w' => regexp_escape::Word,
        'W' => regexp_escape::NotWord, 's' => regexp_escape::Space, 'S' => regexp_escape::NotSpace, _ => -1,
    };
    if kind >= 0 { member(p, regexp_op::Escape, kind); return -1; }
    if (c == 'p' || c == 'P') && p.unicode { property(p, c == 'P'); return -1; }
    if c == 'u' { return unicode_escape(p); }
    if c == 'x' { let n = hex(p, 2); return if n < 0 { 'x' } else { n }; }
    if c == 'n' { return 10; } if c == 'r' { return 13; } if c == 'f' { return 12; }
    if c == 't' { return 9; } if c == 'v' { return 11; } if c == 'b' { return 8; }
    if c == 'c' && ((peek(p) >= 'a' && peek(p) <= 'z') || (peek(p) >= 'A' && peek(p) <= 'Z')) { return take(p) & 31; }
    if c == 'c' && !p.unicode {
        // Annex B permits digits and underscore only in a class. Otherwise
        // the backslash is literal and the c starts the next character.
        if bracket && (js::digit(peek(p)) < 10 || peek(p) == '_') { return take(p) & 31; }
        p.pos -= 1; return '\\';
    }
    if c == '0' && js::digit(peek(p)) >= 10 { return 0; }
    if !p.unicode && js::digit(c) <= 7 {
        var value = js::digit(c); let count: i64 = if value < 4 { 2 } else { 1 };
        for i in count { if js::digit(peek(p)) > 7 { break; } value = 8 * value + js::digit(take(p)); }
        return value;
    }
    if p.unicode {
        for ok in "^$\\.*+?()[]{}|/" { if c == ok { return c; } }
        if bracket && c == '-' { return c; }
        if bracket && p.flags & regexp_flag::UnicodeSets != 0 { for ok in "&-!#%,:;<=>@`~" { if c == ok { return c; } } }
        problem(p, "Invalid escape");
    }
    return c;
}
fn class_character(p: Parser&) -> i64 {
    if eat(p, '\\') { return escape(p, true); }
    return point(p);
}
fn character_class(p: Parser&) -> Term {
    if p.flags & regexp_flag::UnicodeSets != 0 { return unicode_set(p); }
    let first = p.members.len; let inverted = eat(p, '^');
    while peek(p) >= 0 && peek(p) != ']' && p.failure == regexp_failure::None {
        let a = class_character(p);
        if peek(p) == '-' && peek(p, 1) != ']' && peek(p, 1) >= 0 {
            p.pos += 1; let b = class_character(p);
            if a < 0 || b < 0 {
                if p.unicode { problem(p, "Invalid character class range"); break; }
                if a >= 0 { member(p, regexp_op::Range, a, a); } member(p, regexp_op::Range, '-', '-');
                if b >= 0 { member(p, regexp_op::Range, b, b); }
            } else if b < a { problem(p, "Range out of order in character class"); break; }
            else { member(p, regexp_op::Range, a, b); }
        } else if a >= 0 { member(p, regexp_op::Range, a, a); }
    }
    if !eat(p, ']') { problem(p, "Unterminated character class"); }
    let flags = p.modifiers & regexp_op_flag::IgnoreCase;
    return Term { kind: Atom.Class, a: first, b: p.members.len - first, flags: if inverted { flags | regexp_op_flag::Inverted } else { flags } };
}

// Caller consumed '{'. In legacy mode an incomplete quantifier is
// literal text, but a complete one always needs a preceding atom.
fn repeat_bounds(p: Parser&) -> i64, i64 {
    let low = number(p);
    var high = low;
    if eat(p, ',') { high = number(p); if high < 0 { high = regexp_repeat::Unbounded; } }
    if low < 0 || !eat(p, '}') { return -1, -1; }
    return low, high;
}
fn quantifier(p: Parser&, term: Term&) {
    var low: i64 = 0; var high: i64 = regexp_repeat::Unbounded;
    let saved = p.pos;
    if eat(p, '?') { high = 1; }
    else if eat(p, '+') { low = 1; }
    else if eat(p, '*') {}
    else if eat(p, '{') {
        low, high = repeat_bounds(p);
        if low < 0 {
            p.pos = saved; if p.unicode { problem(p, "Incomplete quantifier"); } return;
        }
        if high < low { problem(p, "Numbers out of order in quantifier"); return; }
    } else { return; }
    if term.kind == Atom.Assert || term.kind == Atom.Behind || term.kind == Atom.Look && p.unicode { problem(p, "Invalid quantifier"); return; }
    term.min_count = low; term.max_count = high; term.greedy = !eat(p, '?');
}
fn group_modifiers(p: Parser&) {
    var enable: i64 = 0; var disable: i64 = 0; var removing = false;
    while peek(p) != ':' && peek(p) >= 0 {
        let c = take(p);
        if c == '-' && !removing { removing = true; continue; }
        let bit: i64 = match c { 'i' => regexp_op_flag::IgnoreCase, 'm' => regexp_op_flag::Multiline, 's' => regexp_op_flag::DotAll, _ => 0 };
        if bit == 0 || (enable | disable) & bit != 0 { problem(p, "Invalid group"); return; }
        if removing { disable |= bit; } else { enable |= bit; }
    }
    if !eat(p, ':') || (removing && disable == 0) { problem(p, "Invalid modifier group"); return; }
    p.modifiers = (p.modifiers | enable) & ~disable;
}
// Precharge the source scan, then charge expansion and traversal as
// they happen. Work beyond the allowance signals which limit was hit.
inline fn spend(p: Parser&, n: i64 = 1) -> bool {
    if p.failure != regexp_failure::None { return false; }
    p.work += n;
    if p.work <= p.allowance { return true; }
    problem(p, "regular expression step limit exceeded", regexp_failure::Limit);
    return false;
}
struct ParseFrame {
    first:         i64 = 0, last: i64 = 0, tail: i64 = 0,
    old_modifiers: i64 = 0, before_group: i64 = 0,
    id:            i64 = 0, flags: i64 = 0, kind: Atom = Atom.Alternative,
}
fn put_term(p: Parser&, t: Term) -> i64 {
    if !spend(p, 1) { return 0; }
    let n = p.terms.len;
    if n >= 1048576 { problem(p, "Regular expression size limit exceeded", regexp_failure::Limit); return 0; }
    p.terms.push(t); return n;
}
fn append_term(p: Parser&, frames: ParseFrame[>..<]&, t: Term) {
    let item = put_term(p, t);
    if p.failure != regexp_failure::None { return; }
    let top = frames.len - 1;
    if frames[top].tail == 0 { p.terms[frames[top].last].a = item; }
    else { p.terms[frames[top].tail].next = item; }
    frames[top].tail = item;
}
fn open_group(p: Parser&, frames: ParseFrame[>..<]&) {
    if !spend(p, 1) { return; }
    let before_group = p.groups.len;
    let old = p.modifiers;
    var capture = true; var kind = Atom.Group; var negative = false; var name = Name {};
    if eat(p, '?') {
        capture = false;
        if eat(p, '<') {
            if peek(p) == '=' || peek(p) == '!' { kind = Atom.Behind; negative = take(p) == '!'; }
            else { name = read_name(p); capture = true; }
        } else if peek(p) == '=' || peek(p) == '!' { kind = Atom.Look; negative = take(p) == '!'; }
        else if !eat(p, ':') { group_modifiers(p); }
    }
    if p.failure != regexp_failure::None { return; }
    var id: i64 = 0;
    if capture { id = p.groups.len; p.groups.push(name); }
    let branch = put_term(p, Term { kind: Atom.Alternative });
    if p.failure != regexp_failure::None { return; }
    let flags = if kind != Atom.Group && negative { regexp_op_flag::Negative } else { 0 };
    frames.push(ParseFrame { first: branch, last: branch, old_modifiers: old, before_group: before_group, id: id, flags: flags, kind: kind });
}
fn close_group(p: Parser&, frames: ParseFrame[>..<]&) {
    let f = frames.pop();
    p.modifiers = f.old_modifiers;
    var t = Term { kind: f.kind, a: f.first, b: f.id, flags: f.flags, first_group: f.before_group, last_group: p.groups.len - 1 };
    quantifier(p, t);
    if p.failure != regexp_failure::None { return; }
    append_term(p, frames, t);
}
fn atom(p: Parser&) -> Term {
    let c = point(p); let fold = p.modifiers & regexp_op_flag::IgnoreCase;
    let boundary = fold | (p.modifiers & regexp_op_flag::Multiline);
    if c == '[' { return character_class(p); }
    if c == '.' { return Term { kind: Atom.Dot, flags: p.modifiers & regexp_op_flag::DotAll }; }
    if c == '^' || c == '$' { return Term { kind: Atom.Assert, a: if c == '^' { regexp_assertion::Start } else { regexp_assertion::End }, flags: boundary }; }
    if c == '\\' {
        let after = peek(p);
        if after == 'b' || after == 'B' {
            p.pos += 1; return Term { kind: Atom.Assert, a: if after == 'b' { regexp_assertion::WordBoundary } else { regexp_assertion::NotWordBoundary }, flags: boundary };
        }
        if after >= '1' && after <= '9' {
            let saved = p.pos; let ref = number(p);
            if ref <= p.total_groups { return Term { kind: Atom.Backreference, a: ref, flags: fold }; }
            if p.unicode { problem(p, "Invalid backreference"); }
            p.pos = saved;
        }
        if after == 'k' && (p.unicode || p.named) {
            p.pos += 1; if !eat(p, '<') { problem(p, "Invalid named backreference"); }
            let key = read_name(p); return Term { kind: Atom.Backreference, a: key.start, b: key.count, flags: fold };
        }
        let start = p.members.len; let literal = escape(p, false);
        if literal < 0 {
            let kind = if p.flags & regexp_flag::UnicodeSets != 0 { Atom.Set } else { Atom.Class };
            return Term { kind: kind, a: start, b: p.members.len - start, flags: fold };
        }
        return Term { kind: Atom.Char, a: literal, flags: fold };
    }
    if c == '{' && !p.unicode {
        let saved = p.pos;
        let low, _ = repeat_bounds(p);
        p.pos = saved;
        if low >= 0 { problem(p, "Nothing to repeat"); }
    }
    if c == '*' || c == '+' || c == '?' { problem(p, "Nothing to repeat"); }
    if p.unicode && (c == '{' || c == '}' || c == ']') { problem(p, "Invalid regular expression character"); }
    return Term { kind: Atom.Char, a: c, flags: fold };
}
fn alternatives(p: Parser&) -> i64 {
    let root = put_term(p, Term { kind: Atom.Alternative });
    if p.failure != regexp_failure::None { return 0; }
    var frames: ParseFrame[>..<] = [ParseFrame { first: root, last: root, old_modifiers: p.modifiers }];
    while p.failure == regexp_failure::None {
        let c = peek(p);
        if c < 0 {
            if frames.len > 1 { problem(p, "Unterminated group"); }
            break;
        }
        if c == '|' {
            p.pos += 1;
            let branch = put_term(p, Term { kind: Atom.Alternative });
            if p.failure != regexp_failure::None { break; }
            let top = frames.len - 1;
            p.terms[frames[top].last].next = branch;
            frames[top].last = branch;
            frames[top].tail = 0;
            continue;
        }
        if c == ')' {
            if frames.len == 1 { break; }
            p.pos += 1;
            close_group(p, frames);
            continue;
        }
        if c == '(' {
            p.pos += 1;
            open_group(p, frames);
            continue;
        }
        let before = p.groups.len; var t = atom(p);
        if p.failure != regexp_failure::None { break; }
        t.first_group = before; t.last_group = p.groups.len - 1;
        quantifier(p, t);
        if p.failure != regexp_failure::None { break; }
        append_term(p, frames, t);
    }
    return root;
}
fn parse(p: Parser&, pattern: const u16[:], flags: const u16[:]) -> i64 {
    parse_flags(p, flags); if p.failure != regexp_failure::None { return 0; }
    if pattern.len > 1048576 { problem(p, "Regular expression size limit exceeded", regexp_failure::Limit); return 0; }
    if !spend(p, pattern.len + 1) { return 0; }
    p.input.append(pattern); p.groups.push(Name {}); p.terms.push(Term { kind: Atom.Alternative });
    count_groups(p); let root = alternatives(p);
    if p.failure == regexp_failure::None && p.pos < p.input.len { problem(p, "Unmatched ')'"); }
    return root;
}
