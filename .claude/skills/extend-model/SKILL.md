---
name: extend-model
description: Bring a new form, a new chapter or a new kind of check into the executable model of Fuga - chapter file and folder, scaffolding, registries, boxes for missing parts, guarantees and drivers. Use when a part of the language or of the runtime enters the model for the first time.
---
# Extend the model

## What the model is

The model says what must come out, not how. It is naive and slow on purpose, has no optimisation and no cache, and never reads, writes, measures time or draws random numbers. Model code may import only `dataclasses`, `typing`, `math`, `struct`, `itertools` and `functools`. It computes small programs for real; it does not rebuild what the compiler emits for the GPU, real time, drivers or devices.

## Where the parts go

| Part | Place |
| --- | --- |
| a rule: sentence, examples, code | its own note in the folder of the chapter (skill `write-rule`) |
| scaffolding: code that reads, collects and registers for the rules | a `python` block in the chapter file |
| a part of the language the model leaves out | a box `> [!missing] word` in the chapter, `not_modelled('word', …)` in the code, an example with `open=word` |
| a statement about all programs or runs | a note with `type: guarantee` in `docs/spec/80-guarantees/`, with a function under `@guarantee('<ID>', '<about>')` |
| the small programs a form adds | a block marked `small` and a number of nodes in the chapter; for a definition, which stands only on the top level, a block marked `small top` and a number |
| a check over many programs or runs | a driver, `model/drivers/<name>.py`; changing one is class B |

Scaffolding decides nothing on its own: whatever it does, a rule must say, and an example of that rule must notice when it changes.

## Steps

1. **Create the chapter:** `docs/spec/<nn>-<name>.md` with `type: chapter`, `status: draft`, a German `title` and `needs` (links to the chapters whose names it uses), and a folder of the same name for its notes. The number is the order of reading and loading; a chapter may need only chapters before it.
2. **Say in prose what the chapter covers,** and put a box for every part it leaves out.
3. **Let a new form register itself:** `@form('head')` for its evaluation, `@scanner('head')` for the static walk. An earlier chapter must not learn about a later form.
4. **Keep a tick a function:** from the program and what the cells hold to a value and what the cells hold afterwards. Cells change only at the end of a tick.
5. **Write the rules,** one note each.
6. **Hand the new form to the small programs.** Give the chapter a block marked `small` and a number of nodes, such as `small 4`, with the patterns the form adds, one per line; `{}` stands for an expression: `(if {} {} {})`. The driver `model/drivers/small.py` builds every program from the patterns of all chapters and needs no change; the patterns of a block with the number N stand only in programs of at most N nodes (ADR-0061). After the 19 patterns that ADR-0061 put in blocks `small 5`, there is hardly room left up to 5 nodes: give a new form 4 or less. A definition that stands only on the top level gets a block marked `small top` and a number instead: its first line is the definition, with `{}` where the driver fills in, and the lines after it are the patterns only the expression after it uses, such as its call. The driver puts the definition before an expression that uses one of them and wraps only that expression in its `let`. A pattern needs one node and one for each `{}`, a pattern after a definition the definition's nodes too; `check` reports a pattern that needs more than its block allows. The pull request that brings the form says how many small programs there are with it and how long the job `check` takes at GitHub. Raising the number of a block adds programs, class A; lowering it or taking a pattern away withdraws verdicts and is class B.
7. **Put a case before every guarantee.** A driver is a Python file with `run(api)` that yields pairs `(verdict, text)` with the verdict `ok` or `FOUND`; `api` holds every public name of the model. Write a driver of its own only for runs that are not single programs. A driver with much work can hand it to `api.spread(part, items)`: `part`, a function at the top of the driver, works on the items split over the cores, the k-th share holding every n-th item from the k-th on; with more than one core each share runs in a process of its own that loads the vault itself. The list of what the shares return comes back in that order, as JSON gives it back: numbers, strings, lists, and dicts with strings as keys. A guarantee no driver reaches fails the check. A guarantee about whole programs (`'program'`) answers `None` where it does not compare; `check` counts those cases apart, and one that compares none of its cases fails the check too. For a guarantee of any other kind, `None` is a violation.
8. **Mutate and check:** `python model/mutation.py`, then the full `python model/spec.py check` (skill `work-on-issue`, step 9). While you hand the form to the small programs and put cases before the guarantees, run the full `check` as often as you need the lines of the drivers (AGENTS.md rule 36); for everything else `check --no-drivers` is enough.
9. **Report** what the chapter covers, what it leaves out, and how the small programs now divide into the three verdicts.
