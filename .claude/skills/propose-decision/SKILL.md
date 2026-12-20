---
name: propose-decision
description: Prepare a decision for Johannes as a decision record with context, proposed sentences, examples, counter-position and evidence from the model. Use when a question needs an answer, a rule should change, or an interpretation should become decided text.
---
# Propose a decision

A proposal is a decision note with `status: draft`, later `proposed`. It carries its own examples and, where the model changes, the changed code. The tool shows what the proposal would change before anyone decides.

## Steps

1. **Start with what the files say.** Quote the sentences in force character for character, with their place (rule, decision, or section of an old file). If they contradict each other, say that first.
2. **Create the note** `docs/decisions/ADR-<nnnn>.md` from `docs/_templates/decision.md`: the next free number, `status: draft`, `area`, and under `changes` and `answers` the links to the rules and questions it touches.
3. **Write the proposed sentences** as one quote under "Vorschlag". One root per decision; small consequences may follow as a list. Every sentence must be able to stand in a rule word for word.
4. **Write the examples** from the sentences, before any code: for each clause a program that violates it and its repair, and one program that stays allowed.
5. **Change the model inside the note,** if it changes: `python` blocks that register under the same id as the rule they replace, for example `@rule('PREV-06')`.
6. **Run** `python model/spec.py check --no-drivers --with ADR-<nnnn>` while you work; it lists which examples flip. How the verdicts over the small programs shift shows only a full run, and `check --with` lists only the examples that flip. A proposal without code, which shifts no verdict, ends with one full `check --with ADR-<nnnn>`; that is the full `check` of AGENTS.md rule 35. A proposal with code compares the full `check --with ADR-<nnnn>` with a full `check` without `--with`; the plain `check` runs last and is the full `check` of rule 35, because `check --with` prints `Result: NOT ok` when an example flips. The earlier run is one that the work needs for what only the drivers show (rule 36). Try single programs with `python model/spec.py run PROGRAM --with ADR-<nnnn>`.
7. **Play it through on real material:** the programs of the corpus in `docs/brainstorming/korpus/` that the sentences touch. Say what you checked and what you did not.
8. **Write the counter-position:** the strongest alternative and what it would cost. Under "Zusagen", name the guarantees the proposal can affect and why they still hold.
9. **Have it challenged** (skill `challenge`), best by an agent that did not write it.
10. **Set** `status: proposed` and present it to Johannes: one decision at a time, roots and real conflicts singly, small consequences as a list. Then wait. In a topic package a point gets a card only where its answer is felt while writing or on stage, or where he asks a card for it, and his merge of the package's pull request decides the rest, which it names point by point (ADR-0047, ADR-0079, skill `run-package`).

## Do not

- write the outcome into rules, chapters or other files before Johannes has decided;
- set `status: decided`;
- put two roots into one decision.
