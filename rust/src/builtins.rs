use std::io::Read;
use std::io::Write;
use std::rc::Rc;

use crate::interp::Vm;
use crate::value::{
    list_push, map_find, map_put, value_repr, value_to_string, vix_err_hint, List, Map, Value,
};

fn need_args(vm: &Vm, argc: usize, lo: usize, hi: i32, who: &str) {
    if argc >= lo && (hi < 0 || argc <= hi as usize) {
        return;
    }
    if lo == hi as usize {
        vm.err(
            vm.line,
            format!(
                "{}() expects {} argument{}, got {}",
                who,
                lo,
                if lo == 1 { "" } else { "s" },
                argc
            ),
        );
    } else if hi < 0 {
        vm.err(
            vm.line,
            format!(
                "{}() expects at least {} argument{}, got {}",
                who,
                lo,
                if lo == 1 { "" } else { "s" },
                argc
            ),
        );
    } else {
        vm.err(
            vm.line,
            format!(
                "{}() expects {} to {} arguments, got {}",
                who, lo, hi, argc
            ),
        );
    }
}

fn arg_str<'a>(vm: &Vm, args: &'a [Value], who: &str, i: usize) -> &'a Rc<Vec<u8>> {
    match &args[i] {
        Value::Str(s) => s,
        _ => vm.err(
            vm.line,
            format!(
                "{}() expects a string for argument {}, got {}",
                who,
                i + 1,
                args[i].type_tag()
            ),
        ),
    }
}

fn arg_int(vm: &Vm, args: &[Value], who: &str, i: usize) -> i64 {
    match args[i] {
        Value::Int(v) => v,
        _ => vm.err(
            vm.line,
            format!(
                "{}() expects an int for argument {}, got {}",
                who,
                i + 1,
                args[i].type_tag()
            ),
        ),
    }
}

fn arg_num(vm: &Vm, args: &[Value], who: &str, i: usize) -> f64 {
    if !args[i].is_num() {
        vm.err(
            vm.line,
            format!(
                "{}() expects a number for argument {}, got {}",
                who,
                i + 1,
                args[i].type_tag()
            ),
        );
    }
    args[i].as_f64()
}

fn arg_list<'a>(vm: &Vm, args: &'a [Value], who: &str, i: usize) -> &'a Rc<std::cell::RefCell<List>> {
    match &args[i] {
        Value::List(l) => l,
        _ => vm.err(
            vm.line,
            format!(
                "{}() expects a list for argument {}, got {}",
                who,
                i + 1,
                args[i].type_tag()
            ),
        ),
    }
}

fn arg_map<'a>(
    vm: &Vm,
    args: &'a [Value],
    who: &str,
    i: usize,
) -> &'a Rc<std::cell::RefCell<Map>> {
    match &args[i] {
        Value::Map(m) => m,
        _ => vm.err(
            vm.line,
            format!(
                "{}() expects a map for argument {}, got {}",
                who,
                i + 1,
                args[i].type_tag()
            ),
        ),
    }
}

pub fn b_print(vm: &mut Vm, args: &[Value]) -> Value {
    let _ = vm;
    let mut sb = String::new();
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            sb.push(' ');
        }
        value_repr(a, false, 0, &mut sb);
    }
    sb.push('\n');
    crate::value::out_str(&sb);
    Value::Nil
}

pub fn b_write(vm: &mut Vm, args: &[Value]) -> Value {
    let _ = vm;
    let mut sb = String::new();
    for a in args.iter() {
        value_repr(a, false, 0, &mut sb);
    }
    crate::value::out_str(&sb);
    Value::Nil
}

pub fn b_eprint(vm: &mut Vm, args: &[Value]) -> Value {
    let _ = vm;
    let mut sb = String::new();
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            sb.push(' ');
        }
        value_repr(a, false, 0, &mut sb);
    }
    sb.push('\n');
    crate::value::err_str(&sb);
    Value::Nil
}

pub fn b_ewrite(vm: &mut Vm, args: &[Value]) -> Value {
    let _ = vm;
    let mut sb = String::new();
    for a in args.iter() {
        value_repr(a, false, 0, &mut sb);
    }
    crate::value::err_str(&sb);
    Value::Nil
}

