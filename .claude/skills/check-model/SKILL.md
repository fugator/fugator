---
name: check-model
description: Run the checks of the Fuga specification and read their report (vault, examples, wording, seals, coverage, drivers, guarantees, mutation, self-test). Use at the start of a session, before reporting any change as done, and whenever a check prints a line that is not ok.
---
# Check the model

Run everything from the repository root. The tools need Python 3.11 or newer and no packages (`spec.py` also runs under PyPy), and they write nothing to disk.

| Command | Time | What it answers |
| --- | --- | --- |
| `python model/spec.py check` | minutes | Is the vault consistent, does every example hold, does every guarantee hold on all small programs? |
| `python model/spec.py check --no-drivers` | minutes | The same without the drivers: vault, examples, wording, seals, coverage, `AGENTS.md` and the skills. Check with it while you work (AGENTS.md rule 35) |
| `python model/spec.py check --no-drivers --examples-in NOTE` | seconds | The same with the examples of these notes only, `--examples-in` once for each, and without counting which lines they reach; for the notes you are changing (ADR-0185) |
| `python model/spec.py queue` | instant | What waits for a decision by Johannes? |
| `python model/spec.py gaps` | instant | What does the specification still lack? Issues are cut from this list |
| `python model/spec.py risk --base origin/main` | minutes | Which class is my change, and why? Compares with the commit where the branch left `main`; a folder works as base too |
| `python model/spec.py unchanged --base origin/main` | seconds | Is what the drivers, `mutation.py` and the verdicts of `risk` read the same as on `main`? If it is, they give what they gave there: neither runs, at GitHub or here, and `check --no-drivers` is the full `check` (ADR-0101) |
| `python model/spec.py run PROGRAM` | instant | What do checker and model say to this one program? `PROGRAM` is a file, `-` for standard input, or the text itself; `--ticks N` sets the length |
| `python model/spec.py check --with ADR-<nnnn>` | minutes | What would this proposal change? Examples that flip are listed at the end |
| `python model/mutation.py --base origin/main` | minutes | Would an example notice if the model were wrong in one place, among the places your branch can touch? It says how many changes it made of all and why (ADR-0103). Without `--base`, all of them, as each night on `main`; `--only NOTE` for one note |
| `python model/selftest.py` | minutes; with `--only WORD`, seconds | Do `check` and `risk` still report what they must, does `spec.py` still read the command lines it once read wrong, and does `mcp_server.py` answer? Run it after every change under `model/`, and while you work `--only WORD` for the cases whose names hold the word (AGENTS.md rule 36); a word that selects no case still ends in `Result: ok`. `--part K/N` makes every N-th case, as at GitHub, where it runs in two parts per system; the N parts together are the self-test (ADR-0102) |

`check`, `check --with` and `risk` run every small program through checker and model; almost all of their time goes there, and it grows with the number of small programs. The self-test runs, in its copies, only the small programs up to the number of nodes `model/selftest.py` names (ADR-0045). Give each run the time it needs: a run cut off did not run. `check --no-drivers` leaves out the drivers and the guarantees they count and takes a few minutes; while you work it is enough, and the full `check` runs once before the pull request (AGENTS.md rules 35 to 38).

`Result: ok` in the last line is the only passing result. The same line under `check --no-drivers`, `check --no-examples`, `check --examples-in NOTE`, `selftest.py --only WORD` or one `selftest.py --part K/N` does not show that a change is done: report such a run with its switch (AGENTS.md rule 37). The exception is a change for which `unchanged --base origin/main` says the same: there `check --no-drivers` with `Result: ok` is the full `check`. After a push to an open pull request, the change is done only once a full `check` has printed `Result: ok` on its last commit, at GitHub, which does not check a draft, or locally; name that run with its commit (AGENTS.md rule 38). Report what you ran and what you did not run.

## The three verdicts

To every program the checker and the model say one of three things: a finding, no finding, or "not determined" together with the question or the missing part it stops at. "Not determined" is a correct answer. It becomes wrong only when it is replaced by a guess.

