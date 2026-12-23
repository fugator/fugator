# mutation

Would anything notice if the engine were wrong in one place? `run.py` builds single faults into the Rust code of
`engine/`, its comparison with the model included, one at a time, and lists those that nothing notices
([ADR-0137](../../docs/decisions/ADR-0137.md)). The faults come from
[cargo-mutants](https://mutants.rs), in the version `run.py` names: a `+` becomes a `-`, a condition is turned
around, a function gives a fixed value back. It is a tool like Cargo itself, not a crate of the engine.

`.github/workflows/engine-mutation-nightly.yml` runs it every night on `main`, in sixteen parts, and keeps one issue of
what is left, "engine mutation: n faults nobody notices on main at ...". No pull request waits for it.

## What counts as noticed

A fault is noticed if, with it, a test of the workspace fails, the tests take more than five times as long as
without it (at least 20 seconds) or use more than 1.5 GB, or the report of the comparison is not the same, line for
line, as without it. How many only the time gave away is printed apart. A fault that cannot be built is counted, not
listed. The last is more than the comparison of a pull request asks for: that one lets the engine stop at
more programs or at fewer, as long as the reason stands in `../conformance/stops.txt`.

Each fault goes through three stages, and each stage takes exactly the faults the one before it left. The first
builds and runs only the comparison, on the examples, the corpus and the damaged programs; it notices most faults and
is by far the shortest, because Cargo builds one test program instead of all of them. The second runs every test of the
workspace, the third the comparison on every program.

The run must be able to say both. So it starts at the crate `probe/`, where every fault in one function is noticed and
none in the other; the comparison must fail at a changed report; and a copy of the engine without a fault, outside the
repository like the copies with one, must build and pass before each stage and once more at the end. If one of these
fails, or no fault at all can be built, the run says so, prints no `Result: complete` and says nothing about the engine.

## How to run it

With the answers of the model (`../conformance/README.md`) and cargo-mutants, from the root of the repository:

```
cargo install --locked cargo-mutants@27.1.0
python engine/mutation/run.py ../verdicts.jsonl --only 'src/read.rs'
```

`--only` takes a regular expression over the names of the faults, such as a file, a file with a line or the name of a
function. Without it the run takes every fault: minutes for a small engine, more than a day on 4 cores for 10000 faults;
`--part 1/4` takes a quarter of them. The list of a night names what is new since the run before by the file and by what
the fault does, not by its line; where a file has several alike, the place it names as new can be that of an older one.

## What to do with a fault nobody notices

- Write a test of a relation that notices it (`AGENTS.md` rule 30), or an example in the vault: the comparison runs it
  once `../spec-commit` names a commit that has it.
- If the code it changes makes no difference, take that code away.
- If the fault itself changes nothing anyone could see, name it in `../.cargo/mutants.toml` under `exclude_re`, with a
  comment that says why. An attribute in the Rust code, `mutants::skip`, ends the run: it would leave a fault out
  without a reason that Johannes sees.
- If it shows that the code decides what no rule says, it needs a question (`AGENTS.md` rule 5).
