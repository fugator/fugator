# engine

The engine of Fugator, in Rust. It reads a Fuga program, checks it and computes it tick by tick on
the CPU, without a window and without a GPU ([ADR-0053](../docs/decisions/ADR-0053.md)). The model
of the specification judges it ([ADR-0054](../docs/decisions/ADR-0054.md)): where the model gives
values or reports an error, the engine says the same, to the bit, or stops for a reason that its
list names with the number of an issue; where the model is not determined, the engine gives no
value, no effect and no finding the model does not give.

Nothing in this folder says anything about Fuga or Fugator; that stands in the vault `docs/`
([ADR-0055](../docs/decisions/ADR-0055.md)). The rules for the code here are `AGENTS.md` rules 26
to 30, and its work comes as issues of the kind `engine`.

So far the engine reads every program and computes those of values (`Int`, `Float`, `Bool`,
strings, keywords), calls of the eight operators `+ - * / mod < = not` (`20-expressions`), `let`,
`do` and the names they bind (`30-names`), `if` (`35-if`), `prev`, `reset-when`, `every-when`,
`every`, `pulse-every` and `(entered?)` (`40-state`, `42-reset-when`, `44-every-when`,
`46-entered`), and `defop` with its calls as far as said below (`52-defop`, `53-purity`). It checks
them, gives the findings, and computes `main` for each tick
(`20-expressions`, "Der Tick"); where `main` has no expression, a tick has no value (TICK-04). It
computes a binding only where the value of `main` or a cell needs it (INCR-01), once in the tick.
It computes in columns with masks (ADR-0053 sentence 5); a program without `for-each` is a column
of length 1. The warnings at run time (NUM-04, NUM-16) it does not give yet, and the model does
not show them either.

An `if` computes its condition and each branch that a lane takes; in the other a cell keeps what it
holds (IF-02, PREV-03). A cell is found by its place in the program: the name it belongs to, or
the `prev` itself where it looks back at no name (PREV-02, PREV-04). Cells change at the end of
the tick (TICK-02).

A `reset-when` whose condition holds takes what lies in its body, at any depth, before the body
is computed: the cells of the `prev`, the counts of `pulse-every`, the values an `every-when` holds
and the branches of `if`, also in a branch that does not run (RESET-02, RESET-03). A `prev` on a
name bound outside the body keeps its cell (RESET-04). An `every-when` computes its body in the
first tick in which it is computed, where its condition holds, and in the tick in which a
`reset-when` around it fires (EVERY-06), and holds the value in between (EVERY-02, EVERY-03); a
branch entered anew does not make it run (EVERY-05); `(every n k)` is that with
`(pulse-every n)` as its condition (EVERY-14, REWRITE-02). `(entered?)` is read as ENTER-02 to
ENTER-11 say.

