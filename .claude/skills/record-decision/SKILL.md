---
name: record-decision
description: Carry out a decision Johannes has made on a proposed decision record - move sentences, examples and code into the rules, link them, and seal the record. Use after Johannes said yes or no to a specific proposal, or when a decision note is decided in Obsidian but still carries code or has no seal.
---
# Record a decision

## Before you start

Which points did Johannes decide? Assent that names no point decides no point: ask him. If he changed a sentence while deciding, his sentence is the decided one.

## Decided

1. **In the decision note,** add a section "Entscheidung" with his words, character for character and with the date (`Johannes, 04.12.2026: "…"`), followed by the decided sentences as a quote. Set `status: decided` and `date`.
2. **Move the outcome into the specification** (skill `write-rule`): the wording into the rules word for word, the examples into the notes of the rules, the changed code into their section "Modell". Remove the `python` blocks from the decision note; its examples may stay as a record.
3. **Link.** A rule, guarantee or assumption names the decision under `decisions` when its sentence rests on it: the decided sentence is its wording, or it settles what the wording covers and has no rule of its own (ADR-0005 in PREV-06). Every note of the specification that the record creates or changes stands under the decision's `changes`, also one whose sentence does not rest on the decision, for instance because only its code or an example changed (ADR-0018 and ZS-10); a question it answers stands under `answers` instead. An interpretation the decision now states, and a proposed rule Johannes has seen and agreed to, becomes `status: decided`. A question it answers becomes `status: answered`, and its `open_question` calls leave the code.
4. **Supersede,** if it replaces an earlier decision as a whole: `supersedes` here, `status: superseded` and `superseded_by` there. If it changes only part of one, the earlier decision stays `decided`, and the rules it no longer covers name the new decision instead. The old text stays as it is in both cases.
5. **Check:** `python model/spec.py check` and `python model/mutation.py`.
6. **Seal:** `python model/spec.py seal ADR-<nnnn>` prints the seal. Put it into the property `seal` and run `check` again.
7. **Report to Johannes:** what was decided, in his words; what moved where; and every refinement you recorded that he did not name one by one, marked as such.

## Rejected

Set `status: rejected`, add his words with the date, and seal. Nothing moves into the rules.

## Proposed rules he has seen

When Johannes has read proposed rules with their examples and agrees, set them to `status: decided`, with his words in the pull request. No decision note is needed for that: their wording was decided before. From then on their wording and their examples change only through a decision.

## Never

- seal again after the text of a sealed decision changed. Restore the text;
- record more than was decided. What rode along unnamed is an interpretation until he names it.
