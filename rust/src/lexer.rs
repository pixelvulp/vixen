use crate::value::{vix_err_hint, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokType {
    Eof,
    Newline,
    Ident,
    Int,
    Float,
    String,
    IString,
    Let,
    Fn,
    If,
    Else,
    While,
    For,
    In,
    Return,
    Break,
    Continue,
    True,
    False,
    Nil,
    And,
    Or,
    Not,
    Import,
    As,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Lbrace,
    Rbrace,
    Comma,
    Semi,
    Dot,
    DotDot,
    Colon,
    Assign,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    Eq,
    Neq,
    Lt,
    Le,
    Gt,
    Ge,
    Bang,
    AndAnd,
    OrOr,
    Pipe,
}

#[derive(Clone)]
pub struct Token {
    pub ttype: TokType,
    pub line: i32,
    pub i: i64,
    pub d: f64,
    pub s: Option<String>,
}

impl Token {
    fn new(ttype: TokType, line: i32) -> Token {
        Token {
            ttype,
            line,
            i: 0,
            d: 0.0,
            s: None,
        }
    }
}

const KEYWORDS: &[(&str, TokType)] = &[
    ("let", TokType::Let),
    ("fn", TokType::Fn),
    ("if", TokType::If),
    ("else", TokType::Else),
    ("while", TokType::While),
    ("for", TokType::For),
    ("in", TokType::In),
    ("return", TokType::Return),
    ("break", TokType::Break),
    ("continue", TokType::Continue),
    ("true", TokType::True),
    ("false", TokType::False),
    ("nil", TokType::Nil),
    ("and", TokType::And),
    ("or", TokType::Or),
    ("not", TokType::Not),
    ("import", TokType::Import),
    ("as", TokType::As),
];

pub fn ident_type(w: &str) -> TokType {
    for (kw, tt) in KEYWORDS {
        if *kw == w {
            return *tt;
        }
    }
    TokType::Ident
}

pub fn keywords() -> &'static [(&'static str, TokType)] {
    KEYWORDS
}

