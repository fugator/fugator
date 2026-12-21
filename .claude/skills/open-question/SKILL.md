---
name: open-question
description: Record that the Fuga specification is silent, ambiguous or contradicts itself, instead of choosing a behaviour. Use whenever a rule, model code or later engine code needs an answer that no decided text gives.
---
# Open a question

A guess hidden in code is the worst outcome, because it looks decided. The model therefore stops where the text stops, and says at which question.

## Is it a question?

- The text says nothing, says two things, or can be read in two ways: a question.
- The text may well say it, but the model does not contain that part of the language yet: not a question. Put a box `> [!missing] word` into the chapter, call `not_modelled('word', …)` in the code and add an example with `open=word`.
- You need a sentence to go on and one reading is clearly the intended one: write it as a rule with `status: interpretation` (skill `write-rule`). The model goes on with it, and it waits for a decision like a question does.

## Steps

1. Make sure the text is silent. Search `docs/spec/`, `docs/decisions/` and, while the old files are the origin, `docs/brainstorming/kern.md` and the files next to it. Keep a list of where you looked.
2. Create `docs/spec/<chapter>/NR-<n>.md` from `docs/_templates/question.md` with the next number after the highest one taken (after NR-99 comes NR-100, ADR-0095) and `status: open`. Write in German:
   - what the text does not say, with the nearest sentences quoted character for character and their place;
   - the program at which it surfaced;
   - the possible answers and what each one costs. If you prefer one, say so and say why.
3. Embed it in its chapter: `![[NR-<n>]]`. If the part of the language has no chapter yet, create the chapter as a map with a box for what is missing (skill `extend-model`).
4. Stop the model exactly there: `open_question('NR-<n>', 'what was asked')` during evaluation, `leave_open(facts, 'NR-<n>', '…')` in the static walk.
5. Pin the border with two examples in the note of the question: a program that reaches the stop (`open=NR-<n>`) and a neighbouring program that is still determined.
6. Run `python model/spec.py check --no-drivers`; the full `check` runs once, before the pull request (AGENTS.md rule 35). The question now appears in `python model/spec.py queue`.
7. Put the question to Johannes, one question at a time. An answer is a decision: skill `propose-decision`.
