//! J105-PT103: a method with a loop gets a second body for the arguments and fields its annotations describe, behind a
//! test of the values themselves.
//!
//! A class that is exported may be called by any host with anything, so what TypeScript says of a method's parameter
//! or of a field (`private` or not) proves nothing. A module function has a guarded entry for that (`functions.rs`);
//! a method is written once, and where it holds a `while` or a counting `for`:
//!
//! ```text
//! def read(self, at, single):
//!     text = self.text                                  # the leading `const x = this.f`, read once as before
//!     if type(at) is int and -2147483648 <= at <= 2147483648 and type(single) is bool and type(text) is str:
//!         ...                                           # the body where these are proven
//!     ...                                               # the body as it was
//! ```
//!
//! The test reads locals only, so no getter, proxy, subclass or late write is seen twice or in another order: a field
//! is proven for the local that holds it, never for the next read of the field.

use super::dead_zone::words_at;
use super::inline::canonical_temps;
use super::*;

/// What the second body of a method is lowered under.
pub(super) struct Guarded {
    /// Where the method's lines (a blank one, its `def`, its body) start.
    at: usize,
    pub(super) params: Vec<Option<Fact>>,
    /// The leading `const x = this.f` lines, both bodies'.
    fields: Vec<String>,
    test: String,
    /// The next temporaries' numbers where the second body starts.
    temps: (usize, usize),
}

/// The fact `fact`, read off an annotation, is guarded as, and its test. A number is a small int here: what a
/// position or a size is, and what arithmetic needs no rounding for.
fn guard(fact: &Fact, name: &str) -> Option<(Fact, String)> {
    if fact.num {
        let most = types::COUNT_START;
        let count = Fact {
            count: true,
            ..Fact::int()
        };
        return Some((
            count,
            format!("type({name}) is int and -{most} <= {name} <= {most}"),
        ));
    }
    (fact.str_ || fact.bool_ || fact.list).then(|| (fact.clone(), types::guard_test(fact, name)))
}

/// The annotation of the field `name` of `class`: its declaration's, or its parameter property's.
fn field_type<'p, 'a>(class: &'p Class<'a>, name: &str) -> Option<&'p TSType<'a>> {
    class.body.body.iter().find_map(|e| match e {
        ClassElement::PropertyDefinition(p)
            if !p.r#static && !p.computed && property_key_name(&p.key).as_deref() == Some(name) =>
        {
            p.type_annotation.as_deref().map(|t| &t.type_annotation)
        }
        ClassElement::MethodDefinition(m) if m.kind == MethodDefinitionKind::Constructor => {
            m.value.params.items.iter().find_map(|p| match &p.pattern {
                BindingPattern::BindingIdentifier(id)
                    if id.name == name && (p.accessibility.is_some() || p.readonly) =>
                {
                    p.type_annotation.as_deref().map(|t| &t.type_annotation)
                }
                _ => None,
            })
        }
        _ => None,
    })
}

/// `const name = this.field;`
fn field_const<'p>(s: &'p Statement<'_>) -> Option<(&'p BindingIdentifier<'p>, &'p str)> {
    let Statement::VariableDeclaration(v) = s else {
        return None;
    };
    let [d] = v.declarations.as_slice() else {
        return None;
    };
    match (&d.id, d.init.as_ref().map(strip)) {
        (BindingPattern::BindingIdentifier(id), Some(Expression::StaticMemberExpression(m)))
            if v.kind == VariableDeclarationKind::Const
                && !m.optional
                && matches!(m.object, Expression::ThisExpression(_)) =>
        {
            Some((id, m.property.name.as_str()))
        }
        _ => None,
    }
}

