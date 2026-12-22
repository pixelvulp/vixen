use std::cell::RefCell;
use std::rc::Rc;

use crate::parser::{node, Node, NodeKind};
use crate::value::{
    env_define, env_find, env_new, find_sub, list_push, map_find, map_put, value_eq, value_repr,
    vix_err_hint, Env, FnObj, List, Map, Value, VixErr, MAX_DEPTH,
};
use crate::lexer::TokType;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ES {
    Ok,
    Return,
    Break,
    Continue,
}

pub struct Vm {
    pub globals: Rc<Env>,
    pub file: String,
    pub line: i32,
    pub depth: usize,
    pub ret: Value,
    pub imports: Rc<RefCell<Map>>,
    pub istack: Vec<String>,
    /// Interned single-byte strings, so string indexing and one-char
    /// slicing don't allocate. Indexed by byte value.
    pub chars: Vec<Rc<Vec<u8>>>,
}

impl Vm {
    pub fn new() -> Vm {
        let chars = (0..=255u8).map(|b| Rc::new(vec![b])).collect();
        Vm {
            globals: env_new(None),
            file: String::new(),
            line: 1,
            depth: 0,
            ret: Value::Nil,
            imports: Rc::new(RefCell::new(Map { entries: Vec::new() })),
            istack: Vec::new(),
            chars,
        }
    }

    pub fn char_str(&self, b: u8) -> Value {
        Value::Str(self.chars[b as usize].clone())
    }

    pub fn err(&self, line: i32, msg: String) -> ! {
        vix_err_hint(if line <= 0 { self.line } else { line }, msg, String::new())
    }

    pub fn err_hint(&self, line: i32, msg: String, hint: String) -> ! {
        vix_err_hint(if line <= 0 { self.line } else { line }, msg, hint)
    }
}

pub fn vtype_name(v: &Value) -> &'static str {
    v.type_tag()
}

fn truthy(v: &Value) -> bool {
    v.truthy()
}

pub fn assign_combine(vm: &mut Vm, op: TokType, old: Value, rhs: Value, line: i32) -> Value {
    match op {
        TokType::Assign => rhs,
        TokType::PlusEq => binop(vm, TokType::Plus, old, rhs, line),
        TokType::MinusEq => binop(vm, TokType::Minus, old, rhs, line),
        TokType::StarEq => binop(vm, TokType::Star, old, rhs, line),
        TokType::SlashEq => binop(vm, TokType::Slash, old, rhs, line),
        TokType::PercentEq => binop(vm, TokType::Percent, old, rhs, line),
        _ => vm.err(line, "internal: bad assign op".to_string()),
    }
}

