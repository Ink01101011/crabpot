//! Whether CPython loads a module of the compiler: its limits on indentation, brackets, nested blocks and the depth of
//! an expression, the lowest of the versions 3.11 to 3.15 each. The numbers below were measured on them.

/// What is too deep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Over {
    Indentation,
    Blocks,
    Brackets,
    Expression,
    Parser,
}

impl Over {
    pub(super) fn limit(self) -> String {
        match self {
            Over::Indentation => format!("{INDENTATION} levels of indentation"),
            Over::Blocks => format!("{BLOCKS} loops or `try` statements inside one another"),
            Over::Brackets => format!("{BRACKETS} brackets"),
            Over::Expression => format!("an expression of {EXPRESSION} levels"),
            Over::Parser => "more than its parser holds".to_string(),
        }
    }
}

const INDENTATION: usize = 99;
const BLOCKS: usize = 20;
const BRACKETS: usize = 200;
const EXPRESSION: usize = 2_950;
/// The levels of CPython's own parser.
const PARSER: usize = 5_960;
/// Up to so many brackets no expression of a common length reaches `PARSER`.
const FEW_BRACKETS: usize = 120;

/// The statements at one indentation.
struct Level {
    indent: usize,
    /// How many blocks the header of this level opens for it (none for a function's body, which starts anew).
    opens: Option<usize>,
    /// What the statement it is the body of takes of CPython's parser.
    parser: usize,
    /// The most blocks open inside the statements before the last one, and inside the last one.
    before: usize,
    last: usize,
    /// The last statement is a `try` with an `except`; the `elif`s it has.
    caught: bool,
    elifs: usize,
}

impl Level {
    fn new(indent: usize, header: &str) -> Self {
        let (opens, parser) = body_of(header);
        Self {
            indent,
            opens,
            parser,
            before: 0,
            last: 0,
            caught: false,
            elifs: 0,
        }
    }
}

/// The first limit `code` is over.
pub(super) fn too_deep(code: &str) -> Option<Over> {
    let text = code.as_bytes();
    let mut levels = vec![Level::new(0, "def")];
    let mut header = "";
    let mut at = 0;
    while at < text.len() {
        let indent = text[at..].iter().take_while(|b| **b == b' ').count();
        let start = at + indent;
        match text.get(start) {
            None => break,
            Some(b'\n' | b'#') => {
                at = line_end(text, start) + 1;
                continue;
            }
            Some(_) => {}
        }
        let (end, brackets) = statement_end(text, start);
        if brackets > BRACKETS {
            return Some(Over::Brackets);
        }
        while levels.last().is_some_and(|l| l.indent > indent) {
            if !leave(&mut levels) {
                return Some(Over::Blocks);
            }
        }
        if levels.last().is_some_and(|l| l.indent < indent) {
            levels.push(Level::new(indent, header));
            if levels.len() > INDENTATION + 1 {
                return Some(Over::Indentation);
            }
        }
        if end - start > 2 * EXPRESSION || brackets > FEW_BRACKETS {
            let (nodes, parser) = expression_depth(&text[start..end]);
            let elifs = levels.iter().map(|l| l.elifs).sum::<usize>();
            if nodes > EXPRESSION {
                return Some(Over::Expression);
            }
            let around = levels.iter().map(|l| l.parser).sum::<usize>();
            if parser + around + elifs > PARSER {
                return Some(Over::Parser);
            }
        }
        let rest = &code[start..end];
        let word = rest.split(|c: char| !c.is_ascii_alphabetic()).next();
        header = match word.unwrap_or_default() {
            "async" => rest["async".len()..].trim_start(),
            _ => rest,
        };
        let level = levels.last_mut()?;
        match word.unwrap_or_default() {
            "except" => level.caught = true,
            // What the `try` protects is inside both.
            "finally" => level.last += usize::from(level.caught),
            "elif" => {
                level.elifs += 1;
                if level.elifs > EXPRESSION {
                    return Some(Over::Expression);
                }
            }
            "else" => {}
            _ => {
                level.before = level.before.max(level.last);
                (level.last, level.caught, level.elifs) = (0, false, 0);
            }
        }
        at = end + 1;
    }
    while levels.len() > 1 {
        if !leave(&mut levels) {
            return Some(Over::Blocks);
        }
    }
    None
}

