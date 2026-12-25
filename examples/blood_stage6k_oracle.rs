// Differential oracle for Stage 6K: dev_nrepl::Bencode and dev_server::Json codecs.
// Zero edits to Rust src/ or crates/.
use light_cljs::dev_nrepl::{Bencode, OPS};
use light_cljs::dev_server::Json;
use std::io::Cursor;
use std::time::Instant;

fn cmd_bencode() {
    let deep = format!("{}{}", "l".repeat(70), "e".repeat(70));
    let cases = [
        "",
        "i0e",
        "i-42e",
        "i9223372036854775807e",
        "i-9223372036854775808e",
        "0:",
        "5:hello",
        "li1e3:twoledee",
        "d2:op8:describe2:id1:73:opsli1e2:hiee",
        "i-0e",
        "i01e",
        "i99999999999999999999999e",
        "i",
        "10:short",
        "di1e1:ae",
        "d3:keye",
        "xyz",
        &deep,
    ];
    for c in cases {
        let mut cur = Cursor::new(c.as_bytes());
        match Bencode::read(&mut cur) {
            Ok(None) => println!("none"),
            Ok(Some(v)) => {
                let mut w = Vec::new();
                v.write(&mut w);
                println!("ok {}", String::from_utf8_lossy(&w));
            }
            Err(e) => println!("err {e}"),
        }
    }
    println!("ops={}", OPS.join(","));
    let r1 = Bencode::dict([("ops", Bencode::texts(OPS))]);
    let mut w1 = Vec::new();
    r1.write(&mut w1);
    let r2 = Bencode::read(&mut Cursor::new(&w1[..])).ok().flatten();
    let eq_ok = r2.as_ref() == Some(&r1);
    let has_ops = r2.as_ref().and_then(|v| v.get("ops")).is_some();
    let first_op = r2
        .as_ref()
        .and_then(|v| v.get("ops"))
        .and_then(|v| match v {
            Bencode::List(xs) => xs.first().and_then(Bencode::as_str),
            _ => None,
        })
        .unwrap_or("");
    println!("api eq={eq_ok} has={has_ops} first={first_op}");
}

fn cmd_json() {
    let deep = format!("{}{}", "[".repeat(520), "]".repeat(520));
    let cases = [
        "null",
        "true",
        "false",
        "0",
        "-42",
        "-1.5e3",
        "3.141592653589793",
        " \"hi \\\"there\\\" \\\\ \\/ \\b\\f\\n\\r\\t\" ",
        "\"\\u00e9\\ud83d\\ude00\\ud800x\\u2028\\u2029\"",
        "{\"op\":\"reply\",\"id\":\"7\",\"list\":[true,false,null,[],{}]}",
        "",
        "{",
        "[1,]",
        "{\"a\" 1}",
        "01",
        "1.",
        "1e+",
        "\"\u{0001}\"",
        "nul",
        "1 2",
        "\"\\x\"",
        "\"\\u123g\"",
        &deep,
    ];
    for c in cases {
        match Json::parse(c) {
            Ok(v) => {
                let mut w = String::new();
                v.write(&mut w);
                println!("ok {w}");
            }
            Err(e) => println!("err {e}"),
        }
    }
    let sample = "{\"id\":\"7\"}";
    let r1 = Json::parse(sample).ok();
    let r2 = Json::parse(sample).ok();
    let jeq = r1.is_some() && r1 == r2;
    let jid = r2
        .as_ref()
        .and_then(|v| v.get("id"))
        .and_then(Json::as_str)
        .unwrap_or("");
    println!("api eq={jeq} id={jid}");
}

fn cmd_bench() {
    let bmsg = b"d2:op4:eval2:id2:427:session5:s-1004:code24:(+ 1 2 3 4 5 6 7 8 9 10)3:opsli1ei2ei3ei4ei5eee";
    let mut wb = Vec::new();
    if let Ok(Some(v)) = Bencode::read(&mut Cursor::new(&bmsg[..])) {
        v.write(&mut wb);
    }
    let mut best_b = u128::MAX;
    let mut chk_b = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for _ in 0..2000u64 {
            if let Ok(Some(v)) = Bencode::read(&mut Cursor::new(&bmsg[..])) {
                let mut w = Vec::new();
                v.write(&mut w);
                acc = acc.wrapping_add(w.len() as u64);
            }
        }
        let dt = t0.elapsed().as_nanos();
        chk_b = acc;
        best_b = best_b.min(dt);
    }

    let jmsg = "{\"op\":\"reply\",\"id\":\"42\",\"session\":\"s-100\",\"value\":\"[1 \\\"two\\\" \\\\ \\/]\",\"n\":-1500,\"list\":[true,false,null,[],{}]}";
    let mut wj = String::new();
    if let Ok(v) = Json::parse(jmsg) {
        v.write(&mut wj);
    }
    let mut best_j = u128::MAX;
    let mut chk_j = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for _ in 0..2000u64 {
            if let Ok(v) = Json::parse(jmsg) {
                let mut w = String::new();
                v.write(&mut w);
                acc = acc.wrapping_add(w.len() as u64);
            }
        }
        let dt = t0.elapsed().as_nanos();
        chk_j = acc;
        best_j = best_j.min(dt);
    }

    println!("bench bencode-roundtrip ms={:.3} checksum={chk_b}", best_b as f64 / 1_000_000.0);
    println!("bench json-roundtrip ms={:.3} checksum={chk_j}", best_j as f64 / 1_000_000.0);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("bencode") => cmd_bencode(),
        Some("json") => cmd_json(),
        Some("bench") => cmd_bench(),
        _ => {
            eprintln!("usage: blood_stage6k_oracle <bencode|json|bench>");
            std::process::exit(2);
        }
    }
}
