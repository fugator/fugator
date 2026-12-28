//! One file of Rust, with its faults behind switches.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use proc_macro2::{LineColumn, Span, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr};

use crate::row::{Row, assigns};

/// A fault as cargo-mutants names it.
pub struct Fault {
    pub number: u32,
    pub genre: String,
    /// Where what it changes begins, both counted from 1.
    pub line: usize,
    pub column: usize,
    /// What it puts there.
    pub instead: String,
}

/// These bytes of the new text hold these faults.
pub struct Place {
    pub start: usize,
    pub end: usize,
    pub faults: Vec<u32>,
    pub kind: Kind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// An expression with its faults and their switches.
    Switch,
    /// What a fault puts there, which would stand there too if it were the only one.
    Instead,
    /// What a `match` looks at, whose arms the faults take away.
    Match,
    /// What a function says it gives, whose faults give something else in an `Either`.
    Gives,
}

pub struct Switched {
    pub text: String,
    /// A fault that has no form with a switch stands nowhere.
    pub places: Vec<Place>,
    /// The faults that make no Rust: an `||` beside a `let`, as in `if let Some(x) = y && z`.
    pub never: Vec<u32>,
}

/// Writes the faults into the text of a file. `elsewhere` says of a `const` of it, with whether it is private, if
/// another file may ask for it.
pub fn switched(
    text: &str,
    faults: &[Fault],
    root: &str,
    elsewhere: &dyn Fn(&str, bool) -> bool,
) -> syn::Result<Switched> {
    let file = syn::parse_file(text)?;
    let mut at: HashMap<(&str, usize, usize), Vec<&Fault>> = HashMap::new();
    for fault in faults {
        at.entry((&fault.genre, fault.line, fault.column))
            .or_default()
            .push(fault);
    }
    let lines = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(k, _)| k + 1))
        .collect();
    let mut walk = Walk {
        text,
        lines,
        at,
        on: format!("{root}::__fault::on"),
        either: format!("{root}::__fault::Either"),
        changes: Vec::new(),
        never: Vec::new(),
        seen: HashSet::new(),
        apart: HashSet::new(),
        anew: HashMap::new(),
        constants: HashMap::new(),
    };
    let mut named = HashMap::new();
    names(text.parse()?, &mut named);
    let mut constants = Constants::default();
    constants.visit_file(&file);
    for constant in &constants.0 {
        let name = constant.ident.to_string();
        let private = matches!(constant.vis, syn::Visibility::Inherited);
        let alike = constants.0.iter().filter(|c| c.ident == constant.ident);
        if alike.count() == 1 && !elsewhere(&name, private) {
            walk.constant(constant, named[&name]);
        }
    }
    walk.visit_file(&file);
    // Where the compiler computes, or a macro does what this program does not see, stands the constant as it is: then
    // a switch at the other places would do less than the fault.
    let missed = walk.constants.into_values().filter(|c| c.places > 0);
    let missed: HashSet<u32> = missed.flat_map(|c| c.faults).collect();
    walk.changes
        .retain(|change| !change.faults.iter().any(|n| missed.contains(n)));
    let writer = Writer {
        text,
        changes: &walk.changes,
        out: RefCell::default(),
    };
    writer.write(0, 0, text.len());
    let (text, places) = writer.out.into_inner();
    Ok(Switched {
        text,
        places,
        never: walk.never,
    })
}

/// A piece of the text that is written anew, from these parts.
struct Change {
    start: usize,
    end: usize,
    faults: Vec<u32>,
    parts: Vec<Part>,
    kind: Kind,
}

enum Part {
    Text(String),
    /// These bytes of the text as it is, with the changes in them.
    Source(usize, usize),
    /// What a fault puts there.
    Instead(u32, String),
}

fn text(text: impl Into<String>) -> Part {
    Part::Text(text.into())
}

