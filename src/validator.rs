const MAX_DEPTH: usize = 128;

#[derive(Debug)]
pub struct ValidationError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl ValidationError {
    pub fn print(&self) {
        println!(
            "  -> Error at line {}, column {}: {}",
            self.line, self.column, self.message
        );
    }
}

struct JsonParser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    column: usize,
    depth: usize,
}

impl JsonParser {
    fn new(input: &str) -> JsonParser {
        JsonParser {
            chars: input.chars().collect(),
            pos: 0,
            line: 1,
            column: 1,
            depth: 0,
        }
    }

    // Look at the current character without moving the cursor
    fn peek(&self) -> Option<char> {
        if self.pos < self.chars.len() {
            Some(self.chars[self.pos])
        } else {
            None
        }
    }

    // Consume the current character and update counters
    fn advance(&mut self) -> Option<char> {
        if self.pos < self.chars.len() {
            let ch = self.chars[self.pos];
            self.pos += 1;
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            Some(ch)
        } else {
            None
        }
    }

    // Skip spaces, tabs, and newlines
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn make_error(&self, msg: &str) -> ValidationError {
        ValidationError {
            line: self.line,
            column: self.column,
            message: msg.to_string(),
        }
    }

    fn parse_value(&mut self) -> Result<(), ValidationError> {
        self.skip_whitespace();

        match self.peek() {
            Some('{') => self.parse_object(),
            Some('[') => self.parse_array(),
            Some('"') => self.parse_string(),
            Some('t') => self.parse_literal("true"),
            Some('f') => self.parse_literal("false"),
            Some('n') => self.parse_literal("null"),
            Some('-' | '0'..='9') => self.parse_number(),
            Some(ch) => {
                let msg = format!("Unexpected character: '{}'", ch);
                Err(self.make_error(&msg))
            }
            None => Err(self.make_error("Unexpected end of input (expected a JSON value)")),
        }
    }

