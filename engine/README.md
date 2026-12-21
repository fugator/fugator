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

So far the engine only reads. A program that cannot be read gets `E-READ-01` with its line
(`10-reading`). Every other program stops at the first part of it that the engine cannot compute
yet: a block with lines `;; ===` (versions), one of modules (`;; ---`) or one with a script
(`;; @`) for that; then a leaf that begins beyond ASCII, for the reason `unicode`, because whether
it is a digit (READ-13, READ-15) needs the tables of Unicode, which the engine does not have yet;
and otherwise the part of the first node in reading order. Each reason stands in
`conformance/stops.txt` with the issue that brings its part.

```
Cargo.toml            the workspace: the engine and its comparison; no crate from outside this
                      repository (ADR-0059 sentence 2), and the build fails at `unsafe` (sentence 3)
Cargo.lock
rust-toolchain.toml   the Rust the engine is built and checked with
spec-commit           the commit of main whose model judges the engine (ADR-0054 sentence 8)
src/lib.rs            fugator::run(program, recording): what the engine says to a program
src/read.rs           the reader: from the text a tree of leaves and brackets, each with its line and place,
                      and the counters of its size and depth (ADR-0053 sentence 5)
src/leaf.rs           what a leaf is, by its text
src/block.rs          the lines of a block that say how it is taken: ;; ===, ;; --- and ;; @
src/part.rs           the reasons to stop: the part a program needs next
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
