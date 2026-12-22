use std::rc::Rc;

use crate::lexer::{lex, match_brace, unescape_string, Token, TokType};
use crate::value::{vix_err_hint, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    Nop,
    Block,
    Let,
    FnDecl,
    If,
    While,
    For,
    Return,
    Break,
    Continue,
    ExprStmt,
    Assign,
    Import,
    Lit,
    Ident,
    List,
    Map,
    BinOp,
    UnOp,
    Call,
    Index,
    Dot,
    Fn,
    Range,
}

pub struct Node {
    pub kind: NodeKind,
    pub line: i32,
    pub op: TokType,
    pub lit: Value,
    pub name: Option<String>,
    pub name2: Option<String>,
    pub kids: Vec<Rc<Node>>,
    pub params: Vec<String>,
}

impl Node {
    pub fn new(kind: NodeKind, line: i32) -> Node {
        Node {
            kind,
            line,
            op: TokType::Eof,
            lit: Value::Nil,
            name: None,
            name2: None,
            kids: Vec::new(),
            params: Vec::new(),
        }
    }
}

pub fn node(kind: NodeKind, line: i32) -> Rc<Node> {
    Rc::new(Node::new(kind, line))
}

pub fn kid(n: &mut Node, k: Rc<Node>) {
    n.kids.push(k);
}

pub fn parse_program(src: &str) -> Rc<Node> {
    let toks = lex(src);
    let mut p = Parser { toks, pos: 0 };
    let mut prog = Node::new(NodeKind::Block, 1);
    p.skip_nl();
    while !p.at(TokType::Eof) {
        let stmt = p.parse_stmt();
        kid(&mut prog, stmt);
        p.skip_nl();
    }
    Rc::new(prog)
}

