# conformance

The comparison of the engine with the model ([ADR-0054](../../docs/decisions/ADR-0054.md),
[ADR-0060](../../docs/decisions/ADR-0060.md) sentence 1). It has two halves:

- `model.py` asks the model of a checkout what it says to every program the engine is compared on,
  and writes one JSON line per program. The programs are those of ADR-0054 sentence 1: every
  example in Fuga with attributes that `python model/spec.py check` runs, every small program of
  `model/drivers/small.py` and every file of the corpus as `model/drivers/korpus.py` reads it,
  with the modules it reaches. Not compared are the examples in Python and the runs of
  `islands.py`, which are no programs (ADR-0054, "Vorschlag").
- A program of the corpus is asked as one block of its modules, with no size, as `korpus.py`
  asks it. Where a finding lies in a module that `uses` reaches, `korpus.py` then counts it to the
  file it was reached from ([ADR-0075](../../docs/decisions/ADR-0075.md)); that is how the driver
  reports, not what the model says to the program, so the comparison takes the model's own answer.
- `src/` is the program `conformance`: it runs the engine on every line and judges each answer.

Nothing here says what a program gives: every value, finding and effect the engine must give
comes from the model of the commit `../spec-commit` names, through `model.py` (`AGENTS.md` rule 30).

## How to run it

From the root of the repository, with a checkout at the commit `engine/spec-commit` names:

```
git worktree add --detach ../fugator-model "$(cat engine/spec-commit)"
python engine/conformance/model.py ../fugator-model > ../verdicts.jsonl
cd engine && cargo run --release --locked -p conformance -- ../../verdicts.jsonl
```

`model.py` takes most of the time: it checks and runs every small program in the model, on all
cores. `model.py CHECKOUT examples korpus` leaves the small programs out, for a quick look; the
comparison with the model is only the one over all of them. `conformance` takes `--stops FILE` for
another list and `--report`, after which it fails at nothing; `.github/workflows/engine.yml` uses
`--report` for the run on `main` against the newest model.

## What model.py writes

One JSON array per program, `[source, case, program, ticks, size, verdict]`:

| Entry | What it is |
| --- | --- |
| source | `examples`, `small` or `korpus` |
| case | the program itself, or for the corpus the name of the file |
| program | the text the engine reads, every module of it in one block; `null` where it is the case |
| ticks | how many ticks the program runs: four, or for an example as many as its attributes name |
| size | `[width, height]` where an example names the size; `[]` for an example that names none, where `main` has no size of reference; `null` for a small program and the corpus, where no one names the size (RASTER-17) |
| verdict | what the model says, below |

| Verdict | The model |
| --- | --- |
| `["values", findings, values]` | gives values; the findings are warnings |
| `["values", findings, values, effects]` | the same for an example, with the effects of each tick |
| `["error", findings]` | reports an error |
| `["open", question, findings]` | is not determined: it stops at a box or an open question, maybe after findings |
| `["crash", text]` | failed itself; the comparison cannot judge the program and fails |

The lines `;; @` of a program (ADR-0091) come into the engine as they do into the model: as the
script of the block, through the recording of the run (`Recording::of_block`).

A finding is `[code, line]`. A value or an effect is written as the model shows it (`show_value`,
`show_effect`). The comparison takes two such texts as the same where they are the same apart from
their numbers, and every number is the same number of the same kind: an `Int` by its digits, a
`Float` by its bits, read in 64 bits, which hold every value of 32 bits exactly, and with the sign
of zero. So `1.0000000200408773e+20` and `1.0000000200408773e20` are the same, `1` and `1.0` are
not, and the engine shows a `Float` by its value in 64 bits, not by the shortest text of 32. The
small programs and the corpus show no effects (ADR-0057, "Folgen"), so there none are compared
(ADR-0054, "Entscheidung").

Where `main` has no expression, a tick of the model has no value, and it shows that as `None`
(TICK-04); the comparison takes a tick of the engine without a value for it.

## How an answer is judged

| The model | The engine | Judged |
| --- | --- | --- |
| gives values | the same findings, and in every tick the same value and the same effects | the same |
| reports an error | an error with the same findings | the same |
| is not determined | stops, or reports only findings the model gives | allowed (ADR-0054 sentence 4) |
| gives values or reports an error | stops, with only findings the model gives | a stop: it holds only if its reason stands in `stops.txt` (sentence 6) |
| anything | anything else, or a finding the model does not give, an error without a finding that is an error, or a panic | a deviation |
| fails itself | anything | a deviation: the comparison cannot judge the program |

Findings are compared as a list without their order: the same codes in the same lines, each as
often. The comparison fails at every deviation, at every stop whose reason the list does not name,
and at every line of the list at which the engine stops nowhere, among all programs (sentence 7).
It also fails when it compared no program.

## stops.txt

The list of reasons to stop: one line per reason, the reason and then a space, `#` and the number
of the issue that brings the part the engine lacks, such as

```
collections #322
```

A reason is what the engine names when it stops; it holds no ` #` and begins and ends with no
space. The list has no other lines, and no reason stands in it twice. Striking a line is class A, any other change class B
(ADR-0060 sentences 3 and 4).