pub fn b_len(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "len");
    match &args[0] {
        Value::Str(s) => Value::int(s.len() as i64),
        Value::List(l) => Value::int(l.borrow().items.len() as i64),
        Value::Map(m) => Value::int(m.borrow().entries.len() as i64),
        v => vm.err(
            vm.line,
            format!("len() expects a string, list or map, got {}", v.type_tag()),
        ),
    }
}

pub fn b_type(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "type");
    Value::str(args[0].type_tag().as_bytes())
}

pub fn b_str(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "str");
    value_to_string(&args[0], false)
}

pub fn b_repr(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "repr");
    value_to_string(&args[0], true)
}

pub fn b_int(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "int");
    match &args[0] {
        Value::Int(_) => args[0].clone(),
        Value::Float(f) => {
            let d = *f;
            if !(-9223372036854775808.0..9223372036854775808.0).contains(&d) {
                vm.err(
                    vm.line,
                    format!(
                        "int() cannot convert {} — it does not fit a 64-bit integer",
                        d
                    ),
                );
            }
            Value::int(d as i64)
        }
        Value::Bool(b) => Value::int(if *b { 1 } else { 0 }),
        Value::Str(s) => {
            let text = String::from_utf8_lossy(s).into_owned();
            let trimmed = text.trim();
            match trimmed.parse::<i64>() {
                Ok(v) => Value::int(v),
                Err(_) => vm.err(vm.line, format!("int() cannot parse '{}'", text)),
            }
        }
        v => vm.err(
            vm.line,
            format!("int() cannot convert {}", v.type_tag()),
        ),
    }
}

pub fn b_float(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "float");
    match &args[0] {
        v if v.is_num() => Value::float(v.as_f64()),
        Value::Bool(b) => Value::float(if *b { 1.0 } else { 0.0 }),
        Value::Str(s) => {
            let text = String::from_utf8_lossy(s).into_owned();
            let trimmed = text.trim();
            match trimmed.parse::<f64>() {
                Ok(v) => Value::float(v),
                Err(_) => vm.err(vm.line, format!("float() cannot parse '{}'", text)),
            }
        }
        v => vm.err(
            vm.line,
            format!("float() cannot convert {}", v.type_tag()),
        ),
    }
}

pub fn b_chr(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "chr");
    let c = arg_int(vm, args, "chr", 0);
    if !(0..=0x10FFFF).contains(&c) {
        vm.err(vm.line, "chr() out of range".to_string());
    }
    let ch = match char::from_u32(c as u32) {
        Some(ch) => ch,
        None => vm.err(vm.line, "chr() out of range".to_string()),
    };
    let mut buf = [0u8; 4];
    Value::Str(Rc::new(ch.encode_utf8(&mut buf).as_bytes().to_vec()))
}

pub fn b_byte(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "byte");
    let c = arg_int(vm, args, "byte", 0);
    if !(0..=255).contains(&c) {
        vm.err(vm.line, "byte() out of range (0..255)".to_string());
    }
    vm.char_str(c as u8)
}

pub fn b_ord(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "ord");
    let s = arg_str(vm, args, "ord", 0);
    if s.is_empty() {
        vm.err(vm.line, "ord() of empty string".to_string());
    }
    let c = s[0];
    if c < 0x80 {
        return Value::int(c as i64);
    }
    let n = s.len();
    let r: i64;
    if (c & 0xE0) == 0xC0 && n >= 2 {
        r = (((c & 0x1F) as i64) << 6) | ((s[1] & 0x3F) as i64);
    } else if (c & 0xF0) == 0xE0 && n >= 3 {
        r = (((c & 0x0F) as i64) << 12)
            | (((s[1] & 0x3F) as i64) << 6)
            | ((s[2] & 0x3F) as i64);
    } else if (c & 0xF8) == 0xF0 && n >= 4 {
        r = (((c & 0x07) as i64) << 18)
            | (((s[1] & 0x3F) as i64) << 12)
            | (((s[2] & 0x3F) as i64) << 6)
            | ((s[3] & 0x3F) as i64);
    } else {
        vm.err(vm.line, "ord() of invalid utf-8".to_string());
    }
    Value::int(r)
}

pub fn b_sqrt(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "sqrt");
    Value::float(arg_num(vm, args, "sqrt", 0).sqrt())
}

