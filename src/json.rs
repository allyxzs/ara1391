//! Minimal JSON parser (no external crates) for scenario input.
use crate::nucleo::Scenario;

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Obj(Vec<(String, Value)>),
    Arr(Vec<Value>),
    Str(String),
    Num(f64),
    Bool,
    Null,
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Result<char, String> {
        self.ws();
        self.chars.get(self.pos).copied().ok_or_else(|| "unexpected end of JSON".to_string())
    }
    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.peek()? == c {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("expected '{}' in JSON", c))
        }
    }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            '{' => {
                self.pos += 1;
                let mut obj = Vec::new();
                if self.peek()? == '}' {
                    self.pos += 1;
                    return Ok(Value::Obj(obj));
                }
                loop {
                    let key = match self.value()? {
                        Value::Str(s) => s,
                        _ => return Err("object key must be a string".into()),
                    };
                    self.expect(':')?;
                    let val = self.value()?;
                    obj.push((key, val));
                    match self.peek()? {
                        ',' => self.pos += 1,
                        '}' => {
                            self.pos += 1;
                            return Ok(Value::Obj(obj));
                        }
                        c => return Err(format!("unexpected '{}' in object", c)),
                    }
                }
            }
            '[' => {
                self.pos += 1;
                let mut arr = Vec::new();
                if self.peek()? == ']' {
                    self.pos += 1;
                    return Ok(Value::Arr(arr));
                }
                loop {
                    arr.push(self.value()?);
                    match self.peek()? {
                        ',' => self.pos += 1,
                        ']' => {
                            self.pos += 1;
                            return Ok(Value::Arr(arr));
                        }
                        c => return Err(format!("unexpected '{}' in array", c)),
                    }
                }
            }
            '"' => Ok(Value::Str(self.string()?)),
            't' | 'f' => {
                self.literal()?;
                Ok(Value::Bool)
            }
            'n' => {
                self.literal()?;
                Ok(Value::Null)
            }
            _ => self.number(),
        }
    }
    fn literal(&mut self) -> Result<(), String> {
        while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_alphabetic() {
            self.pos += 1;
        }
        Ok(())
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], '0'..='9' | '.' | '-' | '+' | 'e' | 'E')
        {
            self.pos += 1;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().map(Value::Num).map_err(|_| format!("invalid number '{}'", text))
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect('"')?;
        let mut out = String::new();
        loop {
            let c = *self.chars.get(self.pos).ok_or("unterminated string")?;
            self.pos += 1;
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = *self.chars.get(self.pos).ok_or("unterminated escape")?;
                    self.pos += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'u' => {
                            let hex: String = self.chars.get(self.pos..self.pos + 4)
                                .ok_or("bad \\u escape")?.iter().collect();
                            self.pos += 4;
                            let code = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "bad \\u escape")?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err(format!("invalid escape '\\{}'", e)),
                    }
                }
                c => out.push(c),
            }
        }
    }
}

fn get<'a>(obj: &'a [(String, Value)], key: &str) -> Option<&'a Value> {
    obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}
fn as_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::Str(s)) => s.clone(),
        _ => String::new(),
    }
}
fn as_list(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Arr(items)) => items
            .iter()
            .filter_map(|i| if let Value::Str(s) = i { Some(s.clone()) } else { None })
            .collect(),
        _ => Vec::new(),
    }
}

/// Parse {"scenarios":[{title,year,theme,driver,uncertainty,impact,signals,actors}]}
/// (also accepts a bare array of scenario objects).
pub fn parse_scenarios(input: &str) -> Result<Vec<Scenario>, String> {
    let mut p = Parser { chars: input.chars().collect(), pos: 0 };
    let root = p.value()?;
    let items = match &root {
        Value::Arr(a) => a.clone(),
        Value::Obj(o) => match get(o, "scenarios") {
            Some(Value::Arr(a)) => a.clone(),
            _ => return Err("missing \"scenarios\" array".into()),
        },
        _ => return Err("expected an object with \"scenarios\" or an array".into()),
    };
    if items.is_empty() {
        return Err("no scenarios: provide at least one scenario".into());
    }
    let mut out = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let obj = match item {
            Value::Obj(o) => o,
            _ => return Err(format!("scenario {} is not an object", i + 1)),
        };
        let title = as_str(get(obj, "title"));
        let num = |key: &str| -> Result<f64, String> {
            match get(obj, key) {
                Some(Value::Num(n)) => Ok(*n),
                _ => Err(format!("missing numeric \"{}\" in scenario '{}'", key, title)),
            }
        };
        let year_f = num("year")?;
        if year_f.fract() != 0.0 {
            return Err(format!("invalid year {} in '{}': year must be an integer", year_f, title));
        }
        let uncertainty = num("uncertainty")?;
        let impact = num("impact")?;
        out.push(Scenario {
            title,
            year: year_f as i32,
            theme: as_str(get(obj, "theme")),
            driver: as_str(get(obj, "driver")),
            uncertainty,
            impact,
            signals: as_list(get(obj, "signals")),
            actors: as_list(get(obj, "actors")),
        });
    }
    Ok(out)
}
