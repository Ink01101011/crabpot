//! J105-PT103: a text that a constant pattern of digits matched is read by `Number(...)` as Python's `float` or
//! `int` reads it.
//!
//! `/^-?[0-9]+(?:\.[0-9]+)?$/.test(s)` true, `s` a `const` proven a `str`: `Number(s)` is `float(s)`, back in the
//! int-when-exact spelling. `const m = /([0-9]+)x/.exec(s)`, `m` read by literal indexes only: `Number(m[1])` is
//! `int` of the group. The pattern is read here, and every text it can match is run through the grammar the two
//! languages share (`step`): one text outside it (none, `1_0`, `0x1`, `Infinity`), one form this file does not read
//! (a flag, `\s`, a lookahead, a back reference), and nothing is proven. White space is `\t\n\v\f\r` and the space.

use std::collections::BTreeSet;

use super::*;

/// What is known of a module `const` bound to a regex literal.
pub(super) struct RegexConst {
    pub(super) flags: RegExpFlags,
    /// Every text it matches, from end to end, is a decimal number (`Fact::dec`).
    whole: bool,
    /// Per group: it takes part in every match and holds one digit or more, and nothing else.
    digits: Vec<bool>,
}

/// Where the shared grammar `ws* [+-]? (d+ (. d*)? | . d+) ([eE] [+-]? d+)? ws*` stands behind a text.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum At {
    Start,
    /// Behind white space.
    Blank,
    Sign,
    /// Digits alone, from the start of the text.
    Digits,
    /// Digits behind a sign or white space.
    Whole,
    Dot,
    Fraction,
    E,
    ESign,
    Exponent,
    End,
    Outside,
}

fn step(at: At, c: char) -> At {
    match (at, c) {
        (At::Start | At::Digits, '0'..='9') => At::Digits,
        (At::Blank | At::Sign | At::Whole, '0'..='9') => At::Whole,
        (At::Dot | At::Fraction, '0'..='9') => At::Fraction,
        (At::E | At::ESign | At::Exponent, '0'..='9') => At::Exponent,
        (At::Start | At::Blank, '+' | '-') => At::Sign,
        (At::E, '+' | '-') => At::ESign,
        (At::Start | At::Blank | At::Sign, '.') => At::Dot,
        (At::Digits | At::Whole, '.') => At::Fraction,
        (At::Digits | At::Whole | At::Fraction, 'e' | 'E') => At::E,
        (At::Digits | At::Whole | At::Fraction | At::Exponent | At::End, '\t'..='\r' | ' ') => {
            At::End
        }
        (At::Start | At::Blank, '\t'..='\r' | ' ') => At::Blank,
        _ => At::Outside,
    }
}

enum Node {
    /// The characters it may be, one of each kind `step` tells apart.
    One(BTreeSet<char>),
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    /// Any number of times, `none`: or not at all. (A bound only takes texts away.)
    Many {
        of: Box<Node>,
        none: bool,
        more: bool,
    },
    Group(usize, Box<Node>),
}

/// The kind of `c`: `step` treats every character of a kind alike.
fn kind(c: char) -> char {
    match c {
        '0'..='9' => '0',
        '\t'..='\r' | ' ' => ' ',
        '+' | '-' => '-',
        'e' | 'E' => 'e',
        '.' => '.',
        _ => 'x',
    }
}

/// Every place a text of `node` read from one of `from` may lead to.
fn run(node: &Node, from: &BTreeSet<At>) -> BTreeSet<At> {
    match node {
        Node::One(chars) => from
            .iter()
            .flat_map(|at| chars.iter().map(|c| step(*at, *c)))
            .collect(),
        Node::Seq(parts) => parts.iter().fold(from.clone(), |at, part| run(part, &at)),
        Node::Alt(parts) => parts.iter().flat_map(|part| run(part, from)).collect(),
        Node::Group(_, of) => run(of, from),
        Node::Many { of, none, more } => {
            let mut all = run(of, from);
            let mut before = BTreeSet::new();
            while *more && before != all {
                before.clone_from(&all);
                all.extend(run(of, &before));
            }
            if *none {
                all.extend(from);
            }
            all
        }
    }
}

struct Reader<'p> {
    rest: std::iter::Peekable<std::str::Chars<'p>>,
    groups: usize,
}