pub fn b_pow(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "pow");
    Value::float(arg_num(vm, args, "pow", 0).powf(arg_num(vm, args, "pow", 1)))
}

fn type_rank(v: &Value) -> usize {
    match v {
        Value::Nil => 0,
        Value::Bool(_) => 1,
        Value::Int(_) => 2,
        Value::Float(_) => 3,
        Value::Str(_) => 4,
        Value::List(_) => 5,
        Value::Map(_) => 6,
        Value::Fn(_) => 7,
        Value::Bound(_) => 8,
    }
}

pub fn sort_cmp(a: &Value, b: &Value) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    if a.is_num() && b.is_num() {
        if let (Value::Int(x), Value::Int(y)) = (a, b) {
            return x.cmp(y);
        }
        let x = a.as_f64();
        let y = b.as_f64();
        return if x < y {
            Ordering::Less
        } else if x > y {
            Ordering::Greater
        } else {
            Ordering::Equal
        };
    }
    if let (Value::Str(x), Value::Str(y)) = (a, b) {
        return x.cmp(y);
    }
    if let (Value::List(x), Value::List(y)) = (a, b) {
        let xb = x.borrow();
        let yb = y.borrow();
        let n = xb.items.len().min(yb.items.len());
        for i in 0..n {
            let c = sort_cmp(&xb.items[i], &yb.items[i]);
            if c != Ordering::Equal {
                return c;
            }
        }
        return xb.items.len().cmp(&yb.items.len());
    }
    type_rank(a).cmp(&type_rank(b))
}

pub fn b_min(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, -1, "min");
    let items: Vec<Value> = if args.len() == 1 {
        if let Value::List(l) = &args[0] {
            let items = l.borrow().items.clone();
            if items.is_empty() {
                vm.err(vm.line, "min() of empty list".to_string());
            }
            items
        } else {
            args.to_vec()
        }
    } else {
        args.to_vec()
    };
    let mut best = items[0].clone();
    for item in &items[1..] {
        if sort_cmp(item, &best) == std::cmp::Ordering::Less {
            best = item.clone();
        }
    }
    best
}

pub fn b_max(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, -1, "max");
    let items: Vec<Value> = if args.len() == 1 {
        if let Value::List(l) = &args[0] {
            let items = l.borrow().items.clone();
            if items.is_empty() {
                vm.err(vm.line, "max() of empty list".to_string());
            }
            items
        } else {
            args.to_vec()
        }
    } else {
        args.to_vec()
    };
    let mut best = items[0].clone();
    for item in &items[1..] {
        if sort_cmp(item, &best) == std::cmp::Ordering::Greater {
            best = item.clone();
        }
    }
    best
}

pub fn b_range(vm: &mut Vm, args: &[Value]) -> Value {
    if args.is_empty() || args.len() > 3 {
        vm.err(
            vm.line,
            format!("range() expects 1 to 3 arguments, got {}", args.len()),
        );
    }
    let (a, b, step): (i64, i64, i64) = if args.len() == 1 {
        (0, arg_int(vm, args, "range", 0), 1)
    } else {
        let a = arg_int(vm, args, "range", 0);
        let b = arg_int(vm, args, "range", 1);
        let step = if args.len() == 3 {
            arg_int(vm, args, "range", 2)
        } else {
            1
        };
        (a, b, step)
    };
    if step == 0 {
        vm.err(vm.line, "range() step cannot be 0".to_string());
    }
    let l = Value::list();
    if let Value::List(lr) = &l {
        let mut i = a;
        while if step > 0 { i < b } else { i > b } {
            list_push(lr, Value::int(i));
            i += step;
        }
    }
    l
}

pub fn b_push(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, -1, "push");
    let l = arg_list(vm, args, "push", 0).clone();
    for item in &args[1..] {
        list_push(&l, item.clone());
    }
    args[0].clone()
}

pub fn b_pop(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 2, "pop");
    let l = arg_list(vm, args, "pop", 0).clone();
    let count = l.borrow().items.len() as i64;
    if count == 0 {
        vm.err(vm.line, "pop() of empty list".to_string());
    }
    let mut i = count - 1;
    if args.len() == 2 {
        i = arg_int(vm, args, "pop", 1);
        if i < 0 {
            i += count;
        }
        if i < 0 || i >= count {
            vm.err(vm.line, "pop() index out of range".to_string());
        }
    }
    let v = l.borrow_mut().items.remove(i as usize);
    v
}