## Reading `check`

| Line starts with | Meaning | What to do |
| --- | --- | --- |
| `ERROR file:line` | the vault is inconsistent: a property, a link, an embed, a seal, code that does not load | fix the note; the text says what is wrong |
| `FAIL` | an example does not hold | find out which side misreads the sentence, the example or the code. Never edit the example only to make it pass |
| `CRASH` | checker or model raised an error on an example, or came to no end at a program of a driver, which the line names (ADR-0188) | the model has a hole: fix the code and keep the example |
| `LACKS` | a rule has no wording, origin, code or examples; a diagnostic has no example that triggers it or none that stays clean | supply it (skill `write-rule`) |
| `WORDING` | a decided sentence does not stand word for word in its source | restore the wording, or the note is an interpretation and gets `status: interpretation` |
| `UNREACHED` | no example reaches these lines of the model | add the example that reaches them, or delete the lines |
| `FOUND` | a driver found a program that breaks the checker, the model or a guarantee | reduce it to the smallest program, add that as an example to the rule it belongs to, then fix |
| `FAIL guarantee` | no driver puts a case before a guarantee, or a guarantee compared none of its cases (`none compared`) | extend a driver in `model/drivers/` (skill `extend-model`); for `none compared`, find out why the model never tells what to compare or why the sentence says nothing about these programs |

A guarantee about whole programs counts apart the cases it did not compare (`N not compared`): there its sentence says nothing, or the model does not tell what there is to compare. They are not violations, and the grade of the guarantee speaks only of the cases it compared. A guarantee of any other kind that answers `None` is violated.

A changed seal is never repaired by sealing again. Restore the text of the decision.

## Reading `mutation`

At the start of a session, look for the open issue of the nightly full run on `main`: `gh api "repos/fugator/fugator/issues?state=open&labels=kind:bug" --jq '.[] | select(.title | startswith("mutation: ")) | .html_url'`. Its survivors stand on `main`; a pull request that touches their lines fails until an example notices them (ADR-0103). The nightly run of the engine keeps an issue too, with the label `kind:engine` and a title that starts with `engine mutation: `; no pull request fails at what stands there (ADR-0137). A third issue, with the same label and a title that starts with `engine speed: `, names what the engine needs clearly more for than before; it fails nothing either (ADR-0194).

`SURVIVED file:line what` means the model was changed in that place and no example noticed. One of three things is true:

1. An example is missing. Write it from the wording of the rule the line serves.
2. The line decides something no sentence says. That is an interpretation or a question (skills `write-rule`, `open-question`).
3. The change makes no difference. Simplify the code until it does.

Do not make a survivor disappear by rewriting the line so that the tool no longer changes it.

## Reading `risk`

`Class: A`, `B` or `C` in the last line is computed from what the change touches and from the verdicts of the model on every small program and on every program of a `fuga` block of the specification, before and after; a program of an example is judged by both models (ADR-0033).

- `Verdicts: … newly given` is growth: programs the model did not contain yet now have a verdict. If they stopped at an open question before, it is class C: a question is answered by a decision, never by code.
- `inputs of sessions that stopped at an open question … now give a result or a fault of the program` is class C too: a question is answered by a decision, never by code.
- `changed` or `withdrawn` means the model now says something else to a program it had already judged. That is never class A. Say in the pull request which rule or decision makes it right.
- `no end within 30 s: N before, M now` counts the programs of examples and the inputs of sessions one side did not end in time. They have no verdict there, as at a box, and stand below the line. One that has no end `now` and had one before is an endless loop your change brings, or a program too slow for the machine.
- `STOP` is not a class. The change removes a note or a file of the history, or alters the text of a decided decision. Undo that part.

## Reading `queue`

Everything whose `status` is `proposed`, `interpretation` or `open` waits for Johannes. This list is the most important part of any report: it is where the model had to give an answer the text does not give, or could not give one.
