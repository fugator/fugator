---
name: record-decision
description: Carry out a decision Johannes has made on a proposed decision record - move sentences, examples and code into the rules, link them, and seal the record; or correct a typo or a wrong reference in a sealed decision by an entry under errata. Use after Johannes said yes or no to a specific proposal, when a decision note is decided in Obsidian but still carries code or has no seal, and when a sealed decision has a typo or a wrong reference.
---
# Record a decision

## Before you start

Which points did Johannes decide? Assent that names no point decides no point: ask him. If he changed a sentence while deciding, his sentence is the decided one.

## Decided

1. **In the decision note,** add a section "Entscheidung" with his words, character for character and with the date (`Johannes, 04.12.2026: "…"`), followed by the decided sentences as a quote. Set `status: decided` and `date`.
2. **Move the outcome into the specification** (skill `write-rule`): the wording into the rules word for word, the examples into the notes of the rules, the changed code into their section "Modell". Remove the `python` blocks from the decision note; its examples may stay as a record.
3. **Link.** A rule, guarantee or assumption names the decision under `decisions` when its sentence rests on it: the decided sentence is its wording, or it settles what the wording covers and has no rule of its own (ADR-0005 in PREV-06). Every note of the specification that the record creates or changes, chapters included, stands under the decision's `changes`, also one whose sentence does not rest on the decision (ADR-0018 and ZS-10); a question it answers stands under `answers` instead. An interpretation the decision now states, and a proposed rule Johannes has seen and agreed to, becomes `status: decided`. A question it answers becomes `status: answered`, and its `open_question` calls leave the code.
4. **Supersede,** if it replaces an earlier decision as a whole: `supersedes` here, `status: superseded` and `superseded_by` there. If it changes only part of one, the earlier decision stays `decided`, and the rules it no longer covers name the new decision instead. The old text stays as it is in both cases.
5. **Check:** `python model/spec.py check --no-drivers` and `python model/mutation.py`.
6. **Seal:** `python model/spec.py seal ADR-<nnnn>` prints the seal. Put it into the property `seal` and run `check --no-drivers` again. The full `check` follows as skill `work-on-issue` step 9 says, also when the record goes into a pull request that is already open (AGENTS.md rules 35 and 38).
7. **Report to Johannes:** what was decided, in his words; what moved where; and every refinement you recorded that he did not name one by one, marked as such.

## Rejected

Set `status: rejected`, add his words with the date, and seal. Nothing moves into the rules.

## Proposed rules he has seen

When Johannes has read proposed rules with their examples and agrees, set them to `status: decided`, with his words in the pull request. No decision note is needed for that: their wording was decided before. From then on their wording and their examples change only through a decision.

Rules that the pull request of a topic package brings and its decision quotes need no such step: they are `decided` with his merge of that pull request (ADR-0043 sentence 8, skill `run-package`).

## Errata

A typo or a wrong reference in the text of a sealed decision is corrected by an entry under its property `errata`; its text and its seal stay as they are (ADR-0044).

- Each entry is a line of its own, indented under the key `errata`: `  - "<date>, <section>: statt „<stands>“ lies „<right>“"`, the date written as `2026-12-11`. `<section>` is the text of the last heading before the place, or of the heading the place is in; `<stands>` is the text of the place as it stands there, every link without its double brackets, and long enough to stand only once from that heading, its own text included, to the next heading.
- No entry corrects Johannes' words, a decided sentence or an example, and none changes what the decision lays down: that takes a new decision.
- An entry stays. If it is wrong, a further entry at the end of the list corrects it; of entries whose places overlap, only the last in the list holds.
- Entries come with an issue of the kind `record`, in a pull request that changes nothing else and names every entry in its section "For Johannes". They hold with his merge, which he asks for by the number of that pull request alone; it never stands on a merge list.
- `check` reports an entry without this form, with a heading that does not stand exactly once, or whose `<stands>` does not stand exactly once up to the next heading; `risk` stops when the list changes other than by entries at its end.

## Never

- seal again after the text of a sealed decision changed. Restore the text;
- record more than was decided. What rode along unnamed is an interpretation until he names it.
