const MaximumDepth: usize = 64;

#[derive(Clone)]
pub enum JsonValue {
    Null,
    Boolean(bool),
    Number(f64),
    Text(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    pub fn Get(&self, Key: &str) -> Option<&JsonValue> {
        self.Entries().iter().rev().find(|(Name, _)| Name.as_str() == Key).map(|(_, Value)| Value)
    }

    pub fn Entries(&self) -> &[(String, JsonValue)] {
        match self {
            JsonValue::Object(Entries) => Entries,
            _ => &[],
        }
    }

    pub fn AsBoolean(&self) -> Option<bool> {
        match self {
            JsonValue::Boolean(Value) => Some(*Value),
            _ => None,
        }
    }

    pub fn AsNumber(&self) -> Option<f64> {
        match self {
            JsonValue::Number(Value) => Some(*Value),
            _ => None,
        }
    }

    pub fn AsText(&self) -> Option<&str> {
        match self {
            JsonValue::Text(Value) => Some(Value),
            _ => None,
        }
    }

    pub fn Describe(&self) -> String {
        match self {
            JsonValue::Null => "null".to_string(),
            JsonValue::Boolean(Value) => Value.to_string(),
            JsonValue::Number(Value) => Value.to_string(),
            JsonValue::Text(Value) => format!("\"{}\"", Value.replace('\\', "\\\\").replace('"', "\\\"")),
            JsonValue::Array(Values) => format!("[{}]", Values.iter().map(JsonValue::Describe).collect::<Vec<String>>().join(", ")),
            JsonValue::Object(Entries) => {
                let Parts: Vec<String> = Entries.iter().map(|(Name, Value)| format!("\"{Name}\": {}", Value.Describe())).collect();
                format!("{{{}}}", Parts.join(", "))
            }
        }
    }

    pub fn AsList(&self) -> &[JsonValue] {
        match self {
            JsonValue::Array(Values) => Values,
            _ => &[],
        }
    }
}

pub struct JsonParser {
    Characters: Vec<char>,
    Position: usize,
}

impl JsonParser {
    pub fn Parse(Source: &str) -> Result<JsonValue, String> {
        let mut Parser = JsonParser { Characters: Source.chars().collect(), Position: 0 };
        let Value = Parser.ParseValue(0)?;
        Parser.SkipTrivia();
        if Parser.Position < Parser.Characters.len() {
            return Err(Parser.Failure("Unexpected Content After Document"));
        }
        Ok(Value)
    }

    fn Peek(&self, Offset: usize) -> Option<char> {
        self.Characters.get(self.Position + Offset).copied()
    }

    fn Advance(&mut self) -> Option<char> {
        let Character = self.Peek(0);
        self.Position += 1;
        Character
    }

    fn Failure(&self, Message: &str) -> String {
        let Line = self.Characters.iter().take(self.Position).filter(|Character| **Character == '\n').count() + 1;
        format!("{Message} At Line {Line}")
    }

    fn SkipTrivia(&mut self) {
        loop {
            match (self.Peek(0), self.Peek(1)) {
                (Some(Character), _) if Character.is_whitespace() => self.Position += 1,
                (Some('/'), Some('/')) => {
                    while !matches!(self.Peek(0), None | Some('\n')) {
                        self.Position += 1;
                    }
                }
                (Some('/'), Some('*')) => {
                    self.Position += 2;
                    while self.Peek(0).is_some() && !(self.Peek(0) == Some('*') && self.Peek(1) == Some('/')) {
                        self.Position += 1;
                    }
                    self.Position += 2;
                }
                _ => return,
            }
        }
    }

    fn ParseValue(&mut self, Depth: usize) -> Result<JsonValue, String> {
        if Depth > MaximumDepth {
            return Err(self.Failure("Document Is Nested Too Deeply"));
        }
        self.SkipTrivia();
        match self.Peek(0) {
            Some('{') => self.ParseObject(Depth),
            Some('[') => self.ParseArray(Depth),
            Some('"') => Ok(JsonValue::Text(self.ParseText()?)),
            Some(Character) if Character == '-' || Character.is_ascii_digit() => self.ParseNumber(),
            Some(_) => self.ParseKeyword(),
            None => Err(self.Failure("Unexpected End Of Document")),
        }
    }

