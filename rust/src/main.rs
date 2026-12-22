mod builtins;
mod interp;
mod lexer;
mod parser;
mod repl;
mod value;

use interp::Vm;
use value::{take_vix_err, Value};

const VIXEN_ROM: &str = include_str!("../../vixen.vix");
const STDLIB_ROM: &str = include_str!("../../stdlib.vix");

fn read_file_or_die(path: &str) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("vixen: cannot open '{}': {}", path, e);
            eprintln!("~^._.^~  check the path — scripts usually end in .vix");
            std::process::exit(2);
        }
    }
}

fn usage(out_stdout: bool, friendly: bool) {
    if friendly {
        if out_stdout {
            print!("   /\\_/\\\n  ( o.o )  Vixen got lost — here's what it knows:\n\n");
        } else {
            eprint!("   /\\_/\\\n  ( o.o )  Vixen got lost — here's what it knows:\n\n");
        }
    }
    let text = format!(
        "Vixen {} — a friendly fox of a scripting language\n\
         \n\
         usage:\n\
         \x20 vixen <script.vix> [args...]     run a script (on vixen.vix, the interpreter written in Vixen)\n\
         \x20 vixen --native <script.vix>      run it on the built-in fast interpreter\n\
         \x20 vixen -e '<code>'                run a line of code\n\
         \x20 vixen                            start the interactive shell: code in, commands too\n\
         \n\
         options:\n\
         \x20 -h, --help    show this help\n\
         \x20 --version     show the version\n",
        value::VIX_VERSION
    );
    if out_stdout {
        print!("{}", text);
    } else {
        eprint!("{}", text);
    }
}

/// Run source through the native interpreter, catching VixErr like the C
/// setjmp/longjmp boundary in run_source. Returns the exit code.
fn run_source(vm: &mut Vm, file: &str, src: &str) -> i32 {
    vm.file = file.to_string();
    vm.line = 1;
    let globals = vm.globals.clone();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let prog = parser::parse_program(src);
        for k in &prog.kids {
            let st = interp::exec_node(vm, k, &globals);
            if st != interp::ES::Ok {
                break;
            }
        }
    }));
    match result {
        Ok(_) => 0,
        Err(payload) => {
            if let Some(e) = take_vix_err(payload) {
                let line = if e.line <= 0 { vm.line } else { e.line };
                eprintln!("vixen: {}:{}: {}", vm.file, line, e.msg);
                if !e.hint.is_empty() {
                    eprintln!("~^._.^~  {}", e.hint);
                }
                1
            } else {
                eprintln!("vixen: internal error");
                1
            }
        }
    }
}

/// Locate the boot ROM (vixen.vix): next to the executable, then the working
/// directory, then the embedded copy. Returns (source, display_name).
fn boot_rom(argv0: &str) -> Option<(String, String)> {
    if let Some(slash) = argv0.rfind('/') {
        let dir = &argv0[..slash];
        let path = format!("{}/vixen.vix", dir);
        if std::path::Path::new(&path).exists() {
            let bytes = read_file_or_die(&path);
            return Some((String::from_utf8_lossy(&bytes).into_owned(), "vixen.vix".to_string()));
        }
    }
    if std::path::Path::new("vixen.vix").exists() {
        let bytes = read_file_or_die("vixen.vix");
        return Some((
            String::from_utf8_lossy(&bytes).into_owned(),
            "vixen.vix".to_string(),
        ));
    }
    Some((VIXEN_ROM.to_string(), "<vixen.vix>".to_string()))
}