pub fn binop(vm: &mut Vm, op: TokType, a: Value, b: Value, line: i32) -> Value {
    if op == TokType::And {
        return Value::bool(truthy(&a) && truthy(&b));
    }
    if op == TokType::Or {
        return Value::bool(truthy(&a) || truthy(&b));
    }
    if op == TokType::In {
        if let Value::List(l) = &b {
            for item in &l.borrow().items {
                if value_eq(item, &a, 0) {
                    return Value::bool(true);
                }
            }
            return Value::bool(false);
        }
        if let Value::Str(x) = &b {
            if !matches!(a, Value::Str(_)) {
                vm.err(
                    line,
                    format!(
                        "'in' on a string expects a string on the left, got {}",
                        vtype_name(&a)
                    ),
                );
            }
            let needle = a.as_str_bytes();
            return Value::bool(find_sub(x, &needle).is_some());
        }
        if let Value::Map(m) = &b {
            return Value::bool(map_find(m, &a, 0).is_some());
        }
        vm.err(
            line,
            format!(
                "'in' works with lists, strings and maps on the right, not {}",
                vtype_name(&b)
            ),
        );
    }
    if op == TokType::Eq {
        return Value::bool(value_eq(&a, &b, 0));
    }
    if op == TokType::Neq {
        return Value::bool(!value_eq(&a, &b, 0));
    }
    if op == TokType::Plus {
        if a.is_num() && b.is_num() {
            if let (Value::Int(x), Value::Int(y)) = (&a, &b) {
                return match x.checked_add(*y) {
                    Some(r) => Value::int(r),
                    None => vm.err(line, "integer overflow".to_string()),
                };
            }
            return Value::float(a.as_f64() + b.as_f64());
        }
        if let (Value::Str(x), Value::Str(y)) = (&a, &b) {
            let mut buf = Vec::with_capacity(x.len() + y.len());
            buf.extend_from_slice(x);
            buf.extend_from_slice(y);
            return Value::Str(Rc::new(buf));
        }
        if let (Value::List(x), Value::List(y)) = (&a, &b) {
            let l = Value::list();
            if let Value::List(lr) = &l {
                for item in &x.borrow().items {
                    list_push(lr, item.clone());
                }
                for item in &y.borrow().items {
                    list_push(lr, item.clone());
                }
            }
            return l;
        }
        if (matches!(a, Value::Str(_)) && b.is_num()) || (a.is_num() && matches!(b, Value::Str(_))) {
            vm.err_hint(
                line,
                format!(
                    "cannot add {} and {} (use str() to convert)",
                    vtype_name(&a),
                    vtype_name(&b)
                ),
                "to join text and numbers, convert first: \"n = \" + str(n)".to_string(),
            );
        }
        vm.err(
            line,
            format!(
                "cannot add {} and {} (use str() to convert)",
                vtype_name(&a),
                vtype_name(&b)
            ),
        );
    }
    if matches!(op, TokType::Lt | TokType::Le | TokType::Gt | TokType::Ge) {
        if let (Value::Str(x), Value::Str(y)) = (&a, &b) {
            let c = x.cmp(y);
            return Value::bool(match op {
                TokType::Lt => c == std::cmp::Ordering::Less,
                TokType::Le => c != std::cmp::Ordering::Greater,
                TokType::Gt => c == std::cmp::Ordering::Greater,
                TokType::Ge => c != std::cmp::Ordering::Less,
                _ => unreachable!(),
            });
        }
        if a.is_num() && b.is_num() {
            if let (Value::Int(x), Value::Int(y)) = (&a, &b) {
                return Value::bool(match op {
                    TokType::Lt => x < y,
                    TokType::Le => x <= y,
                    TokType::Gt => x > y,
                    TokType::Ge => x >= y,
                    _ => unreachable!(),
                });
            }
            let x = a.as_f64();
            let y = b.as_f64();
            return Value::bool(match op {
                TokType::Lt => x < y,
                TokType::Le => x <= y,
                TokType::Gt => x > y,
                TokType::Ge => x >= y,
                _ => unreachable!(),
            });
        }
        vm.err(
            line,
            format!(
                "cannot compare {} and {} with an ordering operator — compare values of the same type",
                vtype_name(&a),
                vtype_name(&b)
            ),
        );
    }
    if a.is_num() && b.is_num() {
        match op {
            TokType::Minus => {
                if let (Value::Int(x), Value::Int(y)) = (&a, &b) {
                    return match x.checked_sub(*y) {
                        Some(r) => Value::int(r),
                        None => vm.err(line, "integer overflow".to_string()),
                    };
                }
                return Value::float(a.as_f64() - b.as_f64());
            }
            TokType::Star => {
                if let (Value::Int(x), Value::Int(y)) = (&a, &b) {
                    return match x.checked_mul(*y) {
                        Some(r) => Value::int(r),
                        None => vm.err(line, "integer overflow".to_string()),
                    };
                }
                return Value::float(a.as_f64() * b.as_f64());
            }
            TokType::Slash => {
                let d = b.as_f64();
                if d == 0.0 {
                    vm.err_hint(
                        line,
                        "division by zero".to_string(),
                        "check the denominator — foxes never divide by zero".to_string(),
                    );
                }
                return Value::float(a.as_f64() / d);
            }
            TokType::Percent => {
                if let (Value::Int(x), Value::Int(y)) = (&a, &b) {
                    if *y == 0 {
                        vm.err_hint(
                            line,
                            "division by zero".to_string(),
                            "check the denominator — foxes never divide by zero".to_string(),
                        );
                    }
                    return Value::int(x % y);
                }
                return Value::float(a.as_f64() % b.as_f64());
            }
            _ => {}
        }
    }
    vm.err(
        line,
        format!(
            "cannot apply operator to {} and {}",
            vtype_name(&a),
            vtype_name(&b)
        ),
    );
}