A `defop` it computes where it stands on the top level, with positional and named parameters,
defaults that are a literal, the types `Int`, `Float`, `Bool`, `String`, `Keyword` and `Fn` over
them, at most the option `:pure`, and a body. A call computes the body with the values of the
arguments (DEFOP-02) and with cells of its own (DEFOP-03): a cell is found by the way of calls
that leads to it and then by its place in the program, so that `for-each` (#322) can add a key to
that way. It computes `fn` and the values that are functions, also the bare name of a `defop`
(`50-fn`), a chain with `|>`, which it writes out before it checks (`52-defop`), and recursion
without state up to four calls of recursive operators in one another, which the example of
PURE-26 needs. A type of another part stops the program under that part. In a program with both
`reset-when` and `every-when`, their hints follow the calls (RESET-05, EVERY-15).

The engine keeps its own stack over the calls, so no program makes it recurse with them. It stops
for `depth` at recursion that goes further (PURE-30), for `more instances than the engine counts`
where a tick would hold more than 4096 instances or 4 194 304 places in their columns, for
`instances` where a program without an error calls an operator with state at more than one place,
one of them in a branch (box of `52-defop`, DEFOP-04), and for `fn-flow` where a program with
both forms gives the value of a `fn` another way to its calls than the hints follow.

Every other program it stops at. In this order:

1. A block with a line `;; ===` stops before reading, for `versions`: each of its versions is a
   program of its own (ADR-0076), and which of them are read comes with #325.
2. A text that cannot be read gets `E-READ-01` in the line of its first error (`10-reading`).
   Where that error touches two lines and no rule says which one counts, such as a bracket of
   one line closed by another kind in a later one, the engine stops for `line of a reading
   error` instead: only the model's code chooses there (`AGENTS.md` rule 26; the question is #330).
3. A block of modules (`;; ---`) stops for `modules`, a block with a script (`;; @`) for `sources`,
   and a name or field path with a `/` in it, other than the operator `/`, for `modules` again.
4. A leaf that begins beyond ASCII stops it for `unicode`: whether it is a digit (READ-13,
   READ-15) needs the tables of Unicode, which the engine does not have yet (#328).
5. Otherwise the first node in reading order whose part the engine lacks names the reason. A name
   that no `let` binds brings the part of that name, such as `library` for a function of the
   library. A `prev` with more than its expression and start value stops for `rewrites`, as the
   model is not determined there.
   What nobody knows is no such part. The engine passes over it, reads nothing in it and checks
   what stands around it (ADR-0010): a map, a bracket without a name at its head, a field path
   with no name before its first point or at the head of a call, a `_` where an expression stands,
   and a name of no part, as a value or at the head of a call. A form on the top level whose head
   begins with a capital letter and that no `defop` has as its name is a declaration, in which
   nothing is read either (TICK-05). For the checker such a part has a type that fits every place
   and fixes none (TYPE-06, TYPE-07, TYPE-13; `src/check/unknown.rs`).
6. A program of which it lacks no part is checked. It stops where no rule says what the checker
   reports, which only the code of the model says, or where the code of the model says something
   else than a rule (`src/scope.rs` and `src/check.rs` list the places):
   - `number of findings`: whether there are two findings of a type or one, or whether one follows
     from another, also in a `:pure` body with two `prev` of one name (#342);
   - `types beside an unknown part`: what a type is that only its meeting with an unknown part would
     fix, such as that of a parameter which is called with a `_` and with a `true`. The engine
     checks such a program twice, once as if that type were unknown itself and once as if the
     unknown part said nothing, and stops where the findings differ (#360, whose package answers
     it);
   - `line of a finding`: a finding whose parts stand in different lines, other than at a `prev`
     or an `if` (#342, #357);
   - `condition of reset-when`: a condition that is no `Bool`, for which no rule gives a finding
     (#373);
   - `findings on fn and defop`: what the checker reports on a `fn`, a `defop` or a function
     value, or what it means, where no rule says so or the model says something else than a rule
     (#434);
   - `default that is no literal`: a default of a parameter that is no literal (#435);
   - `chain beside a bound head of a rewrite`: a `|>` in a program that may bind the head of a
     rewrite (LET-11) (#435);
   - `more calls than the hints follow` and `larger types than the engine counts`: limits of the
     engine (ADR-0053 sentence 5);
   - `findings on reset-when, every-when and entered?`: how many findings, and in which line, the
     three forms and `every` give where no rule says so, such as two hints of one code in one line,
     a form not written as one, an `every` without a body, or a condition that reads a name only
     through a `prev` (#373);
   - `code of a finding at reset-when or every-when`: a value of another type than its cell, where
     its type comes from a name before the last expression of the body of one of the two forms;
     here the model says something else than PREV-12 and LET-12 (#373);
   - `findings on prev and if`: how many findings, and in which line, a `prev` or an `if` gives
     (PREV-04, PURE-09), whether two start values that are the same expression in another text are
     written alike (PREV-04), what is found under an `if` not written as one or beside a `prev`
     without a start value (#362);
   - `code of a finding`: a value of another type than its cell, or an `if` or a `prev` before the
     last expression of a body, where the type comes from a name; here the model says something
     else than PREV-12 and LET-12 (#362);
   - `type of a start value`: a start value that holds a name from outside it, where that would
     make the cell a `Float` otherwise than by a `Float` literal in it or a bare name, where the
     model does not find its type, or where a finding may carry the type expected around the cell
     into the name; and two `prev` of one name with start values of two types (#362);
   - `circle or forward reference`: whether a reference lies on a circle (CYCLE-01) or looks
     forward (LET-03), and how many findings circles give that overlap, or several circles or
     forward references in one line (#357);
   - `circle through prev`: whether a circle through a start value, or through what a `prev`
     computes, runs through a `prev` (#362);
   - `findings on names`: how many findings a name bound more than twice gives, which binding a
     use of a name bound twice means, and whether anything is checked in a form not written as
     one (#357);
   - `more findings than the engine counts`: more than 10 000 findings of states in start values
     (PURE-09).
7. Without an error a program with a part that nobody knows stops for `maps`, `call without a
   name`, `field path without a name`, `holes` or `unknown name`, by the first one in reading
   order: it has no value (ADR-0010). Every other one is computed. It stops where the program is
   not determined: for `non-finite`
   at a number that is infinity or NaN, or at a literal with a point that rounds to infinity
   wherever it stands (NUM-10), for `NR-92` at a literal of type `Int` outside its range, for
   `library` at `<` between two values that are no numbers and at a `pulse-every` with `:phase`,
   and for `NR-88` at a `(pulse-every n)` or `(every n k)` whose `n` is no `Int` of at least 1
   written in the text, and for `NR-93` where the value of `main` is a function. And it stops
   for `literal beyond Float` at a literal of type `Float` without a point that rounds to infinity: NUM-10 makes the program
   undetermined, but the model gives values there, as its check looks only at literals with a point
   (#363).

Every reason at which the model gives values or reports an error among the programs compared
stands in `conformance/stops.txt` with the issue that brings its part or asks its question; a line
no compared program needs would fail the comparison (ADR-0054 sentence 7). So some reasons stand
nowhere, although outside the compared programs the engine meets them where the model gives a
verdict: `line of a reading error` (#330), `literal beyond
Float` (#363), where the model gives values, `more findings than the engine counts`, and
`rewrites` where the program has an error beside it: the model reports the error, as in
`(let [a (+ true 1)] (prev 1 2 3))`, and no sentence says that it comes before the box (#362). So
do `code of a finding at reset-when or every-when` (#373) and
`NR-88`, where the program has an error beside the open question, as in `(+ (pulse-every 0) 1)`
(#362). `NR-93`, `depth`, `fn-flow`, `instances` and the five reasons for a part that
nobody knows have no line, as the model is not determined at them among the programs compared, and neither have the limits of the engine. The stops at
`non-finite` in a binding nobody needs that holds a `reset-when` with `(entered?)` in its body, or
a `prev` in a branch that never runs, are what #377 asks (INCR-01, INCR-27). A list line for
these reasons would fail the comparison, since no compared program needs one.

```
Cargo.toml            the workspace: the engine and its comparison; no crate from outside this
                      repository (ADR-0059 sentence 2), and the build fails at `unsafe` (sentence 3)
Cargo.lock
rust-toolchain.toml   the Rust the engine is built and checked with
spec-commit           the commit of main whose model judges the engine (ADR-0054 sentence 8)
src/lib.rs            fugator::run(program, recording): what the engine says to a program
src/read.rs           the reader: from the text a tree of leaves and brackets, each with its
                      line and place, and the counters of its size and depth (ADR-0053 sentence 5)
src/leaf.rs           what a leaf is, by its text
src/block.rs          the lines of a block that say how it is taken: ;; ===, ;; --- and ;; @
src/part.rs           the reasons to stop: the part a program needs next
src/scope.rs          names, let, if and the forms of state: the expressions of a program, what each
                      name means, where the cells are, and the findings that need no types
src/scope/unknown.rs  what nobody knows, over which it passes (ADR-0010)
src/hints.rs          the hints of reset-when and every-when (RESET-05, EVERY-15) and of what
                      a fn reads elsewhere (FN-17)
src/calls.rs          the two hints of reset-when and every-when where a body reaches into calls
src/op.rs             the eight operators and how many arguments each takes
src/check.rs          the checker of types, and all findings together
src/check/unknown.rs  the type of what nobody knows, and the types that meet it
src/column.rs         columns of values with their masks
src/compute.rs        one tick: a column for each expression, the instances of the calls and their
                      cells
src/arithmetic.rs     Int in 32 bits, wrapping
src/main.rs           fugator run PROGRAM [--ticks N]
tests/                relations every answer keeps, whatever the program (AGENTS.md rule 30)
conformance/          the comparison with the model and the list of reasons to stop
```

Every tick comes through a recording of what came in (`Recording`), even while nothing but the
clock comes in, so that a run can be computed again from it (ADR-0053 sentence 5).

## Checks

In this folder; Cargo builds into `target/`, which git and `risk` leave out:

```
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked -- run PROGRAM --ticks 4
```

The comparison with the model is described in [conformance/README.md](conformance/README.md). At
GitHub, `.github/workflows/engine.yml` runs all of it on Linux and Windows, each on x64 and ARM, and
on macOS on ARM, for every pull request that changes something here.
