import .regexp_folds;

namespace regexp;

// ECMAScript Canonicalize. Legacy mode uppercases one UTF-16 code unit
// without a non-ASCII to ASCII mapping. Unicode mode uses simple folding.
// Range tests also search the inverse map. Folding the two endpoints is
// insufficient, since the images of ranges need not be contiguous.
fn lower_bound(table: const u32[:], key: i64) -> i64 {
    var lo: i64 = 0; var hi = table.len / 2;
    while lo < hi { let mid = (lo + hi) / 2; if table[mid * 2] < key { lo = mid + 1; } else { hi = mid; } }
    return lo * 2;
}
fn canonical(c: i64, unicode: bool) -> i64 {
    if c < 128 {
        if unicode && c >= 'A' && c <= 'Z' { return c + 32; }
        if !unicode && c >= 'a' && c <= 'z' { return c - 32; }
        return c;
    }
    let mapping = if unicode { SIMPLE_FOLD[..] } else { LEGACY_UPPER[..] };
    let i = lower_bound(mapping, c);
    if i < mapping.len && mapping[i] == c { return mapping[i + 1]; }
    return c;
}
fn in_range(c: i64, lo: i64, hi: i64, unicode: bool) -> bool {
    if c >= lo && c <= hi { return true; }
    let folded = canonical(c, unicode);
    if folded >= lo && folded <= hi { return true; }
    if hi < 128 {
        return unicode && folded >= 'a' && folded <= 'z' && folded - 32 >= lo && folded - 32 <= hi ||
            !unicode && folded >= 'A' && folded <= 'Z' && folded + 32 >= lo && folded + 32 <= hi;
    }
    let inverse = if unicode { SIMPLE_FOLD_INVERSE[..] } else { LEGACY_UPPER_INVERSE[..] };
    var i = lower_bound(inverse, folded);
    while i < inverse.len && inverse[i] == folded {
        let target = inverse[i + 1]; if target >= lo && target <= hi { return true; } i += 2;
    }
    return false;
}