pub fn eval_node(vm: &mut Vm, n: &Rc<Node>, env: &Rc<Env>) -> Value {
    vm.line = n.line;
    match n.kind {
        NodeKind::Nop => Value::Nil,
        NodeKind::Lit => n.lit.clone(),
        NodeKind::Ident => {
            let name = n.name.as_deref().unwrap_or("");
            match env_find(env, name) {
                Some(v) => v,
                None => {
                    let hint = hint_name(vm, name, env);
                    vm.err_hint(
                        n.line,
                        format!(
                            "undefined variable '{}' (declare it with: let {} = ...)",
                            name, name
                        ),
                        hint,
                    );
                }
            }
        }
        NodeKind::List => {
            let l = Value::list();
            if let Value::List(lr) = &l {
                for k in &n.kids {
                    let v = eval_node(vm, k, env);
                    list_push(lr, v);
                }
            }
            l
        }
        NodeKind::Map => {
            let m = Value::map();
            if let Value::Map(mr) = &m {
                let mut i = 0;
                while i + 1 < n.kids.len() {
                    let k = eval_node(vm, &n.kids[i], env);
                    let v = eval_node(vm, &n.kids[i + 1], env);
                    map_put(mr, k, v);
                    i += 2;
                }
            }
            m
        }
        NodeKind::Fn => {
            let f = FnObj {
                name: None,
                params: n.params.clone(),
                body: n.kids[0].clone(),
                env: env.clone(),
            };
            Value::Fn(Rc::new(f))
        }
        NodeKind::Range => {
            let a = eval_node(vm, &n.kids[0], env);
            let b = eval_node(vm, &n.kids[1], env);
            let (ai, bi) = match (&a, &b) {
                (Value::Int(x), Value::Int(y)) => (*x, *y),
                _ => vm.err(n.line, "range bounds must be ints".to_string()),
            };
            let mut step: i64 = 1;
            if n.kids.len() > 2 {
                let s = eval_node(vm, &n.kids[2], env);
                match s {
                    Value::Int(si) => step = si,
                    _ => vm.err(n.line, "range step must be an int".to_string()),
                }
            }
            if step == 0 {
                vm.err(n.line, "range step cannot be 0".to_string());
            }
            let l = Value::list();
            if let Value::List(lr) = &l {
                let mut i = ai;
                while if step > 0 { i < bi } else { i > bi } {
                    list_push(lr, Value::int(i));
                    i += step;
                }
            }
            l
        }
        NodeKind::UnOp => {
            let v = eval_node(vm, &n.kids[0], env);
            if n.op == TokType::Not {
                return Value::bool(!truthy(&v));
            }
            match v {
                Value::Int(i) => match i.checked_neg() {
                    Some(r) => Value::int(r),
                    None => vm.err(n.line, "integer overflow".to_string()),
                },
                Value::Float(f) => Value::float(-f),
                _ => vm.err(
                    n.line,
                    format!("cannot negate {}", vtype_name(&v)),
                ),
            }
        }
        NodeKind::BinOp => {
            let op = n.op;
            let a = eval_node(vm, &n.kids[0], env);
            if op == TokType::And && !truthy(&a) {
                return Value::bool(false);
            }
            if op == TokType::Or && truthy(&a) {
                return Value::bool(true);
            }
            if op == TokType::Pipe {
                return eval_pipe(vm, a, &n.kids[1], env);
            }
            let b = eval_node(vm, &n.kids[1], env);
            binop(vm, op, a, b, n.line)
        }
        NodeKind::Index => {
            let obj = eval_node(vm, &n.kids[0], env);
            let idx = eval_node(vm, &n.kids[1], env);
            match &obj {
                Value::List(l) => {
                    let i = match idx {
                        Value::Int(i) => i,
                        _ => vm.err(
                            n.line,
                            format!(
                                "list index must be an int, got {}",
                                vtype_name(&idx)
                            ),
                        ),
                    };
                    let items = l.borrow();
                    let count = items.items.len() as i64;
                    let mut ii = i;
                    if ii < 0 {
                        ii += count;
                    }
                    if ii < 0 || ii >= count {
                        let hint = if ii == count {
                            "lists start at 0 — the last item is l[-1]".to_string()
                        } else {
                            format!("valid indexes are 0..{} and -1..-{}", count - 1, count)
                        };
                        vm.err_hint(
                            n.line,
                            format!("list index {} out of range (length {})", i, count),
                            hint,
                        );
                    }
                    items.items[ii as usize].clone()
                }
                Value::Str(s) => {
                    let i = match idx {
                        Value::Int(i) => i,
                        _ => vm.err(
                            n.line,
                            format!(
                                "string index must be an int, got {}",
                                vtype_name(&idx)
                            ),
                        ),
                    };
                    let count = s.len() as i64;
                    let mut ii = i;
                    if ii < 0 {
                        ii += count;
                    }
                    if ii < 0 || ii >= count {
                        let hint = if ii == count {
                            "strings start at 0 — the last character is s[-1]".to_string()
                        } else {
                            String::new()
                        };
                        vm.err_hint(
                            n.line,
                            format!("string index {} out of range (length {})", i, count),
                            hint,
                        );
                    }
                    vm.char_str(s[ii as usize])
                }
                Value::Map(m) => match map_find(m, &idx, 0) {
                    Some(v) => v,
                    None => {
                        let mut kb = String::new();
                        value_repr(&idx, true, 0, &mut kb);
                        vm.err(n.line, format!("map has no key {}", kb));
                    }
                },
                _ => vm.err(
                    n.line,
                    format!("cannot index {}", vtype_name(&obj)),
                ),
            }
        }
        NodeKind::Dot => {
            let obj = eval_node(vm, &n.kids[0], env);
            let name = n.name.as_deref().unwrap_or("");
            if let Value::Map(m) = &obj {
                if let Some(v) = crate::value::map_find_str(m, name) {
                    return v;
                }
            }
            if matches!(obj, Value::Str(_) | Value::List(_) | Value::Map(_)) {
                if let Some(b) = env_find(&vm.globals, name) {
                    if matches!(b, Value::Bound(_) | Value::Fn(_)) {
                        let nb = match b {
                            Value::Bound(bb) => {
                                let orig = bb.borrow();
                                crate::value::Bound {
                                    fn_ptr: orig.fn_ptr,
                                    closure: orig.closure.clone(),
                                    self_val: obj.clone(),
                                    name: orig.name.clone(),
                                    method: true,
                                }
                            }
                            Value::Fn(_) => crate::value::Bound {
                                fn_ptr: None,
                                closure: b.clone(),
                                self_val: obj.clone(),
                                name: name.to_string(),
                                method: true,
                            },
                            _ => unreachable!(),
                        };
                        return Value::Bound(Rc::new(RefCell::new(nb)));
                    }
                }
                if let Value::Map(m) = &obj {
                    let hint = hint_map_key(m, name);
                    vm.err_hint(n.line, format!("map has no field '{}'", name), hint);
                }
                let hint = hint_name(vm, name, &vm.globals);
                vm.err_hint(
                    n.line,
                    format!("value of type {} has no method '{}'", vtype_name(&obj), name),
                    hint,
                );
            }
            vm.err(
                n.line,
                format!(
                    "value of type {} has no field or method '{}'",
                    vtype_name(&obj),
                    name
                ),
            );
        }
        NodeKind::Call => {
            let callee = eval_node(vm, &n.kids[0], env);
            let argc = n.kids.len() - 1;
            let mut args = Vec::with_capacity(argc);
            for i in 0..argc {
                args.push(eval_node(vm, &n.kids[i + 1], env));
            }
            vm.line = n.line;
            call_value(vm, callee, args)
        }
        NodeKind::Assign => {
            let target = n.kids[0].clone();
            let mut rhs = eval_node(vm, &n.kids[1], env);
            match target.kind {
                NodeKind::Ident => {
                    let name = target.name.as_deref().unwrap_or("");
                    if n.op != TokType::Assign {
                        match env_find(env, name) {
                            Some(old) => {
                                rhs = assign_combine(vm, n.op, old, rhs, n.line);
                            }
                            None => {
                                vm.err(n.line, format!("undefined variable '{}'", name));
                            }
                        }
                    }
                    // env assignment: find the env layer that holds it
                    if !env_assign(env, name, rhs.clone()) {
                        vm.err_hint(
                            n.line,
                            format!(
                                "undefined variable '{}' (declare it with: let {} = ...)",
                                name, name
                            ),
                            String::new(),
                        );
                    }
                    rhs
                }
                NodeKind::Index => {
                    let obj = eval_node(vm, &target.kids[0], env);
                    let idx = eval_node(vm, &target.kids[1], env);
                    match &obj {
                        Value::List(l) => {
                            let i = match idx {
                                Value::Int(i) => i,
                                _ => vm.err(n.line, "list index must be an int".to_string()),
                            };
                            let count = l.borrow().items.len() as i64;
                            let mut ii = i;
                            if ii < 0 {
                                ii += count;
                            }
                            if ii < 0 || ii > count {
                                vm.err(
                                    n.line,
                                    format!("list index {} out of range (length {})", i, count),
                                );
                            }
                            if n.op != TokType::Assign {
                                if ii == count {
                                    vm.err(
                                        n.line,
                                        format!(
                                            "list index {} out of range (length {})",
                                            i, count
                                        ),
                                    );
                                }
                                let old = l.borrow().items[ii as usize].clone();
                                rhs = assign_combine(vm, n.op, old, rhs, n.line);
                            }
                            if ii == count {
                                list_push(l, rhs.clone());
                            } else {
                                l.borrow_mut().items[ii as usize] = rhs.clone();
                            }
                            rhs
                        }
                        Value::Map(m) => {
                            if n.op != TokType::Assign {
                                let old = map_find(m, &idx, 0).unwrap_or(Value::Nil);
                                rhs = assign_combine(vm, n.op, old, rhs, n.line);
                            }
                            map_put(m, idx, rhs.clone());
                            rhs
                        }
                        Value::Str(_) => vm.err(
                            n.line,
                            "strings are immutable; build a new one with + or slice()".to_string(),
                        ),
                        _ => vm.err(
                            n.line,
                            format!("cannot assign into {}", vtype_name(&obj)),
                        ),
                    }
                }
                NodeKind::Dot => {
                    let obj = eval_node(vm, &target.kids[0], env);
                    let name = target.name.as_deref().unwrap_or("");
                    if !matches!(obj, Value::Map(_)) {
                        vm.err(
                            n.line,
                            format!(
                                "cannot set field '{}' on {}",
                                name,
                                vtype_name(&obj)
                            ),
                        );
                    }
                    if let Value::Map(m) = &obj {
                        if n.op != TokType::Assign {
                            let old = crate::value::map_find_str(m, name).unwrap_or(Value::Nil);
                            rhs = assign_combine(vm, n.op, old, rhs, n.line);
                        }
                        crate::value::map_put_str(m, name, rhs.clone());
                        rhs
                    } else {
                        unreachable!()
                    }
                }
                _ => vm.err(n.line, "invalid assignment target".to_string()),
            }
        }
        NodeKind::ExprStmt => eval_node(vm, &n.kids[0], env),
        _ => vm.err(n.line, format!("internal: unknown expression kind {:?}", n.kind)),
    }
}

