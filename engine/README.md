# engine

The engine of Fugator, in Rust. It reads a Fuga program, checks it and computes it tick by tick on
the CPU, without a window and without a GPU ([ADR-0053](../docs/decisions/ADR-0053.md)). The model
of the specification judges it ([ADR-0054](../docs/decisions/ADR-0054.md)): where the model gives
values or reports an error, the engine says the same, to the bit, or stops for a reason that its
list names with the number of an issue; where the model is not determined, the engine gives no
value, no effect and no finding the model does not give. Beside it, [gpu/](gpu/README.md) computes
on the GPU what this part already computes on the CPU
([ADR-0119](../docs/decisions/ADR-0119.md)): so far the texels of a raster.

Nothing in this folder says anything about Fuga or Fugator; that stands in the vault `docs/`
([ADR-0055](../docs/decisions/ADR-0055.md)). The rules for the code here are `AGENTS.md` rules 26
to 30, and its work comes as issues of the kind `engine`.

So far the engine reads every program and computes those of values (`Int`, `Float`, `Bool`,
strings, keywords), calls of the eight operators `+ - * / mod < = not` (`20-expressions`) and of
the names of the library that compute with single numbers and `Bool` (`73-library`: `and or > >= <=
min max clamp abs sqrt floor ceil round fract floor-int ceil-int round-int int float mix`), `let`,
`do` and the names they bind (`30-names`), `if` (`35-if`), `prev`, `reset-when`, `every-when`,
`every`, `pulse-every` and `(entered?)` (`40-state`, `42-reset-when`, `44-every-when`,
`46-entered`), and `defop` with its calls as far as said below (`52-defop`, `53-purity`). It checks
them, gives the findings, and computes `main` for each tick
(`20-expressions`, "Der Tick"); where `main` has no expression, a tick has no value (TICK-04). It
computes a binding only where the value of `main` or a cell needs it (INCR-01), once in the tick.
It computes in columns with masks (ADR-0053 sentence 5): the top level is a column of length 1, and
what computes a raster has a lane for each texel. The warnings at run time (NUM-04, NUM-16, LIB-10,
LIB-27) it does not give yet, and the model does not show them either.