pub fn lex(src: &str) -> Vec<Token> {
    let b = src.as_bytes();
    let mut toks: Vec<Token> = Vec::new();
    let mut pos = 0usize;
    let mut line: i32 = 1;

    while pos < b.len() {
        let c = b[pos];
        if c == b'\n' {
            let ln = line;
            while pos < b.len() && b[pos] == b'\n' {
                pos += 1;
                line += 1;
            }
            toks.push(Token::new(TokType::Newline, ln));
            continue;
        }
        if c == b' ' || c == b'\t' || c == b'\r' {
            pos += 1;
            continue;
        }
        if c == b'#' {
            while pos < b.len() && b[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        if c == b'/' && pos + 1 < b.len() && b[pos + 1] == b'/' {
            while pos < b.len() && b[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        // Number literal
        if c.is_ascii_digit() || (c == b'.' && pos + 1 < b.len() && b[pos + 1].is_ascii_digit()) {
            let start = pos;
            while pos < b.len() && b[pos].is_ascii_digit() {
                pos += 1;
            }
            let mut isfloat = false;
            if pos < b.len()
                && b[pos] == b'.'
                && pos + 1 < b.len()
                && b[pos + 1].is_ascii_digit()
            {
                isfloat = true;
                pos += 1;
                while pos < b.len() && b[pos].is_ascii_digit() {
                    pos += 1;
                }
            }
            if pos < b.len() && (b[pos] == b'e' || b[pos] == b'E') {
                let save = pos;
                pos += 1;
                if pos < b.len() && (b[pos] == b'+' || b[pos] == b'-') {
                    pos += 1;
                }
                if pos < b.len() && b[pos].is_ascii_digit() {
                    isfloat = true;
                    while pos < b.len() && b[pos].is_ascii_digit() {
                        pos += 1;
                    }
                } else {
                    pos = save;
                }
            }
            let text = &src[start..pos];
            if text.len() >= 128 {
                vix_err_hint(line, "number literal too long".to_string(), String::new());
            }
            let mut tok = Token::new(if isfloat { TokType::Float } else { TokType::Int }, line);
            if isfloat {
                tok.d = text.parse::<f64>().unwrap_or(0.0);
            } else {
                tok.i = text.parse::<i64>().unwrap_or(0);
            }
            toks.push(tok);
            continue;
        }
        // String literal
        if c == b'"' {
            let ln = line;
            pos += 1;
            let mut sb: Vec<u8> = Vec::new();
            let mut has_brace = false;
            loop {
                if pos >= b.len() || b[pos] == b'"' {
                    break;
                }
                let ch = b[pos];
                if ch == b'\n' {
                    vix_err_hint(ln, "unterminated string".to_string(), String::new());
                }
                if ch == b'\\' {
                    if pos + 1 >= b.len() {
                        vix_err_hint(ln, "unterminated string".to_string(), String::new());
                    }
                    let e = b[pos + 1];
                    if e == b'\n' {
                        line += 1;
                        pos += 2;
                        continue;
                    }
                    sb.push(b'\\');
                    sb.push(e);
                    pos += 2;
                    continue;
                }
                if ch == b'{' {
                    has_brace = true;
                }
                sb.push(ch);
                pos += 1;
            }
            if pos >= b.len() || b[pos] != b'"' {
                vix_err_hint(ln, "unterminated string".to_string(), String::new());
            }
            pos += 1;
            let mut tok = Token::new(
                if has_brace { TokType::IString } else { TokType::String },
                ln,
            );
            tok.s = Some(String::from_utf8_lossy(&sb).into_owned());
            toks.push(tok);
            continue;
        }
        // Identifier / keyword / $-primitive
        if c.is_ascii_alphabetic() || c == b'_' || c == b'$' {
            let start = pos;
            while pos < b.len()
                && (b[pos].is_ascii_alphanumeric() || b[pos] == b'_' || b[pos] == b'$')
            {
                pos += 1;
            }
            let w = &src[start..pos];
            let mut tok = Token::new(ident_type(w), line);
            tok.s = Some(w.to_string());
            toks.push(tok);
            continue;
        }
        let ln = line;
        let c1 = if pos + 1 < b.len() { b[pos + 1] } else { 0 };
        match (c, c1) {
            (b'.', b'.') => {
                pos += 2;
                toks.push(Token::new(TokType::DotDot, ln));
                continue;
            }
            (b'=', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::Eq, ln));
                continue;
            }
            (b'!', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::Neq, ln));
                continue;
            }
            (b'<', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::Le, ln));
                continue;
            }
            (b'>', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::Ge, ln));
                continue;
            }
            (b'+', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::PlusEq, ln));
                continue;
            }
            (b'-', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::MinusEq, ln));
                continue;
            }
            (b'*', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::StarEq, ln));
                continue;
            }
            (b'/', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::SlashEq, ln));
                continue;
            }
            (b'%', b'=') => {
                pos += 2;
                toks.push(Token::new(TokType::PercentEq, ln));
                continue;
            }
            (b'&', b'&') => {
                pos += 2;
                toks.push(Token::new(TokType::AndAnd, ln));
                continue;
            }
            (b'|', b'|') => {
                pos += 2;
                toks.push(Token::new(TokType::OrOr, ln));
                continue;
            }
            (b'|', _) => {
                pos += 1;
                toks.push(Token::new(TokType::Pipe, ln));
                continue;
            }
            _ => {}
        }
        let tt = match c {
            b'(' => TokType::LParen,
            b')' => TokType::RParen,
            b'[' => TokType::LBracket,
            b']' => TokType::RBracket,
            b'{' => TokType::Lbrace,
            b'}' => TokType::Rbrace,
            b',' => TokType::Comma,
            b';' => TokType::Semi,
            b'.' => TokType::Dot,
            b':' => TokType::Colon,
            b'=' => TokType::Assign,
            b'+' => TokType::Plus,
            b'-' => TokType::Minus,
            b'*' => TokType::Star,
            b'/' => TokType::Slash,
            b'%' => TokType::Percent,
            b'<' => TokType::Lt,
            b'>' => TokType::Gt,
            b'!' => TokType::Bang,
            _ => {
                let shown = if c.is_ascii_graphic() || c == b' ' {
                    (c as char).to_string()
                } else {
                    "?".to_string()
                };
                vix_err_hint(
                    ln,
                    format!("unexpected character '{}' (0x{:02x})", shown, c),
                    String::new(),
                );
            }
        };
        pos += 1;
        toks.push(Token::new(tt, ln));
    }
    toks.push(Token::new(TokType::Eof, line));
    toks
}

/// Unescape a string literal body (the raw content between quotes).
pub fn unescape_string(raw: &str) -> Vec<u8> {
    let b = raw.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let ch = b[i];
        if ch == b'\\' && i + 1 < b.len() {
            let e = b[i + 1];
            match e {
                b'n' => out.push(b'\n'),
                b't' => out.push(b'\t'),
                b'r' => out.push(b'\r'),
                b'0' => out.push(0),
                b'e' => out.push(0x1b),
                b'\\' => out.push(b'\\'),
                b'"' => out.push(b'"'),
                b'{' => out.push(b'{'),
                _ => out.push(e),
            }
            i += 2;
        } else {
            out.push(ch);
            i += 1;
        }
    }
    out
}

/// Find the matching close brace for an interpolated string expression.
pub fn match_brace(s: &str, open: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut i = open;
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
        if c == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

// Keep Value import used (parser constructs literal values).
#[allow(dead_code)]
fn _unused(_: Value) {}
