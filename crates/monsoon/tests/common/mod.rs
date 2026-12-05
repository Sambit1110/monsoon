#![allow(dead_code)]
use monsoon::errors::MonsoonError;

/// The (line, message, try) of an error result; panics if the result is Ok.
pub fn err_of<T>(r: Result<T, MonsoonError>) -> (usize, String, Option<String>) {
    match r {
        Ok(_) => panic!("expected an error, got Ok"),
        Err(e) => (e.line, e.message, e.try_instead),
    }
}

/// Compile and run a program with a scripted host; returns what it showed and how it ended.
/// A compile error comes back as `RunResult::Error` with nothing shown.
pub fn run_src(src: &str, answers: &[&str]) -> (Vec<String>, monsoon::vm::RunResult) {
    match monsoon::compile::compile(src) {
        Err(e) => (Vec::new(), monsoon::vm::RunResult::Error(e)),
        Ok(program) => {
            let mut host = monsoon::host::ScriptedHost::new(answers);
            let result = monsoon::vm::run_program(&program, &mut host);
            (host.transcript, result)
        }
    }
}

/// The (answers, transcript) of an expected-output JSON file.
pub fn read_expected(path: &std::path::Path) -> (Vec<String>, Vec<String>) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("can't read {}: {e}", path.display()));
    parse_expected(&text)
}

/// The (answers, transcript) of expected-output JSON text.
pub fn parse_expected(text: &str) -> (Vec<String>, Vec<String>) {
    let mut p = JsonParser {
        chars: text.chars().collect(),
        at: 0,
    };
    let value = p.value();
    p.space();
    assert!(p.at == p.chars.len(), "extra text after the JSON value");
    let Json::Object(fields) = value else {
        panic!("expected a JSON object");
    };
    let strings = |key: &str| -> Vec<String> {
        match fields.iter().find(|(k, _)| k == key) {
            Some((_, Json::Array(items))) => items
                .iter()
                .map(|i| match i {
                    Json::Str(s) => s.clone(),
                    _ => panic!("`{key}` must hold only strings"),
                })
                .collect(),
            _ => panic!("expected an array called `{key}`"),
        }
    };
    (strings("answers"), strings("transcript"))
}

enum Json {
    Object(Vec<(String, Json)>),
    Array(Vec<Json>),
    Str(String),
    Other,
}

struct JsonParser {
    chars: Vec<char>,
    at: usize,
}

impl JsonParser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn next(&mut self) -> char {
        let c = self.peek().expect("the JSON ended too early");
        self.at += 1;
        c
    }

    fn expect(&mut self, want: char) {
        let got = self.next();
        assert!(got == want, "expected `{want}` in JSON, got `{got}`");
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.at += 1;
        }
    }

    fn value(&mut self) -> Json {
        self.space();
        match self.peek().expect("the JSON ended too early") {
            '{' => {
                self.at += 1;
                let mut fields = Vec::new();
                self.space();
                if self.peek() == Some('}') {
                    self.at += 1;
                    return Json::Object(fields);
                }
                loop {
                    self.space();
                    let key = self.string();
                    self.space();
                    self.expect(':');
                    fields.push((key, self.value()));
                    self.space();
                    match self.next() {
                        ',' => continue,
                        '}' => return Json::Object(fields),
                        c => panic!("expected `,` or `}}` in JSON, got `{c}`"),
                    }
                }
            }
            '[' => {
                self.at += 1;
                let mut items = Vec::new();
                self.space();
                if self.peek() == Some(']') {
                    self.at += 1;
                    return Json::Array(items);
                }
                loop {
                    items.push(self.value());
                    self.space();
                    match self.next() {
                        ',' => continue,
                        ']' => return Json::Array(items),
                        c => panic!("expected `,` or `]` in JSON, got `{c}`"),
                    }
                }
            }
            '"' => Json::Str(self.string()),
            _ => {
                // Numbers, true, false and null: not used by these files, skipped over.
                while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || "+-.".contains(c))
                {
                    self.at += 1;
                }
                Json::Other
            }
        }
    }

    fn hex4(&mut self) -> u32 {
        let mut n = 0;
        for _ in 0..4 {
            let d = self.next().to_digit(16).expect("bad \\u escape in JSON");
            n = n * 16 + d;
        }
        n
    }

    fn string(&mut self) -> String {
        self.expect('"');
        let mut out = String::new();
        loop {
            match self.next() {
                '"' => return out,
                '\\' => match self.next() {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let first = self.hex4();
                        let code = if (0xD800..0xDC00).contains(&first) {
                            self.expect('\\');
                            self.expect('u');
                            let second = self.hex4();
                            assert!(
                                (0xDC00..0xE000).contains(&second),
                                "a high surrogate must be followed by a low one"
                            );
                            0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
                        } else {
                            first
                        };
                        out.push(char::from_u32(code).expect("bad \\u escape in JSON"));
                    }
                    c => panic!("unknown escape `\\{c}` in JSON"),
                },
                c => out.push(c),
            }
        }
    }
}