    fn ParseObject(&mut self, Depth: usize) -> Result<JsonValue, String> {
        self.Position += 1;
        let mut Entries = Vec::new();
        loop {
            self.SkipTrivia();
            if self.Peek(0) == Some('}') {
                self.Position += 1;
                return Ok(JsonValue::Object(Entries));
            }
            if self.Peek(0) != Some('"') {
                return Err(self.Failure("Expected A Key"));
            }
            let Key = self.ParseText()?;
            self.SkipTrivia();
            if self.Advance() != Some(':') {
                return Err(self.Failure("Expected A Colon"));
            }
            let Value = self.ParseValue(Depth + 1)?;
            Entries.push((Key, Value));
            self.SkipTrivia();
            match self.Peek(0) {
                Some(',') => self.Position += 1,
                Some('}') => {}
                _ => return Err(self.Failure("Expected A Comma Or Closing Brace")),
            }
        }
    }

    fn ParseArray(&mut self, Depth: usize) -> Result<JsonValue, String> {
        self.Position += 1;
        let mut Values = Vec::new();
        loop {
            self.SkipTrivia();
            if self.Peek(0) == Some(']') {
                self.Position += 1;
                return Ok(JsonValue::Array(Values));
            }
            Values.push(self.ParseValue(Depth + 1)?);
            self.SkipTrivia();
            match self.Peek(0) {
                Some(',') => self.Position += 1,
                Some(']') => {}
                _ => return Err(self.Failure("Expected A Comma Or Closing Bracket")),
            }
        }
    }

    fn ParseText(&mut self) -> Result<String, String> {
        self.Position += 1;
        let mut Value = String::new();
        loop {
            match self.Advance() {
                Some('"') => return Ok(Value),
                Some('\\') => match self.Advance() {
                    Some('n') => Value.push('\n'),
                    Some('t') => Value.push('\t'),
                    Some('r') => Value.push('\r'),
                    Some('b') => Value.push('\u{8}'),
                    Some('f') => Value.push('\u{c}'),
                    Some('u') => {
                        let Digits: String = (0..4).filter_map(|_| self.Advance()).collect();
                        let Code = u32::from_str_radix(&Digits, 16).map_err(|_| self.Failure("Invalid Unicode Escape"))?;
                        Value.push(char::from_u32(Code).unwrap_or('\u{fffd}'));
                    }
                    Some(Other) => Value.push(Other),
                    None => return Err(self.Failure("Unterminated Text")),
                },
                Some(Character) => Value.push(Character),
                None => return Err(self.Failure("Unterminated Text")),
            }
        }
    }

    fn ParseNumber(&mut self) -> Result<JsonValue, String> {
        let Start = self.Position;
        while self.Peek(0).map_or(false, |Character| Character.is_ascii_digit() || matches!(Character, '-' | '+' | '.' | 'e' | 'E')) {
            self.Position += 1;
        }
        let Digits: String = self.Characters[Start..self.Position].iter().collect();
        Digits.parse::<f64>().map(JsonValue::Number).map_err(|_| self.Failure("Invalid Number"))
    }

    fn ParseKeyword(&mut self) -> Result<JsonValue, String> {
        let mut Word = String::new();
        while let Some(Character) = self.Peek(0).filter(|Character| Character.is_ascii_alphabetic()) {
            Word.push(Character);
            self.Position += 1;
        }
        match Word.as_str() {
            "true" => Ok(JsonValue::Boolean(true)),
            "false" => Ok(JsonValue::Boolean(false)),
            "null" => Ok(JsonValue::Null),
            _ => Err(self.Failure("Unknown Value")),
        }
    }
}