impl Lowerer<'_> {
    /// The method `m` of `class`, just written from `out[at]` on with nothing proven: what a second body may be
    /// lowered under.
    pub(super) fn guarded_method(
        &mut self,
        class: &Class<'_>,
        m: &MethodDefinition<'_>,
        names: &[(String, String)],
        out: &[String],
        at: usize,
    ) -> Option<Guarded> {
        let f = &m.value;
        let text = self.code_text(f.span);
        // A loop that counts or asks: one over the elements of an array gains too little to be written twice.
        let counts = |after: &str| {
            after.find(';').is_some_and(|end| {
                let head = &after[..end];
                !words_at(head).any(|(_, _, w, member)| !member && matches!(&*w, "of" | "in"))
            })
        };
        let loops = words_at(&text).any(|(_, end, w, member)| {
            !member && (w == "while" || w == "for" && counts(&text[end..]))
        });
        let plain = f.params.rest.is_none()
            && names.len() == f.params.items.len()
            && f.params.items.iter().all(|p| {
                p.initializer.is_none() && matches!(p.pattern, BindingPattern::BindingIdentifier(_))
            });
        if m.kind != MethodDefinitionKind::Method
            || m.r#static
            || f.r#async
            || f.generator
            || !loops
            || !plain
            || own_arguments(&text)
            || !self.scopes.is_empty()
        {
            return None;
        }
        let body = out.get(at + 2..)?;
        // One function's scope holds both bodies, so neither may define a function in it.
        let defines = |l: &String| {
            ["def ", "async def ", "class ", "nonlocal ", "global "]
                .iter()
                .any(|w| l.trim_start().starts_with(w))
        };
        if body.iter().any(defines) {
            return None;
        }
        let mut tests = Vec::new();
        let mut params = Vec::new();
        for (p, (_, py)) in f.params.items.iter().zip(names) {
            let fact = p
                .type_annotation
                .as_deref()
                .filter(|_| !p.optional)
                .and_then(|t| self.types.param_fact(&t.type_annotation))
                .and_then(|fact| guard(&fact, py));
            params.push(fact.map(|(fact, test)| {
                tests.push(test);
                fact
            }));
        }
        let mut fields = Vec::new();
        self.guarded_fields.clear();
        for (s, line) in f.body.iter().flat_map(|b| &b.statements).zip(body) {
            let Some((id, field)) = field_const(s) else {
                break;
            };
            let Some((py, read)) = line.trim_start().split_once(" = self.") else {
                break;
            };
            if !is_name(py) || !is_name(read) {
                break;
            }
            fields.push(line.clone());
            if let Some((fact, test)) = field_type(class, field)
                .and_then(|t| self.types.param_fact(t))
                .and_then(|fact| guard(&fact, py))
            {
                tests.push(test);
                self.guarded_fields.insert(id.span.start, fact);
            }
        }
        (!tests.is_empty()).then(|| Guarded {
            at,
            params,
            fields,
            test: tests.join(" and "),
            temps: (self.tmp, self.hot_tmp),
        })
    }

    /// The fact of `const x = this.f` in the second body, where the test before it proved one.
    pub(super) fn guarded_field(&self, id: &BindingIdentifier<'_>, fact: Fact) -> Fact {
        match self.guarded_fields.get(&id.span.start) {
            Some(proven) => proven.clone(),
            None => fact,
        }
    }

    /// The second body stands from `out[second]` on: the two become one method, or the first alone where the proofs
    /// changed nothing.
    pub(super) fn join_guarded(&mut self, plan: Guarded, second: usize, out: &mut Vec<String>) {
        self.guarded_fields.clear();
        let mut proven = out.split_off(second);
        proven.drain(..2);
        for line in &plan.fields {
            match proven.iter().position(|l| l == line) {
                Some(at) => drop(proven.remove(at)),
                None => return,
            }
        }
        let rest = plan.at + 2 + plan.fields.len();
        let general: Vec<&String> = out[rest..].iter().collect();
        if canonical_temps(&proven.iter().collect::<Vec<_>>()) == canonical_temps(&general) {
            (self.tmp, self.hot_tmp) = plan.temps;
            return;
        }
        let mut lines = vec![format!("        if {}:", plan.test)];
        lines.extend(proven.into_iter().map(|l| match l.is_empty() {
            true => l,
            false => format!("    {l}"),
        }));
        out.splice(rest..rest, lines);
    }
}