Of the library it lacks what vectors, colours, `Option` and lists bring (LIB-30 on), also in the
names above where such a value stands in them (LIB-33). `sin`, `exp`, `pow` and their like wait for
the decision on their bits (NR-77), and `lerp` comes with `63-transitions` (#325); `mix`, which is
`lerp` by LIB-29, is computed step by step as FADE-18 writes it.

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

Of rasters (`67-rasters`) it reads and checks `rel`, `vox`, `size-of` and `generate`, with what
computes on the GPU because a `generate` does (`66-gpu`, GPU-05): state in a delegate (RASTER-14),
recursion and strings there or in what is called from there (GPU-37, GPU-41), a raster as the
condition of a form (GPU-30, RASTER-41), a raster as a side of a size (RASTER-28), and a
`(rel k)` without a size of reference (RASTER-17). It computes the sizes (RASTER-18, RASTER-20) and
the texels, each from its place `p` (RASTER-09 to RASTER-11), 1024 at a time, so that a large raster
takes no more memory than its texels.

An operator that gets a raster is lifted: it gives a raster of the same size and computes on the
texels at the same place, with a value of the CPU for every texel (RASTER-29, RASTER-30). So is a call
of a `defop` that gets one, if its parameters and what it gives are `Int`, `Float` or `Bool`
(RASTER-31), and `select`, which computes both sides and takes for each texel one of them (RASTER-35,
RASTER-36). They compute on the GPU as well, so in the body of such a `defop` the same is an error as
in a delegate, and state in it is (GPU-31). The rasters that meet have one size (RASTER-25). Where the
text shows two to be different, through the names they have, that is an error (RASTER-22, RASTER-26),
and where they differ only in a tick, the engine stops for `sizes that differ in a tick`, as the model
is not determined there (RASTER-24, box `failure`). Each call of a `|>` sees the size of the one before
it; what stands around the `|>` does not see its size in the text.

With `fugator::run_on` a device computes the texels in the place of the CPU, and all else stays on
the CPU, the size included. For that a delegate, a lifted operator, a `select` and the body of a
lifted `defop` become a kernel each (`src/kernel.rs`): a flat list of steps, the same for every texel,
with the calls written out and both branches of each `if` written down. Values from outside are
computed before and given to the kernel, and so are the rasters that a lifted one gets (GPU-11,
GPU-13), so that the kernel stays the same from tick to tick while the program does; only in the first
tick a `prev` in the delegate gives its start value and makes another one (PREV-06). Nothing falls back
to the CPU in silence (GPU-09). With a device the engine stops where without one it computes:

- for `GPU body without a kernel` (#470) at a delegate with a form of rasters in it, and at a delegate
  or a lifted `defop` with a name of the library in it, or with a value that is neither a number nor a
  `Bool` where a texel decides about it or it is computed with, such as a keyword at `=` or the place
  as what an `if` gives;
- for `larger kernels than the engine counts`, a limit of the engine, at more than 4096 steps or
  bodies of calls, so also where a `defop` calls itself, which a delegate reaches only through a name
  outside it (#449);
- for `larger sizes than the engine counts` also at a raster that the device does not take, and where
  it takes each raster that one operator gets, but not all of them in one buffer (`gpu/README.md`);
- for any reason to stop, such as `non-finite` or `depth`, in what a name from outside stands for that
  only a branch reads which no texel takes: nobody knows that before the kernel has run.

The engine keeps its own stack over the calls, so no program makes it recurse with them. It stops
for `depth` at recursion that goes further (PURE-30), for `more instances than the engine counts`
where a tick would hold more than 4096 instances or 4 194 304 places in their columns, sixteen
lanes of a place counted as one more, for `instances` where a program without an error calls an
operator with state at more than one place, one of them in a branch (box of `52-defop`, DEFOP-04),
and for `fn-flow` where a program with both forms gives the value of a `fn` another way to its
calls than the hints follow.

Every other program it stops at. In this order:

1. A block with a line `;; ===` stops before reading, for `versions`: each of its versions is a
   program of its own (ADR-0076), and which of them are read comes with #325.
2. A text that cannot be read gets `E-READ-01` in the line of its first error (`10-reading`).
   Where that error touches two lines and no rule says which one counts, such as a bracket of
   one line closed by another kind in a later one, the engine stops for `line of a reading
   error` instead: only the model's code chooses there (`AGENTS.md` rule 26; the question is #330).
3. A block of modules (`;; ---`) stops for `modules`, a block with a script (`;; @`) for `sources`,
   and a name or field path with a `/` in it, other than the operator `/`, for `modules` again.
4. A leaf that begins, maybe after a minus sign, with a character that Unicode 14.0 does not know or
   that cannot be seen stops it for `unicode`: the model does not know there whether it is a digit
   (box `unicode` of `10-reading`), as it asks the tables of its Python, and Python 3.11 has those
   of Unicode 14.0. Every other leaf the engine tells apart by a table of its own, made from the
   newest Unicode (READ-13, READ-15, READ-22).
5. Otherwise the first node in reading order whose part the engine lacks names the reason. A name
   that no `let` binds brings the part of that name: `library` for a function of the library that
   it does not have yet, or for one that stands as a value and not at the head of a call, and
   `unknown name` for a name of no part and for a field path at the head of a call, which the model
   passes over (ADR-0010) and the engine does not yet (#346). A `prev` with more than its
   expression and start value stops for `rewrites`, as the model is not determined there.
6. A program of which it lacks no part is checked. It stops where no rule says what the checker
   reports, which only the code of the model says, or where the code of the model says something
   else than a rule (the files of `src/scope/` and `src/check/` list the places):
   - `number of findings`: whether there are two findings of a type or one, or whether one follows
     from another (#342);
   - `line of a finding`: a finding whose parts stand in different lines, other than at a `prev`
     or an `if` (#342, #357);
   - `condition of reset-when`: a condition that is no `Bool`, for which no rule gives a finding
     (#373);
   - `findings on fn and defop`: what the checker reports on a `fn`, a `defop` or a function
     value, or what it means, where no rule says so or the model says something else than a rule,
     also in a `:pure` body with two `prev` of one name (#434);
   - `findings on calls of the library`: whether `int`, `float` and their like fix the type of
     their argument, which code two types for one name have there, and whether `mix` lacks `Lerp`
     (`E-TYP-12`) beside another finding or over a parameter that could be a `Float` (#440);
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
     else than PREV-12 and LET-12; and, where no rule says which finding it is, arithmetic over a
     parameter whose use needs no number, a `fn` with a `prev` in it that does not have the type of
     its signature, and a cell that gives its type to a call of the value of a name (#362);
   - `type of a start value`: a start value that holds a name from outside it, where that would
     make the cell a `Float` otherwise than by a `Float` literal in it or a bare name, where the
     model does not find its type, or where a finding may carry the type expected around the cell
     into the name, such as an operator over a parameter; and two `prev` of one name with start
     values of two types (#362);
   - `circle or forward reference`: whether a reference lies on a circle (CYCLE-01) or looks
     forward (LET-03), and how many findings circles give that overlap, or several circles or
     forward references in one line (#357);
   - `circle through prev`: whether a circle through a start value, or through what a `prev`
     computes, runs through a `prev` (#362);
   - `capital and small letters`: whether a name that begins beyond ASCII begins with a capital or a
     small letter (TICK-05, DEFOP-12), where that letter has no partner of the other kind, such as
     `ß`, or one whose own partner is another letter, such as `µ`, or where it is both in one, such
     as `ǅ`, or a sign or a number that looks like a letter (#454);
   - `findings on names`: how many findings a name bound more than twice gives, which binding a
     use of a name bound twice means, and whether anything is checked in a form not written as
     one (#357);
   - `more findings than the engine counts`: more than 10 000 findings of states in start values
     (PURE-09), more than 10 000 bodies that the GPU bodies reach (GPU-25), or more than 4 194 304
     steps through names to the sizes that the text shows (RASTER-22);
   - `types of rasters`: which types the forms of rasters take and give, and what is found where
     another one stands there, such as an `Int` in `(rel 1)`, a delegate with two parameters, a
     raster given to a `defop` that takes a string, a `defop` over a raster that the text does not
     show where something in it does not compute on the GPU, or two rasters beside each other whose
     texels the text does not show to be alike. No rule says it; the model stops there or lets the
     value stand (box `raster-signatures`, #361). Only at the result of a `defop` that gets a raster
     it goes by the type in the signature and may find more, so there the engine stops beside another
     finding too. The model also gives up the type of a name from outside in an argument of these
     forms, although TYPE-02 carries it there:
     `(let [h 0.5] (generate (rel 1.0) (fn [p] (if false h 1))))` has `Float` texels by NUM-08 and
     `Int` ones in the model. The engine stops where its answer hangs on such a type;
   - `library`: a name of the library that meets a raster, where the model is not determined either
     (`73-library`, #326);
   - `rasters in a cell`: a `prev` whose cell holds a raster, or may hold one (#393);
   - `findings on GPU bodies` (#449): state in a delegate that a name stands for, and the bit of a
     branch in a delegate that a `defop` reads there, for which the model gives one finding fewer
     than RASTER-14 says; a `defop` that a GPU body names without calling
     it, which the model does not follow (GPU-37, GPU-41); a name from outside with a `fn` in its
     expression, whose body the model takes for one that the GPU body calls; and a string from
     outside where another type is expected, for which the model gives only that finding (GPU-41).
7. Without an error it is computed. It stops for `larger sizes than the engine counts` at a
   `(rel k)` with a side beyond what 32 bits hold, at a raster of more than 33 554 432 texels, and
   where the rasters of one tick have more than 134 217 728 texels together.
   It stops where the program is not determined: for `non-finite` at a number that is infinity or
   NaN, or at a literal with a point that rounds to infinity wherever it stands (NUM-10), for
   `NR-92` at a literal of type `Int` outside its range, for `library` at `<` and what is said by
   it, such as `min`, between two values that are no numbers and at a `pulse-every` with `:phase`,
   for `NR-88` at a `(pulse-every n)` or `(every n k)` whose `n` is no `Int` of at least 1 written
   in the text, and for `NR-93` where the value of `main` is a function. And it stops for `literal beyond Float` at a literal of type
   `Float` without a point that rounds to infinity: NUM-10 makes the program undetermined, but the
   model gives values there, as its check looks only at literals with a point (#363).

Every reason at which the model gives values or reports an error among the programs compared
stands in `conformance/stops.txt` with the issue that brings its part or asks its question; a line
no compared program needs would fail the comparison (ADR-0054 sentence 7). So some reasons stand
there although the model is not determined at what they name, because it reports an error elsewhere
in the program: `maps` and `call without a name` (#346), as in `1 (1 2)`, `holes` and
`field path without a name` (#346), beside a `_` or such a field path, `swap` (#325), `rewrites`,
as in `(let [a (+ true 1)] (prev 1 2 3))`, where no sentence says that the error comes before the
box, and `NR-88`, as in `(+ (pulse-every 0) 1)` (both #362). Most of these programs are broken ones
(`conformance/README.md`). Five reasons stand nowhere, although outside the compared programs the
engine meets them where the model gives a verdict: `literal beyond Float` (#363), where the model
gives values, `more findings than the engine counts`, `capital and small letters` (#454),
`findings on calls of the library` (#440), and `unicode`, only where a newer Python than 3.11 runs
the model and knows the character, which needs no issue as long as `.github/workflows/engine.yml`
judges with 3.11. `NR-93`, `depth`, `fn-flow` and `instances` have no line, as the model is not
determined at them among the programs compared, and neither have the limits of the engine. The stops
at `non-finite` in a binding nobody needs that holds a `reset-when` with `(entered?)` in its body,
or a `prev` in a branch that never runs, are what #377 asks (INCR-01, INCR-27).

```
Cargo.toml            the workspace: the engine and its comparison; no crate from outside this
                      repository (ADR-0059 sentence 2), and the build fails at `unsafe` (sentence 3)
Cargo.lock
rust-toolchain.toml   the Rust the engine is built and checked with
spec-commit           the commit of main whose model judges the engine (ADR-0054 sentence 8)
src/lib.rs            fugator::run(program, recording): what the engine says to a program, and
                      run_on with a device beside them
src/read.rs           the reader: from the text a tree of leaves and brackets, each with its
                      line and place, and the counters of its size and depth (ADR-0053 sentence 5)
src/leaf.rs           what a leaf is, by its text
src/unicode/          which characters are digits: the table, what makes it, and the licence of
                      Unicode for it
src/block.rs          the lines of a block that say how it is taken: ;; ===, ;; --- and ;; @
src/part.rs           the reasons to stop: the part a program needs next
src/scope/            the expressions of a program: what each node is, what each name means, where
                      the state is, and the findings that need no types
src/hints.rs          the hints of reset-when and every-when (RESET-05, EVERY-15) and of what
                      a fn reads elsewhere (FN-17)
src/calls.rs          the two hints of reset-when and every-when where a body reaches into calls
src/op.rs             the eight operators and how many arguments each takes
src/library.rs        the names of the library over single numbers and Bool, and how many arguments
                      each takes
src/check/            the checker of types, and all findings together
src/column.rs         columns of values with their masks
src/compute/          one tick: a column for each expression, the instances of the calls and their
                      cells; and in kernel.rs what computes on the GPU as a kernel
src/kernel.rs         a kernel, and what a device has to do that computes one
src/arithmetic.rs     Int in 32 bits, wrapping, and the way from a Float to one
src/main.rs           fugator run PROGRAM [--ticks N]
tests/                relations every answer keeps, whatever the program (AGENTS.md rule 30); in
                      tests/shared/ programs that the tests of gpu/ use too
conformance/          the comparison with the model, on whole and on broken programs, and the list of
                      reasons to stop
gpu/                  the part that computes on the GPU, a workspace of its own and the only one with
                      crates from outside (ADR-0117)
deny.toml             the licences those crates may carry (ADR-0083)
```

A program goes through `scope`, then `check`, then `compute` for each tick. Each of the three is a
folder: its `mod.rs` holds what the parts of the language share and the walk over the program,
which matches the head or the role of a node and calls into the file of its part. A part has the
same name in all three:

| File | The part | scope | check | compute |
| --- | --- | --- | --- | --- |
| `literal.rs` | leaves that are values | | x | x |
| `operators.rs` | the eight operators | | x | x |
| `library.rs` | the names of the library over single numbers and `Bool` | | x | x |
| `names.rs` | names, `let`, `do` | x | x | x |
| `branch.rs` | `if` | x | x | x |
| `state.rs` | `prev` | x | x | x |
| `renew.rs` | `reset-when`, `every-when`, `every`, `pulse-every`, `(entered?)` | x | x | x |
| `function.rs` | `fn` and the calls of its value | x | x | x |
| `defop.rs` | definitions, signatures and calls | x | x | x |
| `raster.rs` | `rel`, `vox`, `size-of`, `generate`, `select` and what computes on the GPU | x | x | x |

Beside them, `scope/purity.rs` finds where state arises over the calls and `scope/eager.rs` which
bindings are computed though nobody reads them, and `scope/shown.rs` which size the text shows a
raster to have; `check/types.rs` holds the types and
`check/later.rs` what can only be told once they are known; `compute/instances.rs` holds the
instances of the calls, `compute/cells.rs` the state between two ticks, and `compute/lifted.rs`
computes what is lifted over rasters.

Every tick comes through a recording of what came in (`Recording`), even while nothing but the
clock comes in, so that a run can be computed again from it (ADR-0053 sentence 5).

## Where a new part of the language goes

A part gets a file of its own in each of the three folders, or a place in one of the files above,
and one arm in each walk. The arm calls into the file of the part; only what is a single line may
stand in the arm itself. In this order:

1. `scope/`: `Walk::enter` (`scope/mod.rs`) calls a method that reads the form, gives its node a
   [`Role`](src/scope/mod.rs) and puts what stands in it on the stack of the walk. A form with a
   head gets an arm at its head, a literal in square or curly brackets one at its bracket, before
   the head is asked for. A role holds the numbers of the nodes it needs, so that the other two need
   not read the form again. What brings state says so with `state_in_a_start` and `state_in_a_fn`,
   and counts in `scope/eager.rs`; what the hints on `reset-when` and `every-when` reach counts in
   `src/hints.rs` and `src/calls.rs`.
2. `check/`: the role in `Checker::node` (`check/mod.rs`) calls `check_…`, which returns what is
   known of the node; the compiler asks for this arm. A type that is made of others, such as a list
   or an option, is a new `ShapeKind` in `check/types.rs` with its parts; the walks over types go
   over the parts and need nothing new. Compare two types with `can_be_one`, never with `==`, which
   compares their numbers in the table. What depends on types that are not fixed yet is a new
   `Later`. A type that a signature names is one of `Declared` (`scope/defop.rs`): `Walk::declared`
   reads it, `lacking_type` and `part_of_type` give up the reason to stop there, and it gets its
   type in `Checker::of_signature` (`check/defop.rs`).
3. `compute/`: a node begins once what decides about it is computed (`begin_…`), names what it
   needs (`needs_of_…`) and is computed (`compute_…`). `begin`, `needs` and `compute` in
   `compute/mod.rs` get an arm each, as far as the part has something to say there; the compiler
   does not ask for these. A new kind of value is a variant of `Data` (`src/column.rs`); the
   compiler asks for it wherever lanes are taken apart, in `src/column.rs` and at `=` in
   `compute/operators.rs`. What lives from one tick to the next is a map of `Cells`
   (`compute/cells.rs`), found by instance and place and taken away in `Cells::take_away`. A key
   that makes several instances of one call goes into `Way`.
4. `src/part.rs`: the heads that the engine now has leave their reason to stop. What the part still
   lacks keeps one, and what no rule says gets one with the number of a question (`AGENTS.md`
   rules 5 and 26); the comment at the top of the file says what it is about.
5. `conformance/stops.txt`: the line of a reason goes once no compared program needs it, as the
   comparison then demands (ADR-0054 sentence 7).
6. `tests/`: a file for the part, with relations every answer keeps and no expected value
   (`AGENTS.md` rule 30).

A definition on the top level, such as `defrecord`, needs more, as the program may use its names
before it stands there:

- `Walk::define` (`scope/defop.rs`) reads the definitions before the walk, and `Scoped::main`
  (`scope/mod.rs`) leaves them out of `main` (TICK-03).
- A head that a definition of the program makes is asked for in `Walk::enter` where `defined` is,
  and on the top level a head with a capital letter is a declaration before that (TICK-05).
- `Declared::of` sees only the name of a type; one that the program defines needs the table of the
  definitions.
- A type with a name is a `ShapeKind` that holds the number of its definition, with only that as
  parts which differs from use to use. So a record that holds a list of itself has no end to reach.
- A field path gives `E-TYP-11` at every type the engine knows (`check/names.rs`, `check/state.rs`)
  until the type has fields.

The order in which a walk looks counts where a program has more than one finding or reason to stop,
as the first reason is the one it stops with. So a change that only moves code leaves the output of
the comparison as it was, to the byte.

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

Whether anything would notice a mistake here is asked each night on `main`:
[mutation/README.md](mutation/README.md) (ADR-0137).
