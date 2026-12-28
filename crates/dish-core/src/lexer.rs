//! Lexer. Turns recipe source into positioned tokens.
//!
//! Deliberately tiny: identifiers, numbers, quoted strings and a handful of
//! punctuation marks. `#` starts a comment.

use crate::error::Error;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Ident(String),
    Num(f64),
    Text(String),
    Sym(char),
}

#[derive(Clone, Debug)]
pub struct Spanned {
    pub tok: Tok,
    pub line: usize,
}

pub fn lex(src: &str) -> Result<Vec<Spanned>, Error> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;

    while i < chars.len() {
        let c = chars[i];
        match c {
            '\n' => {
                line += 1;
                i += 1;
            }
            ' ' | '\t' | '\r' => i += 1,
            '#' => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '{' | '}' | '(' | ')' | ':' | ',' | '=' | ';' | '[' | ']' => {
                out.push(Spanned {
                    tok: Tok::Sym(c),
                    line,
                });
                i += 1;
            }
            '"' => {
                i += 1;
                let mut s = String::new();
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 1;
                        s.push(chars[i]);
                    } else {
                        s.push(chars[i]);
                    }
                    i += 1;
                }
                if i >= chars.len() {
                    return Err(Error::new(line, "unterminated string"));
                }
                i += 1;
                out.push(Spanned {
                    tok: Tok::Text(s),
                    line,
                });
            }
            _ if c.is_ascii_digit() => {
                let mut s = String::new();
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    s.push(chars[i]);
                    i += 1;
                }
                let v: f64 = s
                    .parse()
                    .map_err(|_| Error::new(line, format!("bad number `{s}`")))?;
                out.push(Spanned {
                    tok: Tok::Num(v),
                    line,
                });
            }
            _ if is_ident_start(c) => {
                let mut s = String::new();
                while i < chars.len() && is_ident_char(chars[i]) {
                    s.push(chars[i]);
                    i += 1;
                }
                out.push(Spanned {
                    tok: Tok::Ident(s),
                    line,
                });
            }
            _ => {
                return Err(Error::new(line, format!("unexpected character `{c}`")));
            }
        }
    }

    out.push(Spanned {
        tok: Tok::Sym('\0'),
        line,
    });
    Ok(out)
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '°'
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '°'
}