/// Assign to an existing variable in the env chain. Returns false if undefined.
fn env_assign(env: &Rc<Env>, name: &str, v: Value) -> bool {
    let mut cur = Some(env.clone());
    while let Some(e) = cur {
        let mut found = false;
        {
            let vars = e.vars.borrow();
            for entry in vars.iter() {
                if let Value::Str(k) = &entry.k {
                    if k.as_slice() == name.as_bytes() {
                        found = true;
                        break;
                    }
                }
            }
        }
        if found {
            let mut vars = e.vars.borrow_mut();
            for entry in vars.iter_mut() {
                if let Value::Str(k) = &entry.k {
                    if k.as_slice() == name.as_bytes() {
                        entry.v = v;
                        return true;
                    }
                }
            }
        }
        cur = e.parent.clone();
    }
    false
}

pub fn call_value(vm: &mut Vm, callee: Value, args: Vec<Value>) -> Value {
    match callee {
        Value::Bound(b) => {
            let bb = b.borrow();
            if bb.method {
                let mut args2 = Vec::with_capacity(args.len() + 1);
                args2.push(bb.self_val.clone());
                args2.extend(args);
                let argc = args2.len();
                drop(bb);
                if let Some(f) = b.borrow().fn_ptr {
                    return f(vm, &args2);
                }
                let closure = b.borrow().closure.clone();
                let _ = argc;
                call_value(vm, closure, args2)
            } else if let Some(f) = bb.fn_ptr {
                f(vm, &args)
            } else {
                vm.err(vm.line, "internal: bound without fn".to_string())
            }
        }
        Value::Fn(f) => {
            if args.len() != f.params.len() {
                let msg = if let Some(name) = &f.name {
                    format!(
                        "{}() expects {} argument{}, got {}",
                        name,
                        f.params.len(),
                        if f.params.len() == 1 { "" } else { "s" },
                        args.len()
                    )
                } else {
                    format!(
                        "function expects {} argument{}, got {}",
                        f.params.len(),
                        if f.params.len() == 1 { "" } else { "s" },
                        args.len()
                    )
                };
                vm.err(vm.line, msg);
            }
            let e = env_new(Some(f.env.clone()));
            for (i, pname) in f.params.iter().enumerate() {
                env_define(&e, pname, args[i].clone());
            }
            if vm.depth >= MAX_DEPTH {
                vm.err(vm.line, "too much recursion".to_string());
            }
            vm.depth += 1;
            let st = exec_node(vm, &f.body, &e);
            vm.depth -= 1;
            if st == ES::Return {
                let r = vm.ret.clone();
                vm.ret = Value::Nil;
                return r;
            }
            Value::Nil
        }
        Value::Nil => vm.err_hint(
            vm.line,
            "nil is not callable".to_string(),
            "nil can't be called — maybe the function forgot its return".to_string(),
        ),
        Value::Str(_) => vm.err_hint(
            vm.line,
            "str is not callable".to_string(),
            "strings can't be called — for shell commands use run(\"...\")".to_string(),
        ),
        Value::Int(_) | Value::Float(_) => vm.err_hint(
            vm.line,
            format!("{} is not callable", vtype_name(&callee)),
            "numbers can't be called — did you mean to compare with == ?".to_string(),
        ),
        _ => vm.err(
            vm.line,
            format!("{} is not callable", vtype_name(&callee)),
        ),
    }
}