/// Locate the standard library (stdlib.vix): same search order.
fn find_stdlib(argv0: &str) -> Option<String> {
    if let Some(slash) = argv0.rfind('/') {
        let dir = &argv0[..slash];
        let path = format!("{}/stdlib.vix", dir);
        if std::path::Path::new(&path).exists() {
            let bytes = read_file_or_die(&path);
            return Some(String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    if std::path::Path::new("stdlib.vix").exists() {
        let bytes = read_file_or_die("stdlib.vix");
        return Some(String::from_utf8_lossy(&bytes).into_owned());
    }
    Some(STDLIB_ROM.to_string())
}

fn load_stdlib(vm: &mut Vm, argv0: &str) -> i32 {
    let stdlib = match find_stdlib(argv0) {
        Some(s) => s,
        None => {
            eprintln!("vixen: stdlib.vix not found — the standard library is part of the source tree");
            eprintln!("~^._.^~  run from the Vixen checkout, or rebuild with `make`");
            return 1;
        }
    };
    let rc = run_source(vm, "<stdlib.vix>", &stdlib);
    if rc != 0 {
        eprintln!("vixen: the standard library failed to load");
        return 1;
    }
    0
}

fn boot_and_run(vm: &mut Vm, rom_name: &str, argv: &[String], rom: &str) -> i32 {
    builtins::set_args_globals(vm, rom_name, argv);
    run_source(vm, rom_name, rom)
}

fn main() {
    // Silence the default panic hook for expected VixErr unwinding; the
    // catch sites (run_source / REPL / try_parse_expr) report them properly.
    std::panic::set_hook(Box::new(|info| {
        if info.payload().is::<value::VixErr>() {
            return;
        }
        eprintln!("{}", info);
    }));

    let args: Vec<String> = std::env::args().collect();
    let argv0 = args.first().cloned().unwrap_or_else(|| "vixen".to_string());

    let mut vm = Vm::new();
    builtins::register_builtins(&mut vm);
    if load_stdlib(&mut vm, &argv0) != 0 {
        std::process::exit(1);
    }

    let mut eval_code: Option<String> = None;
    let mut file: Option<String> = None;
    let mut file_idx: usize = 0;
    let mut unknown_opt: Option<String> = None;
    let mut native = false;

    let mut i = 1usize;
    while i < args.len() {
        if file.is_none() && eval_code.is_none() {
            let a = &args[i];
            if a == "-h" || a == "--help" {
                usage(true, false);
                return;
            }
            if a == "--version" {
                println!("Vixen {}", value::VIX_VERSION);
                return;
            }
            if a == "--native" {
                native = true;
                i += 1;
                continue;
            }
            if a == "-e" {
                if i + 1 >= args.len() {
                    eprintln!("vixen: -e needs a piece of code");
                    usage(false, true);
                    std::process::exit(2);
                }
                i += 1;
                eval_code = Some(args[i].clone());
                i += 1;
                continue;
            }
            if a.starts_with('-') && a.len() > 1 {
                unknown_opt = Some(a.clone());
                break;
            }
        }
        if file.is_none() {
            file = Some(args[i].clone());
            file_idx = i;
        }
        i += 1;
    }

    // Unknown options belong to the ROM's CLI (e.g. --lex, --ast).
    if let Some(ref opt) = unknown_opt {
        if !native {
            if let Some((rom, rom_name)) = boot_rom(&argv0) {
                let rest: Vec<String> = args[1..].to_vec();
                std::process::exit(boot_and_run(&mut vm, &rom_name, &rest, &rom));
            }
        }
        eprintln!("vixen: unknown option '{}'", opt);
        usage(false, true);
        std::process::exit(2);
    }

    if file.is_some() && !native {
        if let Some((rom, rom_name)) = boot_rom(&argv0) {
            let rest: Vec<String> = args[file_idx..].to_vec();
            std::process::exit(boot_and_run(&mut vm, &rom_name, &rest, &rom));
        }
        eprintln!("~^._.^~  vixen.vix not found — using the built-in fast interpreter");
    }
    if eval_code.is_some() && !native {
        if let Some((rom, rom_name)) = boot_rom(&argv0) {
            let bootargs = vec!["-e".to_string(), eval_code.clone().unwrap()];
            std::process::exit(boot_and_run(&mut vm, &rom_name, &bootargs, &rom));
        }
        eprintln!("~^._.^~  vixen.vix not found — using the built-in fast interpreter");
    }

    if let Some(f) = file {
        let src = read_file_or_die(&f);
        let src_str = String::from_utf8_lossy(&src).into_owned();
        let rest: Vec<String> = args[file_idx + 1..].to_vec();
        builtins::set_args_globals(&mut vm, &f, &rest);
        std::process::exit(run_source(&mut vm, &f, &src_str));
    }
    if let Some(code) = eval_code {
        builtins::set_args_globals(&mut vm, "-e", &[]);
        std::process::exit(run_source(&mut vm, "-e", &code));
    }
    builtins::set_args_globals(&mut vm, "<repl>", &[]);
    repl::repl(&mut vm);
}

// Keep Value import used.
#[allow(dead_code)]
fn _unused(_: Value) {}
