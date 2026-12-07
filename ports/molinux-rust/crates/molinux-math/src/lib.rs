//! Pure-Rust mathematical engine shared by `leibnitz`, `geg`, `gtkgraph`, and `gonvert`.
//! Supports real & complex arithmetic, user-defined constants with cycle detection,
//! trig angle units (radians/degrees/gradians), polynomial least-squares fitting,
//! and multi-base / Roman numeral conversions.

use num_complex::Complex64;
use std::collections::{HashMap, HashSet};
use std::f64::consts::{E, PI};

/// Angle mode for direct and inverse trigonometric functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleMode {
    Radians,
    Degrees,
    Gradians,
}

impl AngleMode {
    fn to_rad_factor(self) -> f64 {
        match self {
            Self::Radians => 1.0,
            Self::Degrees => PI / 180.0,
            Self::Gradians => PI / 200.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(Complex64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Pipe,
    Bang,
    LParen,
    RParen,
    Comma,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Num(Complex64),
    Var(String),
    UnaryNeg(Box<Expr>),
    Factorial(Box<Expr>),
    BinOp {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Parallel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathError {
    pub message: String,
}

impl MathError {
    fn new(msg: impl Into<String>) -> Self {
        Self { message: msg.into() }
    }
}

impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for MathError {}

/// Evaluation context carrying `x`, user constants/functions, and angle unit.
#[derive(Debug, Clone)]
pub struct EvalContext {
    pub x: Option<f64>,
    pub angle_mode: AngleMode,
    pub constants: HashMap<String, String>,
}

impl Default for EvalContext {
    fn default() -> Self {
        Self {
            x: None,
            angle_mode: AngleMode::Radians,
            constants: HashMap::new(),
        }
    }
}

/// Normalize Greek pi or Unicode minus signs before tokenizing.
fn normalize_expr(input: &str) -> String {
    input
        .replace('π', " pi ")
        .replace('−', "-")
        .replace('×', "*")
        .replace('÷', "/")
        .replace("||", "|")
}

fn tokenize(input: &str) -> Result<Vec<Token>, MathError> {
    let norm = normalize_expr(input);
    let chars: Vec<char> = norm.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '0' && i + 1 < chars.len() {
            let next = chars[i + 1];
            if next == 'x' || next == 'X' || next == 'b' || next == 'B' || next == 'o' || next == 'O'
            {
                let radix = match next {
                    'x' | 'X' => 16,
                    'b' | 'B' => 2,
                    _ => 8,
                };
                i += 2;
                let start = i;
                while i < chars.len() && chars[i].is_digit(radix) {
                    i += 1;
                }
                if i == start {
                    return Err(MathError::new("Invalid radix literal"));
                }
                let digits: String = chars[start..i].iter().collect();
                let val = i64::from_str_radix(&digits, radix)
                    .map_err(|_| MathError::new(format!("Overflow in radix literal: {digits}")))?;
                out.push(Token::Number(Complex64::new(val as f64, 0.0)));
                continue;
            }
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            let mut seen_dot = false;
            while i < chars.len() {
                let ch = chars[i];
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else if (ch == 'e' || ch == 'E')
                    && i > start
                    && i + 1 < chars.len()
                    && (chars[i + 1].is_ascii_digit()
                        || ((chars[i + 1] == '+' || chars[i + 1] == '-')
                            && i + 2 < chars.len()
                            && chars[i + 2].is_ascii_digit()))
                {
                    i += 1;
                    if chars[i] == '+' || chars[i] == '-' {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            let num_str: String = chars[start..i].iter().collect();
            let v: f64 = num_str
                .parse()
                .map_err(|_| MathError::new(format!("Invalid number: {num_str}")))?;
            // Allow engineering suffix `i` or `j` immediately adjacent (e.g. `2.5i`)
            if i < chars.len()
                && (chars[i] == 'i' || chars[i] == 'j')
                && (i + 1 >= chars.len() || !chars[i + 1].is_alphanumeric())
            {
                i += 1;
                out.push(Token::Number(Complex64::new(0.0, v)));
            } else {
                out.push(Token::Number(Complex64::new(v, 0.0)));
            }
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            out.push(Token::Ident(ident));
            continue;
        }
        let tok = match c {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '^' => Token::Caret,
            '|' => Token::Pipe,
            '!' => Token::Bang,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            other => return Err(MathError::new(format!("Unexpected character '{other}'"))),
        };
        out.push(tok);
        i += 1;
    }

    // Insert implicit multiplication (e.g. `2x`, `2(x+1)`, `pi x`, `) (`)
    let mut with_mul = Vec::with_capacity(out.len() * 2);
    for idx in 0..out.len() {
        if idx > 0 {
            let prev_ends_val = matches!(
                out[idx - 1],
                Token::Number(_) | Token::RParen | Token::Bang | Token::Ident(_)
            );
            let next_starts_val =
                matches!(out[idx], Token::Number(_) | Token::Ident(_) | Token::LParen);
            let is_func_call =
                matches!(out[idx - 1], Token::Ident(_)) && matches!(out[idx], Token::LParen);
            if prev_ends_val && next_starts_val && !is_func_call {
                with_mul.push(Token::Star);
            }
        }
        with_mul.push(out[idx].clone());
    }
    Ok(with_mul)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let t = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(t)
        } else {
            None
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, MathError> {
        self.parse_parallel()
    }

    fn parse_parallel(&mut self) -> Result<Expr, MathError> {
        let mut lhs = self.parse_add()?;
        while matches!(self.peek(), Some(Token::Pipe)) {
            self.next();
            let rhs = self.parse_add()?;
            lhs = Expr::BinOp {
                op: BinOp::Parallel,
                left: Box::new(lhs),
                right: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<Expr, MathError> {
        let mut lhs = self.parse_mul()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.next();
                    lhs = Expr::BinOp {
                        op: BinOp::Add,
                        left: Box::new(lhs),
                        right: Box::new(self.parse_mul()?),
                    };
                }
                Some(Token::Minus) => {
                    self.next();
                    lhs = Expr::BinOp {
                        op: BinOp::Sub,
                        left: Box::new(lhs),
                        right: Box::new(self.parse_mul()?),
                    };
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<Expr, MathError> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.next();
                    lhs = Expr::BinOp {
                        op: BinOp::Mul,
                        left: Box::new(lhs),
                        right: Box::new(self.parse_unary()?),
                    };
                }
                Some(Token::Slash) => {
                    self.next();
                    lhs = Expr::BinOp {
                        op: BinOp::Div,
                        left: Box::new(lhs),
                        right: Box::new(self.parse_unary()?),
                    };
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, MathError> {
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.next();
                Ok(Expr::UnaryNeg(Box::new(self.parse_unary()?)))
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, MathError> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            // Unary minus after caret binds tightly in math: x^-2
            let exp = self.parse_unary()?;
            Ok(Expr::BinOp {
                op: BinOp::Pow,
                left: Box::new(base),
                right: Box::new(exp),
            })
        } else {
            Ok(base)
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, MathError> {
        let mut expr = self.parse_primary()?;
        while matches!(self.peek(), Some(Token::Bang)) {
            self.next();
            expr = Expr::Factorial(Box::new(expr));
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, MathError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(Expr::Num(n)),
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.next();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.parse_expr()?);
                            match self.peek() {
                                Some(Token::Comma) => {
                                    self.next();
                                }
                                Some(Token::RParen) => break,
                                _ => return Err(MathError::new("Expected ',' or ')' in call")),
                            }
                        }
                    }
                    self.next();
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Token::LParen) => {
                let inner = self.parse_expr()?;
                match self.next() {
                    Some(Token::RParen) => Ok(inner),
                    _ => Err(MathError::new("Missing closing ')'")),
                }
            }
            other => Err(MathError::new(format!("Unexpected token: {other:?}"))),
        }
    }
}

/// Parse an expression string into an AST.
pub fn parse(input: &str) -> Result<Expr, MathError> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err(MathError::new("Empty expression"));
    }
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() {
        return Err(MathError::new("Unexpected trailing tokens"));
    }
    Ok(expr)
}

/// Evaluate an expression string to a `Complex64` under the supplied context.
pub fn eval_complex(input: &str, ctx: &EvalContext) -> Result<Complex64, MathError> {
    let expr = parse(input)?;
    let mut visited = HashSet::new();
    eval_ast(&expr, ctx, &mut visited)
}

/// Evaluate an expression string as a finite real `f64`, rejecting non-real results cleanly.
pub fn eval_real(input: &str, ctx: &EvalContext) -> Result<f64, MathError> {
    let z = eval_complex(input, ctx)?;
    if z.im.abs() > 1e-11 || !z.re.is_finite() {
        return Err(MathError::new("Non-real or undefined value"));
    }
    Ok(z.re)
}

fn eval_ast(
    expr: &Expr,
    ctx: &EvalContext,
    visited: &mut HashSet<String>,
) -> Result<Complex64, MathError> {
    match expr {
        Expr::Num(n) => Ok(*n),
        Expr::UnaryNeg(inner) => Ok(-eval_ast(inner, ctx, visited)?),
        Expr::Factorial(inner) => {
            let z = eval_ast(inner, ctx, visited)?;
            if z.im.abs() > 1e-12 || z.re < 0.0 || z.re > 170.0 || (z.re - z.re.round()).abs() > 1e-9
            {
                return Err(MathError::new("Factorial requires integer in 0..=170"));
            }
            let n = z.re.round() as u64;
            let prod = (1..=n).fold(1.0_f64, |acc, k| acc * k as f64);
            Ok(Complex64::new(prod, 0.0))
        }
        Expr::Var(name) => {
            if name == "x" {
                return ctx
                    .x
                    .map(|v| Complex64::new(v, 0.0))
                    .ok_or_else(|| MathError::new("Variable 'x' has no value"));
            }
            if let Some(def) = ctx.constants.get(name) {
                if !visited.insert(name.clone()) {
                    return Err(MathError::new(format!("Cyclic constant reference: {name}")));
                }
                let ast = parse(def)?;
                let val = eval_ast(&ast, ctx, visited)?;
                visited.remove(name);
                return Ok(val);
            }
            match name.to_ascii_lowercase().as_str() {
                "pi" => Ok(Complex64::new(PI, 0.0)),
                "e" => Ok(Complex64::new(E, 0.0)),
                "i" | "j" => Ok(Complex64::new(0.0, 1.0)),
                "tau" => Ok(Complex64::new(2.0 * PI, 0.0)),
                _ => Err(MathError::new(format!("Unknown identifier '{name}'"))),
            }
        }
        Expr::BinOp { op, left, right } => {
            let a = eval_ast(left, ctx, visited)?;
            let b = eval_ast(right, ctx, visited)?;
            match op {
                BinOp::Add => Ok(a + b),
                BinOp::Sub => Ok(a - b),
                BinOp::Mul => Ok(a * b),
                BinOp::Div => {
                    if b.norm_sqr() == 0.0 {
                        Err(MathError::new("Division by zero"))
                    } else {
                        Ok(a / b)
                    }
                }
                BinOp::Pow => Ok(a.powc(b)),
                BinOp::Parallel => {
                    let sum = a + b;
                    if sum.norm_sqr() == 0.0 {
                        Err(MathError::new("Parallel zero sum"))
                    } else {
                        Ok((a * b) / sum)
                    }
                }
            }
        }
        Expr::Call { name, args } => {
            let mut vals = Vec::with_capacity(args.len());
            for arg in args {
                vals.push(eval_ast(arg, ctx, visited)?);
            }
            eval_builtin(name, &vals, ctx.angle_mode)
        }
    }
}

fn require_args(name: &str, vals: &[Complex64], n: usize) -> Result<(), MathError> {
    if vals.len() != n {
        Err(MathError::new(format!("{name} expects {n} argument(s)")))
    } else {
        Ok(())
    }
}

fn require_min_args(name: &str, vals: &[Complex64], min: usize) -> Result<(), MathError> {
    if vals.len() < min {
        Err(MathError::new(format!(
            "{name} expects at least {min} argument(s)"
        )))
    } else {
        Ok(())
    }
}

fn eval_builtin(
    raw_name: &str,
    vals: &[Complex64],
    angle_mode: AngleMode,
) -> Result<Complex64, MathError> {
    let fname = raw_name.to_ascii_lowercase();
    let rad = angle_mode.to_rad_factor();
    match fname.as_str() {
        "abs" => {
            require_args(&fname, vals, 1)?;
            Ok(Complex64::new(vals[0].norm(), 0.0))
        }
        "sqrt" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].sqrt())
        }
        "sign" | "sgn" => {
            require_args(&fname, vals, 1)?;
            let s = if vals[0].re > 0.0 {
                1.0
            } else if vals[0].re < 0.0 {
                -1.0
            } else {
                0.0
            };
            Ok(Complex64::new(s, 0.0))
        }
        "round" => {
            require_args(&fname, vals, 1)?;
            Ok(Complex64::new(vals[0].re.round(), 0.0))
        }
        "trunc" | "truncate" => {
            require_args(&fname, vals, 1)?;
            Ok(Complex64::new(vals[0].re.trunc(), 0.0))
        }
        "floor" => {
            require_args(&fname, vals, 1)?;
            Ok(Complex64::new(vals[0].re.floor(), 0.0))
        }
        "ceil" => {
            require_args(&fname, vals, 1)?;
            Ok(Complex64::new(vals[0].re.ceil(), 0.0))
        }
        "exp" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].exp())
        }
        "ln" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].ln())
        }
        "log10" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].ln() / 10.0_f64.ln())
        }
        "log2" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].ln() / 2.0_f64.ln())
        }
        "log" => match vals.len() {
            1 => Ok(vals[0].ln() / 10.0_f64.ln()),
            // Leibnitz syntax: log(base, x)
            2 => Ok(vals[1].ln() / vals[0].ln()),
            _ => Err(MathError::new("log expects 1 or 2 arguments")),
        },
        "sin" => {
            require_args(&fname, vals, 1)?;
            Ok((vals[0] * rad).sin())
        }
        "cos" => {
            require_args(&fname, vals, 1)?;
            Ok((vals[0] * rad).cos())
        }
        "tan" => {
            require_args(&fname, vals, 1)?;
            Ok((vals[0] * rad).tan())
        }
        "asin" | "arcsin" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].asin() / rad)
        }
        "acos" | "arccos" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].acos() / rad)
        }
        "atan" | "arctan" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].atan() / rad)
        }
        "atan2" | "arctan2" => {
            require_args(&fname, vals, 2)?;
            Ok(Complex64::new(vals[0].re.atan2(vals[1].re) / rad, 0.0))
        }
        "sinh" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].sinh())
        }
        "cosh" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].cosh())
        }
        "tanh" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].tanh())
        }
        "asinh" | "arcsinh" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].asinh())
        }
        "acosh" | "arccosh" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].acosh())
        }
        "atanh" | "arctanh" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].atanh())
        }
        "re" => {
            require_args(&fname, vals, 1)?;
            Ok(Complex64::new(vals[0].re, 0.0))
        }
        "im" => {
            require_args(&fname, vals, 1)?;
            Ok(Complex64::new(vals[0].im, 0.0))
        }
        "arg" => {
            require_args(&fname, vals, 1)?;
            Ok(Complex64::new(vals[0].arg() / rad, 0.0))
        }
        "conj" | "conjugate" => {
            require_args(&fname, vals, 1)?;
            Ok(vals[0].conj())
        }
        "rotate" => {
            // Leibnitz help: rotate(complex number, angle to rotate in degrees)
            require_args(&fname, vals, 2)?;
            let theta = vals[1].re.to_radians();
            let rot = Complex64::new(theta.cos(), theta.sin());
            Ok(vals[0] * rot)
        }
        "min" => {
            require_min_args(&fname, vals, 1)?;
            let m = vals
                .iter()
                .map(|z| z.re)
                .fold(f64::INFINITY, f64::min);
            Ok(Complex64::new(m, 0.0))
        }
        "max" => {
            require_min_args(&fname, vals, 1)?;
            let m = vals
                .iter()
                .map(|z| z.re)
                .fold(f64::NEG_INFINITY, f64::max);
            Ok(Complex64::new(m, 0.0))
        }
        "parallel" => {
            require_min_args(&fname, vals, 2)?;
            let mut inv_sum = Complex64::new(0.0, 0.0);
            for &z in vals {
                if z.norm_sqr() == 0.0 {
                    return Ok(Complex64::new(0.0, 0.0));
                }
                inv_sum += Complex64::new(1.0, 0.0) / z;
            }
            if inv_sum.norm_sqr() == 0.0 {
                Err(MathError::new("Parallel conductance is zero"))
            } else {
                Ok(Complex64::new(1.0, 0.0) / inv_sum)
            }
        }
        _ => Err(MathError::new(format!("Unknown function '{raw_name}'"))),
    }
}