/// Try to parse a single expression; returns None on any parse error
/// (mirrors the C try_parse_expr setjmp/longjmp speculative parse).
pub fn try_parse_expr(src: &str) -> Option<Rc<Node>> {
    let result = std::panic::catch_unwind(|| {
        let toks = lex(src);
        let mut p = Parser { toks, pos: 0 };
        p.skip_nl();
        let e = p.parse_expr();
        p.skip_nl();
        if p.at(TokType::Eof) {
            Some(e)
        } else {
            None
        }
    });
    match result {
        Ok(v) => v,
        Err(_) => None,
    }
}

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn pk(&self) -> &Token {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }
    fn pk2(&self) -> &Token {
        let i = (self.pos + 1).min(self.toks.len() - 1);
        &self.toks[i]
    }
    fn pk3(&self) -> &Token {
        let i = (self.pos + 2).min(self.toks.len() - 1);
        &self.toks[i]
    }
    fn adv(&mut self) -> Token {
        let t = self.pk().clone();
        if t.ttype != TokType::Eof {
            self.pos += 1;
        }
        t
    }
    fn at(&self, t: TokType) -> bool {
        self.pk().ttype == t
    }
    fn eat(&mut self, t: TokType) -> bool {
        if self.at(t) {
            self.adv();
            true
        } else {
            false
        }
    }
    fn skip_nl(&mut self) {
        while self.at(TokType::Newline) || self.at(TokType::Semi) {
            self.adv();
        }
    }

    fn tok_show(t: &Token) -> String {
        match t.ttype {
            TokType::Eof => "end of file".to_string(),
            TokType::Newline => "end of line".to_string(),
            TokType::Ident => t.s.clone().unwrap_or_default(),
            TokType::Int | TokType::Float => "number".to_string(),
            TokType::String => "string".to_string(),
            _ => "token".to_string(),
        }
    }

    fn expect(&mut self, t: TokType, what: &str) -> Token {
        if !self.at(t) {
            let got = Self::tok_show(self.pk());
            vix_err_hint(
                self.pk().line,
                format!("expected {}, got {}", what, got),
                String::new(),
            );
        }
        self.adv()
    }

    fn expect_hint(&mut self, t: TokType, what: &str, hint: &str) -> Token {
        if !self.at(t) {
            let got = Self::tok_show(self.pk());
            vix_err_hint(
                self.pk().line,
                format!("expected {}, got {}", what, got),
                hint.to_string(),
            );
        }
        self.adv()
    }

    pub fn parse_expr(&mut self) -> Rc<Node> {
        self.parse_or()
    }

    fn parse_primary(&mut self) -> Rc<Node> {
        let t = self.pk().clone();
        match t.ttype {
            TokType::Int => {
                self.adv();
                let mut n = Node::new(NodeKind::Lit, t.line);
                n.lit = Value::int(t.i);
                Rc::new(n)
            }
            TokType::Float => {
                self.adv();
                let mut n = Node::new(NodeKind::Lit, t.line);
                n.lit = Value::float(t.d);
                Rc::new(n)
            }
            TokType::String => {
                self.adv();
                let mut n = Node::new(NodeKind::Lit, t.line);
                let raw = t.s.unwrap_or_default();
                n.lit = Value::Str(Rc::new(unescape_string(&raw)));
                Rc::new(n)
            }
            TokType::IString => {
                self.adv();
                self.parse_interp(&t)
            }
            TokType::True | TokType::False => {
                self.adv();
                let mut n = Node::new(NodeKind::Lit, t.line);
                n.lit = Value::bool(t.ttype == TokType::True);
                Rc::new(n)
            }
            TokType::Nil => {
                self.adv();
                let mut n = Node::new(NodeKind::Lit, t.line);
                n.lit = Value::Nil;
                Rc::new(n)
            }
            TokType::Ident => {
                self.adv();
                let mut n = Node::new(NodeKind::Ident, t.line);
                n.name = t.s;
                Rc::new(n)
            }
            TokType::LParen => {
                self.adv();
                self.skip_nl();
                let e = self.parse_expr();
                self.skip_nl();
                self.expect(TokType::RParen, "')'");
                e
            }
            TokType::LBracket => {
                self.adv();
                let mut n = Node::new(NodeKind::List, t.line);
                self.skip_nl();
                if !self.at(TokType::RBracket) {
                    loop {
                        let e = self.parse_expr();
                        kid(&mut n, e);
                        self.skip_nl();
                        if self.eat(TokType::Comma) {
                            self.skip_nl();
                            if self.at(TokType::RBracket) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect(TokType::RBracket, "']'");
                Rc::new(n)
            }
            TokType::Lbrace => {
                self.adv();
                let mut n = Node::new(NodeKind::Map, t.line);
                self.skip_nl();
                if !self.at(TokType::Rbrace) {
                    loop {
                        let kt = self.pk().clone();
                        let k: Rc<Node>;
                        if kt.ttype == TokType::Ident || kt.ttype == TokType::String {
                            self.adv();
                            let mut kn = Node::new(NodeKind::Lit, kt.line);
                            let raw = kt.s.unwrap_or_default();
                            kn.lit = Value::Str(Rc::new(unescape_string(&raw)));
                            k = Rc::new(kn);
                        } else if kt.ttype == TokType::Int {
                            self.adv();
                            let mut kn = Node::new(NodeKind::Lit, kt.line);
                            kn.lit = Value::int(kt.i);
                            k = Rc::new(kn);
                        } else {
                            let got = Self::tok_show(&kt);
                            vix_err_hint(
                                kt.line,
                                format!("expected map key, got {}", got),
                                String::new(),
                            );
                        }
                        self.expect_hint(
                            TokType::Colon,
                            "':'",
                            "map entries look like  key: value",
                        );
                        self.skip_nl();
                        let v = self.parse_expr();
                        kid(&mut n, k);
                        kid(&mut n, v);
                        self.skip_nl();
                        if self.eat(TokType::Comma) {
                            self.skip_nl();
                            if self.at(TokType::Rbrace) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect(TokType::Rbrace, "'}'");
                Rc::new(n)
            }
            TokType::Fn => {
                self.adv();
                let mut n = Node::new(NodeKind::Fn, t.line);
                self.expect(TokType::LParen, "'('");
                self.skip_nl();
                if !self.at(TokType::RParen) {
                    loop {
                        let pt = self.expect(TokType::Ident, "parameter name");
                        n.params.push(pt.s.unwrap_or_default());
                        self.skip_nl();
                        if self.eat(TokType::Comma) {
                            self.skip_nl();
                            continue;
                        }
                        break;
                    }
                }
                self.expect(TokType::RParen, "')'");
                self.skip_nl();
                let body = self.parse_block();
                kid(&mut n, body);
                Rc::new(n)
            }
            _ => {
                let got = Self::tok_show(&t);
                vix_err_hint(
                    t.line,
                    format!("expected expression, got {}", got),
                    String::new(),
                );
            }
        }
    }

    fn parse_postfix(&mut self) -> Rc<Node> {
        let mut e = self.parse_primary();
        loop {
            let t = self.pk().clone();
            if t.ttype == TokType::LParen {
                self.adv();
                let mut c = Node::new(NodeKind::Call, t.line);
                kid(&mut c, e);
                self.skip_nl();
                if !self.at(TokType::RParen) {
                    loop {
                        let arg = self.parse_expr();
                        kid(&mut c, arg);
                        if c.kids.len() > 256 {
                            vix_err_hint(
                                t.line,
                                "too many arguments (max 256)".to_string(),
                                String::new(),
                            );
                        }
                        self.skip_nl();
                        if self.eat(TokType::Comma) {
                            self.skip_nl();
                            if self.at(TokType::RParen) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect(TokType::RParen, "')'");
                e = Rc::new(c);
            } else if t.ttype == TokType::LBracket {
                self.adv();
                let mut ix = Node::new(NodeKind::Index, t.line);
                kid(&mut ix, e);
                self.skip_nl();
                let idx = self.parse_expr();
                kid(&mut ix, idx);
                self.skip_nl();
                self.expect(TokType::RBracket, "']'");
                e = Rc::new(ix);
            } else if t.ttype == TokType::Dot {
                self.adv();
                let ft = self.expect(TokType::Ident, "field name after '.'");
                let mut d = Node::new(NodeKind::Dot, t.line);
                d.name = ft.s;
                kid(&mut d, e);
                e = Rc::new(d);
            } else {
                break;
            }
        }
        e
    }

    fn parse_unary(&mut self) -> Rc<Node> {
        let t = self.pk().clone();
        if t.ttype == TokType::Minus {
            self.adv();
            let mut u = Node::new(NodeKind::UnOp, t.line);
            u.op = TokType::Minus;
            let e = self.parse_unary();
            kid(&mut u, e);
            return Rc::new(u);
        }
        self.parse_postfix()
    }

    fn parse_mul(&mut self) -> Rc<Node> {
        let mut e = self.parse_unary();
        while self.at(TokType::Star) || self.at(TokType::Slash) || self.at(TokType::Percent) {
            let t = self.adv();
            self.skip_nl();
            let mut b = Node::new(NodeKind::BinOp, t.line);
            b.op = t.ttype;
            kid(&mut b, e);
            let rhs = self.parse_unary();
            kid(&mut b, rhs);
            e = Rc::new(b);
        }
        e
    }

    fn parse_add(&mut self) -> Rc<Node> {
        let mut e = self.parse_mul();
        while self.at(TokType::Plus) || self.at(TokType::Minus) {
            let t = self.adv();
            self.skip_nl();
            let mut b = Node::new(NodeKind::BinOp, t.line);
            b.op = t.ttype;
            kid(&mut b, e);
            let rhs = self.parse_mul();
            kid(&mut b, rhs);
            e = Rc::new(b);
        }
        e
    }

    fn parse_range(&mut self) -> Rc<Node> {
        let mut e = self.parse_add();
        while self.at(TokType::DotDot) {
            let t = self.adv();
            self.skip_nl();
            let mut r = Node::new(NodeKind::Range, t.line);
            kid(&mut r, e);
            let rhs = self.parse_add();
            kid(&mut r, rhs);
            e = Rc::new(r);
        }
        e
    }

    fn parse_pipe(&mut self) -> Rc<Node> {
        let mut e = self.parse_range();
        while self.at(TokType::Pipe) {
            let t = self.adv();
            self.skip_nl();
            let mut b = Node::new(NodeKind::BinOp, t.line);
            b.op = TokType::Pipe;
            kid(&mut b, e);
            let rhs = self.parse_range();
            kid(&mut b, rhs);
            e = Rc::new(b);
        }
        e
    }

    fn is_cmp_tok(t: TokType) -> bool {
        matches!(
            t,
            TokType::Eq | TokType::Neq | TokType::Lt | TokType::Le | TokType::Gt | TokType::Ge | TokType::In
        )
    }

    fn parse_cmp(&mut self) -> Rc<Node> {
        let mut e = self.parse_pipe();
        while Self::is_cmp_tok(self.pk().ttype) {
            let t = self.adv();
            self.skip_nl();
            let mut b = Node::new(NodeKind::BinOp, t.line);
            b.op = t.ttype;
            kid(&mut b, e);
            let rhs = self.parse_pipe();
            kid(&mut b, rhs);
            e = Rc::new(b);
        }
        e
    }

    fn parse_not(&mut self) -> Rc<Node> {
        if self.at(TokType::Not) || self.at(TokType::Bang) {
            let t = self.adv();
            let mut u = Node::new(NodeKind::UnOp, t.line);
            u.op = TokType::Not;
            let e = self.parse_not();
            kid(&mut u, e);
            return Rc::new(u);
        }
        self.parse_cmp()
    }

    fn parse_and(&mut self) -> Rc<Node> {
        let mut e = self.parse_not();
        while self.at(TokType::And) || self.at(TokType::AndAnd) {
            let t = self.adv();
            self.skip_nl();
            let mut b = Node::new(NodeKind::BinOp, t.line);
            b.op = TokType::And;
            kid(&mut b, e);
            let rhs = self.parse_not();
            kid(&mut b, rhs);
            e = Rc::new(b);
        }
        e
    }

    fn parse_or(&mut self) -> Rc<Node> {
        let mut e = self.parse_and();
        while self.at(TokType::Or) || self.at(TokType::OrOr) {
            let t = self.adv();
            self.skip_nl();
            let mut b = Node::new(NodeKind::BinOp, t.line);
            b.op = TokType::Or;
            kid(&mut b, e);
            let rhs = self.parse_and();
            kid(&mut b, rhs);
            e = Rc::new(b);
        }
        e
    }

    pub fn parse_block(&mut self) -> Rc<Node> {
        let t = self.expect_hint(
            TokType::Lbrace,
            "'{'",
            "a block opens with '{' and closes with '}' — check the line above",
        );
        let mut b = Node::new(NodeKind::Block, t.line);
        self.skip_nl();
        while !self.at(TokType::Rbrace) && !self.at(TokType::Eof) {
            let stmt = self.parse_stmt();
            kid(&mut b, stmt);
            self.skip_nl();
        }
        self.expect_hint(
            TokType::Rbrace,
            "'}'",
            "a block opens with '{' and closes with '}' — check the line above",
        );
        Rc::new(b)
    }

    fn parse_fn_rest(&mut self, name: String, line: i32) -> Rc<Node> {
        let mut n = Node::new(NodeKind::FnDecl, line);
        n.name = Some(name);
        self.expect(TokType::LParen, "'('");
        self.skip_nl();
        if !self.at(TokType::RParen) {
            loop {
                let pt = self.expect(TokType::Ident, "parameter name");
                n.params.push(pt.s.unwrap_or_default());
                self.skip_nl();
                if self.eat(TokType::Comma) {
                    self.skip_nl();
                    continue;
                }
                break;
            }
        }
        self.expect(TokType::RParen, "')'");
        self.skip_nl();
        let body = self.parse_block();
        kid(&mut n, body);
        Rc::new(n)
    }

    pub fn parse_stmt(&mut self) -> Rc<Node> {
        self.skip_nl();
        let t = self.pk().clone();
        match t.ttype {
            TokType::Eof => return node(NodeKind::Nop, t.line),
            TokType::Let => {
                self.adv();
                let id = self.expect_hint(
                    TokType::Ident,
                    "variable name",
                    "name the variable: let count = 0",
                );
                let mut n = Node::new(NodeKind::Let, id.line);
                n.name = id.s;
                self.skip_nl();
                if self.eat(TokType::Assign) {
                    self.skip_nl();
                    let e = self.parse_expr();
                    kid(&mut n, e);
                }
                return Rc::new(n);
            }
            TokType::Fn => {
                if self.pk2().ttype == TokType::Ident && self.pk3().ttype == TokType::LParen {
                    self.adv();
                    let id = self.adv();
                    return self.parse_fn_rest(id.s.unwrap_or_default(), id.line);
                }
            }
            TokType::If => {
                self.adv();
                let mut n = Node::new(NodeKind::If, t.line);
                let cond = self.parse_expr();
                kid(&mut n, cond);
                self.skip_nl();
                let then_block = self.parse_block();
                kid(&mut n, then_block);
                self.skip_nl();
                if self.eat(TokType::Else) {
                    self.skip_nl();
                    if self.at(TokType::If) {
                        let els = self.parse_stmt();
                        kid(&mut n, els);
                    } else {
                        let els = self.parse_block();
                        kid(&mut n, els);
                    }
                }
                return Rc::new(n);
            }
            TokType::While => {
                self.adv();
                let mut n = Node::new(NodeKind::While, t.line);
                let cond = self.parse_expr();
                kid(&mut n, cond);
                self.skip_nl();
                let body = self.parse_block();
                kid(&mut n, body);
                return Rc::new(n);
            }
            TokType::For => {
                self.adv();
                let mut n = Node::new(NodeKind::For, t.line);
                let v1 = self.expect_hint(
                    TokType::Ident,
                    "loop variable",
                    "loops read: for item in things { ... }",
                );
                n.name = v1.s;
                if self.eat(TokType::Comma) {
                    let v2 = self.expect(TokType::Ident, "second loop variable");
                    n.name2 = v2.s;
                }
                self.expect_hint(
                    TokType::In,
                    "'in'",
                    "loops read: for item in things { ... }",
                );
                self.skip_nl();
                let iter = self.parse_expr();
                kid(&mut n, iter);
                self.skip_nl();
                let body = self.parse_block();
                kid(&mut n, body);
                return Rc::new(n);
            }
            TokType::Return => {
                self.adv();
                let mut n = Node::new(NodeKind::Return, t.line);
                if !self.at(TokType::Newline)
                    && !self.at(TokType::Semi)
                    && !self.at(TokType::Rbrace)
                    && !self.at(TokType::Eof)
                {
                    let e = self.parse_expr();
                    kid(&mut n, e);
                }
                return Rc::new(n);
            }
            TokType::Break => {
                self.adv();
                return node(NodeKind::Break, t.line);
            }
            TokType::Continue => {
                self.adv();
                return node(NodeKind::Continue, t.line);
            }
            TokType::Lbrace => {
                return self.parse_block();
            }
            TokType::Import => {
                self.adv();
                let mut n2 = Node::new(NodeKind::Import, t.line);
                let e = self.parse_expr();
                kid(&mut n2, e);
                if self.eat(TokType::As) {
                    let an = self.expect_hint(
                        TokType::Ident,
                        "module name after 'as'",
                        "import reads: import \"tools.vix\" as tools",
                    );
                    n2.name = an.s;
                }
                return Rc::new(n2);
            }
            _ => {}
        }
        let e = self.parse_expr();
        let tt = self.pk().ttype;
        let mut e = e;
        if matches!(
            tt,
            TokType::Assign
                | TokType::PlusEq
                | TokType::MinusEq
                | TokType::StarEq
                | TokType::SlashEq
                | TokType::PercentEq
        ) {
            let op = self.adv();
            if e.kind != NodeKind::Ident && e.kind != NodeKind::Index && e.kind != NodeKind::Dot {
                vix_err_hint(
                    op.line,
                    "invalid assignment target".to_string(),
                    "you can assign to a variable (x = 1), a list item (l[0] = 1) or a map field (m.key = 1)".to_string(),
                );
            }
            self.skip_nl();
            let rhs = self.parse_expr();
            let mut a = Node::new(NodeKind::Assign, op.line);
            a.op = op.ttype;
            kid(&mut a, e);
            kid(&mut a, rhs);
            e = Rc::new(a);
        }
        let mut s = Node::new(NodeKind::ExprStmt, t.line);
        kid(&mut s, e);
        Rc::new(s)
    }

    fn parse_interp(&mut self, tok: &Token) -> Rc<Node> {
        let raw = tok.s.clone().unwrap_or_default();
        let b = raw.as_bytes();
        let len = b.len();
        let mut acc: Option<Rc<Node>> = None;
        let mut lit: Vec<u8> = Vec::new();
        let mut i = 0usize;

        macro_rules! push_lit {
            ($acc:ident, $lit:ident) => {{
                if !$lit.is_empty() || $acc.is_none() {
                    let mut lnode = Node::new(NodeKind::Lit, tok.line);
                    let raw = String::from_utf8_lossy(&$lit).into_owned();
                    lnode.lit = Value::Str(Rc::new(unescape_string(&raw)));
                    let lnode = Rc::new(lnode);
                    if $acc.is_none() {
                        $acc = Some(lnode);
                    } else {
                        let mut bo = Node::new(NodeKind::BinOp, tok.line);
                        bo.op = TokType::Plus;
                        kid(&mut bo, $acc.take().unwrap());
                        kid(&mut bo, lnode);
                        $acc = Some(Rc::new(bo));
                    }
                }
                $lit.clear();
            }};
        }

        while i < len {
            let c = b[i];
            if c == b'\\' && i + 1 < len {
                if b[i + 1] == b'{' {
                    lit.push(b'{');
                    i += 2;
                    continue;
                }
                lit.push(b'\\');
                lit.push(b[i + 1]);
                i += 2;
                continue;
            }
            if c == b'{' {
                let j = match_brace(&raw, i);
                let mut done = false;
                if let Some(j) = j {
                    if j > i + 1 {
                        let mut a = i + 1;
                        let mut bb = j;
                        while a < bb && (b[a] as char).is_whitespace() {
                            a += 1;
                        }
                        while bb > a && (b[bb - 1] as char).is_whitespace() {
                            bb -= 1;
                        }
                        if bb > a {
                            let src = &raw[a..bb];
                            if let Some(e) = try_parse_expr(src) {
                                // Wrap in str(...)
                                let mut call = Node::new(NodeKind::Call, tok.line);
                                let mut callee = Node::new(NodeKind::Ident, tok.line);
                                callee.name = Some("str".to_string());
                                kid(&mut call, Rc::new(callee));
                                kid(&mut call, e);
                                let e = Rc::new(call);
                                push_lit!(acc, lit);
                                if acc.is_none() {
                                    acc = Some(e);
                                } else {
                                    let mut bo = Node::new(NodeKind::BinOp, tok.line);
                                    bo.op = TokType::Plus;
                                    kid(&mut bo, acc.take().unwrap());
                                    kid(&mut bo, e);
                                    acc = Some(Rc::new(bo));
                                }
                                i = j + 1;
                                done = true;
                            }
                        }
                    }
                }
                if !done {
                    lit.push(b'{');
                    i += 1;
                }
                continue;
            }
            lit.push(c);
            i += 1;
        }
        push_lit!(acc, lit);
        acc.unwrap()
    }
}