pub fn b_insert(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 3, 3, "insert");
    let l = arg_list(vm, args, "insert", 0).clone();
    let count = l.borrow().items.len() as i64;
    let mut i = arg_int(vm, args, "insert", 1);
    if i < 0 {
        i += count + 1;
    }
    if i < 0 || i > count {
        vm.err(vm.line, "insert() index out of range".to_string());
    }
    l.borrow_mut().items.insert(i as usize, args[2].clone());
    args[0].clone()
}

pub fn b_trim(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 2, "trim");
    let s = arg_str(vm, args, "trim", 0).clone();
    let set: Option<Rc<Vec<u8>>> = if args.len() == 2 {
        Some(arg_str(vm, args, "trim", 1).clone())
    } else {
        None
    };
    let bytes = s.as_slice();
    let mut a = 0usize;
    let mut b = bytes.len();
    while a < b {
        let c = bytes[a];
        if let Some(set) = &set {
            if !set.contains(&c) {
                break;
            }
        } else if !(c as char).is_whitespace() {
            break;
        }
        a += 1;
    }
    while b > a {
        let c = bytes[b - 1];
        if let Some(set) = &set {
            if !set.contains(&c) {
                break;
            }
        } else if !(c as char).is_whitespace() {
            break;
        }
        b -= 1;
    }
    Value::Str(Rc::new(bytes[a..b].to_vec()))
}

pub fn b_slice(vm: &mut Vm, args: &[Value]) -> Value {
    if args.len() < 2 || args.len() > 3 {
        vm.err(
            vm.line,
            format!("slice() expects 2 or 3 arguments, got {}", args.len()),
        );
    }
    let v = &args[0];
    let len: i64 = match v {
        Value::Str(s) => s.len() as i64,
        Value::List(l) => l.borrow().items.len() as i64,
        _ => vm.err(
            vm.line,
            format!("slice() expects a string or list, got {}", v.type_tag()),
        ),
    };
    let mut start = arg_int(vm, args, "slice", 1);
    let mut end = len;
    if args.len() == 3 {
        end = arg_int(vm, args, "slice", 2);
    }
    if start < 0 {
        start += len;
    }
    if end < 0 {
        end += len;
    }
    if start < 0 {
        start = 0;
    }
    if end > len {
        end = len;
    }
    if end < start {
        end = start;
    }
    match v {
        Value::Str(s) => {
            if end - start == 1 {
                vm.char_str(s[start as usize])
            } else {
                Value::Str(Rc::new(s[start as usize..end as usize].to_vec()))
            }
        }
        Value::List(l) => {
            let out = Value::list();
            if let Value::List(ol) = &out {
                for i in start..end {
                    list_push(ol, l.borrow().items[i as usize].clone());
                }
            }
            out
        }
        _ => unreachable!(),
    }
}

pub fn b_del(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "del");
    let m = arg_map(vm, args, "del", 0).clone();
    crate::value::map_delete(&m, &args[1]);
    args[0].clone()
}

pub fn b_read(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "read");
    let path = arg_str(vm, args, "read", 0);
    let path_str = String::from_utf8_lossy(path).into_owned();
    match std::fs::read(&path_str) {
        Ok(bytes) => Value::Str(Rc::new(bytes)),
        Err(e) => vm.err(
            vm.line,
            format!("read: cannot open '{}': {}", path_str, e),
        ),
    }
}

pub fn b_write_file(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "write_file");
    let path = arg_str(vm, args, "write_file", 0);
    let data = arg_str(vm, args, "write_file", 1);
    let path_str = String::from_utf8_lossy(path).into_owned();
    match std::fs::write(&path_str, data.as_slice()) {
        Ok(_) => Value::Nil,
        Err(e) => vm.err(
            vm.line,
            format!("write_file: cannot open '{}': {}", path_str, e),
        ),
    }
}