pub fn pipe_input(vm: &mut Vm, a: Value) -> Value {
    if let Value::Str(_) = a {
        return a;
    }
    if let Value::Map(m) = &a {
        if let Some(out) = map_find(m, &Value::str(b"out"), 0) {
            if matches!(out, Value::Str(_)) {
                return out;
            }
        }
    }
    vm.err(
        vm.line,
        format!(
            "pipes carry text — pipe r.out from a run() result, not a {}",
            vtype_name(&a)
        ),
    );
}

pub fn eval_pipe(vm: &mut Vm, a: Value, right: &Rc<Node>, env: &Rc<Env>) -> Value {
    let mut a = a;
    if let Value::Map(m) = &a {
        if let Some(out) = map_find(m, &Value::str(b"out"), 0) {
            a = out;
        }
    }
    if right.kind == NodeKind::Call && right.kids[0].kind == NodeKind::Ident {
        let nm = right.kids[0].name.as_deref().unwrap_or("");
        if let Some(cand) = env_find(env, nm) {
            if let Value::Bound(b) = &cand {
                let is_run_exec = {
                    let bb = b.borrow();
                    bb.fn_ptr
                        .map(|f| {
                            std::ptr::fn_addr_eq(f, crate::builtins::b_run as crate::value::BuiltinFn)
                                || std::ptr::fn_addr_eq(
                                    f,
                                    crate::builtins::b_exec as crate::value::BuiltinFn,
                                )
                        })
                        .unwrap_or(false)
                };
                if is_run_exec {
                    let argc = right.kids.len() - 1;
                    let mut args = Vec::with_capacity(argc + 1);
                    for i in 0..argc {
                        args.push(eval_node(vm, &right.kids[i + 1], env));
                    }
                    args.push(pipe_input(vm, a));
                    vm.line = right.line;
                    let f = b.borrow().fn_ptr.unwrap();
                    return f(vm, &args);
                }
            }
            let argc = right.kids.len() - 1;
            let mut args = Vec::with_capacity(argc + 1);
            args.push(a);
            for i in 0..argc {
                args.push(eval_node(vm, &right.kids[i + 1], env));
            }
            vm.line = right.line;
            return call_value(vm, cand, args);
        }
        let hint = hint_name(vm, nm, env);
        vm.err_hint(right.line, format!("undefined variable '{}'", nm), hint);
    }
    let f = eval_node(vm, right, env);
    if !matches!(f, Value::Fn(_) | Value::Bound(_)) {
        vm.err(
            right.line,
            format!(
                "the right side of '|' must be a function or command call, got {}",
                vtype_name(&f)
            ),
        );
    }
    call_value(vm, f, vec![a])
}

