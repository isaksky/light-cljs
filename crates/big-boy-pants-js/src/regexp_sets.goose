import .regexp_parse;
import .regexp_emoji;

namespace regexp;

// Bound the logical expansion even for shared tables. Count the points of
// each string property and the two endpoints of each character range.
fn set_budget(p: Parser&, points: i64) -> bool {
    p.set_size += points;
    if p.set_size <= 1048576 { return true; }
    problem(p, "Regular expression set limit exceeded", regexp_failure::Limit);
    return false;
}
fn string_property(p: Parser&, key: const u8[:], invert: bool) -> bool {
    for name, i in EMOJI_NAMES {
        if name != key { continue; }
        if invert { problem(p, "Cannot complement a string property"); }
        else if set_budget(p, EMOJI_POINTS[i]) { member(p, regexp_op::SetEmoji, i); }
        return true;
    }
    return false;
}

// ClassSetCharacter, shared with ClassStringDisjunction. A class escape
// writes its own operand and returns -1. It cannot appear in a string or
// at either end of a range.
fn set_character(p: Parser&) -> i64 {
    if eat(p, '\\') { return escape(p, true); }
    let c = peek(p);
    for syntax in "()[]{}/-|" {
        if c == syntax { problem(p, "Invalid set character"); return -1; }
    }
    if c == peek(p, 1) {
        for reserved in "!#$%&*+,.:;<=>?@^`~" {
            if c == reserved { problem(p, "Reserved double punctuator"); return -1; }
        }
    }
    return point(p);
}
fn set_strings(p: Parser&) -> bool {
    p.pos += 2;
    if !eat(p, '{') { problem(p, "Invalid class string"); return false; }
    var strings = false; var first = true;
    while p.failure == regexp_failure::None {
        let header = p.members.len;
        member(p, regexp_op::SetString, 0);
        while p.failure == regexp_failure::None && peek(p) != '}' && peek(p) != '|' {
            let c = set_character(p);
            if c < 0 { problem(p, "Invalid class string character"); return false; }
            member(p, regexp_op::SetPoint, c);
        }
        if p.failure != regexp_failure::None { return false; }
        let count = p.members.len - header - 1;
        p.members[header].a = count;
        if count != 1 { strings = true; }
        if !first { member(p, regexp_op::SetUnion, 0); }
        first = false;
        if eat(p, '}') { break; }
        p.pos += 1;
    }
    return strings;
}

// Each bracket pair permits one operation. A range forces union. Keep
// MayContainStrings syntactic, even for a subtraction that happens to
// remove every string. Parentheses are not part of the set grammar.
struct SetFrame { inverted: bool, first: bool = true, operation: i64 = -1, strings: bool = false }
fn set_operand(p: Parser&, frame: SetFrame&, strings: bool) {
    if frame.first { frame.first = false; frame.strings = strings; return; }
    member(p, frame.operation, 0);
    if frame.operation == regexp_op::SetUnion { frame.strings = frame.strings || strings; }
    if frame.operation == regexp_op::SetIntersect { frame.strings = frame.strings && strings; }
}
fn set_operator(p: Parser&, frame: SetFrame&) {
    var op: i64 = regexp_op::SetUnion;
    if peek(p) == '&' && peek(p, 1) == '&' {
        if peek(p, 2) == '&' { problem(p, "Invalid intersection"); return; }
        op = regexp_op::SetIntersect;
    } else if peek(p) == '-' && peek(p, 1) == '-' { op = regexp_op::SetSubtract; }
    if frame.operation >= 0 && frame.operation != op { problem(p, "Mixed class set operations"); return; }
    frame.operation = op;
    if op != regexp_op::SetUnion { p.pos += 2; }
}
fn set_leaf(p: Parser&, frame: SetFrame&) -> bool {
    if peek(p) == '\\' && peek(p, 1) == 'q' { return set_strings(p); }
    let start = p.members.len;
    let a = set_character(p);
    if a < 0 {
        if p.members.len == start { problem(p, "Expected a class set operand"); return false; }
        return p.members[start].kind == regexp_op::SetEmoji;
    }
    var b = a;
    if peek(p) == '-' && peek(p, 1) != '-' {
        if frame.operation >= 0 && frame.operation != regexp_op::SetUnion { problem(p, "Range in set operation"); return false; }
        frame.operation = regexp_op::SetUnion; p.pos += 1;
        b = set_character(p);
        if b < a { problem(p, "Invalid character class range"); return false; }
    }
    member(p, regexp_op::Range, a, b);
    return false;
}
fn unicode_set(p: Parser&) -> Term {
    let first = p.members.len;
    var frames: SetFrame[>..<] = [];
    var frame = SetFrame { inverted: eat(p, '^') };
    while p.failure == regexp_failure::None {
        if peek(p) < 0 { problem(p, "Unterminated character class"); break; }
        if eat(p, ']') {
            if frame.first { member(p, regexp_op::SetRanges, 0); }
            if frame.inverted {
                if frame.strings { problem(p, "Cannot complement a string set"); break; }
                member(p, regexp_op::SetComplement, 0);
            }
            if frames.len == 0 { break; }
            let strings = frame.strings;
            frame = frames.pop();
            set_operand(p, frame, strings);
            continue;
        }
        if !frame.first { set_operator(p, frame); }
        if p.failure != regexp_failure::None { break; }
        if eat(p, '[') {
            frames.push(frame);
            frame = SetFrame { inverted: eat(p, '^') };
        } else {
            let strings = set_leaf(p, frame);
            if p.failure == regexp_failure::None { set_operand(p, frame, strings); }
        }
    }
    return Term { kind: Atom.Set, a: first, b: p.members.len - first, flags: p.modifiers & regexp_op_flag::IgnoreCase };
}