pub fn b_append_file(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "append_file");
    let path = arg_str(vm, args, "append_file", 0);
    let data = arg_str(vm, args, "append_file", 1);
    let path_str = String::from_utf8_lossy(path).into_owned();
    match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path_str)
    {
        Ok(mut f) => match f.write_all(data.as_slice()) {
            Ok(_) => Value::Nil,
            Err(e) => vm.err(
                vm.line,
                format!("append_file: error writing '{}': {}", path_str, e),
            ),
        },
        Err(e) => vm.err(
            vm.line,
            format!("append_file: cannot open '{}': {}", path_str, e),
        ),
    }
}

pub fn b_exists(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "exists");
    let path = arg_str(vm, args, "exists", 0);
    let path_str = String::from_utf8_lossy(path).into_owned();
    Value::bool(std::path::Path::new(&path_str).exists())
}

pub fn b_is_file(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "is_file");
    let path = arg_str(vm, args, "is_file", 0);
    let path_str = String::from_utf8_lossy(path).into_owned();
    Value::bool(std::path::Path::new(&path_str).is_file())
}

pub fn b_is_dir(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "is_dir");
    let path = arg_str(vm, args, "is_dir", 0);
    let path_str = String::from_utf8_lossy(path).into_owned();
    Value::bool(std::path::Path::new(&path_str).is_dir())
}

pub fn b_ls(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "ls");
    let path = arg_str(vm, args, "ls", 0);
    let path_str = String::from_utf8_lossy(path).into_owned();
    let rd = match std::fs::read_dir(&path_str) {
        Ok(rd) => rd,
        Err(e) => vm.err(vm.line, format!("ls: cannot open '{}': {}", path_str, e)),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in rd.flatten() {
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    let l = Value::list();
    if let Value::List(lr) = &l {
        for n in names {
            list_push(lr, Value::str_from_string(n));
        }
    }
    l
}

pub fn b_mkdir(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "mkdir");
    let path = arg_str(vm, args, "mkdir", 0);
    let path_str = String::from_utf8_lossy(path).into_owned();
    match std::fs::create_dir(&path_str) {
        Ok(_) => Value::Nil,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Value::Nil,
        Err(e) => vm.err(
            vm.line,
            format!("mkdir: cannot create '{}': {}", path_str, e),
        ),
    }
}

pub fn b_chmod(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "chmod");
    let path = arg_str(vm, args, "chmod", 0);
    let mode = arg_int(vm, args, "chmod", 1);
    let path_str = String::from_utf8_lossy(path).into_owned();
    use std::os::unix::fs::PermissionsExt;
    match std::fs::set_permissions(&path_str, std::fs::Permissions::from_mode(mode as u32)) {
        Ok(_) => Value::Nil,
        Err(e) => vm.err(
            vm.line,
            format!("chmod: cannot change '{}': {}", path_str, e),
        ),
    }
}

pub fn b_rm(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "rm");
    let path = arg_str(vm, args, "rm", 0);
    let path_str = String::from_utf8_lossy(path).into_owned();
    let p = std::path::Path::new(&path_str);
    if !p.exists() {
        return Value::bool(false);
    }
    let res = if p.is_dir() {
        std::fs::remove_dir(p)
    } else {
        std::fs::remove_file(p)
    };
    match res {
        Ok(_) => Value::bool(true),
        Err(e) => vm.err(vm.line, format!("rm: cannot remove '{}': {}", path_str, e)),
    }
}

pub fn b_move(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "move");
    let a = arg_str(vm, args, "move", 0);
    let b = arg_str(vm, args, "move", 1);
    let a_str = String::from_utf8_lossy(a).into_owned();
    let b_str = String::from_utf8_lossy(b).into_owned();
    match std::fs::rename(&a_str, &b_str) {
        Ok(_) => Value::Nil,
        Err(e) => vm.err(
            vm.line,
            format!("move: cannot move '{}' to '{}': {}", a_str, b_str, e),
        ),
    }
}

pub fn b_copy(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "copy");
    let a = arg_str(vm, args, "copy", 0);
    let b = arg_str(vm, args, "copy", 1);
    let a_str = String::from_utf8_lossy(a).into_owned();
    let b_str = String::from_utf8_lossy(b).into_owned();
    match std::fs::copy(&a_str, &b_str) {
        Ok(_) => Value::Nil,
        Err(e) => vm.err(vm.line, format!("copy: cannot copy: {}", e)),
    }
}

/// Exit code from a process status, matching C: WEXITSTATUS or 128+signal.
fn exit_code(s: &std::process::ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    if let Some(c) = s.code() {
        c
    } else if let Some(sig) = s.signal() {
        128 + sig
    } else {
        -1
    }
}

