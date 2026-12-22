use std::cell::RefCell;
use std::rc::Rc;

pub const VIX_VERSION: &str = "0.5.0";

/// Write to stdout, ignoring errors (EPIPE etc.) like the C fwrite path.
pub fn out_str(s: &str) {
    use std::io::Write;
    let mut o = std::io::stdout().lock();
    let _ = o.write_all(s.as_bytes());
    let _ = o.flush();
}

/// Write to stderr, ignoring errors, like the C fwrite path.
pub fn err_str(s: &str) {
    use std::io::Write;
    let mut o = std::io::stderr().lock();
    let _ = o.write_all(s.as_bytes());
    let _ = o.flush();
}
pub const MAX_DEPTH: usize = 5000;

/// Error payload carried through panics, mirroring the C setjmp/longjmp
/// error unwinding. Caught at run_source / REPL / try_parse_expr boundaries.
pub struct VixErr {
    pub line: i32,
    pub msg: String,
    pub hint: String,
}

pub fn vix_err_hint(line: i32, msg: String, hint: String) -> ! {
    std::panic::panic_any(VixErr { line, msg, hint });
}

/// Extract a VixErr from a caught panic payload, if it is one.
pub fn take_vix_err(payload: Box<dyn std::any::Any + Send>) -> Option<VixErr> {
    match payload.downcast::<VixErr>() {
        Ok(e) => Some(*e),
        Err(_) => None,
    }
}

#[derive(Clone)]
pub enum Value {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Rc<Vec<u8>>),
    List(Rc<RefCell<List>>),
    Map(Rc<RefCell<Map>>),
    Fn(Rc<FnObj>),
    Bound(Rc<RefCell<Bound>>),
}

pub struct List {
    pub items: Vec<Value>,
}

#[derive(Clone)]
pub struct Entry {
    pub k: Value,
    pub v: Value,
}

pub struct Map {
    pub entries: Vec<Entry>,
}

pub struct Env {
    pub parent: Option<Rc<Env>>,
    pub vars: RefCell<Vec<Entry>>,
}

pub struct FnObj {
    pub name: Option<String>,
    pub params: Vec<String>,
    pub body: Rc<crate::parser::Node>,
    pub env: Rc<Env>,
}

pub type BuiltinFn = fn(&mut crate::interp::Vm, &[Value]) -> Value;

pub struct Bound {
    pub fn_ptr: Option<BuiltinFn>,
    pub closure: Value,
    pub self_val: Value,
    pub name: String,
    pub method: bool,
}

impl Value {
    pub fn bool(b: bool) -> Value {
        Value::Bool(b)
    }
    pub fn int(i: i64) -> Value {
        Value::Int(i)
    }
    pub fn float(f: f64) -> Value {
        Value::Float(f)
    }
    pub fn str(s: &[u8]) -> Value {
        Value::Str(Rc::new(s.to_vec()))
    }
    pub fn str_from_string(s: String) -> Value {
        Value::Str(Rc::new(s.into_bytes()))
    }
    pub fn list() -> Value {
        Value::List(Rc::new(RefCell::new(List { items: Vec::new() })))
    }
    pub fn map() -> Value {
        Value::Map(Rc::new(RefCell::new(Map {
            entries: Vec::new(),
        })))
    }

    pub fn type_tag(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "bool",
            Value::Int(_) => "int",
            Value::Float(_) => "float",
            Value::Str(_) => "str",
            Value::List(_) => "list",
            Value::Map(_) => "map",
            Value::Fn(_) => "fn",
            Value::Bound(_) => "fn",
        }
    }

    pub fn is_num(&self) -> bool {
        matches!(self, Value::Int(_) | Value::Float(_))
    }

    pub fn as_f64(&self) -> f64 {
        match self {
            Value::Int(i) => *i as f64,
            Value::Float(f) => *f,
            _ => 0.0,
        }
    }

    pub fn as_str_bytes(&self) -> Rc<Vec<u8>> {
        match self {
            Value::Str(s) => s.clone(),
            _ => Rc::new(Vec::new()),
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Value::Nil => false,
            Value::Bool(b) => *b,
            _ => true,
        }
    }
}

pub fn list_push(l: &Rc<RefCell<List>>, v: Value) {
    l.borrow_mut().items.push(v);
}

pub fn map_find(m: &Rc<RefCell<Map>>, key: &Value, depth: usize) -> Option<Value> {
    if depth > 100 {
        return None;
    }
    for e in &m.borrow().entries {
        if value_eq(&e.k, key, depth + 1) {
            return Some(e.v.clone());
        }
    }
    None
}

/// Like map_find but for string keys given as &str, avoiding allocation
/// of a temporary Value::Str key.
pub fn map_find_str(m: &Rc<RefCell<Map>>, key: &str) -> Option<Value> {
    let kb = key.as_bytes();
    for e in &m.borrow().entries {
        if let Value::Str(k) = &e.k {
            if k.as_slice() == kb {
                return Some(e.v.clone());
            }
        }
    }
    None
}

