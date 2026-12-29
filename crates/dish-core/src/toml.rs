//! A tiny TOML subset.
//!
//! Only what the data files need: `[[table]]`, `key = "string"`, `key = 1.5`,
//! `key = ["a", "b"]`, and `#` comments. Written by hand because the project has
//! no external dependencies and a 200-line parser is cheaper than a supply chain.

use crate::ast::Type;
use crate::pantry::Item;

#[derive(Default)]
struct Partial {
    name: Option<String>,
    class: Option<String>,
    tags: Vec<String>,
    salt: f64,
    acid: f64,
    sugar: f64,
    umami: f64,
    fat: f64,
    aroma: f64,
}

fn unquote(s: &str) -> Result<String, String> {
    let s = s.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        Ok(s[1..s.len() - 1].to_string())
    } else {
        Err(format!("expected a quoted string, got `{s}`"))
    }
}

fn parse_array(s: &str) -> Result<Vec<String>, String> {
    let s = s.trim();
    if !s.starts_with('[') || !s.ends_with(']') {
        return Err(format!("expected an array, got `{s}`"));
    }
    let inner = &s[1..s.len() - 1];
    if inner.trim().is_empty() {
        return Ok(Vec::new());
    }
    inner
        .split(',')
        .map(|part| unquote(part.trim()))
        .collect::<Result<Vec<_>, _>>()
}

fn num(s: &str) -> Result<f64, String> {
    s.trim()
        .parse::<f64>()
        .map_err(|_| format!("expected a number, got `{s}`"))
}

impl Partial {
    fn finish(self, line: usize) -> Result<Item, String> {
        let name = self.name.ok_or_else(|| format!("line {line}: entry has no name"))?;
        let class_name = self
            .class
            .ok_or_else(|| format!("line {line}: `{name}` has no class"))?;
        let class = Type::from_ident(&class_name)
            .ok_or_else(|| format!("line {line}: unknown class `{class_name}`"))?;

        Ok(Item {
            name: Box::leak(name.into_boxed_str()),
            class,
            tags: Box::leak(
                self.tags
                    .into_iter()
                    .map(|t| &*Box::leak(t.into_boxed_str()))
                    .collect::<Vec<&'static str>>()
                    .into_boxed_slice(),
            ),
            salt_g: self.salt,
            acid_g: self.acid,
            sugar_g: self.sugar,
            umami: self.umami,
            fat_g: self.fat,
            aroma: self.aroma,
        })
    }
}

/// Parse a pantry file.
pub fn parse_pantry(src: &str) -> Result<Vec<Item>, String> {
    let mut items: Vec<Item> = Vec::new();
    let mut cur: Option<Partial> = None;
    let mut line_no = 0usize;

    for raw in src.lines() {
        line_no += 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[ingredient]]" {
            if let Some(p) = cur.take() {
                items.push(p.finish(line_no)?);
            }
            cur = Some(Partial::default());
            continue;
        }

        let Some(eq) = line.find('=') else {
            return Err(format!("line {line_no}: expected `key = value`"));
        };
        let key = line[..eq].trim();
        let val = line[eq + 1..].trim();

        let Some(p) = cur.as_mut() else {
            return Err(format!("line {line_no}: value outside a [[ingredient]] block"));
        };

        match key {
            "name" => p.name = Some(unquote(val)?),
            "class" => p.class = Some(unquote(val)?),
            "tags" => p.tags = parse_array(val)?,
            "salt" => p.salt = num(val)?,
            "acid" => p.acid = num(val)?,
            "sugar" => p.sugar = num(val)?,
            "umami" => p.umami = num(val)?,
            "fat" => p.fat = num(val)?,
            "aroma" => p.aroma = num(val)?,
            other => return Err(format!("line {line_no}: unknown key `{other}`")),
        }
    }

    if let Some(p) = cur.take() {
        items.push(p.finish(line_no)?);
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_small_file() {
        let src = r#"
# a comment
[[ingredient]]
name = "butter"
class = "Fat"
tags = ["fat"]
salt = 0.6
fat = 81

[[ingredient]]
name = "milk"
class = "Liquid"
tags = ["milk_protein"]
"#;
        let items = parse_pantry(src).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "butter");
        assert_eq!(items[0].fat_g, 81.0);
        assert_eq!(items[1].tags, vec!["milk_protein"]);
    }

    #[test]
    fn rejects_an_unknown_class() {
        let src = "[[ingredient]]\nname = \"x\"\nclass = \"Nonsense\"\n";
        assert!(parse_pantry(src).is_err());
    }
}