/// Format a complex result nicely for Leibnitz calculator tape display.
pub fn format_complex(z: Complex64) -> String {
    let re = if z.re.abs() < 1e-13 { 0.0 } else { z.re };
    let im = if z.im.abs() < 1e-13 { 0.0 } else { z.im };
    if im == 0.0 {
        format_float(re)
    } else if re == 0.0 {
        format!("{}i", format_float(im))
    } else if im > 0.0 {
        format!("{} + {}i", format_float(re), format_float(im))
    } else {
        format!("{} - {}i", format_float(re), format_float(-im))
    }
}

pub fn format_float(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let abs = v.abs();
    if !(1e-6..1e10).contains(&abs) {
        format!("{v:.6e}")
    } else {
        let s = format!("{v:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Leibnitz-style base formatting: Base 2 padded to multiple of 8, Base 16 padded to multiple of 2.
pub fn format_base_padded(value: u64, radix: u32) -> String {
    match radix {
        2 => {
            let raw = format!("{value:b}");
            let rem = raw.len() % 8;
            let pad = if rem == 0 { 0 } else { 8 - rem };
            format!("{}{}", "0".repeat(pad), raw)
        }
        8 => format!("{value:o}"),
        10 => format!("{value}"),
        16 => {
            let raw = format!("{value:X}");
            if raw.len() % 2 != 0 {
                format!("0{raw}")
            } else {
                raw
            }
        }
        r => {
            let mut n = value;
            if n == 0 {
                return "0".to_string();
            }
            const ALPH: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
            let r = (r as u64).max(2).min(ALPH.len() as u64);
            let mut chars = Vec::new();
            while n > 0 {
                chars.push(ALPH[(n % r) as usize] as char);
                n /= r;
            }
            chars.into_iter().rev().collect()
        }
    }
}

/// Convert positive integer (1..=3999) to uppercase Roman numeral for `gonvert`.
pub fn to_roman(mut n: u32) -> Result<String, MathError> {
    if n == 0 || n >= 4000 {
        return Err(MathError::new("Roman numerals support range 1..3999"));
    }
    const TABLE: &[(u32, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for &(val, sym) in TABLE {
        while n >= val {
            out.push_str(sym);
            n -= val;
        }
    }
    Ok(out)
}

/// Parse standard uppercase/lowercase Roman numeral to integer.
pub fn from_roman(s: &str) -> Result<u32, MathError> {
    let s = s.trim().to_ascii_uppercase();
    if s.is_empty() {
        return Err(MathError::new("Empty roman numeral"));
    }
    let val = |c: char| -> Option<u32> {
        match c {
            'I' => Some(1),
            'V' => Some(5),
            'X' => Some(10),
            'L' => Some(50),
            'C' => Some(100),
            'D' => Some(500),
            'M' => Some(1000),
            _ => None,
        }
    };
    let chars: Vec<char> = s.chars().collect();
    let mut total = 0_u32;
    for i in 0..chars.len() {
        let cur = val(chars[i]).ok_or_else(|| MathError::new("Invalid roman symbol"))?;
        let next = chars.get(i + 1).and_then(|&c| val(c)).unwrap_or(0);
        if cur < next {
            total = total.saturating_sub(cur);
        } else {
            total = total.saturating_add(cur);
        }
    }
    Ok(total)
}

/// Least-squares polynomial regression used by `gtkgraph` ("Curve fit").
/// Returns `(coefficients c0 + c1*x + ... + cdeg*x^deg, mse)`.
pub fn polynomial_fit(points: &[(f64, f64)], degree: usize) -> Result<(Vec<f64>, f64), MathError> {
    let n = points.len();
    let m = degree + 1;
    if n < m {
        return Err(MathError::new(format!(
            "Need at least {m} points for degree {degree}"
        )));
    }

    // Normal equations X^T X c = X^T y
    let mut a = vec![vec![0.0_f64; m + 1]; m];
    for row in 0..m {
        for col in 0..m {
            a[row][col] = points.iter().map(|&(x, _)| x.powi((row + col) as i32)).sum();
        }
        a[row][m] = points
            .iter()
            .map(|&(x, y)| y * x.powi(row as i32))
            .sum();
    }

    // Gaussian elimination with partial pivoting
    for col in 0..m {
        let mut best_row = col;
        let mut best_val = a[col][col].abs();
        for r in (col + 1)..m {
            if a[r][col].abs() > best_val {
                best_val = a[r][col].abs();
                best_row = r;
            }
        }
        if best_val < 1e-14 {
            return Err(MathError::new("Singular matrix in curve fit"));
        }
        a.swap(col, best_row);
        let pivot = a[col][col];
        for c in col..=m {
            a[col][c] /= pivot;
        }
        for r in 0..m {
            if r != col {
                let factor = a[r][col];
                for c in col..=m {
                    a[r][c] -= factor * a[col][c];
                }
            }
        }
    }

    let coeffs: Vec<f64> = a.iter().map(|row| row[m]).collect();
    let mse = points
        .iter()
        .map(|&(x, y)| {
            let pred: f64 = coeffs
                .iter()
                .enumerate()
                .map(|(p, &c)| c * x.powi(p as i32))
                .sum();
            (y - pred).powi(2)
        })
        .sum::<f64>()
        / n as f64;
    Ok((coeffs, mse))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leibnitz_parallel_and_complex() {
        let ctx = EvalContext::default();
        let p = eval_real("parallel(100, 100)", &ctx).unwrap();
        assert!((p - 50.0).abs() < 1e-9);
        let pipe = eval_real("100 | 100", &ctx).unwrap();
        assert!((pipe - 50.0).abs() < 1e-9);

        let rot = eval_complex("rotate(1+0i, 90)", &ctx).unwrap();
        assert!(rot.re.abs() < 1e-9 && (rot.im - 1.0).abs() < 1e-9);

        let lb = eval_real("log(2, 8)", &ctx).unwrap();
        assert!((lb - 3.0).abs() < 1e-9);
    }

    #[test]
    fn trig_modes_and_hex() {
        let mut ctx = EvalContext::default();
        ctx.angle_mode = AngleMode::Degrees;
        assert!((eval_real("sin(30)", &ctx).unwrap() - 0.5).abs() < 1e-9);
        assert!((eval_real("0xFF", &ctx).unwrap() - 255.0).abs() < 1e-9);
    }

    #[test]
    fn constants_and_cycle_detection() {
        let mut ctx = EvalContext::default();
        ctx.constants.insert("a".into(), "2*b".into());
        ctx.constants.insert("b".into(), "3*a".into());
        let err = eval_real("a + 1", &ctx).unwrap_err();
        assert!(err.message.contains("Cyclic"));

        ctx.constants.insert("g".into(), "9.80665".into());
        ctx.constants.insert("h".into(), "10".into());
        assert!((eval_real("2*g*h", &ctx).unwrap() - 196.133).abs() < 1e-6);
    }

    #[test]
    fn base_padding_and_roman_and_polyfit() {
        assert_eq!(format_base_padded(5, 2), "00000101");
        assert_eq!(format_base_padded(10, 16), "0A");
        assert_eq!(to_roman(2026).unwrap(), "MMXXVI");
        assert_eq!(from_roman("MMXXVI").unwrap(), 2026);

        let pts = vec![(0.0, 1.0), (1.0, 3.0), (2.0, 7.0), (3.0, 13.0)]; // 1 + x + x^2
        let (c, mse) = polynomial_fit(&pts, 2).unwrap();
        assert!((c[0] - 1.0).abs() < 1e-9);
        assert!((c[1] - 1.0).abs() < 1e-9);
        assert!((c[2] - 1.0).abs() < 1e-9);
        assert!(mse < 1e-18);
    }
}