pub fn map_find_entry(m: &Rc<RefCell<Map>>, key: &Value, depth: usize) -> Option<usize> {
    if depth > 100 {
        return None;
    }
    for (i, e) in m.borrow().entries.iter().enumerate() {
        if value_eq(&e.k, key, depth + 1) {
            return Some(i);
        }
    }
    None
}

pub fn map_put(m: &Rc<RefCell<Map>>, k: Value, v: Value) {
    if let Some(i) = map_find_entry(m, &k, 0) {
        m.borrow_mut().entries[i].v = v;
        return;
    }
    m.borrow_mut().entries.push(Entry { k, v });
}

/// Like map_put but for string keys given as &str.
pub fn map_put_str(m: &Rc<RefCell<Map>>, key: &str, v: Value) {
    let kb = key.as_bytes();
    for e in m.borrow_mut().entries.iter_mut() {
        if let Value::Str(k) = &e.k {
            if k.as_slice() == kb {
                e.v = v;
                return;
            }
        }
    }
    m.borrow_mut().entries.push(Entry {
        k: Value::str(kb),
        v,
    });
}

pub fn map_delete(m: &Rc<RefCell<Map>>, key: &Value) -> bool {
    if let Some(i) = map_find_entry(m, key, 0) {
        m.borrow_mut().entries.remove(i);
        return true;
    }
    false
}

pub fn env_new(parent: Option<Rc<Env>>) -> Rc<Env> {
    Rc::new(Env {
        parent,
        vars: RefCell::new(Vec::new()),
    })
}

pub fn env_find(e: &Rc<Env>, name: &str) -> Option<Value> {
    let mut cur = Some(e.clone());
    while let Some(env) = cur {
        for entry in env.vars.borrow().iter() {
            if let Value::Str(k) = &entry.k {
                if k.as_slice() == name.as_bytes() {
                    return Some(entry.v.clone());
                }
            }
        }
        cur = env.parent.clone();
    }
    None
}

pub fn env_define(e: &Rc<Env>, name: &str, v: Value) {
    {
        let vars = e.vars.borrow();
        for entry in vars.iter() {
            if let Value::Str(k) = &entry.k {
                if k.as_slice() == name.as_bytes() {
                    drop(vars);
                    e.vars.borrow_mut()
                        .iter_mut()
                        .find(|en| matches!(&en.k, Value::Str(kk) if kk.as_slice() == name.as_bytes()))
                        .unwrap()
                        .v = v;
                    return;
                }
            }
        }
    }
    e.vars
        .borrow_mut()
        .push(Entry {
            k: Value::str(name.as_bytes()),
            v,
        });
}

pub fn value_eq(a: &Value, b: &Value, depth: usize) -> bool {
    if depth > 100 {
        return true;
    }
    if a.is_num() && b.is_num() {
        if let (Value::Int(x), Value::Int(y)) = (a, b) {
            return x == y;
        }
        return a.as_f64() == b.as_f64();
    }
    match (a, b) {
        (Value::Nil, Value::Nil) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Int(x), Value::Int(y)) => x == y,
        (Value::Float(x), Value::Float(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::List(x), Value::List(y)) => {
            let xb = x.borrow();
            let yb = y.borrow();
            if xb.items.len() != yb.items.len() {
                return false;
            }
            xb.items
                .iter()
                .zip(yb.items.iter())
                .all(|(u, v)| value_eq(u, v, depth + 1))
        }
        (Value::Map(x), Value::Map(y)) => {
            let xb = x.borrow();
            let yb = y.borrow();
            if xb.entries.len() != yb.entries.len() {
                return false;
            }
            xb.entries.iter().all(|e| {
                map_find(y, &e.k, depth + 1)
                    .map(|v| value_eq(&e.v, &v, depth + 1))
                    .unwrap_or(false)
            })
        }
        (Value::Fn(x), Value::Fn(y)) => Rc::ptr_eq(x, y),
        (Value::Bound(x), Value::Bound(y)) => Rc::ptr_eq(x, y),
        _ => false,
    }
}

