# engine

The engine of Fugator, in Rust. There is no code here yet.

Its first step reads, checks and runs a Fuga program tick by tick on the CPU, without a window and
without a GPU ([ADR-0053](../docs/decisions/ADR-0053.md)). The model of the specification judges
it ([ADR-0054](../docs/decisions/ADR-0054.md)): where the model gives values or reports an error,
the engine says the same, to the bit, or stops for a reason that its list names with the number
of an issue; where the model is not determined, the engine gives no value either.

Nothing in this folder says anything about Fuga or Fugator; that stands in the vault `docs/`
([ADR-0055](../docs/decisions/ADR-0055.md)). The rules for the code here are `AGENTS.md` rules 26
to 30, and its work comes as issues of the kind `engine`.

The first pull request with code brings, roughly:

```
Cargo.toml        the Cargo workspace of the engine
spec-commit       the commit of main whose model judges the engine
src/              read, check, run
conformance/      the comparison with the model and the list of reasons to stop
```