struct Walk<'a> {
    text: &'a str,
    /// The first byte of each line.
    lines: Vec<usize>,
    at: HashMap<(&'a str, usize, usize), Vec<&'a Fault>>,
    /// The path of the function that asks for a fault.
    on: String,
    /// The path of the type of two iterators.
    either: String,
    /// In the order of the walk, so an outer one before those in it.
    changes: Vec<Change>,
    /// As in `Switched`.
    never: Vec<u32>,
    /// The operators whose row `row` has looked at; here and in `anew` by the byte where they stand.
    seen: HashSet<usize>,
    /// The faults of operators that do not only change what their own operator does.
    apart: HashSet<u32>,
    /// The faults for which all that an operator joins is written anew, and how.
    anew: HashMap<usize, Vec<(&'a Fault, String)>>,
    /// By the name.
    constants: HashMap<String, Constant>,
}

/// A `const` with faults. The compiler computes it, so no switch stands in it, but one can stand where it is used.
struct Constant {
    faults: Vec<u32>,
    /// The places where its name stands and that the walk has not come to.
    places: usize,
}

impl<'a> Walk<'a> {
    fn byte(&self, place: LineColumn) -> usize {
        let line = self.lines[place.line - 1];
        let before = self.text[line..].chars().take(place.column);
        line + before.map(char::len_utf8).sum::<usize>()
    }

    fn bytes(&self, span: Span) -> (usize, usize) {
        (self.byte(span.start()), self.byte(span.end()))
    }

    fn source(&self, span: Span) -> Part {
        let (start, end) = self.bytes(span);
        Part::Source(start, end)
    }

    /// The text of a span in one line.
    fn flat(&self, span: Span) -> String {
        let (start, end) = self.bytes(span);
        self.text[start..end].replace('\n', " ")
    }

    /// The faults of this genre that begin where the span does.
    fn faults(&self, genre: &str, span: Span) -> Vec<&'a Fault> {
        let start = span.start();
        let key = (genre, start.line, start.column + 1);
        self.at.get(&key).cloned().unwrap_or_default()
    }

    fn change(&mut self, (start, end): (usize, usize), faults: &[&Fault], parts: Vec<Part>) {
        self.changes.push(Change {
            start,
            end,
            faults: numbers(faults),
            parts,
            kind: Kind::Switch,
        });
    }

    /// `if on(1) { … } else if on(2) { … } else { otherwise }`, each with what `form` makes of the fault.
    fn choice(
        &self,
        faults: &[&Fault],
        form: impl Fn(&Fault) -> String,
        otherwise: Vec<Part>,
    ) -> Vec<Part> {
        let mut parts = Vec::new();
        for fault in faults {
            parts.push(text(format!("if {}({}) {{ ", self.on, fault.number)));
            parts.push(Part::Instead(fault.number, form(fault)));
            parts.push(text(" } else "));
        }
        parts.push(text("{ "));
        parts.extend(otherwise);
        parts.push(text(" }"));
        parts
    }

    /// Looks at each fault in a row of operators: does the row still bind as it did?
    fn row(&mut self, top: &syn::ExprBinary) {
        let row = Row::of(top);
        let binds = row.operands.iter().any(|e| matches!(e, Expr::Let(_)));
        for (at, b) in row.operators.iter().enumerate() {
            let (from, to) = self.bytes(b.op.span());
            self.seen.insert(from);
            for fault in self.faults("BinaryOperator", b.op.span()) {
                let with = |(start, end): (usize, usize)| {
                    let (before, after) = (&self.text[start..from], &self.text[to..end]);
                    format!("{before}{}{after}", fault.instead)
                };
                // No `||` may stand beside a `let`.
                if binds && fault.instead == "||" {
                    self.never.push(fault.number);
                    self.apart.insert(fault.number);
                    continue;
                }
                let new = syn::parse_str(&with(self.bytes(top.span())));
                let new = match &new {
                    Ok(Expr::Binary(new)) => Row::of(new),
                    _ => Row::default(),
                };
                // What it reads otherwise, such as `a as usize < b`, is left to the compiler.
                if new.operators.len() != row.operators.len() {
                    self.apart.insert(fault.number);
                } else if new.joins[at] != row.joins[at] {
                    let around = row.operators[row.around(at, &new)];
                    let text = with(self.bytes(around.span()));
                    let place = self.byte(around.op.span().start());
                    self.anew.entry(place).or_default().push((fault, text));
                    self.apart.insert(fault.number);
                }
            }
        }
    }

    /// Each fault in a `const` makes one of its own beside it, for the places that `visit_expr_path` finds.
    fn constant(&mut self, constant: &syn::ItemConst, named: usize) {
        let mut operators = Operators::default();
        operators.visit_expr(&constant.expr);
        let (start, end) = self.bytes(constant.expr.span());
        let (name, given) = (&constant.ident, self.flat(constant.ty.span()));
        let mut parts = Vec::new();
        let mut faults = Vec::new();
        for (genre, operator) in operators.0 {
            let (from, to) = self.bytes(operator);
            for fault in self.faults(genre, operator) {
                let instead = if genre == "UnaryOperator" {
                    ""
                } else {
                    &fault.instead
                };
                let (before, after) = (&self.text[start..from], &self.text[to..end]);
                let new = format!("{before}{instead}{after}");
                if syn::parse_str::<Expr>(&new).is_err() {
                    continue;
                }
                let number = fault.number;
                parts.push(text(format!(" const {name}__{number}: {given} = ")));
                parts.push(Part::Instead(number, new));
                parts.push(text(";"));
                faults.push(fault);
            }
        }
        if faults.is_empty() || !constant.attrs.iter().all(|a| a.path().is_ident("doc")) {
            return;
        }
        let (_, end) = self.bytes(constant.span());
        self.change((end, end), &faults, parts);
        let constant = Constant {
            faults: numbers(&faults),
            places: named - 1,
        };
        self.constants.insert(name.to_string(), constant);
    }

    /// A function that gives something else back before its first statement.
    fn body(&mut self, signature: &syn::Signature, block: &syn::Block) {
        let Some(first) = block.stmts.first() else {
            return;
        };
        // Two values cannot both be the one type that `impl …` stands for, but the two of `Either` can.
        let either = gives_an_iterator(&signature.output);
        if !either && self.flat(signature.output.span()).contains("impl ") {
            return;
        }
        // The fault begins at the first statement, or before it, at a comment or an attribute of it.
        let open = block.brace_token.span.open().end();
        let first = first.span().start();
        let mut faults: Vec<&Fault> = Vec::new();
        for (&(genre, line, column), more) in &self.at {
            let place = (line, column);
            if genre == "FnValue"
                && place > (open.line, open.column)
                && place <= (first.line, first.column + 1)
            {
                faults.extend(more);
            }
        }
        if faults.is_empty() {
            return;
        }
        faults.sort_by_key(|fault| fault.number);
        if either {
            // It stays as it is. An error that stands there says that an `Either` is not all that the function gives.
            let (start, end) = self.bytes(signature.output.span());
            self.changes.push(Change {
                start,
                end,
                faults: numbers(&faults),
                parts: vec![Part::Source(start, end)],
                kind: Kind::Gives,
            });
            return self.iterator(block, &faults);
        }
        let mut parts = Vec::new();
        for fault in &faults {
            parts.push(text(format!(" if {}({}) {{ ", self.on, fault.number)));
            parts.push(Part::Instead(
                fault.number,
                format!("return {};", fault.instead),
            ));
            parts.push(text(" }"));
        }
        let start = self.byte(open);
        self.change((start, start), &faults, parts);
    }

    /// The same for one that gives `impl Iterator`: each value goes into an `Either` of its own, the first into
    /// `This`, the second into `That(This)` and so on, and what the function gives itself into the last `That`.
    fn iterator(&mut self, block: &syn::Block, faults: &[&Fault]) {
        let either = &self.either;
        let that = |times: usize| format!("{either}::That(").repeat(times);
        let mut parts = Vec::new();
        for (k, fault) in faults.iter().enumerate() {
            let before = format!(" if {}({}) {{ return ", self.on, fault.number);
            parts.push(text(format!("{before}{}{either}::This(", that(k))));
            parts.push(Part::Instead(fault.number, fault.instead.clone()));
            parts.push(text(format!("{}; }}", ")".repeat(k + 1))));
        }
        let (start, end) = (
            self.byte(block.brace_token.span.open().end()),
            self.byte(block.brace_token.span.close().start()),
        );
        let own = |start, end| {
            [
                text(format!("{}{{", that(faults.len()))),
                Part::Source(start, end),
                text(format!("}}{}", ")".repeat(faults.len()))),
            ]
        };
        parts.push(text(" "));
        parts.extend(own(start, end));
        let mut returns = Returns::default();
        returns.visit_block(block);
        let given = returns.0.into_iter().map(|value| self.bytes(value));
        let given: Vec<_> = given
            .map(|(start, end)| ((start, end), own(start, end).into()))
            .collect();
        self.change((start, end), faults, parts);
        for (place, parts) in given {
            self.change(place, faults, parts);
        }
    }
}

