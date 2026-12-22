use std::io::Write;
use std::rc::Rc;

use crate::builtins;
use crate::interp::{eval_node, exec_node, ES, Vm};
use crate::parser::{parse_program, NodeKind};
use crate::value::{env_find, map_find, value_repr, Value};

const REPL_KEYWORDS: &[&str] = &[
    "let", "fn", "if", "else", "for", "while", "return", "break", "continue", "in", "not", "and",
    "or", "true", "false", "nil", "import",
];

const REPL_CORE: &[&str] = &[
    "print", "eprint", "write", "assert", "input", "len", "str", "int", "float", "type", "range",
    "push", "pop", "repr", "bool", "chr", "ord", "globals", "apply", "env", "run", "exec",
];

fn repl_in_words(w: &str, words: &[&str]) -> bool {
    words.contains(&w)
}

/// First word of a command line: [A-Za-z_./] then [A-Za-z0-9_/%~-]*.
/// Returns the word, or None when the line cannot start a command.
fn repl_first_word(s: &str) -> Option<String> {
    let b = s.as_bytes();
    if b.is_empty() {
        return None;
    }
    let c0 = b[0];
    if !(c0.is_ascii_alphabetic() || c0 == b'_' || c0 == b'.' || c0 == b'/') {
        return None;
    }
    let mut n = 0usize;
    while n < b.len() {
        let c = b[n];
        if c.is_ascii_alphanumeric()
            || b"_/%~-".contains(&c)
            || (c == b'/' && n > 0)
        {
            n += 1;
        } else {
            break;
        }
    }
    Some(s[..n].to_string())
}

fn repl_unquote(s: &str) -> String {
    let mut s = s.trim_end_matches([' ', '\t']).to_string();
    let b = s.as_bytes();
    if b.len() >= 2 {
        let first = b[0];
        let last = b[b.len() - 1];
        if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
            s = s[1..s.len() - 1].to_string();
        }
    }
    s
}

fn repl_env_name(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || !(b[0].is_ascii_alphabetic() || b[0] == b'_') {
        return false;
    }
    b[1..]
        .iter()
        .all(|&c| c.is_ascii_alphanumeric() || c == b'_')
}

fn repl_shell_run(vm: &mut Vm, cmd: &str, word: &str) {
    let cv = Value::str(cmd.as_bytes());
    let r = builtins::b_run(vm, &[cv]);
    if let Value::Map(m) = &r {
        if let Some(out) = map_find(m, &Value::str(b"out"), 0) {
            if let Value::Str(s) = &out {
                if !s.is_empty() {
                    crate::value::out_str(&String::from_utf8_lossy(s));
                }
            }
        }
        let mut eb = String::new();
        if let Some(err) = map_find(m, &Value::str(b"err"), 0) {
            if let Value::Str(s) = &err {
                if !s.is_empty() {
                    eb = String::from_utf8_lossy(s).into_owned();
                    crate::value::err_str(&eb);
                }
            }
        }
        let c = match map_find(m, &Value::str(b"code"), 0) {
            Some(Value::Int(i)) => i,
            _ => 0,
        };
        if c != 0 {
            if c == 127 && eb.contains("not found") {
                crate::value::err_str(&format!(
                    "~^._.^~  the fox sniffed every hole — '{}' is not in $PATH\n",
                    word
                ));
            } else {
                crate::value::err_str(&format!("[exit {}]\n", c));
            }
        }
    }
}

fn repl_help() {
    print!(
        "vixen shell — every line is Vixen; anything that isn't runs as a command.\n\
         \n\
         \x20 1 + 2                  Vixen: prints  = 3\n\
         \x20 let r = run(\"ls\")      capture a command as {{code, out, err, ok}}\n\
         \x20 ls -la /tmp            a command: runs it, streams its output\n\
         \x20 cd /tmp                changes this shell's folder\n\
         \x20 export NAME=value      sets it for this shell and its children\n\
         \x20 NAME=value             the same, bash style\n\
         \x20 exit [code]            leave the shell\n\
         \n\
         Vixen keeps the line when the first word is code: a keyword, a variable,\n\
         or a call with parentheses. Ctrl-C cancels the line, Ctrl-D leaves.\n"
    );
}

