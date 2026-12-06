//! A small JSON reader, just enough to read the saved paint selection.
//!
//! It accepts exactly what `JSON.parse` accepts (up to a nesting limit), but
//! keeps only objects and strings; any other value is read and dropped.

/// A JSON value, reduced to what the game reads.
#[derive(Debug, PartialEq)]
pub enum Json {
    Object(Vec<(String, Json)>),
    String(String),
    /// Numbers, booleans, `null` and arrays.
    Other,
}

impl Json {
    /// Parses a whole JSON text; `None` if it is not valid JSON.
    pub fn parse(text: &str) -> Option<Self> {
        let mut reader = Reader {
            bytes: text.as_bytes(),
            position: 0,
        };
        let value = reader.value(0)?;
        reader.skip_whitespace();
        (reader.position == reader.bytes.len()).then_some(value)
    }

    /// The string member `key` of an object; the last one wins, as in JavaScript.
    pub fn string_member(&self, key: &str) -> Option<&str> {
        let Self::Object(members) = self else {
            return None;
        };
        match members.iter().rev().find(|(name, _)| name == key) {
            Some((_, Self::String(value))) => Some(value),
            _ => None,
        }
    }
}

/// Deeper nesting is rejected, so that hostile data cannot overflow the stack.
const MAX_DEPTH: usize = 64;

struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.position).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.position += 1;
        Some(byte)
    }

    fn expect(&mut self, byte: u8) -> Option<()> {
        (self.next()? == byte).then_some(())
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.position += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Option<Json> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.skip_whitespace();
        match self.peek()? {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => self.string().map(Json::String),
            b't' => self.literal("true"),
            b'f' => self.literal("false"),
            b'n' => self.literal("null"),
            _ => self.number(),
        }
    }

    fn literal(&mut self, word: &str) -> Option<Json> {
        let end = self.position + word.len();
        (self.bytes.get(self.position..end)? == word.as_bytes()).then_some(())?;
        self.position = end;
        Some(Json::Other)
    }

    fn object(&mut self, depth: usize) -> Option<Json> {
        self.expect(b'{')?;
        let mut members = Vec::new();
        self.skip_whitespace();
        if self.peek()? == b'}' {
            self.position += 1;
            return Some(Json::Object(members));
        }
        loop {
            self.skip_whitespace();
            let key = self.string()?;
            self.skip_whitespace();
            self.expect(b':')?;
            members.push((key, self.value(depth + 1)?));
            self.skip_whitespace();
            match self.next()? {
                b',' => continue,
                b'}' => return Some(Json::Object(members)),
                _ => return None,
            }
        }
    }

    fn array(&mut self, depth: usize) -> Option<Json> {
        self.expect(b'[')?;
        self.skip_whitespace();
        if self.peek()? == b']' {
            self.position += 1;
            return Some(Json::Other);
        }
        loop {
            self.value(depth + 1)?;
            self.skip_whitespace();
            match self.next()? {
                b',' => continue,
                b']' => return Some(Json::Other),
                _ => return None,
            }
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.position;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.position += 1;
        }
        self.position - start
    }

    /// `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`
    fn number(&mut self) -> Option<Json> {
        if self.peek() == Some(b'-') {
            self.position += 1;
        }
        match self.peek()? {
            b'0' => self.position += 1,
            b'1'..=b'9' => {
                self.digits();
            }
            _ => return None,
        }
        if self.peek() == Some(b'.') {
            self.position += 1;
            (self.digits() > 0).then_some(())?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.position += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.position += 1;
            }
            (self.digits() > 0).then_some(())?;
        }
        Some(Json::Other)
    }

    fn string(&mut self) -> Option<String> {
        self.expect(b'"')?;
        let mut text = String::new();
        loop {
            let start = self.position;
            while !matches!(self.peek()?, b'"' | b'\\' | 0..=0x1f) {
                self.position += 1;
            }
            // The input is a `str`, and the run ends at an ASCII byte: valid UTF-8.
            text.push_str(core::str::from_utf8(&self.bytes[start..self.position]).ok()?);
            match self.next()? {
                b'"' => return Some(text),
                b'\\' => text.push(self.escape()?),
                _ => return None, // control characters must be escaped
            }
        }
    }

    fn escape(&mut self) -> Option<char> {
        Some(match self.next()? {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => return self.unicode_escape(),
            _ => return None,
        })
    }

    /// `\uXXXX`, joining surrogate pairs; a lone surrogate becomes U+FFFD.
    fn unicode_escape(&mut self) -> Option<char> {
        let first = self.hex4()?;
        if (0xd800..0xdc00).contains(&first)
            && self.bytes.get(self.position..self.position + 2) == Some(b"\\u")
        {
            let saved = self.position;
            self.position += 2;
            let second = self.hex4()?;
            if (0xdc00..0xe000).contains(&second) {
                let code = 0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00);
                return char::from_u32(code);
            }
            self.position = saved;
        }
        Some(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    fn hex4(&mut self) -> Option<u32> {
        let mut value = 0;
        for _ in 0..4 {
            let digit = char::from(self.next()?).to_digit(16)?;
            value = value * 16 + digit;
        }
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_objects_and_strings() {
        let json =
            Json::parse(r#" { "id": "blue", "n": [1, -2.5e3, true, null, {}], "id": "red" } "#)
                .unwrap();
        assert_eq!(
            json.string_member("id"),
            Some("red"),
            "the last member wins"
        );
        assert_eq!(json.string_member("n"), None);
        assert_eq!(json.string_member("missing"), None);
    }

    #[test]
    fn decodes_escapes() {
        let json = Json::parse(r#""a\"\\\/\n\u0041\ud83d\ude00\ud800""#).unwrap();
        assert_eq!(json, Json::String("a\"\\/\nA\u{1f600}\u{fffd}".into()));
    }

    #[test]
    fn rejects_what_json_parse_rejects() {
        for text in [
            "",
            "{not json",
            "{'id': 1}",
            "{\"a\":1,}",
            "[1,]",
            "01",
            "1.",
            "-",
            "\"tab\there\"",
            "\"\\x\"",
            "{} {}",
            "tru",
            "NaN",
        ] {
            assert_eq!(Json::parse(text), None, "{text}");
        }
    }

    #[test]
    fn limits_the_nesting() {
        let nested = |depth: usize| "[".repeat(depth) + &"]".repeat(depth);
        assert!(Json::parse(&nested(10)).is_some());
        assert!(Json::parse(&nested(1000)).is_none());
    }
}
