//! Recursive-descent parser.
//!
//! Grammar (v0):
//!
//! ```text
//! recipe     := "recipe" IDENT "{" item* "}"
//! item       := ingredient | step | serve
//! ingredient := "ingredient" IDENT ":" IDENT ("=" value)? ";"?
//! step       := "step" IDENT "{" action* "}"
//! action     := IDENT "(" arglist? ")" ";"?
//! arglist    := arg ("," arg)*
//! arg        := IDENT ":" value | value
//! value      := NUMBER IDENT | STRING | IDENT
//! serve      := "serve" IDENT ";"?
//! ```

use crate::ast::{Action, Arg, Expect, Ingredient, ObsKind, Recipe, Step, Tag, Type, Value};
use crate::error::Error;
use crate::lexer::{lex, Spanned, Tok};
use crate::unit::{unit, Dim};

pub fn parse(src: &str) -> Result<Recipe, Error> {
    let toks = lex(src)?;
    let mut p = Parser { toks, pos: 0 };
    p.recipe()
}

struct Parser {
    toks: Vec<Spanned>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Spanned {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn peek_at(&self, n: usize) -> &Spanned {
        &self.toks[(self.pos + n).min(self.toks.len() - 1)]
    }

    fn advance(&mut self) -> Spanned {
        let t = self.toks[self.pos.min(self.toks.len() - 1)].clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn at_sym(&self, c: char) -> bool {
        matches!(self.peek().tok, Tok::Sym(x) if x == c)
    }

    fn at_kw(&self, k: &str) -> bool {
        matches!(&self.peek().tok, Tok::Ident(s) if s == k)
    }

    fn eat_sym(&mut self, c: char) -> Result<(), Error> {
        if self.at_sym(c) {
            self.advance();
            Ok(())
        } else {
            Err(Error::new(self.peek().line, format!("expected `{c}`")))
        }
    }

    fn eat_kw(&mut self, k: &str) -> Result<(), Error> {
        if self.at_kw(k) {
            self.advance();
            Ok(())
        } else {
            Err(Error::new(self.peek().line, format!("expected `{k}`")))
        }
    }

    fn ident(&mut self) -> Result<String, Error> {
        let sp = self.advance();
        match sp.tok {
            Tok::Ident(s) => Ok(s),
            _ => Err(Error::new(sp.line, "expected a name")),
        }
    }

    /// A bare number, with no unit. `serves 4`.
    fn number(&mut self) -> Result<f64, Error> {
        let sp = self.advance();
        match sp.tok {
            Tok::Num(v) => Ok(v),
            _ => Err(Error::new(sp.line, "expected a number")),
        }
    }

    fn recipe(&mut self) -> Result<Recipe, Error> {
        let line = self.peek().line;
        self.eat_kw("recipe")?;
        let name = self.ident()?;
        self.eat_sym('{')?;

        let mut ingredients = Vec::new();
        let mut steps = Vec::new();
        let mut serve = None;
        let mut excludes = Vec::new();
        let mut expects = Vec::new();
        let mut serves = None;

        loop {
            if self.at_sym('}') {
                self.advance();
                break;
            }
            if self.at_kw("ingredient") {
                ingredients.push(self.ingredient()?);
            } else if self.at_kw("step") {
                steps.push(self.step()?);
            } else if self.at_kw("serves") {
                self.advance();
                serves = Some(self.number()?);
                let _ = self.eat_sym(';');
            } else if self.at_kw("expect") {
                expects.push(self.expect(ObsKind::Assert)?);
            } else if self.at_kw("predict") {
                expects.push(self.expect(ObsKind::Predict)?);
            } else if self.at_kw("measure") {
                expects.push(self.expect(ObsKind::Measure)?);
            } else if self.at_kw("serve") {
                self.advance();
                serve = Some(self.ident()?);
                let _ = self.eat_sym(';');
            } else if self.at_kw("exclude") {
                self.advance();
                loop {
                    excludes.push(self.ident()?);
                    if self.at_sym(',') {
                        self.advance();
                    } else {
                        break;
                    }
                }
                let _ = self.eat_sym(';');
            } else {
                return Err(Error::new(
                    self.peek().line,
                    "expected `ingredient`, `step`, `serve`, `exclude`, `expect`, or `}`",
                ));
            }
        }

        Ok(Recipe {
            name,
            ingredients,
            steps,
            serve,
            excludes,
            expects,
            serves,
            line,
        })
    }

    fn expect(&mut self, kind: ObsKind) -> Result<Expect, Error> {
        let line = self.peek().line;
        self.advance(); // the keyword
        self.eat_sym('(')?;
        let target = self.ident()?;

        let mut cmp = None;
        let mut value = None;
        if self.at_sym(',') {
            self.advance();
            cmp = Some(self.ident()?);
            self.eat_sym(':')?;
            value = Some(self.value()?);
        }
        self.eat_sym(')')?;
        let _ = self.eat_sym(';');

        Ok(Expect {
            kind,
            target,
            cmp,
            value,
            line,
        })
    }

    fn ingredient(&mut self) -> Result<Ingredient, Error> {
        let line = self.peek().line;
        self.eat_kw("ingredient")?;
        let name = self.ident()?;
        self.eat_sym(':')?;
        let ty_ident = self.ident()?;
        let ty = Type::from_ident(&ty_ident)
            .ok_or_else(|| Error::new(line, format!("unknown type `{ty_ident}`")))?;

        let init = if self.at_sym('=') {
            self.advance();
            Some(self.value()?)
        } else {
            None
        };

        let mut tags = Vec::new();
        if self.at_sym('[') {
            self.advance();
            loop {
                if self.at_sym(']') {
                    self.advance();
                    break;
                }
                let name = self.ident()?;
                let value = if self.at_sym(':') {
                    self.advance();
                    Some(self.ident()?)
                } else {
                    None
                };
                tags.push(Tag { name, value });
                if self.at_sym(',') {
                    self.advance();
                }
            }
        }

        let _ = self.eat_sym(';');

        Ok(Ingredient {
            name,
            ty,
            init,
            tags,
            line,
        })
    }

    fn step(&mut self) -> Result<Step, Error> {
        let line = self.peek().line;
        self.eat_kw("step")?;
        let name = self.ident()?;
        self.eat_sym('{')?;

        let mut actions = Vec::new();
        while !self.at_sym('}') {
            actions.push(self.action()?);
        }
        self.eat_sym('}')?;

        Ok(Step {
            name,
            actions,
            line,
        })
    }

    fn action(&mut self) -> Result<Action, Error> {
        let line = self.peek().line;
        let name = self.ident()?;
        self.eat_sym('(')?;

        let mut args = Vec::new();
        if !self.at_sym(')') {
            loop {
                args.push(self.arg()?);
                if self.at_sym(',') {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.eat_sym(')')?;
        let _ = self.eat_sym(';');

        Ok(Action { name, args, line })
    }

    fn arg(&mut self) -> Result<Arg, Error> {
        if let Tok::Ident(key) = self.peek().tok.clone() {
            if matches!(self.peek_at(1).tok, Tok::Sym(':')) {
                self.advance(); // the key
                self.advance(); // the colon
                let v = self.value()?;
                return Ok(Arg::Named(key, v));
            }
        }
        Ok(Arg::Pos(self.value()?))
    }

    fn value(&mut self) -> Result<Value, Error> {
        let sp = self.advance();
        match sp.tok {
            Tok::Num(v) => {
                // A number may stand alone (`at_least: 0.6`) or carry a unit.
                if !matches!(self.peek().tok, Tok::Ident(_)) {
                    return Ok(Value::Quantity {
                        value: v,
                        unit: String::new(),
                        dim: Dim::Dimensionless,
                        base: v,
                    });
                }
                let unit_sp = self.advance();
                let unit_name = match unit_sp.tok {
                    Tok::Ident(s) => s,
                    _ => {
                        return Err(Error::new(
                            unit_sp.line,
                            "expected a unit after the number",
                        ))
                    }
                };
                let (dim, factor) = unit(&unit_name).ok_or_else(|| {
                    Error::new(unit_sp.line, format!("unknown unit `{unit_name}`"))
                })?;
                Ok(Value::Quantity {
                    value: v,
                    unit: unit_name,
                    dim,
                    base: v * factor,
                })
            }
            Tok::Text(s) => Ok(Value::Text(s)),
            Tok::Ident(s) => Ok(Value::Ref(s)),
            _ => Err(Error::new(sp.line, "expected a value")),
        }
    }
}