/// Decide what a line wants to be. Returns 0 = hand to Vixen, 1 = handled, 2 = leave shell.
fn repl_shell_line(vm: &mut Vm, cmd: &str) -> i32 {
    let word = match repl_first_word(cmd) {
        Some(w) => w,
        None => return 0,
    };
    let wl = word.len();
    let rest = cmd[wl..].trim_start_matches([' ', '\t']);

    if word == "exit" || word == "quit" {
        if rest.is_empty() {
            return 2;
        }
        if !rest
            .chars()
            .all(|c| c.is_ascii_digit() || c == ' ' || c == '\t')
        {
            return 0;
        }
        let code: i64 = rest.trim().parse().unwrap_or(0);
        builtins::b_exit(vm, &[Value::int(code)]);
        return 1;
    }
    if word == "help" && rest.is_empty() {
        repl_help();
        return 1;
    }
    if word == "cd" {
        if rest.is_empty() {
            match std::env::var("HOME") {
                Ok(home) if !home.is_empty() => {
                    builtins::b_cd(vm, &[Value::str_from_string(home)]);
                }
                _ => vm.err(vm.line, "cd: no argument and $HOME is not set".to_string()),
            }
        } else {
            let mut path = rest.to_string();
            path = repl_unquote(&path);
            if path == "~" {
                match std::env::var("HOME") {
                    Ok(home) if !home.is_empty() => path = home,
                    _ => vm.err(vm.line, "cd: $HOME is not set".to_string()),
                }
            } else if let Some(stripped) = path.strip_prefix("~/") {
                if let Ok(home) = std::env::var("HOME") {
                    if !home.is_empty() {
                        path = format!("{}/{}", home, stripped);
                    }
                }
            }
            builtins::b_cd(vm, &[Value::str_from_string(path)]);
        }
        return 1;
    }
    if word == "export" && !rest.is_empty() {
        let eq = match rest.find('=') {
            Some(e) => e,
            None => vm.err(vm.line, "export wants NAME=value".to_string()),
        };
        if eq == 0 || !repl_env_name(&rest[..eq]) {
            vm.err(vm.line, "export wants NAME=value".to_string());
        }
        let name = &rest[..eq];
        let val = repl_unquote(&rest[eq + 1..]);
        builtins::b_setenv(
            vm,
            &[Value::str(name.as_bytes()), Value::str_from_string(val)],
        );
        return 1;
    }
    // NAME=value bash style
    let cb = cmd.as_bytes();
    if repl_env_name(&word) && cb.len() > wl && cb[wl] == b'=' && cb.get(wl + 1) != Some(&b'=') {
        let val = repl_unquote(&cmd[wl + 1..]);
        builtins::b_setenv(vm, &[Value::str(word.as_bytes()), Value::str_from_string(val)]);
        return 1;
    }
    if repl_in_words(&word, REPL_KEYWORDS) {
        return 0;
    }
    let gv = env_find(&vm.globals, &word);
    if rest.is_empty() {
        if gv.is_none() {
            repl_shell_run(vm, cmd, &word);
            return 1;
        }
        if let Some(ref g) = gv {
            if matches!(g, Value::Bound(_) | Value::Fn(_)) && !repl_in_words(&word, REPL_CORE) {
                repl_shell_run(vm, cmd, &word);
                return 1;
            }
        }
        return 0;
    }
    if cmd.contains('=') {
        return 0;
    }
    if let Some(ref g) = gv {
        if matches!(g, Value::Bound(_) | Value::Fn(_))
            && !cmd.contains('(')
            && !repl_in_words(&word, REPL_CORE)
        {
            repl_shell_run(vm, cmd, &word);
            return 1;
        }
        return 0;
    }
    if cmd.contains('(') {
        return 0;
    }
    repl_shell_run(vm, cmd, &word);
    1
}

fn balanced(s: &str) -> bool {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if in_str {
            if c == b'\\' {
                if i + 1 < b.len() {
                    i += 1;
                }
            } else if c == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == b'#' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            if i >= b.len() {
                break;
            }
            continue;
        }
        if c == b'/' && i + 1 < b.len() && b[i + 1] == b'/' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            if i >= b.len() {
                break;
            }
            continue;
        }
        if c == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if c == b'(' || c == b'[' || c == b'{' {
            depth += 1;
        } else if c == b')' || c == b']' || c == b'}' {
            depth -= 1;
        }
        i += 1;
    }
    depth <= 0 && !in_str
}

pub fn repl(vm: &mut Vm) {
    vm.file = "<repl>".to_string();
    println!(
        "Vixen {} — a scripting language that doubles as a shell.",
        crate::value::VIX_VERSION
    );
    println!("Type code, or just a command. `help` for the tour, Ctrl-D to leave.");

    let stdin = std::io::stdin();
    let mut buf = String::new();

    loop {
        print!("{}", if buf.is_empty() { "vix> " } else { "... " });
        let _ = std::io::stdout().flush();

        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => {}
            Err(_) => {
                println!();
                break;
            }
        }
        buf.push_str(&line);
        while buf.ends_with('\n') || buf.ends_with('\r') {
            buf.pop();
        }
        if buf.ends_with('\\') {
            buf.pop();
            continue;
        }
        if !balanced(&buf) {
            buf.push('\n');
            continue;
        }
        if buf.is_empty() {
            continue;
        }

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            vm.file = "<repl>".to_string();
            vm.line = 1;
            let sh = repl_shell_line(vm, &buf);
            if sh == 2 {
                return 2;
            }
            if sh == 1 {
                return 1;
            }
            let prog = parse_program(&buf);
            if prog.kids.len() == 1
                && prog.kids[0].kind == NodeKind::ExprStmt
                && prog.kids[0].kids[0].kind != NodeKind::Assign
            {
                let v = eval_node(vm, &prog.kids[0].kids[0], &vm.globals.clone());
                if !matches!(v, Value::Nil) {
                    let mut sb = String::new();
                    value_repr(&v, true, 0, &mut sb);
                    println!("= {}", sb);
                }
            } else {
                for k in &prog.kids {
                    let st = exec_node(vm, k, &vm.globals.clone());
                    if st != ES::Ok {
                        break;
                    }
                }
            }
            0
        }));

        match result {
            Ok(2) => break,
            Ok(_) => {}
            Err(payload) => {
                if let Some(e) = crate::value::take_vix_err(payload) {
                    let line = if e.line <= 0 { vm.line } else { e.line };
                    eprintln!("vixen: {}:{}: {}", vm.file, line, e.msg);
                    if !e.hint.is_empty() {
                        eprintln!("~^._.^~  {}", e.hint);
                    }
                } else {
                    eprintln!("vixen: internal error");
                }
            }
        }
        buf.clear();
    }
}

// Keep Rc import used.
#[allow(dead_code)]
fn _unused(_: Rc<()> ) {}
