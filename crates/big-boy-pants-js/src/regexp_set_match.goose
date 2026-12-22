import .regexp_match;
import .regexp_emoji;

namespace source;

// At a fixed input position and direction, each possible matching string
// has a unique UTF-16 width. Thus set algebra on sorted, distinct widths
// is exact, including the empty string and strings of one code point.
fn combine_widths(m: Matcher&, widths: i64[>..<]&, left: i64, right: i64, kind: i64) -> bool {
    var a = left; var b = right;
    var result: i64[>..] = [];
    while a < right || b < widths.len {
        if !spend(m, 1) { return false; }
        if b == widths.len || a < right && widths[a] < widths[b] {
            if kind != regexp_op::SetIntersect { result.push(widths[a]); }
            a += 1;
        } else if a == right || widths[b] < widths[a] {
            if kind == regexp_op::SetUnion { result.push(widths[b]); }
            b += 1;
        } else {
            if kind != regexp_op::SetSubtract { result.push(widths[a]); }
            a += 1; b += 1;
        }
    }
    widths.resize(left); widths.append(result);
    return true;
}
fn range_contains(m: Matcher&, rows: const program::PatternOp[:], c: i64) -> bool {
    var lo: i64 = 0; var hi = rows.len;
    while lo < hi {
        if !spend(m, 1) { return false; }
        let mid = (lo + hi) / 2; let row = rows[mid];
        if c < row.a { hi = mid; } else if c > row.b { lo = mid + 1; } else { return true; }
    }
    return false;
}
// For /iv, fold the positive property before taking a complement. Probe
// each equivalent code point against the sorted positive ranges.
fn property_contains(m: Matcher&, rows: const program::PatternOp[:], c: i64, fold: bool) -> bool {
    if !fold { return range_contains(m, rows, c); }
    let key = regexp::canonical(c, true);
    if range_contains(m, rows, key) { return true; }
    let inverse = regexp::SIMPLE_FOLD_INVERSE[..];
    var i = regexp::lower_bound(inverse, key);
    while i < inverse.len && inverse[i] == key && m.used <= m.allowance {
        if range_contains(m, rows, inverse[i + 1]) { return true; }
        i += 2;
    }
    return false;
}
fn set_read<T>(input: const T[:], at: i64, reverse: bool) -> i64, i64 {
    if reverse {
        if at > 0 { return previous_character(input, at, true); }
    } else if at < input.len { return character(input, at, true); }
    return -1, 0;
}
fn string_width<T>(m: Matcher&, rows: const program::PatternOp[:], input: const T[:], pos: i64, reverse: bool, fold: bool) -> i64 {
    var width: i64 = 0;
    for i in rows.len {
        if !spend(m, 1) { return -1; }
        let c, w = set_read(input, if reverse { pos - width } else { pos + width }, reverse);
        let expected = rows[if reverse { rows.len - i - 1 } else { i }].a;
        if c < 0 || c != expected && (!fold || regexp::canonical(c, true) != regexp::canonical(expected, true)) { return -1; }
        width += w;
    }
    return width;
}
// The sparse alias table maps equivalent spellings to the unique label
// used by the emoji data. Each trie row stores its incoming
// code point, accepted property mask, first child row and child count.
// The final property (RGI_Emoji) accepts every nonzero mask.
fn emoji_widths<T>(m: Matcher&, widths: i64[>..<]&, id: i64, input: const T[:], pos: i64, reverse: bool, fold: bool) {
    let trie = if reverse { regexp::EMOJI_REVERSE[..] } else { regexp::EMOJI_FORWARD[..] };
    var row: i64 = 0; var width: i64 = 0;
    while trie[row + 3] != 0 {
        if !spend(m, 1) { return; }
        let point, w = set_read(input, if reverse { pos - width } else { pos + width }, reverse);
        if point < 0 { return; }
        var c = point;
        if fold {
            let aliases = regexp::EMOJI_FOLD[..];
            let i = regexp::lower_bound(aliases, c);
            if i < aliases.len && aliases[i] == c { c = aliases[i + 1]; }
        }
        width += w;
        var lo: i64 = trie[row + 2]; var hi = lo + trie[row + 3];
        let end = hi;
        while lo < hi {
            if !spend(m, 1) { return; }
            let mid = (lo + hi) / 2;
            if trie[4 * mid] < c { lo = mid + 1; } else { hi = mid; }
        }
        if lo == end || trie[4 * lo] != c { return; }
        row = 4 * lo;
        let mask: i64 = trie[row + 1];
        if mask != 0 && (id == regexp::EMOJI_NAMES.len - 1 || mask & (1 << id) != 0) { widths.push(width); }
    }
}
fn set_match<T>(m: Matcher&, ops: const program::PatternOp[:], op: program::PatternOp, input: const T[:], pos: i64, pc: i64) -> i64, i64 {
    let reverse = op.kind == regexp_op::ReverseSet;
    let fold = op.flags & regexp_op_flag::IgnoreCase != 0;
    let c, w = set_read(input, pos, reverse);
    var starts: i64[>..<] = []; var widths: i64[>..<] = [];
    var i:      i64       = op.a; let end = i + op.b;
    while i < end {
        if !spend(m, 1) { return match_status::Limit, pos; }
        let x = ops[i]; i += 1;
        let kind: i64 = x.kind; let a: i64 = x.a;
        if kind == regexp_op::SetComplement {
            let start = starts[starts.len - 1];
            if widths.len > start { widths.resize(start); } else if c >= 0 { widths.push(w); }
            continue;
        }
        if kind == regexp_op::SetUnion || kind == regexp_op::SetIntersect || kind == regexp_op::SetSubtract {
            let right = starts.pop();
            if !combine_widths(m, widths, starts[starts.len - 1], right, kind) { return match_status::Limit, pos; }
            continue;
        }
        starts.push(widths.len);
        match kind {
            regexp_op::SetEmoji => { emoji_widths(m, widths, a, input, pos, reverse, fold); },
            regexp_op::SetString => {
                let width = string_width(m, ops[i..(i + a)], input, pos, reverse, fold);
                if width >= 0 { widths.push(width); }
                i += a;
            },
            regexp_op::SetRanges => {
                if c >= 0 && property_contains(m, ops[i..(i + a)], c, fold) { widths.push(w); }
                i += a;
            },
            regexp_op::Range => {
                if c >= 0 && (if fold { regexp::in_range(c, a, x.b, true) } else { c >= a && c <= x.b }) { widths.push(w); }
            },
            _ => { if c >= 0 && class_escape(a, c, fold) { widths.push(w); } },
        }
        if m.used > m.allowance { return match_status::Limit, pos; }
    }
    if widths.len == 0 { return match_status::None, pos; }
    // Push shortest first. The next failure resumes with the second
    // longest match and exactly the same capture and repeat state.
    let longest = widths.pop();
    for width in widths {
        if !save(m, pc, if reverse { pos - width } else { pos + width }, choice_kind::Choice) { return match_status::Limit, pos; }
    }
    return match_status::Matched, if reverse { pos - longest } else { pos + longest };
}