/// Write data to a temp file and open it for reading; the directory entry is
/// removed immediately (Linux), mirroring C's tmpfile() for run()/exec() stdin.
fn stdin_temp_file(vm: &mut Vm, data: &[u8], who: &str) -> std::fs::File {
    let mut path = std::env::temp_dir();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    path.push(format!("vixen-{who}-stdin-{}-{nanos}", std::process::id()));
    if let Err(e) = std::fs::write(&path, data) {
        vm.err(vm.line, format!("{who}: cannot create temp file: {e}"));
    }
    let f = match std::fs::File::open(&path) {
        Ok(f) => f,
        Err(e) => vm.err(vm.line, format!("{who}: cannot create temp file: {e}")),
    };
    let _ = std::fs::remove_file(&path);
    f
}

pub fn b_run(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 2, "run");
    let cmd = arg_str(vm, args, "run", 0);
    let cmd_str = String::from_utf8_lossy(cmd).into_owned();

    let mut command = std::process::Command::new("/bin/sh");
    command.arg("-c").arg(&cmd_str);
    command.stdout(std::process::Stdio::piped());
    command.stderr(std::process::Stdio::piped());
    if args.len() == 2 {
        let data = arg_str(vm, args, "run", 1).as_slice().to_vec();
        command.stdin(std::process::Stdio::from(stdin_temp_file(vm, &data, "run")));
    }

    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => vm.err(vm.line, format!("run: fork failed: {}", e)),
    };

    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};
    let out_done = Arc::new(AtomicBool::new(false));
    let err_done = Arc::new(AtomicBool::new(false));

    let mut stdout_handle = child.stdout.take();
    let out_done2 = out_done.clone();
    let out_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut so) = stdout_handle {
            let _ = so.read_to_end(&mut buf);
        }
        out_done2.store(true, Ordering::Relaxed);
        buf
    });
    let mut stderr_handle = child.stderr.take();
    let err_done2 = err_done.clone();
    let err_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut se) = stderr_handle {
            let _ = se.read_to_end(&mut buf);
        }
        err_done2.store(true, Ordering::Relaxed);
        buf
    });

    // Waiter thread owns the child so the main loop can poll its exit while
    // the reader threads drain the pipes.
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait());
    });

    let mut status = None;
    let mut hinted = false;
    loop {
        if status.is_none() {
            if let Ok(s) = rx.try_recv() {
                status = Some(s);
            }
        }
        let readers_done =
            out_done.load(Ordering::Relaxed) && err_done.load(Ordering::Relaxed);
        if status.is_some() && readers_done {
            break;
        }
        if status.is_some() && !readers_done && !hinted {
            hinted = true;
            crate::value::err_str(
                "~^._.^~  the command exited, but a process it backgrounded still holds its output pipe\n\
                 ~^._.^~  run() waits until every writer exits — send background jobs elsewhere:\n\
                 ~^._.^~  cmd > /dev/null &   or, for fifos, open them read-write first: exec 3<>fifo\n",
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    let out = out_thread.join().unwrap_or_default();
    let err = err_thread.join().unwrap_or_default();
    let code = match status {
        Some(Ok(s)) => exit_code(&s),
        _ => -1,
    };

    let m = Value::map();
    if let Value::Map(mr) = &m {
        map_put(mr, Value::str(b"code"), Value::int(code as i64));
        map_put(mr, Value::str(b"out"), Value::Str(Rc::new(out)));
        map_put(mr, Value::str(b"err"), Value::Str(Rc::new(err)));
        map_put(mr, Value::str(b"ok"), Value::bool(code == 0));
    }
    m
}

pub fn b_exec(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 2, "exec");
    let cmd = arg_str(vm, args, "exec", 0);
    let cmd_str = String::from_utf8_lossy(cmd).into_owned();

    let mut command = std::process::Command::new("/bin/sh");
    command.arg("-c").arg(&cmd_str);
    // Inherit stdout/stderr so output streams directly, like C.
    if args.len() == 2 {
        let data = arg_str(vm, args, "exec", 1).as_slice().to_vec();
        command.stdin(std::process::Stdio::from(stdin_temp_file(vm, &data, "exec")));
    }

    crate::value::out_str("");
    let status = match command.spawn().and_then(|mut c| c.wait()) {
        Ok(s) => s,
        Err(e) => vm.err(vm.line, format!("exec: fork failed: {}", e)),
    };
    Value::int(exit_code(&status) as i64)
}

pub fn b_cd(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "cd");
    let path = arg_str(vm, args, "cd", 0);
    let path_str = String::from_utf8_lossy(path).into_owned();
    match std::env::set_current_dir(&path_str) {
        Ok(_) => Value::Nil,
        Err(e) => vm.err(
            vm.line,
            format!("cd: cannot change to '{}': {}", path_str, e),
        ),
    }
}

