import std;
import .source_vm;
import .realm;
import .date;

namespace source;

// The compiler realm uses UTC for both local and UTC dates. Keep the
// calendar calculation shared with the numeric constructor and setters.
fn date_text(job: Job&, b: Builtin, time: f64) -> Value {
    let valid, f = date_fields(time);
    if !valid { return text(job.heap, "Invalid Date"); }
    let utc = b == Builtin.DatePrototypeToUTCString;
    let days = "SunMonTueWedThuFriSat";
    let months = "JanFebMarAprMayJunJulAugSepOctNovDec";
    var out: u8[>..] = [];
    if b != Builtin.DatePrototypeToTimeString {
        out.append(days[(3 * f.weekday)..(3 * f.weekday + 3)]);
        if utc { out.push(','); }
        out.push(' ');
        if utc { append_padded(out, f.date, 2); out.push(' '); }
        out.append(months[(3 * f.month)..(3 * f.month + 3)]);
        out.push(' ');
        if !utc { append_padded(out, f.date, 2); out.push(' '); }
        if f.year < 0 { out.push('-'); }
        append_padded(out, abs(f.year), 4);
    }
    if b != Builtin.DatePrototypeToDateString {
        if out.len > 0 { out.push(' '); }
        append_padded(out, f.hours, 2); out.push(':');
        append_padded(out, f.minutes, 2); out.push(':');
        append_padded(out, f.seconds, 2);
        out.append(" GMT");
        if !utc { out.append("+0000 (Coordinated Universal Time)"); }
    }
    if !charge(job.heap, out.len) { return Value.Undefined; }
    return text(job.heap, out);
}

// Read the original code units, including arbitrarily long fractions,
// without copying them into an auxiliary string or involving a locale.
struct DateInput { value: Value, i: i64, end: i64 }
inline fn date_peek(h: const Heap&, s: const DateInput&) -> i64 {
    return if s.i < s.end { unit(h, s.value, s.i) } else { -1 };
}
fn date_take(h: const Heap&, s: DateInput&, c: i64) -> bool {
    if date_peek(h, s) != c { return false; }
    s.i += 1; return true;
}
fn date_word(h: const Heap&, s: DateInput&, word: const u8[:]) -> bool {
    if s.end - s.i < word.len { return false; }
    for c, j in word {
        let code = unit(h, s.value, s.i + j);
        if code != c && !(c >= 'A' && c <= 'Z' && code == c + 32 || c >= 'a' && c <= 'z' && code == c - 32) { return false; }
    }
    s.i += word.len; return true;
}
inline fn date_digit(c: i64) -> bool { return c >= '0' && c <= '9'; }
fn date_number(h: const Heap&, s: DateInput&, min_digits: i64, max_digits: i64) -> i64 {
    var result: i64 = 0;
    for i in max_digits {
        let c = date_peek(h, s);
        if !date_digit(c) { return if i >= min_digits { result } else { -1 }; }
        result = result * 10 + c - '0'; s.i += 1;
    }
    return result;
}
fn date_month(h: const Heap&, s: DateInput&) -> i64 {
    let months = "JanFebMarAprMayJunJulAugSepOctNovDec";
    for i in 12 { if date_word(h, s, months[(3 * i)..(3 * i + 3)]) { return i + 1; } }
    return -1;
}
fn date_weekday(h: const Heap&, s: DateInput&) -> bool {
    let names = "SunMonTueWedThuFriSat";
    for i in 7 { if date_word(h, s, names[(3 * i)..(3 * i + 3)]) { return true; } }
    return false;
}
// The Date Time String Format, plus the UTC and local formats emitted
// above. Calendar day 1..31 follows MakeDay, including month rollover.
fn parse_date(h: Heap&, v: Value) -> f64 {
    let nan = date_nan();
    let n = str_len(h, v);
    if !charge(h, n) { return nan; }
    var s = DateInput { value: v, i: 0, end: n };
    while s.i < s.end && str_white_space(unit(h, v, s.i)) { s.i += 1; }
    while s.i < s.end && str_white_space(unit(h, v, s.end - 1)) { s.end -= 1; }
    var year: i64 = 0; var month: i64 = 1; var day: i64 = 1;
    let spelled = date_weekday(h, s);
    if spelled {
        let utc = date_take(h, s, ',');
        if !date_take(h, s, ' ') { return nan; }
        if utc {
            day = date_number(h, s, 1, 2);
            if !date_take(h, s, ' ') { return nan; }
            month = date_month(h, s);
        } else {
            month = date_month(h, s);
            if !date_take(h, s, ' ') { return nan; }
            day = date_number(h, s, 1, 2);
        }
        if !date_take(h, s, ' ') { return nan; }
        let negative = date_take(h, s, '-');
        year = date_number(h, s, 4, 6);
        if year < 0 { return nan; }
        if negative { year = -year; }
    } else {
        let negative = date_take(h, s, '-');
        let width: i64 = if negative || date_take(h, s, '+') { 6 } else { 4 };
        year = date_number(h, s, width, width);
        if year < 0 || negative && year == 0 { return nan; }
        if negative { year = -year; }
        if date_take(h, s, '-') {
            month = date_number(h, s, 2, 2);
            if date_take(h, s, '-') { day = date_number(h, s, 2, 2); }
        }
    }
    if month < 1 || month > 12 || day < 1 || day > 31 { return nan; }
    var hour: i64 = 0; var minute: i64 = 0; var second: i64 = 0; var ms: i64 = 0;
    var zone: i64 = 0;
    if date_take(h, s, ' ') || !spelled && date_word(h, s, "T") {
        hour = date_number(h, s, 2, 2);
        if hour < 0 || hour > 24 || !date_take(h, s, ':') { return nan; }
        minute = date_number(h, s, 2, 2);
        if minute < 0 || minute > 59 { return nan; }
        if date_take(h, s, ':') {
            second = date_number(h, s, 2, 2);
            if second < 0 || second > 59 { return nan; }
            if date_take(h, s, '.') {
                if !date_digit(date_peek(h, s)) { return nan; }
                var scale: i64 = 100;
                while date_digit(date_peek(h, s)) {
                    let digit = date_peek(h, s) - '0';
                    if hour == 24 && digit != 0 { return nan; }
                    ms += digit * scale; scale /= 10; s.i += 1;
                }
            }
        }
        if hour == 24 && (minute != 0 || second != 0) { return nan; }
        if spelled && !date_word(h, s, " GMT") { return nan; }
        let west = date_take(h, s, '-');
        if west || date_take(h, s, '+') {
            let zh = date_number(h, s, 2, 2);
            date_take(h, s, ':');
            let zm = date_number(h, s, 2, 2);
            if zh < 0 || zh > 23 || zm < 0 || zm > 59 { return nan; }
            zone = (zh * 60 + zm) * (if west { -1 } else { 1 });
        } else if !spelled { date_word(h, s, "Z"); }
        if spelled { date_word(h, s, " (Coordinated Universal Time)"); }
    } else if !spelled { date_word(h, s, "Z"); }
    if s.i != s.end { return nan; }
    let days, exact = make_day(year, month - 1, day);
    if !exact { return nan; }
    return time_clip(make_date(days, make_time(hour, minute - zone, second, ms)));
}
