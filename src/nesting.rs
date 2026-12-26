//! How deep a program may nest. The parser and the lowering call themselves once per level, and CPython reads a file only
//! up to fixed depths, so both ends are checked here: a source too deep is refused before it is parsed, one that is deep
//! is compiled on a thread with room for it, and a module CPython would not load is refused with the place that nests
//! deepest.

/// The most brackets inside one another a source may have.
const BRACKETS: usize = 10_000;
/// The most tokens one place of a source may stand behind: those of the statement or list item it is in, and of each one
/// around that, so also a chain with no bracket (`a + b + ...`, `if (a) ... else if (b) ...`).
const TOKENS: usize = 200_000;
/// The brackets and the tokens the caller's own stack holds in any case.
const SHALLOW: (usize, usize) = (16, 60);
/// Room for `TOKENS`, of which only what is used is ever taken.
const STACK: usize = 1 << 30;

/// The deepest places of a source.
#[derive(Clone, Copy, Default)]
pub struct Depth {
    /// The most brackets inside one another, and where the innermost opens.
    brackets: (usize, usize),
    /// The most tokens one stands behind, and where it is.
    tokens: (usize, usize),
}

/// Runs `f` where a source as deep as `depth` has room.
pub fn with_room<T: Send>(depths: &[Depth], f: impl FnOnce() -> T + Send) -> T {
    if depths
        .iter()
        .all(|d| d.brackets.0 <= SHALLOW.0 && d.tokens.0 <= SHALLOW.1)
    {
        return f();
    }
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new().stack_size(STACK);
        let thread = thread
            .spawn_scoped(scope, f)
            .expect("a thread for a deep source");
        thread
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// `code`, compiled from `source`, nests deeper than CPython loads: how, and where the source is deepest.
pub fn too_deep_for_python(source: &str, code: &str) -> Option<(usize, String)> {
    let over = python::too_deep(code)?;
    let depth = Depth::of(source);
    let at = match over {
        python::Over::Indentation | python::Over::Blocks if depth.brackets.0 >= 20 => {
            depth.brackets.1
        }
        _ => depth.tokens.1,
    };
    let construct = format!("nesting deeper than Python loads ({})", over.limit());
    Some((at, construct))
}

impl Depth {
    /// What makes the source deeper than the compiler reads, and where.
    pub fn refused(&self) -> Option<(usize, String)> {
        if self.brackets.0 > BRACKETS {
            let construct = format!("nesting deeper than {BRACKETS} brackets");
            return Some((self.brackets.1, construct));
        }
        (self.tokens.0 > TOKENS).then(|| {
            let construct = format!("nesting deeper than {TOKENS} tokens");
            (self.tokens.1, construct)
        })
    }

    /// Reads `source` by its tokens only. Where a token is not certain (a regular expression or a division), a wrong
    /// guess miscounts at most what is on its line.
    pub fn of(source: &str) -> Self {
        let mut scan = Scan {
            text: source.as_bytes(),
            at: 0,
            open: Vec::new(),
            outer: 0,
            run: 0,
            last: Last::Start,
            line_break: false,
            deepest: Self::default(),
        };
        while scan.at < scan.text.len() {
            scan.token();
        }
        scan.deepest
    }
}

/// What the last token was.
#[derive(Clone, Copy, PartialEq)]
enum Last {
    Start,
    /// The end of a value: a name, a literal, `]`.
    Value,
    /// `)`; `true` behind `if`, `for`, `while` or `with`, whose statement comes next.
    Paren(bool),
    Brace,
    /// `if`, `for`, `while` or `with`.
    Head,
    /// Any other token: more must follow.
    Operator,
}

struct Open {
    /// The run of the code around the bracket.
    run: usize,
    head: bool,
    template: bool,
}

struct Scan<'s> {
    text: &'s [u8],
    at: usize,
    open: Vec<Open>,
    /// The sum of the runs around the innermost bracket.
    outer: usize,
    /// The tokens since the statement or list item began.
    run: usize,
    last: Last,
    line_break: bool,
    deepest: Depth,
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$' | b'\\' | b'#' | b'@') || !b.is_ascii()
}