fn numbers(faults: &[&Fault]) -> Vec<u32> {
    faults.iter().map(|fault| fault.number).collect()
}

/// Whether a function gives `impl Iterator<…>`, perhaps with more bounds.
fn gives_an_iterator(output: &syn::ReturnType) -> bool {
    let syn::ReturnType::Type(_, given) = output else {
        return false;
    };
    let syn::Type::ImplTrait(given) = &**given else {
        return false;
    };
    given.bounds.iter().any(|bound| match bound {
        syn::TypeParamBound::Trait(bound) => {
            let name = bound.path.segments.last();
            name.is_some_and(|name| name.ident.to_string().ends_with("Iterator"))
        }
        _ => false,
    })
}

/// What a function gives back before its end, less what a closure or a function in it does.
#[derive(Default)]
struct Returns(Vec<Span>);

impl<'ast> Visit<'ast> for Returns {
    fn visit_item(&mut self, _: &'ast syn::Item) {}
    fn visit_expr_closure(&mut self, _: &'ast syn::ExprClosure) {}

    fn visit_expr_return(&mut self, r: &'ast syn::ExprReturn) {
        self.0.extend(r.expr.as_ref().map(|value| value.span()));
        visit::visit_expr_return(self, r);
    }
}

/// Every `const` that stands for itself, not in an `impl`.
#[derive(Default)]
struct Constants<'a>(Vec<&'a syn::ItemConst>);

impl<'ast> Visit<'ast> for Constants<'ast> {
    fn visit_item_const(&mut self, constant: &'ast syn::ItemConst) {
        self.0.push(constant);
    }
}

