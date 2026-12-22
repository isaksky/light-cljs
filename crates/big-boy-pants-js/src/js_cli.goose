import std;
import os;
import .program;
import .js_lower;

namespace js_cli;

// A non-executing frontend for the corpus and standalone VM tools. Success
// writes a validated GSP image. Syntax errors, unsupported language features
// and I/O or image failures have distinct exit codes.
extern fn process_exit(status: i32) = "exit";
fn fail(status: i32, msg: const u8[:]) {
    var line: u8[>..] = [];
    for c in msg { line.push(if c < 32 { 32 } else { c }); }
    print(line); flush_stdout(); process_exit(status);
}
fn export_image(input: const u8[:], output: const u8[:], sloppy: bool = false) {
    var source: u8[>..] = []; var data: u8[>..] = [];
    if !read_file(input, source) { fail(1, str("error:cannot read ", input)); return; }
    var tree = js::Tree { inherited_strict: !sloppy };
    if !js::compile(tree, source, data) {
        var line: i64 = 1; var column: i64 = 1;
        for c, i in source[..min(source.len, tree.error_at)] {
            if c == 13 || (c == 10 && (i == 0 || source[i - 1] != 13)) { line += 1; column = 1; }
            else if c != 10 && c & 192 != 128 { column += 1; }
        }
        let status: i32 = if tree.refused { 3 } else { 2 };
        fail(status, str(if tree.refused { "unsupported:" } else { "syntax:" }, line, ":", column, ": ", tree.message)); return;
    }
    let status = program::validate(data);
    if status != program::Error.None { fail(1, str("error:invalid image ", status)); return; }
    if !write_file(output, data) { fail(1, str("error:cannot write ", output)); return; }
    print("exported:", tree.functions.len, ":", program::word(data, 24));
}
