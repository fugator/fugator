# mutation

Would anything notice if the engine were wrong in one place? `run.py` builds single faults into the Rust code of
`engine/`, its comparison with the model included, one at a time, and lists those that nothing notices
([ADR-0137](../../docs/decisions/ADR-0137.md)). The faults come from
[cargo-mutants](https://mutants.rs), in the version `run.py` names: a `+` becomes a `-`, a condition is turned
around, a function gives a fixed value back. It is a tool like Cargo itself, not a crate of the engine.

`.github/workflows/engine-mutation-nightly.yml` runs it every night on `main`, in parts, eight at a time, and keeps one
issue of what is left, "engine mutation: n faults nobody notices on main at ...". No pull request waits for it.

## What a night computes

In the night to Sunday, and by hand on any day, the run computes every fault. In any other night it computes only faults
that are new or whose function changed ([ADR-0205](../../docs/decisions/ADR-0205.md)): those that the last run did not
know, or whose function read otherwise then. Where a function only moved down in its file it is the same; for a fault
outside of every function the whole file counts. The last run is the one of the newest state of `main` that came to its
end (`last.py`). Of every other fault the list says what was found last, so it always holds all of them, and the issue
says on which day all were computed last.

So a new test for an old fault shows only on Sunday, and so does a test that is gone. Who wants to know it earlier runs
these faults with `--only`, or the workflow by hand.

`run.py --choose` writes down what a night computes and what it keeps, each part takes its share of that with
`--chosen`, and `run.py --list` puts the parts and what was kept together, into the list and into the file that the
next night begins from. There are as many parts as the faults need, `ENOUGH` for each. Before it chooses, `--choose`
tries its choice at a copy of `probe/` (below) in which something has changed, and ends if it takes too much or too
little.

A part that failed can be started again for seven days, and then the run comes to its end late. If a night of a later
state of `main` was there before it, the issue keeps the list of that one, and a late run over all faults only says in a
comment where its own is. The next night that computes takes over what it found of every fault that was last computed at
an earlier state; as long as nothing changes in the engine, no night does.

## All faults in one engine

To build the engine anew for each fault takes a minute or so, and there are more than ten thousand. So the run writes
them all into one copy of the engine, each behind a switch that is off
([ADR-0151](../../docs/decisions/ADR-0151.md)), builds that once and turns on one after another:

- `switch/` writes them: where the code says `a < b`, the copy asks whether fault 17 is on, which makes it `a <= b`,
  or fault 18, or none. The question is a function of a module that the copy gets, `switch/src/fault.rs`. Where a row
  of operators binds anew with the fault, such as `a || b || c` with `&&` for the second, the whole row stands there
  once more as the fault makes it. A `const` cannot ask: the copy gets a second `const` beside it for each fault, and
  the places that use it ask, if no other file uses it. What a function gives back as an `impl Iterator` is wrapped,
  so that the iterator of the code and the one of each fault have one type. Reading Rust takes two crates from
  outside, `syn` and `proc-macro2`; the engine itself gets neither.
- `hunt/` runs the programs of the comparison in the copy: each once without a fault, which also shows the faults it
  reaches, and then with each of these that nothing has noticed so far. It turns a fault on in one of its own
  threads: in one that the engine starts there itself, as for a large raster, the fault stays off. So a `const` that
  is used on both sides has two values there. In the tests a fault is on in all threads.
- `together.py` builds the copy, starts both, and runs the tests of the engine in the same way: each test only with
  the faults that it reaches.

What has no such form is built alone, by cargo-mutants, as every fault was before: a fault in a `const fn` or in a
`const` that other files use, in a function that gives back another `impl Trait`, what the compiler refuses only
because of the switch, and what ended the process of the hunt. Of the 27672 faults of 2026-12-27 these are about 500:
316 without a form and, in the run of that day, 202 that ended the hunt or were on beside one that did. They take a
good part of the time. The run builds only as many at once as the memory of the machine holds, and it ends where a
compiler was killed: cargo-mutants would say that the fault cannot be built.

With `--alone` the run builds every fault alone. It should say the same, less what a switch does otherwise: where the
compiler sees by itself that the code with a fault panics, such as at a division by a `const` that is zero now, it
refuses only the fault alone; and behind a switch a fault stays off in the threads that the engine starts for the
hunt, counts as noticed at a single program and has other limits of time.

## What counts as noticed

A fault is noticed if, with it,

- a test of the workspace fails, or
- the comparison says something else to one program: another count, another reason to stop, another line of its report, or
- the tests or the program take much longer or do not end, or the tests use more than 3 GB.

How many only the time gave away is printed apart. A fault that cannot be built is counted, not listed. The second is
more than the comparison of a pull request asks for: that one lets the engine stop at more programs or at fewer, as
long as the reason stands in `../conformance/stops.txt`, or in `../conformance/device.txt` for a stop with a device
only. For a fault in the comparison itself its whole report counts too, line for line, and for one that is built alone
only that.

There are three stages, and each takes exactly the faults the one before it left. The first runs only the comparison, on
the examples, the corpus and the damaged programs, and it notices most faults. The second runs the tests, the third the
comparison on every program.

The run must be able to say both. So it starts at the crate `probe/`, which has each kind of fault in one file where a
test notices it and in another where none does. It must tell them apart with switches and without, and with a switch
the functions there must give the very values that they give with the fault alone. A third file has faults that look
as if a switch could do them and must be left to be built alone. A kind of fault that the engine has and `probe/` has
not ends the run. The hunt brings four faults of its own (`probe` in `switch/src/fault.rs`): one does nothing and must
stay unnoticed at every program, one changes what the comparison counts, one never ends, and one ends the process. In
the copy with every fault all tests must pass while none is on, one by one, before the tests and after them, and the
report of the comparison must be the one of the engine itself, at the beginning and at the end. For the faults built
alone the comparison must fail at a changed report, and a copy of the engine without a fault, outside the repository
like the copies with one, must build and pass before each stage and all stages once more at the end. If one of these
fails, the run says so, prints no `Result: complete` and says nothing about the engine.

Beside every copy of the engine lies one of `docs/`, as beside the engine itself: a test may read the specification.

## How to run it

With the answers of the model (`../conformance/README.md`) and cargo-mutants, from the root of the repository:

```
cargo install --locked cargo-mutants@27.1.0
python engine/mutation/run.py ../verdicts.jsonl --only 'src/read.rs'
```

`--only` takes a regular expression over the names of the faults, such as a file, a file with a line or the name of a
function. Without it the run takes every fault: on 2026-12-24 there were 17672, and a quarter of them, `--part 1/4`,
took three and a quarter hours on 4 cores; on 2026-12-26 there were 25003. The list of a night names what is new since
the run before by the file and by what the fault does, not by its line; where a file has several alike, the place it
names as new can be that of an older one.

`switch/` and `hunt/` are workspaces of their own, which the checks of the engine do not build. For `switch/`: `cargo
fmt --check` and `cargo clippy --release --locked -- -D warnings` there. `hunt/` builds only in a copy that `switch/`
has written, and with the files of `../conformance/src/` that it uses. `probe/src/values.txt` holds what the functions
of `probe/` give; its test prints it where it fails.

## What to do with a fault nobody notices

- Write a test of a relation that notices it (`AGENTS.md` rule 30), or an example in the vault: the comparison runs it
  once `../spec-commit` names a commit that has it.
- If the code it changes makes no difference, take that code away.
- If the fault itself changes nothing anyone could see, name it in `../.cargo/mutants.toml` under `exclude_re`, with a
  comment that says why. An attribute in the Rust code, `mutants::skip`, ends the run: it would leave a fault out
  without a reason that Johannes sees.
- If it shows that the code decides what no rule says, it needs a question (`AGENTS.md` rule 5).