pub fn hint_name(vm: &Vm, name: &str, env: &Rc<Env>) -> String {
    let _ = vm;
    let mut best = String::new();
    let mut bestd = 99usize;
    let mut bestkw = String::new();
    let mut bestkwd = 99usize;
    let mut cur = Some(env.clone());
    while let Some(e) = cur {
        for entry in e.vars.borrow().iter() {
            if let Value::Str(k) = &entry.k {
                let ks = String::from_utf8_lossy(k).into_owned();
                let d = crate::value::edit_distance(name, &ks);
                if d < bestd {
                    bestd = d;
                    best = ks;
                }
            }
        }
        cur = e.parent.clone();
    }
    for (kw, _) in crate::lexer::keywords() {
        let d = crate::value::edit_distance(name, kw);
        if d < bestkwd {
            bestkwd = d;
            bestkw = kw.to_string();
        }
    }
    if !bestkw.is_empty() && bestkwd <= 2 && bestkwd < bestd {
        format!("did you mean the keyword '{}'?", bestkw)
    } else if !best.is_empty() && bestd <= 3 && bestd <= 2 + name.len() / 4 {
        format!("did you mean '{}'?", best)
    } else {
        String::new()
    }
}

pub fn hint_map_key(m: &Rc<RefCell<Map>>, name: &str) -> String {
    let mut best = String::new();
    let mut bestd = 99usize;
    let mut all = String::new();
    let mut count = 0;
    for e in m.borrow().entries.iter() {
        if count >= 8 {
            break;
        }
        if let Value::Str(k) = &e.k {
            let ks = String::from_utf8_lossy(k).into_owned();
            let d = crate::value::edit_distance(name, &ks);
            if d < bestd {
                bestd = d;
                best = ks.clone();
            }
            if count > 0 {
                all.push_str(", ");
            }
            all.push_str(&ks);
            count += 1;
        }
    }
    if !best.is_empty() && bestd <= 3 && bestd <= 2 + name.len() / 4 {
        format!("did you mean '{}'?", best)
    } else if count > 0 {
        format!("this map has: {}", all)
    } else {
        String::new()
    }
}

