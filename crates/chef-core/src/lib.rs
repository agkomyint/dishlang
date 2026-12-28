//! Chef core: lexer, parser, AST, type checker, and the effect boundary.
//!
//! Everything in this crate is pure. No file I/O, no clock, no hardware.
//! The only side effects a recipe can cause go through [`effect::Cooker`].

pub mod ast;
pub mod check;
pub mod effect;
pub mod error;
pub mod interp;
pub mod lexer;
pub mod parser;
pub mod unit;