impl Reader<'_> {
    fn eat(&mut self, c: char) -> bool {
        self.rest.next_if_eq(&c).is_some()
    }

    fn alt(&mut self) -> Option<Node> {
        let mut parts = vec![self.seq()?];
        while self.eat('|') {
            parts.push(self.seq()?);
        }
        Some(if parts.len() == 1 {
            parts.remove(0)
        } else {
            Node::Alt(parts)
        })
    }

    fn seq(&mut self) -> Option<Node> {
        let mut parts = Vec::new();
        while self.rest.peek().is_some_and(|c| !"|)$".contains(*c)) {
            let atom = self.atom()?;
            parts.push(self.repeated(atom)?);
        }
        Some(Node::Seq(parts))
    }

    fn atom(&mut self) -> Option<Node> {
        match self.rest.next()? {
            '(' => {
                let group = if self.eat('?') {
                    if !self.eat(':') {
                        return None;
                    }
                    None
                } else {
                    self.groups += 1;
                    Some(self.groups)
                };
                let of = self.alt()?;
                if !self.eat(')') {
                    return None;
                }
                Some(match group {
                    Some(at) => Node::Group(at, Box::new(of)),
                    None => of,
                })
            }
            '[' => self.class(),
            '\\' => Some(Node::One(self.escaped()?)),
            '^' | '.' | '*' | '+' | '?' | '{' | '}' | ']' => None,
            c => Some(Node::One([kind(c)].into())),
        }
    }

    /// Behind a `\`: a character it spells, or `\d`.
    fn escaped(&mut self) -> Option<BTreeSet<char>> {
        let c = match self.rest.next()? {
            'd' => '0',
            't' | 'n' | 'v' | 'f' | 'r' => ' ',
            'x' => {
                let hex: String = [self.rest.next()?, self.rest.next()?].iter().collect();
                char::from(u8::from_str_radix(&hex, 16).ok()?)
            }
            c if c.is_ascii_punctuation() => c,
            _ => return None,
        };
        Some([kind(c)].into())
    }

    fn class(&mut self) -> Option<Node> {
        let mut chars = BTreeSet::new();
        if self.eat('^') {
            return None;
        }
        loop {
            let first = self.rest.next()?;
            if first == ']' {
                return Some(Node::One(chars));
            }
            if first == '\\' {
                chars.extend(self.escaped()?);
                // A range from or to an escape is not read.
                if self.rest.peek() == Some(&'-') {
                    return None;
                }
                continue;
            }
            if self.rest.peek() == Some(&'-') {
                self.rest.next();
                let last = self.rest.next()?;
                if last == ']' {
                    chars.extend([kind(first), '-']);
                    return Some(Node::One(chars));
                }
                if last == '\\' || !first.is_ascii() || !last.is_ascii() {
                    return None;
                }
                chars.extend((first..=last).map(kind));
            } else {
                chars.insert(kind(first));
            }
        }
    }

    fn repeated(&mut self, atom: Node) -> Option<Node> {
        let (none, more) = match self.rest.peek() {
            Some('*') => (true, true),
            Some('+') => (false, true),
            Some('?') => (true, false),
            Some('{') => {
                let mut least = String::new();
                self.rest.next();
                while let Some(c) = self.rest.next_if(char::is_ascii_digit) {
                    least.push(c);
                }
                while self
                    .rest
                    .peek()
                    .is_some_and(|c| c.is_ascii_digit() || *c == ',')
                {
                    self.rest.next();
                }
                if self.rest.peek() != Some(&'}') || least.is_empty() {
                    return None;
                }
                (least.trim_start_matches('0').is_empty(), true)
            }
            _ => return Some(atom),
        };
        self.rest.next();
        self.eat('?');
        if self.rest.peek().is_some_and(|c| "*+?{".contains(*c)) {
            return None;
        }
        Some(Node::Many {
            of: Box::new(atom),
            none,
            more,
        })
    }
}

/// The groups of `node` that take part in every match, each with whether it holds digits alone.
fn sure_groups(node: &Node, out: &mut Vec<bool>) {
    match node {
        Node::Seq(parts) => parts.iter().for_each(|part| sure_groups(part, out)),
        Node::Group(at, of) => {
            out[*at] = run(of, &[At::Start].into()) == [At::Digits].into();
            sure_groups(of, out);
        }
        _ => {}
    }
}

/// Whether every match of `pattern` is a decimal number from end to end, and per group whether it is digits.
fn read(pattern: &str) -> Option<(bool, Vec<bool>)> {
    let mut chars = pattern.chars().peekable();
    let from_start = chars.next_if_eq(&'^').is_some();
    let mut reader = Reader {
        rest: chars,
        groups: 0,
    };
    let node = reader.alt()?;
    let to_end = reader.eat('$');
    if reader.rest.next().is_some() {
        return None;
    }
    // `^a|b$` holds each anchor in one branch only.
    let anchored = from_start && to_end && !matches!(node, Node::Alt(_));
    let ends = run(&node, &[At::Start].into());
    let number = |at: &At| {
        matches!(
            at,
            At::Digits | At::Whole | At::Fraction | At::Exponent | At::End
        )
    };
    let mut digits = vec![false; reader.groups + 1];
    sure_groups(&node, &mut digits);
    Some((anchored && ends.iter().all(number), digits))
}

impl RegexConst {
    pub(super) fn of(r: &RegExpLiteral<'_>) -> Self {
        let flags = r.regex.flags;
        let said = flags
            .is_empty()
            .then(|| read(r.regex.pattern.text.as_str()))
            .flatten();
        let (whole, digits) = said.unwrap_or_default();
        RegexConst {
            flags,
            whole,
            digits,
        }
    }
}