pub fn read_file_into(vm: &mut Vm, path: &str) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => vm.err_hint(
            vm.line,
            format!("import: cannot open '{}': {}", path, e),
            "check the path — imports are relative to the importing script's folder".to_string(),
        ),
    }
}

pub fn import_resolve(vm: &mut Vm, path: &str) -> String {
    if path.starts_with('/') {
        if std::path::Path::new(path).exists() {
            return path.to_string();
        }
        vm.err_hint(
            vm.line,
            format!("import: cannot find '{}'", path),
            "check the path — imports are relative to the importing script's folder".to_string(),
        );
    }
    let f = vm.file.clone();
    if !f.is_empty() && f != "<repl>" && f != "-e" {
        if let Some(slash) = f.rfind('/') {
            let dir = &f[..slash];
            let p = format!("{}/{}", dir, path);
            if std::path::Path::new(&p).exists() {
                return p;
            }
        }
    }
    if std::path::Path::new(path).exists() {
        return path.to_string();
    }
    if let Ok(cwd) = std::env::current_dir() {
        let p = cwd.join(path);
        if p.exists() {
            return p.to_string_lossy().into_owned();
        }
    }
    vm.err_hint(
        vm.line,
        format!("import: cannot find '{}'", path),
        "check the path — imports are relative to the importing script's folder".to_string(),
    );
}

pub fn import_stem(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    let stem = match base.rfind('.') {
        Some(dot) if dot > 0 => &base[..dot],
        _ => base,
    };
    let mut out = String::new();
    let first = stem.chars().next().unwrap_or('m');
    if first.is_ascii_digit() {
        out.push('_');
    }
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push_str("m_");
    }
    out
}