/// The operators in an expression, with the genre of their faults.
#[derive(Default)]
struct Operators(Vec<(&'static str, Span)>);

impl<'ast> Visit<'ast> for Operators {
    fn visit_expr_binary(&mut self, b: &'ast syn::ExprBinary) {
        self.0.push(("BinaryOperator", b.op.span()));
        visit::visit_expr_binary(self, b);
    }

    fn visit_expr_unary(&mut self, u: &'ast syn::ExprUnary) {
        self.0.push(("UnaryOperator", u.op.span()));
        visit::visit_expr_unary(self, u);
    }
}

/// How often each name stands in the text, also in a macro and in a text such as `"{NAME}"` or `"{x:.NAME$}"`.
pub fn names(tokens: TokenStream, named: &mut HashMap<String, usize>) {
    for token in tokens {
        match token {
            TokenTree::Group(group) => names(group.stream(), named),
            TokenTree::Ident(name) => *named.entry(name.to_string()).or_default() += 1,
            TokenTree::Literal(literal) => {
                for part in literal.to_string().split('{').skip(1) {
                    let held = part.split('}').next().unwrap_or(part);
                    for name in held.split(|c: char| !c.is_alphanumeric() && c != '_') {
                        *named.entry(name.to_string()).or_default() += 1;
                    }
                }
            }
            TokenTree::Punct(_) => {}
        }
    }
}

/// The names that a macro of the text writes where it is used, which can be in another file.
pub fn names_in_macros(tokens: TokenStream, named: &mut HashMap<String, usize>) {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (k, token) in tokens.iter().enumerate() {
        let TokenTree::Group(group) = token else {
            continue;
        };
        // `macro_rules! name { … }`
        let head = k.checked_sub(3).map(|start| tokens[start].to_string());
        if head.is_some_and(|head| head == "macro_rules") {
            names(group.stream(), named);
        } else {
            names_in_macros(group.stream(), named);
        }
    }
}

/// Whether a condition binds names, as in `if let Some(x) = y && z`: it cannot stand in brackets then.
fn binds(condition: &Expr) -> bool {
    match condition {
        Expr::Let(_) => true,
        Expr::Binary(b) if matches!(b.op, BinOp::And(_)) => binds(&b.left) || binds(&b.right),
        _ => false,
    }
}

impl<'ast> Visit<'ast> for Walk<'_> {
    // Nothing can ask for a fault where the compiler computes, and a pattern and a type hold no fault.
    fn visit_item_const(&mut self, _: &'ast syn::ItemConst) {}
    fn visit_item_static(&mut self, _: &'ast syn::ItemStatic) {}
    fn visit_impl_item_const(&mut self, _: &'ast syn::ImplItemConst) {}
    fn visit_expr_const(&mut self, _: &'ast syn::ExprConst) {}
    fn visit_type(&mut self, _: &'ast syn::Type) {}
    fn visit_pat(&mut self, _: &'ast syn::Pat) {}

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if f.sig.constness.is_none() {
            self.body(&f.sig, &f.block);
            visit::visit_item_fn(self, f);
        }
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if f.sig.constness.is_none() {
            self.body(&f.sig, &f.block);
            visit::visit_impl_item_fn(self, f);
        }
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if let Some(block) = &f.default {
            self.body(&f.sig, block);
        }
        visit::visit_trait_item_fn(self, f);
    }

    /// A `const` with faults: one of the others comes instead, all of them places as it is one.
    fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
        let Some(name) = p.path.get_ident().map(|name| name.to_string()) else {
            return;
        };
        let Some(constant) = self.constants.get_mut(&name) else {
            return;
        };
        constant.places -= 1;
        let mut parts = vec![text("(*")];
        for number in &constant.faults {
            let on = &self.on;
            parts.push(text(format!(
                "if {on}({number}) {{ &{name}__{number} }} else "
            )));
        }
        parts.push(text(format!("{{ &{name} }})")));
        let faults = constant.faults.clone();
        let (start, end) = self.bytes(p.span());
        self.changes.push(Change {
            start,
            end,
            faults,
            parts,
            kind: Kind::Switch,
        });
    }

    fn visit_expr_binary(&mut self, b: &'ast syn::ExprBinary) {
        use BinOp::*;
        let place = self.byte(b.op.span().start());
        if !assigns(&b.op) && !self.seen.contains(&place) {
            self.row(b);
        }
        if let Some(anew) = self.anew.remove(&place) {
            let faults: Vec<&Fault> = anew.iter().map(|(fault, _)| *fault).collect();
            let text_of = |fault: &Fault| {
                let anew = anew.iter().find(|(f, _)| f.number == fault.number);
                anew.unwrap().1.clone()
            };
            let mut parts = vec![text("(")];
            parts.extend(self.choice(&faults, text_of, vec![self.source(b.span())]));
            parts.push(text(")"));
            self.change(self.bytes(b.span()), &faults, parts);
        }
        let mut faults = self.faults("BinaryOperator", b.op.span());
        faults.retain(|fault| !self.apart.contains(&fault.number));
        if !faults.is_empty() {
            let op = self.flat(b.op.span());
            let (left, right) = (self.source(b.left.span()), self.source(b.right.span()));
            let sides = |with: &str| format!("__l {with} __r");
            let either = self.choice(
                &faults,
                |fault| sides(&fault.instead),
                vec![text(sides(&op))],
            );
            let mut parts = Vec::new();
            match b.op {
                // Each way the right side is asked only where it was asked before.
                And(_) | Or(_) => {
                    let still = if matches!(b.op, And(_)) { "!=" } else { "==" };
                    let on = format!("{}({})", self.on, faults[0].number);
                    parts.extend([text("({ let __l: bool = "), left]);
                    parts.push(text(format!("; if __l {still} {on} {{ ")));
                    parts.extend([right, text(" } else { __l } })")]);
                }
                Eq(_) | Ne(_) | Lt(_) | Le(_) | Gt(_) | Ge(_) => {
                    parts.extend([text("(match (&("), left, text("), &("), right]);
                    parts.push(text(")) { (__l, __r) => "));
                    parts.extend(either);
                    parts.push(text(" })"));
                }
                Add(_) | Sub(_) | Mul(_) | Div(_) | Rem(_) | BitXor(_) | BitAnd(_) | BitOr(_)
                | Shl(_) | Shr(_) => {
                    parts.extend([text("(match ("), left, text(", "), right]);
                    parts.push(text(") { (__l, __r) => "));
                    parts.extend(either);
                    parts.push(text(" })"));
                }
                // `+=` and its like: the left side is a place, so it stands in each branch.
                _ => {
                    let place = self.flat(b.left.span());
                    parts.extend([text("(match "), right, text(" { __r => ")]);
                    parts.extend(self.choice(
                        &faults,
                        |fault| format!("{place} {} __r", fault.instead),
                        vec![left, text(format!(" {op} __r"))],
                    ));
                    parts.push(text(" })"));
                }
            }
            self.change(self.bytes(b.span()), &faults, parts);
        }
        visit::visit_expr_binary(self, b);
    }

    fn visit_expr_unary(&mut self, u: &'ast syn::ExprUnary) {
        let faults = self.faults("UnaryOperator", u.op.span());
        if !faults.is_empty() {
            let op = self.flat(u.op.span());
            let mut parts = vec![text("(match ("), self.source(u.expr.span())];
            parts.push(text(") { __l => "));
            parts.extend(self.choice(
                &faults,
                |_| "__l".to_string(),
                vec![text(format!("{op}__l"))],
            ));
            parts.push(text(" })"));
            self.change(self.bytes(u.span()), &faults, parts);
        }
        visit::visit_expr_unary(self, u);
    }

    fn visit_expr_match(&mut self, m: &'ast syn::ExprMatch) {
        // The compiler looks at an arm with a guard as if it were not there.
        let without = m.arms.iter().filter(|arm| arm.guard.is_none());
        let without: Vec<u32> = without
            .flat_map(|arm| numbers(&self.faults("MatchArm", arm.span())))
            .collect();
        if !without.is_empty() {
            let (start, end) = self.bytes(m.expr.span());
            self.changes.push(Change {
                start,
                end,
                faults: without,
                parts: vec![Part::Source(start, end)],
                kind: Kind::Match,
            });
        }
        for arm in &m.arms {
            let gone = self.faults("MatchArm", arm.span());
            let there: String = gone
                .iter()
                .map(|fault| format!("!{}({}) && ", self.on, fault.number))
                .collect();
            let Some((_, guard)) = &arm.guard else {
                if !gone.is_empty() {
                    let (_, end) = self.bytes(arm.pat.span());
                    self.change((end, end), &gone, vec![text(format!(" if {there}true"))]);
                }
                continue;
            };
            let mut faults = self.faults("MatchArmGuard", guard.span());
            if (gone.is_empty() && faults.is_empty()) || binds(guard) {
                continue;
            }
            let held = |always: &str, form: fn(String) -> String| -> String {
                let faults = faults.iter().filter(|fault| fault.instead == always);
                faults
                    .map(|fault| form(format!("{}({})", self.on, fault.number)))
                    .collect()
            };
            let (yes, no) = (
                held("true", |on| format!("{on} || ")),
                held("false", |on| format!("!{on} && ")),
            );
            let parts = vec![
                text(format!("{there}({yes}{no}(")),
                self.source(guard.span()),
                text("))"),
            ];
            faults.extend(gone);
            self.change(self.bytes(guard.span()), &faults, parts);
        }
        visit::visit_expr_match(self, m);
    }

    /// A field that is left out where `..` gives the others: it comes from there too.
    fn visit_expr_struct(&mut self, s: &'ast syn::ExprStruct) {
        if let Some(rest) = &s.rest {
            for field in &s.fields {
                let faults = self.faults("StructField", field.span());
                if faults.is_empty() {
                    continue;
                }
                let name = match &field.member {
                    syn::Member::Named(name) => name.to_string(),
                    syn::Member::Unnamed(index) => index.index.to_string(),
                };
                // A place gives this field away and keeps the others for `..`.
                let there = matches!(**rest, Expr::Path(_) | Expr::Field(_));
                let (path, rest) = (self.flat(s.path.span()), self.flat(rest.span()));
                let mut parts = vec![text(format!("{name}: "))];
                parts.extend(self.choice(
                    &faults,
                    |_| match there {
                        true => format!("{rest}.{name}"),
                        false => format!("let __s: {path} = {rest}; __s.{name}"),
                    },
                    vec![self.source(field.expr.span())],
                ));
                self.change(self.bytes(field.span()), &faults, parts);
            }
        }
        visit::visit_expr_struct(self, s);
    }
}

struct Writer<'a> {
    text: &'a str,
    changes: &'a [Change],
    out: RefCell<(String, Vec<Place>)>,
}

impl Writer<'_> {
    /// Writes these bytes of the text, with the changes in them from this one on.
    fn write(&self, from: usize, start: usize, end: usize) {
        let mut inside: Vec<usize> = (from..self.changes.len())
            .filter(|&k| self.changes[k].start >= start && self.changes[k].end <= end)
            .collect();
        inside.sort_by_key(|&k| (self.changes[k].start, Reverse(self.changes[k].end), k));
        let mut at = start;
        for k in inside {
            let change = &self.changes[k];
            // Inside the one before, which has written it.
            if change.start < at {
                continue;
            }
            self.push(&self.text[at..change.start]);
            let begin = self.length();
            for part in &change.parts {
                match part {
                    Part::Text(text) => self.push(text),
                    Part::Source(start, end) => self.write(k + 1, *start, *end),
                    Part::Instead(number, text) => {
                        let begin = self.length();
                        self.push(text);
                        self.place(begin, vec![*number], Kind::Instead);
                    }
                }
            }
            self.place(begin, change.faults.clone(), change.kind);
            at = change.end;
        }
        self.push(&self.text[at..end]);
    }

    fn length(&self) -> usize {
        self.out.borrow().0.len()
    }

    fn push(&self, text: &str) {
        self.out.borrow_mut().0.push_str(text);
    }

    fn place(&self, start: usize, faults: Vec<u32>, kind: Kind) {
        let mut out = self.out.borrow_mut();
        let end = out.0.len();
        out.1.push(Place {
            start,
            end,
            faults,
            kind,
        });
    }
}
