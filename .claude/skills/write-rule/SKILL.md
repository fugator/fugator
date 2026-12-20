---
name: write-rule
description: Add or change a rule of the Fuga specification as one note with wording, examples and model code. Use when a decided sentence moves into the specification, when the code or the examples of a rule change, or when the model needs a sentence that no decision states (an interpretation).
---
# Write a rule

A rule is one sentence that can be changed, shown and violated on its own. It lives in one note, `docs/spec/<chapter>/<ID>.md`, which its chapter embeds exactly once. The formats are described in `docs/conventions.md`; start from `docs/_templates/rule.md`.

The order of work is fixed: sentence, examples, code. The examples are written from the sentence while there is no code yet, so that they cannot repeat a mistake of the code.

## Steps

1. **Find the sentence.** Open the decision under `docs/decisions/` or, while the old files are still the origin, the numbered sentence in `docs/brainstorming/kern.md`. Copy the wording character for character into the first quote of the note.
   - Name the origin: `decisions: ["[[ADR-0002]]"]`, or `source: "kern 4.1 Nr. 3"`.
   - The note gets `status: proposed`: its wording is decided text, but Johannes has not seen the note with its examples yet. Only he makes it `decided` (skill `record-decision`).
   - If no decided text states what you need, the note gets `status: interpretation`. If you cannot write a sentence without choosing a behaviour, stop and use the skill `open-question`.
2. **Choose the id.** The topic of the chapter in capitals, a hyphen, two digits: `LET-07`. Take the next free number and never reuse one. The file name is the id, and `title` is a short German title.
3. **Write the examples from the wording alone,** as `fuga` blocks directly under the quote:
   - for each clause of the sentence one program that violates it (`finding=CODE@LINE`) and the same program repaired (`clean`);
   - one program the rule allows although a careless reading would forbid it;
   - where the rule is about values, `value=` with one value per tick. Work the values out by hand before you run anything.
4. **Write the code** under the heading "Modell" at the end of the note: a function with `@rule('<ID>')` that yields `Finding(code, line, text)`, or the evaluation of a form. Say what must come out, not how to get it fast. Use only names of the chapters listed under `needs`. Where the text gives no answer, call `open_question('NR-<nn>', …)`; never return a guess.
5. **Embed** the note in its chapter where a reader needs it: a line of its own, `![[<ID>]]`.
6. **Check.** Run `python model/spec.py check --no-drivers` after every change and read every line that is not `ok` (skill `check-model`). If an example fails, find out whether the example or the code misreads the sentence. The full `check` runs once, before the pull request (skill `work-on-issue`, step 9).
7. **Mutate.** Run `python model/mutation.py --only <ID>`, and for the chapter too if you touched its scaffolding. Every survivor needs an example, or the line goes.
8. **Report** the id, the wording, what each example pins, and everything you had to interpret.

## Do not

- change the wording or an example of a decided rule; that takes a decision (skill `propose-decision`). Further examples are welcome;
- put a second sentence into the note;
- put scaffolding into a rule note or a rule into a chapter;
- reuse the id of a dropped rule. A rule that no longer holds keeps its file with `status: dropped`.