pub fn b_pwd(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 0, 0, "pwd");
    match std::env::current_dir() {
        Ok(p) => Value::str_from_string(p.to_string_lossy().into_owned()),
        Err(e) => vm.err(vm.line, format!("pwd: {}", e)),
    }
}

pub fn b_env(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 2, "env");
    let name = arg_str(vm, args, "env", 0);
    let name_str = String::from_utf8_lossy(name).into_owned();
    match std::env::var(&name_str) {
        Ok(v) => Value::str_from_string(v),
        Err(_) => {
            if args.len() == 2 {
                args[1].clone()
            } else {
                Value::Nil
            }
        }
    }
}

pub fn b_setenv(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "setenv");
    let name = arg_str(vm, args, "setenv", 0);
    let val = arg_str(vm, args, "setenv", 1);
    let name_str = String::from_utf8_lossy(name).into_owned();
    let val_str = String::from_utf8_lossy(val).into_owned();
    std::env::set_var(&name_str, &val_str);
    Value::Nil
}

pub fn b_sleep(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "sleep");
    let mut sec = arg_num(vm, args, "sleep", 0);
    if sec < 0.0 {
        sec = 0.0;
    }
    std::thread::sleep(std::time::Duration::from_secs_f64(sec));
    Value::Nil
}

pub fn b_time(_vm: &mut Vm, args: &[Value]) -> Value {
    need_args(_vm, args.len(), 0, 0, "time");
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    Value::float(d.as_secs() as f64 + d.subsec_micros() as f64 / 1e6)
}

pub fn b_date(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 0, 1, "date");
    let fmt = if args.len() == 1 {
        String::from_utf8_lossy(arg_str(vm, args, "date", 0)).into_owned()
    } else {
        "%Y-%m-%d %H:%M:%S".to_string()
    };
    let now = chrono::Local::now();
    Value::str_from_string(now.format(&fmt).to_string())
}

pub fn b_rand(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "rand");
    let n = arg_int(vm, args, "rand", 0);
    if n <= 0 {
        vm.err(vm.line, "rand() expects a positive int".to_string());
    }
    // Simple xorshift PRNG seeded from time + pid.
    use std::sync::atomic::{AtomicU64, Ordering};
    static STATE: AtomicU64 = AtomicU64::new(0);
    let mut s = STATE.load(Ordering::Relaxed);
    if s == 0 {
        s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15)
            ^ (std::process::id() as u64) << 32;
        if s == 0 {
            s = 0x9E3779B97F4A7C15;
        }
    }
    // xorshift64
    s ^= s << 13;
    s ^= s >> 7;
    s ^= s << 17;
    STATE.store(s, Ordering::Relaxed);
    Value::int((s % n as u64) as i64)
}

pub fn b_input(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 0, 1, "input");
    if args.len() == 1 {
        let p = arg_str(vm, args, "input", 0);
        crate::value::out_str(&String::from_utf8_lossy(p));
    }
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) => Value::Nil,
        Ok(_) => {
            while line.ends_with('\n') || line.ends_with('\r') {
                line.pop();
            }
            Value::str_from_string(line)
        }
        Err(_) => Value::Nil,
    }
}

pub fn b_assert(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 2, "assert");
    if !args[0].truthy() {
        if args.len() == 2 {
            let msg = arg_str(vm, args, "assert", 1);
            vm.err(
                vm.line,
                format!("assertion failed: {}", String::from_utf8_lossy(msg)),
            );
        }
        vm.err(vm.line, "assertion failed".to_string());
    }
    Value::Nil
}