/// Format a float the way the C sb_float does: try precisions 15..=17 with
/// %g-style formatting (P significant digits, trailing zeros stripped,
/// scientific notation when exp < -4 or exp >= P) until one round-trips.
/// Appends ".0" when the result looks like an integer.
pub fn format_float(d: f64) -> String {
    if d.is_nan() {
        return "nan".to_string();
    }
    if d.is_infinite() {
        return if d < 0.0 { "-inf" } else { "inf" }.to_string();
    }
    for prec in 15..=17u32 {
        // Scientific notation with prec-1 digits after the point = prec sig digits.
        let sci = format!("{:.*e}", (prec - 1) as usize, d);
        let epos = match sci.find('e') {
            Some(p) => p,
            None => continue,
        };
        let exp: i32 = match sci[epos + 1..].parse() {
            Ok(e) => e,
            Err(_) => continue,
        };
        let use_sci = exp < -4 || exp >= prec as i32;
        let rendered = if use_sci {
            let mut mantissa = sci[..epos].to_string();
            while mantissa.ends_with('0') {
                mantissa.pop();
            }
            if mantissa.ends_with('.') {
                mantissa.pop();
            }
            let sign = if exp < 0 { "-" } else { "+" };
            format!("{}e{}{:02}", mantissa, sign, exp.abs())
        } else {
            let decimals = (prec as i32 - 1 - exp).max(0) as usize;
            let mut s = format!("{:.*}", decimals, d);
            if s.contains('.') {
                while s.ends_with('0') {
                    s.pop();
                }
                if s.ends_with('.') {
                    s.pop();
                }
            }
            s
        };
        if rendered.parse::<f64>() == Ok(d) {
            return ensure_decimal(rendered);
        }
    }
    ensure_decimal(format!("{}", d))
}

fn ensure_decimal(s: String) -> String {
    if !s.contains('.') && !s.contains('e') && !s.contains('E') && !s.contains("inf") && !s.contains("nan")
    {
        format!("{}.0", s)
    } else {
        s
    }
}

pub fn value_repr(v: &Value, repr: bool, depth: usize, out: &mut String) {
    if depth > 50 {
        out.push_str("...");
        return;
    }
    match v {
        Value::Nil => out.push_str("nil"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(i) => out.push_str(&i.to_string()),
        Value::Float(f) => out.push_str(&format_float(*f)),
        Value::Str(s) => {
            if repr {
                out.push('"');
                for &c in s.iter() {
                    match c {
                        b'\n' => out.push_str("\\n"),
                        b'\t' => out.push_str("\\t"),
                        b'\r' => out.push_str("\\r"),
                        0 => out.push_str("\\0"),
                        27 => out.push_str("\\e"),
                        b'"' => out.push_str("\\\""),
                        b'\\' => out.push_str("\\\\"),
                        c if c < 0x20 || c == 127 => {
                            out.push_str(&format!("\\u{:04x}", c));
                        }
                        c => out.push(c as char),
                    }
                }
                out.push('"');
            } else {
                out.push_str(&String::from_utf8_lossy(s));
            }
        }
        Value::List(l) => {
            out.push('[');
            for (i, item) in l.borrow().items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                value_repr(item, true, depth + 1, out);
            }
            out.push(']');
        }
        Value::Map(m) => {
            out.push('{');
            for (i, e) in m.borrow().entries.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                value_repr(&e.k, true, depth + 1, out);
                out.push_str(": ");
                value_repr(&e.v, true, depth + 1, out);
            }
            out.push('}');
        }
        Value::Fn(f) => {
            if let Some(name) = &f.name {
                out.push_str(&format!("<fn {}>", name));
            } else {
                out.push_str("<fn>");
            }
        }
        Value::Bound(b) => {
            out.push_str(&format!("<method {}>", b.borrow().name));
        }
    }
}

pub fn value_to_string(v: &Value, repr: bool) -> Value {
    let mut s = String::new();
    value_repr(v, repr, 0, &mut s);
    Value::str_from_string(s)
}

pub fn find_sub(hay: &[u8], ned: &[u8]) -> Option<usize> {
    if ned.is_empty() {
        return Some(0);
    }
    if ned.len() > hay.len() {
        return None;
    }
    hay.windows(ned.len()).position(|w| w == ned)
}

pub fn edit_distance(a: &str, b: &str) -> usize {
    let la = a.len();
    let lb = b.len();
    if la == 0 || lb == 0 {
        return la + lb;
    }
    if la > 31 || lb > 31 {
        return if a == b { 0 } else { 99 };
    }
    if la.abs_diff(lb) > 3 {
        return 99;
    }
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut dp = vec![vec![0usize; lb + 1]; la + 1];
    for i in 0..=la {
        dp[i][0] = i;
    }
    for j in 0..=lb {
        dp[0][j] = j;
    }
    for i in 1..=la {
        for j in 1..=lb {
            let cost = if ab[i - 1] == bb[j - 1] { 0 } else { 1 };
            let mut m = dp[i - 1][j] + 1;
            if dp[i][j - 1] + 1 < m {
                m = dp[i][j - 1] + 1;
            }
            if dp[i - 1][j - 1] + cost < m {
                m = dp[i - 1][j - 1] + cost;
            }
            if i > 1
                && j > 1
                && ab[i - 1] == bb[j - 2]
                && ab[i - 2] == bb[j - 1]
                && dp[i - 2][j - 2] + 1 < m
            {
                m = dp[i - 2][j - 2] + 1;
            }
            dp[i][j] = m;
        }
    }
    dp[la][lb]
}
