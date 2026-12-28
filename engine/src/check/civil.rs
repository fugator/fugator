//! What the functions over civil time take and give, and which forms read the time zone of the computer
//! (`74-time`, from TIME-21 on).

use super::types::{ANY, Name, STRING, Type};
use super::waiting::Later;
use super::{Checker, SIGNATURES};
use crate::civil::{Civil, Dated, Part, ReadBy};
use crate::scope::Role;

impl Checker<'_, '_> {
    /// A call of a function over civil time (TIME-33, TIME-36, TIME-39, TIME-42).
    pub(super) fn dated(&mut self, id: usize, of: Dated) -> Type {
        let takes: Vec<Type> = of.takes().iter().map(|of| self.declared(of)).collect();
        let gives = self.declared(&of.gives());
        let gives = match of {
            Dated::Parse(_) => self.option(gives),
            _ => gives,
        };
        if of.reads_the_zone() {
            self.zone_reads.insert((id, ReadBy::Itself));
        }
        self.by_signature(id, &takes, gives)
    }

    /// `(format-time x pattern)` (TIME-44). Whether the pattern fits, the type of `x` says.
    pub(super) fn format_time(&mut self, id: usize, args: &[usize]) -> Type {
        match args {
            &[time, _] => self.soon(Later::Pattern {
                of: self.typ(time),
                node: id,
            }),
            _ => self.miscalled(id, args),
        }
        STRING
    }

    /// Whether what a `format-time` gets is a time that has what each letter of the pattern stands for, and
    /// whether a language names what is a word there (TIME-46, TIME-47).
    pub(super) fn fits_its_pattern(&mut self, of: Type, node: usize) {
        let scoped = self.scoped;
        let Role::FormatTime {
            args,
            pattern,
            lang,
        } = &scoped.roles[node]
        else {
            unreachable!("only a `format-time` has a pattern");
        };
        let of = match self.types.name(of) {
            Some(Name::Any) => return,
            Some(Name::Civil(of)) => of,
            _ => return self.mismatched((of, args[0])),
        };
        let line = self.line(args[1]);
        let Some(pattern) = pattern else {
            // The pattern may still come (HOLE-05), but no call is one.
            let is_a_hole = scoped.is_a_written_hole(self.tree, args[1]);
            if !is_a_hole || self.tree.leaf(args[1]).is_none() {
                self.report("E-FORM-03", line);
            }
            return;
        };
        if of == Civil::WallTime {
            self.reads_the_zone(node, ReadBy::Itself);
        }
        let is_spoken = matches!(lang, Some(Some(_)));
        let fits = |part: &Part| part.is_of(of) && (is_spoken || !part.is_a_name());
        if !pattern.iter().all(fits) {
            self.report("E-FORM-03", line);
        }
        if *lang == Some(None) && !pattern.iter().any(Part::is_a_name) {
            self.leave_open_at(node, SIGNATURES);
        }
    }

    /// The type of the field of this name in a time of the calendar, which `node` names (TIME-23 to TIME-25).
    pub(super) fn field_of_a_civil(&mut self, of: Civil, name: &str, node: usize) -> Option<Type> {
        let field = of.field(name)?;
        if field.reads_the_zone() {
            self.reads_the_zone(node, ReadBy::Itself);
        }
        let of = field.declared(self.scoped.weekday);
        Some(self.declared(&of))
    }

    /// This node does, as its types say; not where they are only tried in the place of a hole (FIND-17).
    fn reads_the_zone(&mut self, node: usize, by: ReadBy) {
        if !self.is_trying() {
            self.zone_reads.insert((node, by));
        }
    }

    /// The text of a `WallTime` rests on the time zone (TIME-43).
    pub(super) fn reads_the_zone_for_a_text(&mut self, of: Type, node: usize) {
        if self.types.name(of) == Some(Name::Civil(Civil::WallTime)) {
            self.reads_the_zone(node, ReadBy::ItsText);
        }
    }

    /// A call of a name whose types the library says: each argument has the type there. What the name means for a value
    /// of a type that nobody knows, nobody knows either.
    pub(super) fn by_signature(&mut self, id: usize, takes: &[Type], gives: Type) -> Type {
        let nodes = self.args(id);
        if nodes.len() == takes.len() {
            for (&node, &want) in nodes.iter().zip(takes) {
                self.expect(want, self.typ(node), node, super::MISFIT);
            }
        } else {
            self.miscalled(id, nodes);
        }
        match self.unknown(&self.given(nodes)) {
            true => ANY,
            false => gives,
        }
    }
}
