use super::value::Value;
use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, PartialEq)]
pub enum ParseError {
    UnexpectedEof,
    UnexpectedToken(char),
    InvalidString,
    InvalidNumber,
    InvalidLiteral,
}

pub fn parse(input: &str) -> Result<Value, ParseError> {
    let mut parser = Parser::new(input);
    let value = parser.parse_value()?;
    parser.skip_whitespace();
    if parser.chars.peek().is_some() {
        return Err(ParseError::UnexpectedToken(parser.chars.next().unwrap()));
    }
    Ok(value)
}

struct Parser<'a> {
    chars: Peekable<Chars<'a>>,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars().peekable(),
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.chars.peek() {
            if c.is_whitespace() {
                self.chars.next();
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self) -> Result<Value, ParseError> {
        self.skip_whitespace();
        match self.chars.peek() {
            Some(&'"') => self.parse_string().map(Value::String),
            Some(&'{') => self.parse_object().map(Value::Object),
            Some(&'[') => self.parse_array().map(Value::Array),
            Some(&'t') | Some(&'f') => self.parse_bool().map(Value::Bool),
            Some(&'n') => self.parse_null().map(|_| Value::Null),
            Some(&c) if c.is_ascii_digit() || c == '-' => self.parse_number().map(Value::Number),
            Some(&c) => Err(ParseError::UnexpectedToken(c)),
            None => Err(ParseError::UnexpectedEof),
        }
    }

    fn parse_string(&mut self) -> Result<String, ParseError> {
        self.chars.next(); // consume '"'
        let mut result = String::new();
        while let Some(c) = self.chars.next() {
            match c {
                '"' => return Ok(result),
                '\\' => {
                    match self.chars.next() {
                        Some('"') => result.push('"'),
                        Some('\\') => result.push('\\'),
                        Some('/') => result.push('/'),
                        Some('b') => result.push('\x08'),
                        Some('f') => result.push('\x0C'),
                        Some('n') => result.push('\n'),
                        Some('r') => result.push('\r'),
                        Some('t') => result.push('\t'),
                        // Unicode escape \uXXXX (simplified)
                        Some('u') => {
                            let mut hex = String::new();
                            for _ in 0..4 {
                                if let Some(hc) = self.chars.next() {
                                    hex.push(hc);
                                } else {
                                    return Err(ParseError::InvalidString);
                                }
                            }
                            if let Ok(val) = u32::from_str_radix(&hex, 16) {
                                if let Some(char_val) = std::char::from_u32(val) {
                                    result.push(char_val);
                                } else {
                                    return Err(ParseError::InvalidString);
                                }
                            } else {
                                return Err(ParseError::InvalidString);
                            }
                        }
                        _ => return Err(ParseError::InvalidString),
                    }
                }
                _ => result.push(c),
            }
        }
        Err(ParseError::UnexpectedEof)
    }

    fn parse_number(&mut self) -> Result<f64, ParseError> {
        let mut num_str = String::new();
        if let Some(&'-') = self.chars.peek() {
            num_str.push(self.chars.next().unwrap());
        }

        let mut has_digits = false;
        while let Some(&c) = self.chars.peek() {
            if c.is_ascii_digit() {
                num_str.push(self.chars.next().unwrap());
                has_digits = true;
            } else {
                break;
            }
        }

        if !has_digits {
            return Err(ParseError::InvalidNumber);
        }

        if let Some(&'.') = self.chars.peek() {
            num_str.push(self.chars.next().unwrap());
            let mut has_frac_digits = false;
            while let Some(&c) = self.chars.peek() {
                if c.is_ascii_digit() {
                    num_str.push(self.chars.next().unwrap());
                    has_frac_digits = true;
                } else {
                    break;
                }
            }
            if !has_frac_digits {
                return Err(ParseError::InvalidNumber);
            }
        }

        if let Some(&'e') | Some(&'E') = self.chars.peek() {
            num_str.push(self.chars.next().unwrap());
            if let Some(&'+') | Some(&'-') = self.chars.peek() {
                num_str.push(self.chars.next().unwrap());
            }
            let mut has_exp_digits = false;
            while let Some(&c) = self.chars.peek() {
                if c.is_ascii_digit() {
                    num_str.push(self.chars.next().unwrap());
                    has_exp_digits = true;
                } else {
                    break;
                }
            }
            if !has_exp_digits {
                return Err(ParseError::InvalidNumber);
            }
        }

        num_str
            .parse::<f64>()
            .map_err(|_| ParseError::InvalidNumber)
    }

    fn parse_object(&mut self) -> Result<HashMap<String, Value>, ParseError> {
        self.chars.next(); // consume '{'
        let mut obj = HashMap::new();
        self.skip_whitespace();
        if let Some(&'}') = self.chars.peek() {
            self.chars.next();
            return Ok(obj);
        }

        loop {
            self.skip_whitespace();
            if self.chars.peek() != Some(&'"') {
                return Err(ParseError::UnexpectedToken(
                    *self.chars.peek().unwrap_or(&' '),
                ));
            }
            let key = self.parse_string()?;
            self.skip_whitespace();
            if self.chars.next() != Some(':') {
                return Err(ParseError::UnexpectedToken(':'));
            }
            let val = self.parse_value()?;
            obj.insert(key, val);

            self.skip_whitespace();
            match self.chars.next() {
                Some(',') => continue,
                Some('}') => return Ok(obj),
                Some(c) => return Err(ParseError::UnexpectedToken(c)),
                None => return Err(ParseError::UnexpectedEof),
            }
        }
    }

    fn parse_array(&mut self) -> Result<Vec<Value>, ParseError> {
        self.chars.next(); // consume '['
        let mut arr = Vec::new();
        self.skip_whitespace();
        if let Some(&']') = self.chars.peek() {
            self.chars.next();
            return Ok(arr);
        }

        loop {
            let val = self.parse_value()?;
            arr.push(val);

            self.skip_whitespace();
            match self.chars.next() {
                Some(',') => continue,
                Some(']') => return Ok(arr),
                Some(c) => return Err(ParseError::UnexpectedToken(c)),
                None => return Err(ParseError::UnexpectedEof),
            }
        }
    }

    fn parse_bool(&mut self) -> Result<bool, ParseError> {
        if self.expect("true") {
            Ok(true)
        } else if self.expect("false") {
            Ok(false)
        } else {
            Err(ParseError::InvalidLiteral)
        }
    }

    fn parse_null(&mut self) -> Result<(), ParseError> {
        if self.expect("null") {
            Ok(())
        } else {
            Err(ParseError::InvalidLiteral)
        }
    }

    fn expect(&mut self, s: &str) -> bool {
        for expected_c in s.chars() {
            if self.chars.peek() == Some(&expected_c) {
                self.chars.next();
            } else {
                return false;
            }
        }
        true
    }
}