impl Scan<'_> {
    fn peek(&self, ahead: usize) -> u8 {
        self.text.get(self.at + ahead).copied().unwrap_or(0)
    }

    /// Goes on behind the first `end` from here, or to the end of the text.
    fn skip_past(&mut self, end: &[u8]) {
        let rest = &self.text[self.at..];
        let found = rest.windows(end.len()).position(|w| w == end);
        self.at += found.map_or(rest.len(), |i| i + end.len());
    }

    /// One token more in this run.
    fn count(&mut self, last: Last) {
        self.run += 1;
        self.last = last;
        self.line_break = false;
        let tokens = self.outer + self.run + self.open.len();
        if tokens > self.deepest.tokens.0 {
            self.deepest.tokens = (tokens, self.at);
        }
    }

    fn enter(&mut self, template: bool) {
        let head = self.last == Last::Head;
        self.count(Last::Operator);
        let run = std::mem::take(&mut self.run);
        self.open.push(Open {
            run,
            head,
            template,
        });
        self.outer += run;
        if self.open.len() > self.deepest.brackets.0 {
            self.deepest.brackets = (self.open.len(), self.at);
        }
    }

    /// Whether the bracket closed was a template's `${`.
    fn leave(&mut self, brace: bool) -> bool {
        let Some(open) = self.open.pop() else {
            return false;
        };
        self.outer -= open.run;
        self.run = open.run;
        self.count(match (brace, open.head) {
            (true, _) => Last::Brace,
            (false, head) => Last::Paren(head),
        });
        open.template
    }

    fn token(&mut self) {
        let b = self.peek(0);
        match b {
            b'\n' => {
                self.line_break = true;
                self.at += 1;
            }
            b if b.is_ascii_whitespace() => self.at += 1,
            b'/' if self.peek(1) == b'/' => {
                while !matches!(self.peek(0), b'\n' | 0) {
                    self.at += 1;
                }
            }
            b'/' if self.peek(1) == b'*' => {
                let from = self.at;
                self.at += 2;
                self.skip_past(b"*/");
                self.line_break |= self.text[from..self.at].contains(&b'\n');
            }
            b'/' if matches!(
                self.last,
                Last::Start | Last::Paren(true) | Last::Operator | Last::Head
            ) =>
            {
                self.count(Last::Value);
                self.regex();
            }
            b'"' | b'\'' => {
                self.word_starts(b"");
                self.count(Last::Value);
                self.at += 1;
                while !matches!(self.peek(0), 0 | b'\n') && self.peek(0) != b {
                    self.at += 1 + usize::from(self.peek(0) == b'\\');
                }
                self.at += 1;
            }
            b'`' => {
                self.count(Last::Value);
                self.at += 1;
                self.template();
            }
            b'(' | b'[' | b'{' => {
                self.enter(false);
                self.at += 1;
            }
            b')' | b']' => {
                self.leave(false);
                self.at += 1;
                if b == b']' {
                    self.last = Last::Value;
                }
            }
            b'}' => {
                let template = self.leave(true);
                self.at += 1;
                if template {
                    self.last = Last::Value;
                    self.template();
                }
            }
            b';' | b',' => {
                self.count(Last::Operator);
                self.at += 1;
                // `if (a) b; else ...` goes on.
                if b == b',' || !self.else_follows() {
                    self.run = 0;
                }
            }
            b if is_word(b) => self.word(),
            _ => {
                let doubled = matches!(b, b'+' | b'-') && self.peek(1) == b;
                // `a++` ends a value, `++a` starts one.
                let last = if doubled && self.last == Last::Value
                    || b == b'!' && self.last == Last::Value && self.peek(1) != b'='
                {
                    Last::Value
                } else {
                    Last::Operator
                };
                self.count(last);
                self.at += 1 + usize::from(doubled);
            }
        }
    }

    fn else_follows(&self) -> bool {
        let mut ahead = Scan {
            text: self.text,
            at: self.at,
            open: Vec::new(),
            ..*self
        };
        loop {
            match (ahead.peek(0), ahead.peek(1)) {
                (b, _) if b.is_ascii_whitespace() => ahead.at += 1,
                (b'/', b'/' | b'*') => ahead.token(),
                _ => break,
            }
        }
        ahead.text[ahead.at..].starts_with(b"else") && !is_word(ahead.peek(4))
    }

    /// A word that cannot go on what stands before it starts a statement: behind a block, or on a line of its own
    /// behind a value.
    fn word_starts(&mut self, word: &[u8]) {
        let goes_on = matches!(
            word,
            b"else"
                | b"catch"
                | b"finally"
                | b"while"
                | b"in"
                | b"of"
                | b"instanceof"
                | b"as"
                | b"satisfies"
                | b"extends"
                | b"implements"
                | b"is"
        );
        let ends = match self.last {
            Last::Brace => true,
            Last::Value | Last::Paren(false) => self.line_break,
            _ => false,
        };
        if ends && !goes_on {
            self.run = 0;
        }
    }

    fn word(&mut self) {
        let from = self.at;
        let mut end = from;
        while end < self.text.len() && is_word(self.text[end]) {
            end += 1;
        }
        let word = &self.text[from..end];
        let member = from > 0 && self.text[from - 1] == b'.';
        if !member {
            self.word_starts(word);
        }
        let last = match word {
            _ if member => Last::Value,
            b"if" | b"for" | b"while" | b"with" => Last::Head,
            // `for await (`
            b"await" if self.last == Last::Head => Last::Head,
            b"return" | b"typeof" | b"void" | b"delete" | b"await" | b"yield" | b"throw"
            | b"new" | b"in" | b"of" | b"instanceof" | b"else" | b"do" | b"case" | b"extends"
            | b"keyof" | b"as" | b"default" => Last::Operator,
            _ => Last::Value,
        };
        self.count(last);
        self.at = end;
    }

    fn regex(&mut self) {
        let mut class = false;
        self.at += 1;
        loop {
            match self.peek(0) {
                0 | b'\n' => return,
                b'\\' => self.at += 1,
                b'[' => class = true,
                b']' => class = false,
                b'/' if !class => break,
                _ => {}
            }
            self.at += 1;
        }
        self.at += 1;
        while is_word(self.peek(0)) {
            self.at += 1;
        }
    }

    /// A template's text, up to its end or the next `${`.
    fn template(&mut self) {
        while self.at < self.text.len() {
            match (self.peek(0), self.peek(1)) {
                (b'`', _) => {
                    self.at += 1;
                    return;
                }
                (b'$', b'{') => {
                    self.enter(true);
                    self.at += 2;
                    return;
                }
                (b'\\', _) => self.at += 2,
                _ => self.at += 1,
            }
        }
    }
}

mod python;