pub fn exec_node(vm: &mut Vm, n: &Rc<Node>, env: &Rc<Env>) -> ES {
    vm.line = n.line;
    match n.kind {
        NodeKind::Nop => ES::Ok,
        NodeKind::Block => {
            let benv = env_new(Some(env.clone()));
            for k in &n.kids {
                let st = exec_node(vm, k, &benv);
                if st != ES::Ok {
                    return st;
                }
            }
            ES::Ok
        }
        NodeKind::Let => {
            let v = if !n.kids.is_empty() {
                eval_node(vm, &n.kids[0], env)
            } else {
                Value::Nil
            };
            let name = n.name.as_deref().unwrap_or("");
            env_define(env, name, v);
            ES::Ok
        }
        NodeKind::FnDecl => {
            let name = n.name.clone().unwrap_or_default();
            let f = FnObj {
                name: Some(name.clone()),
                params: n.params.clone(),
                body: n.kids[0].clone(),
                env: env.clone(),
            };
            env_define(env, &name, Value::Fn(Rc::new(f)));
            ES::Ok
        }
        NodeKind::If => {
            let c = eval_node(vm, &n.kids[0], env);
            if truthy(&c) {
                return exec_node(vm, &n.kids[1], env);
            }
            if n.kids.len() > 2 {
                return exec_node(vm, &n.kids[2], env);
            }
            ES::Ok
        }
        NodeKind::While => {
            loop {
                let c = eval_node(vm, &n.kids[0], env);
                if !truthy(&c) {
                    break;
                }
                let st = exec_node(vm, &n.kids[1], env);
                if st == ES::Return {
                    return ES::Return;
                }
                if st == ES::Break {
                    break;
                }
            }
            ES::Ok
        }
        NodeKind::For => {
            let iter = n.kids[0].clone();
            let body = n.kids[1].clone();
            let name = n.name.clone().unwrap_or_default();
            let name2 = n.name2.clone();
            if iter.kind == NodeKind::Range {
                let a = eval_node(vm, &iter.kids[0], env);
                let b = eval_node(vm, &iter.kids[1], env);
                let (ai, bi) = match (&a, &b) {
                    (Value::Int(x), Value::Int(y)) => (*x, *y),
                    _ => vm.err(n.line, "range bounds must be ints".to_string()),
                };
                let mut step: i64 = 1;
                if iter.kids.len() > 2 {
                    let s = eval_node(vm, &iter.kids[2], env);
                    match s {
                        Value::Int(si) => step = si,
                        _ => vm.err(n.line, "range step must be an int".to_string()),
                    }
                }
                if step == 0 {
                    vm.err(n.line, "range step cannot be 0".to_string());
                }
                let mut i = ai;
                while if step > 0 { i < bi } else { i > bi } {
                    let fe = env_new(Some(env.clone()));
                    env_define(&fe, &name, Value::int(i));
                    let st = exec_node(vm, &body, &fe);
                    if st == ES::Return {
                        return ES::Return;
                    }
                    if st == ES::Break {
                        break;
                    }
                    i += step;
                }
                return ES::Ok;
            }
            let coll = eval_node(vm, &iter, env);
            match coll {
                Value::List(l) => {
                    let count = l.borrow().items.len();
                    for i in 0..count {
                        let item = l.borrow().items[i].clone();
                        let fe = env_new(Some(env.clone()));
                        env_define(&fe, &name, item);
                        if let Some(n2) = &name2 {
                            env_define(&fe, n2, Value::int(i as i64));
                        }
                        let st = exec_node(vm, &body, &fe);
                        if st == ES::Return {
                            return ES::Return;
                        }
                        if st == ES::Break {
                            break;
                        }
                    }
                    ES::Ok
                }
                Value::Str(s) => {
                    for (i, &c) in s.iter().enumerate() {
                        let fe = env_new(Some(env.clone()));
                        env_define(&fe, &name, vm.char_str(c));
                        if let Some(n2) = &name2 {
                            env_define(&fe, n2, Value::int(i as i64));
                        }
                        let st = exec_node(vm, &body, &fe);
                        if st == ES::Return {
                            return ES::Return;
                        }
                        if st == ES::Break {
                            break;
                        }
                    }
                    ES::Ok
                }
                Value::Map(m) => {
                    let count = m.borrow().entries.len();
                    for i in 0..count {
                        let (k, v) = {
                            let entries = m.borrow();
                            (entries.entries[i].k.clone(), entries.entries[i].v.clone())
                        };
                        let fe = env_new(Some(env.clone()));
                        env_define(&fe, &name, k);
                        if let Some(n2) = &name2 {
                            env_define(&fe, n2, v);
                        }
                        let st = exec_node(vm, &body, &fe);
                        if st == ES::Return {
                            return ES::Return;
                        }
                        if st == ES::Break {
                            break;
                        }
                    }
                    ES::Ok
                }
                _ => vm.err(
                    n.line,
                    format!("cannot iterate over {}", vtype_name(&coll)),
                ),
            }
        }
        NodeKind::Return => {
            vm.ret = if !n.kids.is_empty() {
                eval_node(vm, &n.kids[0], env)
            } else {
                Value::Nil
            };
            ES::Return
        }
        NodeKind::Break => ES::Break,
        NodeKind::Continue => ES::Continue,
        NodeKind::Import => {
            let pv = eval_node(vm, &n.kids[0], env);
            let path = match pv {
                Value::Str(s) => String::from_utf8_lossy(&s).into_owned(),
                _ => {
                    vm.err_hint(
                        n.line,
                        format!(
                            "import expects a string path, got {}",
                            vtype_name(&pv)
                        ),
                        "import reads: import \"tools.vix\" as tools".to_string(),
                    );
                }
            };
            let resolved = import_resolve(vm, &path);
            let cached = map_find(&vm.imports, &Value::str(resolved.as_bytes()), 0);
            let exports: Value;
            if let Some(c) = cached {
                exports = c;
            } else {
                for stacked in &vm.istack {
                    if *stacked == resolved {
                        vm.err(n.line, format!("circular import of '{}'", resolved));
                    }
                }
                if vm.istack.len() >= 32 {
                    vm.err(n.line, "imports nested too deeply".to_string());
                }
                let src = read_file_into(vm, &resolved);
                vm.istack.push(resolved.clone());
                let savefile = vm.file.clone();
                let saveline = vm.line;
                vm.file = resolved.clone();
                let src_str = String::from_utf8_lossy(&src).into_owned();
                let prog = crate::parser::parse_program(&src_str);
                let menv = env_new(Some(vm.globals.clone()));
                for k in &prog.kids {
                    let st = exec_node(vm, k, &menv);
                    if st != ES::Ok {
                        break;
                    }
                }
                vm.file = savefile;
                vm.line = saveline;
                vm.istack.pop();
                exports = Value::Map(Rc::new(RefCell::new(Map {
                    entries: menv.vars.borrow().clone(),
                })));
                map_put(
                    &vm.imports,
                    Value::str(resolved.as_bytes()),
                    exports.clone(),
                );
            }
            let name = n
                .name
                .clone()
                .unwrap_or_else(|| import_stem(&resolved));
            env_define(env, &name, exports);
            ES::Ok
        }
        NodeKind::ExprStmt | NodeKind::Assign => {
            eval_node(vm, n, env);
            ES::Ok
        }
        _ => vm.err(n.line, format!("internal: unknown statement kind {:?}", n.kind)),
    }
}

pub fn _unused(_: VixErr) {}
pub fn _unused2(_: &List) {}
pub fn _unused3(_: &Rc<Node>) {
    let _ = node(NodeKind::Nop, 0);
}