pub fn b_exit(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 0, 1, "exit");
    let mut code = 0;
    if args.len() == 1 {
        match args[0] {
            Value::Int(i) => code = i as i32,
            _ => vm.err(vm.line, "exit() expects an int".to_string()),
        }
    }
    let _ = std::io::stdout().flush();
    std::process::exit(code);
}

pub fn b_apply(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 2, 2, "apply");
    let l = arg_list(vm, args, "apply", 1).clone();
    if vm.depth >= crate::value::MAX_DEPTH {
        vm.err(vm.line, "too much recursion".to_string());
    }
    let call_args = l.borrow().items.clone();
    vm.depth += 1;
    let out = crate::interp::call_value(vm, args[0].clone(), call_args);
    vm.depth -= 1;
    out
}

pub fn b_globals(vm: &mut Vm, args: &[Value]) -> Value {
    if !args.is_empty() {
        vm.err(
            vm.line,
            format!("globals() expects 0 arguments, got {}", args.len()),
        );
    }
    let m = Value::map();
    if let Value::Map(mr) = &m {
        for e in vm.globals.vars.borrow().iter() {
            map_put(mr, e.k.clone(), e.v.clone());
        }
    }
    m
}

pub fn b_err(vm: &mut Vm, args: &[Value]) -> Value {
    need_args(vm, args.len(), 1, 1, "err");
    let s = arg_str(vm, args, "err", 0);
    vix_err_hint(
        vm.line,
        String::from_utf8_lossy(s).into_owned(),
        String::new(),
    );
}

pub fn register_builtins(vm: &mut Vm) {
    use crate::value::{env_define, Bound};
    use std::cell::RefCell;

    let builtins: &[(&str, crate::value::BuiltinFn)] = &[
        ("print", b_print),
        ("write", b_write),
        ("eprint", b_eprint),
        ("ewrite", b_ewrite),
        ("min", b_min),
        ("max", b_max),
        ("range", b_range),
        ("push", b_push),
        ("pop", b_pop),
        ("trim", b_trim),
        ("slice", b_slice),
        ("run", b_run),
        ("exec", b_exec),
        ("env", b_env),
        ("input", b_input),
        ("assert", b_assert),
        ("exit", b_exit),
        ("$len", b_len),
        ("$type", b_type),
        ("$str", b_str),
        ("$repr", b_repr),
        ("$int", b_int),
        ("$float", b_float),
        ("$chr", b_chr),
        ("$ord", b_ord),
        ("$byte", b_byte),
        ("$sqrt", b_sqrt),
        ("$pow", b_pow),
        ("$insert", b_insert),
        ("$del", b_del),
        ("$read", b_read),
        ("$write_file", b_write_file),
        ("$append_file", b_append_file),
        ("$exists", b_exists),
        ("$is_file", b_is_file),
        ("$is_dir", b_is_dir),
        ("$ls", b_ls),
        ("$mkdir", b_mkdir),
        ("$chmod", b_chmod),
        ("$rm", b_rm),
        ("$move", b_move),
        ("$copy", b_copy),
        ("$cd", b_cd),
        ("$pwd", b_pwd),
        ("$setenv", b_setenv),
        ("$sleep", b_sleep),
        ("$time", b_time),
        ("$date", b_date),
        ("$rand", b_rand),
        ("$apply", b_apply),
        ("$globals", b_globals),
        ("$err", b_err),
    ];

    for (name, f) in builtins {
        let b = Bound {
            fn_ptr: Some(*f),
            closure: Value::Nil,
            self_val: Value::Nil,
            name: name.to_string(),
            method: false,
        };
        env_define(
            &vm.globals,
            name,
            Value::Bound(Rc::new(RefCell::new(b))),
        );
    }
}

pub fn set_args_globals(vm: &mut Vm, program: &str, argv: &[String]) {
    let l = Value::list();
    if let Value::List(lr) = &l {
        for a in argv {
            list_push(lr, Value::str_from_string(a.clone()));
        }
    }
    crate::value::env_define(&vm.globals, "args", l);
    crate::value::env_define(&vm.globals, "program", Value::str_from_string(program.to_string()));
}

// Keep imports used.
#[allow(dead_code)]
fn _unused(_vm: &Vm) {
    let _ = map_find;
    let _ = value_repr;
    let _ = vix_err_hint;
}