impl Lowerer<'_> {
    /// `c` answered `true`: `P.test(x)`, written as `P`'s own search (`regex_direct`), `x` proven a `str` and `P` a
    /// pattern of decimal numbers.
    pub(super) fn decimal_narrowing(&mut self, c: &CallExpression<'_>) -> Option<(Key, Fact)> {
        let Expression::StaticMemberExpression(m) = strip_parens(&c.callee) else {
            return None;
        };
        let [arg] = c.arguments.as_slice() else {
            return None;
        };
        if m.property.name != "test"
            || m.optional
            || c.optional
            || !self.direct_tests.contains(&c.span)
        {
            return None;
        }
        let known = self.regex_const_of(&m.object)?;
        if !known.whole {
            return None;
        }
        let key = self.narrowable(arg.as_expression()?)?;
        let fact = self.current(&key).filter(|f| f.str_ && !f.top)?;
        Some((key, Fact { dec: true, ..fact }))
    }

    /// What is known of the module `const` `e` names, a regex literal's.
    pub(super) fn regex_const_of(&self, e: &Expression<'_>) -> Option<&RegexConst> {
        let Expression::Identifier(id) = strip(e) else {
            return None;
        };
        let name = id.name.as_str();
        self.regex_consts.get(name).filter(|_| {
            !self.is_scoped(name)
                && self.catch_param(name).is_none()
                && self.self_name(name).is_none()
        })
    }

    /// `value`, the call `c`: `Number(x)` of a text a pattern of digits matched.
    pub(super) fn decimal_number(&mut self, c: &CallExpression<'_>, value: Py) -> Py {
        let Some(x) = value
            .code
            .strip_prefix("_js_number(")
            .and_then(|x| x.strip_suffix(')'))
        else {
            return value;
        };
        let (false, [arg]) = (value.top, c.arguments.as_slice()) else {
            return value;
        };
        let Some(arg) = arg.as_expression() else {
            return value;
        };
        if !matches!(strip(&c.callee), Expression::Identifier(id) if id.name == "Number") {
            return value;
        }
        let code = match strip(arg) {
            Expression::Identifier(_) if is_name(x) => {
                let key = self.narrowable(arg);
                if !key
                    .and_then(|k| self.current(&k))
                    .is_some_and(|f| f.dec && !f.top)
                {
                    return value;
                }
                format!("_js_double_out(float({x}))")
            }
            Expression::ComputedMemberExpression(m) if self.walrus_ok() => {
                let (Expression::Identifier(id), Expression::NumericLiteral(n)) =
                    (strip(&m.object), strip(&m.expression))
                else {
                    return value;
                };
                let digits = self
                    .binding_at(id.name.as_str(), id.span.start)
                    .and_then(|b| self.exec_consts.get(&b))
                    .and_then(|p| self.regex_consts.get(p))
                    .is_some_and(|p| {
                        n.value.fract() == 0.0
                            && n.value >= 1.0
                            && p.digits.get(n.value as usize) == Some(&true)
                    });
                if !digits {
                    return value;
                }
                self.hot_tmp += 1;
                let t = format!("_js_h{}", self.hot_tmp);
                format!("(int({t}) if len({t} := {x}) <= 15 else _js_number({t}))")
            }
            _ => return value,
        };
        Py {
            code,
            prec: ATOM,
            ..value
        }
    }
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn a_pattern_is_of_numbers_only_where_every_text_of_it_is() {
        let whole = |p: &str| read(p).is_some_and(|(whole, _)| whole);
        for yes in [
            "^[0-9]+$",
            r"^\d+$",
            r"^(?:-?[1-9][0-9]*|0|-?[0-9]*\.[0-9]+|[0-9]+)[\t\n\x0c\r ]*$",
            r"^ *[+-]?\d{1,3}(\.\d*)?(?:[eE][-+]?\d+)?$",
            r"^\d+?\.$",
        ] {
            assert!(whole(yes), "{yes}");
        }
        for no in [
            "[0-9]+",
            "^[0-9]+",
            "[0-9]+$",
            "^[0-9]*$",
            "^[0-9]{0,3}$",
            r"^\.$",
            "^[0-9_]+$",
            "^[0-9]+[a-f]$",
            r"^0x\d+$",
            "^[0-9]|[0-9]$",
            "^(?:[0-9]+|)$",
            r"^\s*\d+$",
            r"^\w+$",
            "^[^a]$",
            "^.$",
            r"^\d+\x1c$",
            r"^\d+(?!a)$",
            r"^(\d)\1$",
            r"^\d e\d$",
            r"^\d+e$",
            "^[+-]$",
            "^[0-:]+$",
            r"^\d+\n\d$",
            "^Infinity$",
        ] {
            assert!(!whole(no), "{no}");
        }
    }

    #[test]
    fn a_group_is_of_digits_only_where_it_takes_part_and_holds_nothing_else() {
        let groups = |p: &str| read(p).unwrap().1;
        assert_eq!(groups(r"^([0-9]+)[ ]+([0-9]+) R"), [false, true, true]);
        assert_eq!(groups(r"(a)(\d+)"), [false, false, true]);
        assert_eq!(groups(r"(\d+)?(\d*)(-\d)"), [false; 4]);
        assert_eq!(groups(r"(\d)+|(\d)"), [false; 3]);
        assert_eq!(groups(r"((\d)(\d))( \d)"), [false, true, true, true, false]);
    }
}
