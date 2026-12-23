---
name: review-change
description: Review one pull request or branch of the Fugator repository with fresh context - run the checks yourself, predict from each sentence what it demands before reading examples and code, and report objections. Use when asked to review a change, and before a pull request goes to Johannes.
---
# Review a change

You are the second hand. You did not write the change, and you read it without the conversation that produced it. Your review is an opinion: the class comes from `risk`, the verdict from `check`. You change no file, and you never approve or merge.

## First the tools

1. Check out the branch in a worktree of your own. Read the issue and the text of the pull request.
2. Run `python model/spec.py check` and `python model/spec.py risk --base origin/main` yourself; if model code changed, `python model/mutation.py --base origin/main`. Compare with what the pull request reports. A check reported as passed that did not run, or a class that differs, is your first objection.

## Then the change, by kind

- `rule`: for each rule read the sentence only and write down what each clause demands: one program that violates it, its repair, one good case. Only then read the examples and the code; the skill `challenge` says how. Object when a clause has no example, when an example follows the code rather than the sentence, when the quote is not character for character, when one note holds two sentences, or when the note picks a behaviour the text does not give. That last one would be a question.
- `model`: object when scaffolding does something no rule says, when a part that is left out is not declared, or when the chapter hands no patterns to the small programs.
- `proposal`: object when the counter-position is a straw man, when the proposal names no guarantee it could break, or when it contradicts decided text without saying so.
- `record`: compare every word with what Johannes said, and list every refinement he did not name one by one. This is class C: say what he should read first. For an entry under `errata`, object when it corrects his words, a decided sentence or an example, when it changes what the decision lays down, or when the pull request changes anything else (ADR-0044 sentences 3 and 5).
- `package`, before its first card: hold every point of the document against the decided text. Object to every sorting that ADR-0079 does not give: a point whose answer is felt while writing or on stage, or that Johannes asked a card for, without its card; a card for any other point; a card whose program only a measurement tells apart, or was written for the card; a point without a card that the document does not name with its recommended answer and reason, or a root or conflict without a card outside their own section; and every conflict that does not name the decided text it touches.
- `package`, the pull request: compare the decision and "For Johannes" with the document as it stood before the first card, and object to every deviation, example of a rule that did not stand there, addendum or point without a card that they do not name (ADR-0043 sentence 7, ADR-0047 sentence 4). Look at the history of the document in the branch: after the first card it only grew at its end. Then read the rules and the code as for `rule` and `model`; a part of the package left as a box is an objection (ADR-0043 sentence 6).
- `tool`: object when a new check comes without a defect in the self-test, or when a check was weakened to let something pass.
- `engine`: object when the code does something no rule says or takes it from the Python of the model, when it gives a value or an effect where the model is not determined or a finding the model does not give, when it stops where the model gives values or reports an error and the reason does not stand with an issue in the list, when a test or a case of the comparison was deleted, weakened or skipped to make a check pass, when a test states what a Fuga program gives, or when a crate or `unsafe` comes in without a decision (AGENTS.md rules 26 to 30).

- `spike`: object when the code reads Fuga, states what a Fuga program gives or adds a case to the comparison of the engine, when a crate in its `Cargo.lock` has a licence that is not on the list of ADR-0083, when `unsafe` serves anything but a call into the operating system, a driver, wgpu or wgpu-hal that Rust allows no other way, or when what the measurement means for Fugator stands anywhere but in its report under `docs/research/` (ADR-0083, ADR-0084).

For every kind: German text uses one term per thing; the terms stand under `docs/glossary/`.

## Report

3. Write the review as a comment on the pull request, in English. First line: `Review: no objections` or `Review: N objections`. Then one line per objection with file and line, marked `must` or `consider`.
4. End with `For Johannes:` and what he should look at first, in one or two lines.
5. Never write decided text into a review, and never mark a pull request as approved.