    fn parse_object(&mut self) -> Result<(), ValidationError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.make_error("Maximum nesting depth exceeded"));
        }

        self.advance(); 
        self.skip_whitespace();

        // Handle empty object: {}
        if self.peek() == Some('}') {
            self.advance();
            self.depth -= 1;
            return Ok(());
        }

        loop {
            self.skip_whitespace();

            if self.peek() != Some('"') {
                return Err(self.make_error("Object keys must be double-quoted strings"));
            }
            self.parse_string()?;

            self.skip_whitespace();

            if self.peek() != Some(':') {
                return Err(self.make_error("Expected ':' after object key"));
            }
            self.advance(); // consume ':'

            self.parse_value()?;
            self.skip_whitespace();

            match self.peek() {
                Some(',') => {
                    self.advance(); // consume ','
                    self.skip_whitespace();
                    if self.peek() == Some('}') {
                        return Err(self.make_error("Trailing comma before '}'"));
                    }
                }
                Some('}') => {
                    self.advance(); // consume closing '}'
                    break;
                }
                Some(ch) => {
                    let msg = format!("Expected ',' or '}}' in object, found '{}'", ch);
                    return Err(self.make_error(&msg));
                }
                None => {
                    return Err(self.make_error("Unterminated object (missing '}')"));
                }
            }
        }

        self.depth -= 1;
        Ok(())
    }

    fn parse_array(&mut self) -> Result<(), ValidationError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.make_error("Maximum nesting depth exceeded"));
        }

        self.advance(); // consume opening '['
        self.skip_whitespace();

        // Handle empty array: []
        if self.peek() == Some(']') {
            self.advance();
            self.depth -= 1;
            return Ok(());
        }

        loop {
            self.parse_value()?;
            self.skip_whitespace();

            match self.peek() {
                Some(',') => {
                    self.advance(); // consume ','
                    self.skip_whitespace();
                    if self.peek() == Some(']') {
                        return Err(self.make_error("Trailing comma before ']'"));
                    }
                }
                Some(']') => {
                    self.advance(); // consume closing ']'
                    break;
                }
                Some(ch) => {
                    let msg = format!("Expected ',' or ']' in array, found '{}'", ch);
                    return Err(self.make_error(&msg));
                }
                None => {
                    return Err(self.make_error("Unterminated array (missing ']')"));
                }
            }
        }

        self.depth -= 1;
        Ok(())
    }

    fn parse_literal(&mut self, expected: &str) -> Result<(), ValidationError> {
        for exp_ch in expected.chars() {
            match self.peek() {
                Some(ch) if ch == exp_ch => {
                    self.advance();
                }
                _ => {
                    let msg = format!("Invalid token (expected '{}')", expected);
                    return Err(self.make_error(&msg));
                }
            }
        }
        Ok(())
    }

    fn parse_string(&mut self) -> Result<(), ValidationError> {
        self.advance(); // consume opening '"'

        loop {
            match self.peek() {
                Some('"') => {
                    self.advance(); // consume closing '"'
                    return Ok(());
                }
                Some('\\') => {
                    self.advance(); // consume '\'
                    match self.peek() {
                        Some('"' | '\\' | '/' | 'b' | 'f' | 'n' | 'r' | 't') => {
                            self.advance();
                        }
                        Some('u') => {
                            self.advance(); // consume 'u'
                            for _ in 0..4 {
                                match self.peek() {
                                    Some(h) if h.is_ascii_hexdigit() => {
                                        self.advance();
                                    }
                                    _ => {
                                        return Err(self.make_error(
                                            "Invalid Unicode \\u escape (expected 4 hex digits)",
                                        ));
                                    }
                                }
                            }
                        }
                        Some(esc) => {
                            let msg = format!("Invalid escape sequence: '\\{}'", esc);
                            return Err(self.make_error(&msg));
                        }
                        None => {
                            return Err(self.make_error("Unexpected end of input after '\\'"));
                        }
                    }
                }
                Some(ch) if (ch as u32) < 32 => {
                    return Err(self.make_error("Unescaped control character inside JSON string"));
                }
                Some(_) => {
                    self.advance();
                }
                None => {
                    return Err(self.make_error("Unterminated string (missing closing '\"')"));
                }
            }
        }
    }

    fn parse_number(&mut self) -> Result<(), ValidationError> {
        if self.peek() == Some('-') {
            self.advance();
        }

        match self.peek() {
            Some('0') => {
                self.advance();
                if let Some('0'..='9') = self.peek() {
                    return Err(self.make_error("Leading zeros are not allowed in JSON numbers"));
                }
            }
            Some('1'..='9') => {
                while let Some('0'..='9') = self.peek() {
                    self.advance();
                }
            }
            _ => return Err(self.make_error("Invalid number (expected a digit)")),
        }

        if self.peek() == Some('.') {
            self.advance();
            match self.peek() {
                Some('0'..='9') => {
                    while let Some('0'..='9') = self.peek() {
                        self.advance();
                    }
                }
                _ => return Err(self.make_error("Expected at least one digit after '.'")),
            }
        }

        if self.peek() == Some('e') || self.peek() == Some('E') {
            self.advance();
            if self.peek() == Some('+') || self.peek() == Some('-') {
                self.advance();
            }
            match self.peek() {
                Some('0'..='9') => {
                    while let Some('0'..='9') = self.peek() {
                        self.advance();
                    }
                }
                _ => return Err(self.make_error("Expected at least one digit in exponent")),
            }
        }

        Ok(())
    }
}

pub fn validate_json(input: &str) -> Result<(), ValidationError> {
    let mut parser = JsonParser::new(input);
    parser.skip_whitespace();

    if parser.peek().is_none() {
        return Err(parser.make_error("Input is empty (no JSON content found)"));
    }

    parser.parse_value()?;
    parser.skip_whitespace();

    if let Some(ch) = parser.peek() {
        let msg = format!("Unexpected trailing character after JSON value: '{}'", ch);
        return Err(parser.make_error(&msg));
    }

    Ok(())
}