/// The blocks a statement opens for its body (none counts on through a function or class), and the levels of the parser.
fn body_of(header: &str) -> (Option<usize>, usize) {
    match header.split(|c: char| !c.is_ascii_alphabetic()).next() {
        Some("def" | "class") => (None, 7),
        Some("for" | "while" | "with" | "try") => (Some(1), 6),
        Some("finally") => (Some(1), 7),
        Some("except") => (Some(2), 8),
        Some("else") => (Some(0), 7),
        _ => (Some(0), 6),
    }
}

/// The innermost level ends: whether its blocks are few enough.
fn leave(levels: &mut Vec<Level>) -> bool {
    let Some(level) = levels.pop() else {
        return true;
    };
    let inside = level.before.max(level.last);
    let Some(opens) = level.opens else {
        return inside <= BLOCKS;
    };
    if let Some(around) = levels.last_mut() {
        around.last = around.last.max(inside + opens);
    }
    inside + opens <= BLOCKS
}

fn line_end(text: &[u8], at: usize) -> usize {
    let rest = &text[at..];
    at + rest.iter().position(|b| *b == b'\n').unwrap_or(rest.len())
}

/// Where the string whose quote is at `at` ends (behind its last quote).
fn string_end(text: &[u8], at: usize) -> usize {
    let quote = text[at];
    let triple = text[at..].starts_with(&[quote; 3]);
    let mut i = at + if triple { 3 } else { 1 };
    while i < text.len() {
        match text[i] {
            b'\\' => i += 1,
            b if b == quote && (!triple || text[i..].starts_with(&[quote; 3])) => {
                return i + if triple { 3 } else { 1 };
            }
            _ => {}
        }
        i += 1;
    }
    text.len()
}

/// Where the line of the statement at `at` ends, brackets and strings read over, and how many brackets it has inside one
/// another.
fn statement_end(text: &[u8], at: usize) -> (usize, usize) {
    let mut depth = 0;
    let mut deepest = 0;
    let mut i = at;
    while i < text.len() {
        match text[i] {
            b'"' | b'\'' => {
                i = string_end(text, i);
                continue;
            }
            b'#' => {
                i = line_end(text, i);
                continue;
            }
            b'\\' => i += 1,
            b'\n' if depth == 0 => return (i, deepest),
            b'(' | b'[' | b'{' => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            b')' | b']' | b'}' => depth = usize::saturating_sub(depth, 1),
            _ => {}
        }
        i += 1;
    }
    (text.len(), deepest)
}

/// How tightly an operator of Python binds.
type Binds = u8;
const YIELD: Binds = 0;
const NAMED: Binds = 1;
const LAMBDA: Binds = 2;
const CONDITION: Binds = 3;
const OR: Binds = 4;
const AND: Binds = 5;
const COMPARE: Binds = 6;
const UNARY: Binds = 14;
const POWER: Binds = 15;

/// Levels of CPython's parser: in 3.11 to 3.14, and in 3.15.
type Levels = [usize; 2];

fn add(a: Levels, b: Levels) -> Levels {
    [a[0] + b[0], a[1] + b[1]]
}

/// What an operator that waits for its right side takes.
fn levels(binds: Binds) -> Levels {
    match binds {
        YIELD => [1, 3],
        CONDITION => [1, 2],
        LAMBDA | OR | AND | POWER => [2, 2],
        COMPARE => [3, 3],
        UNARY | NAMED => [1, 1],
        _ => [0, 0],
    }
}

/// The expression being read inside one pair of brackets.
#[derive(Default)]
struct Operands {
    /// The operators that wait for what is right of them, with the depth of what is left.
    waiting: Vec<(Binds, usize)>,
    /// The depth of the operand read last, if one is.
    operand: Option<usize>,
    /// The deepest of those that ended (at a comma).
    deepest: usize,
    /// What the brackets around it and `waiting` take of the parser.
    around: Levels,
    taken: Levels,
    /// What an item behind a comma takes more.
    next_item: Levels,
}

impl Operands {
    /// What binds at least as tightly as `binds` is one operand now: its depth.
    fn close(&mut self, binds: Binds) -> usize {
        let mut depth = self.operand.take().unwrap_or(0);
        while let Some((b, left)) = self.waiting.pop_if(|(b, _)| *b >= binds) {
            let [old, new] = levels(b);
            self.taken = [self.taken[0] - old, self.taken[1] - new];
            depth = depth.max(left) + 1;
        }
        depth
    }

    fn wait(&mut self, binds: Binds, left: usize) {
        self.waiting.push((binds, left));
        self.taken = add(self.taken, levels(binds));
    }

