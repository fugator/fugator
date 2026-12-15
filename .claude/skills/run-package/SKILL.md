---
name: run-package
description: Take a topic package of the Fuga specification - the questions of one part of the language that Johannes decides together - from its document through its cards to the one pull request that brings the decision, the rules with their examples and the model code. Use when an issue of the kind package is yours, and when you prepare or send the cards of a package.
---
# Run a topic package

A topic package, a package for short, is the questions of one part of the language that Johannes decides together. It goes as one issue of the kind `package`, one branch and one pull request, and his merge of that pull request is the decision (ADR-0043). Which of its points get a card say ADR-0047 and ADR-0079, whose sentences replace sentences 1 and 2 of ADR-0047. This skill is the way to keep the sentences of those decisions; where they and this skill disagree, the decisions hold. For the parts it points to other skills: `propose-decision` for context, counter-position and guarantees, `challenge` and `review-change` for the reviews, `write-rule` for the rules, `extend-model` for a new form or chapter, `record-decision` for the decision note and its seal.

## The document

1. Start as `work-on-issue` says, in a worktree of your own on the branch `package/<issue>-<slug>`. Write what the package proposes as one document, `docs/brainstorming/packages/<name>.md`, commit it and open the pull request as a draft. Until the merge the package waits for Johannes there, not as a note on `main` (ADR-0043 sentence 3).
2. Before the first card the document names every sentence it proposes as a rule, in its wording, with examples and their results, and under every answer of every question that gets a card, examples with their results (sentence 4). No file carries code yet: work the results out by hand from the sentences, and say so. Quote the decided text a point rests on character for character, with its place.
3. For every point the document says whether it gets a card, and for a conflict which decided text it touches (ADR-0047 sentence 3). A point gets a card only when its answer is felt while writing or on stage: a program of a scenario or of the corpus gets an error under one answer and none under another, or looks, sounds or runs differently (ADR-0079 sentence 1). A difference that only a measurement shows, such as in the last bit of a number, does not count (ADR-0079 sentence 2). The program is written from the stage, not for the card; for each point with a card the document names it and shows what each answer makes of it, and so does the card (ADR-0079 sentence 3). Every other point gets no card, nor a place in a list on a card, also a root, a question whose answer carries many rules of the package, a point in doubt, and a conflict, a point where decided texts contradict each other and no decided text says which holds, or where the recommendation changes or narrows decided text or makes an exception to it; the document names it with the recommended answer and its reason, roots and conflicts in a section of their own (ADR-0079 sentence 4). A point Johannes asks a card for gets one (ADR-0079 sentence 5).
4. Before the first card a review with fresh context holds every point of the document against the decided text (`review-change`, `challenge`), done by an agent that did not write the document. Work in what it finds before the first card.

## The cards

5. One question per card and one card at a time (AGENTS.md rule 14): the question, the program from the stage and what each answer makes of it (ADR-0079 sentence 3), two to four answers with one sentence each on what follows, and a recommendation. Johannes reads the document before the cards; point him to it. He may read it where GitHub shows the file, or in a reading view such as a Claude Doc that carries the same text and the same addenda; what holds is the file (ADR-0043, "Folgen").
6. From the first card on, the document only grows at its end: an addendum with date and time (UTC) that says what it adds or changes. What stands there stays, also after the merge (sentence 5). A point that gets a card later gets an addendum with the reason and with examples under each answer before its card comes (sentence 4; ADR-0047 sentence 3).
7. Write each choice down at once in the text of the pull request: his answer as he chose it, with date and time, and the last addendum that stood in the document when he chose, or that none stood.

## The pull request

8. After the cards the one pull request brings (sentence 6):
   - the decision `docs/decisions/ADR-<nnnn>.md` with `status: decided`: for each card his words with date and time and the last addendum that stood; every sentence that becomes a rule, quoted; every deviation from the document as it stood before the first card, every example of a rule that did not stand there, and every addendum with what it adds or changes (sentence 7); every point without a card, one by one, with the rules it goes into (ADR-0047 sentence 4). Seal it last (`record-decision`, step 6).
   - the rules of the package with their examples (`write-rule`): each quotes its sentence as the decision quotes it and names the decision under `decisions`. They carry `status: decided`, as the decision does, and are decided with his merge (sentence 8).
   - the code with which the model computes them (`write-rule`, `extend-model`). What needs a part of the language outside the package that the model does not hold yet stands as a box, and the examples that reach it name the box; where the document gave such an example a result, that is a deviation (sentence 7). No part of the package is left as a box.
9. The section "For Johannes" names the same deviations, addenda and points without a card (sentence 7; ADR-0047 sentence 4). He reads the document before the cards and "For Johannes" before the merge; the whole diff is read by a review with fresh context (`review-change`) before you name the pull request to him.
10. Run the checks as for any change (`work-on-issue`, steps 9 to 11). The class is C.
11. The pull request merges only when Johannes asks for exactly this one by its number, by the skill `merge-change`; it never stands on a merge list (sentence 9). "passt" under "For Johannes" decides nothing: say that "merge PR <n>" is the answer that does.

## Never

- change the document after its first card other than by an addendum at its end; on `main`, `risk` stops it (sentence 10);
- give a rule a sentence of the document as its `source`: `check` does not take the documents of packages as a source, and the wording of a rule stands in the decision;
- send a card for a point whose answer is not felt while writing or on stage and that Johannes did not ask a card for, or leave a point whose answer is felt, or that he asked a card for, without its card;
- put the decision, the rules or the code into a second pull request.