    fn operator(&mut self, binds: Binds) {
        if self.operand.is_none() {
            // A sign, `not`, `await`, `*args`.
            self.wait(UNARY, 0);
            return;
        }
        // `**` and a condition group to the right; `and`, `or` and comparisons are one node with many operands.
        let right = binds == POWER || binds == CONDITION;
        let depth = self.close(binds + u8::from(right || binds <= COMPARE));
        match self.waiting.last_mut() {
            Some((b, left)) if *b == binds && !right && binds <= COMPARE => {
                *left = depth.max(*left)
            }
            _ => self.wait(binds, depth),
        }
    }

    fn end(&mut self) -> usize {
        self.deepest = self.deepest.max(self.close(0));
        self.deepest
    }
}

/// How many nodes of the expressions of `line`, a statement, stand inside one another at most (or a few more), and how
/// many levels CPython's parser takes for them.
fn expression_depth(line: &[u8]) -> (usize, usize) {
    let mut open: Vec<Operands> = Vec::new();
    let mut now = Operands::default();
    let mut parser = 0;
    let mut i = 0;
    while i < line.len() {
        let [old, new] = add(now.around, now.taken);
        parser = parser.max(old).max(new);
        let b = line[i];
        let next = line.get(i + 1).copied().unwrap_or(0);
        let mut width = 1;
        match b {
            b'"' | b'\'' => {
                now.operand = Some(now.operand.unwrap_or(0).max(1));
                width = string_end(line, i) - i;
            }
            b'(' | b'[' | b'{' => {
                let (takes, next_item) = match b {
                    _ if now.operand.is_some() => ([24, 25], [4, 4]),
                    b'(' => ([28, 27], [2, 5]),
                    b'[' => ([29, 28], [0, 0]),
                    _ => ([29, 27], [0, 0]),
                };
                let inner = Operands {
                    around: add(add(now.around, now.taken), takes),
                    next_item,
                    ..Operands::default()
                };
                open.push(std::mem::replace(&mut now, inner));
            }
            b')' | b']' | b'}' => {
                let inside = now.end();
                now = open.pop().unwrap_or_default();
                // Of a call or a subscript, what stands before it is inside too.
                now.operand = Some(inside.max(now.operand.unwrap_or(0)) + 1);
            }
            b'.' if now.operand.is_some() => now.operand = now.operand.map(|d| d + 1),
            b':' if next == b'=' => {
                now.operand = None;
                now.wait(NAMED, 0);
                width = 2;
            }
            b',' | b':' | b';' => {
                now.end();
                now.around = add(now.around, std::mem::take(&mut now.next_item));
            }
            b'=' if next != b'=' => {
                now.end();
                now.around = add(now.around, std::mem::take(&mut now.next_item));
            }
            b'*' if next == b'*' => {
                now.operator(POWER);
                width = 2;
            }
            b'<' | b'>' if next == b => {
                now.operator(10);
                width = 2;
            }
            b'=' | b'!' | b'<' | b'>' => {
                now.operator(COMPARE);
                width = 1 + usize::from(next == b'=');
            }
            b'|' => now.operator(7),
            b'^' => now.operator(8),
            b'&' => now.operator(9),
            b'+' | b'-' => now.operator(11),
            b'*' | b'/' | b'%' | b'@' => {
                now.operator(12);
                width = 1 + usize::from(next == b);
            }
            b'~' => now.operator(UNARY),
            b if b.is_ascii_alphanumeric() || b == b'_' || !b.is_ascii() => {
                let word = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_' || !b.is_ascii();
                width = line[i..].iter().take_while(|b| word(b)).count();
                match &line[i..i + width] {
                    b"or" => now.operator(OR),
                    b"and" => now.operator(AND),
                    b"not" | b"await" => now.operator(UNARY),
                    b"in" | b"is" => now.operator(COMPARE),
                    b"if" => now.operator(CONDITION),
                    b"else" => {
                        // The test and what is before `if` stand side by side.
                        let test = now.close(CONDITION + 1);
                        if let Some((_, left)) = now.waiting.last_mut() {
                            *left = test.max(*left);
                        }
                    }
                    b"lambda" => {
                        let to = line[i..].iter().position(|b| *b == b':');
                        width = to.map_or(width, |to| to + 1);
                        now.wait(LAMBDA, 0);
                    }
                    b"for" | b"async" | b"return" => {
                        now.end();
                    }
                    b"yield" => now.wait(YIELD, 0),
                    b"from" => {}
                    _ => now.operand = Some(now.operand.unwrap_or(0).max(1)),
                }
            }
            _ => {}
        }
        i += width;
    }
    (now.end(), parser)
}
