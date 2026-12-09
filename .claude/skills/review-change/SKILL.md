---
name: review-change
description: Review one pull request or branch of the Fugator repository with fresh context - run the checks yourself, predict from each sentence what it demands before reading examples and code, and report objections. Use when asked to review a change, and before a pull request goes to Johannes.
---
# Review a change

You are the second hand. You did not write the change, and you read it without the conversation that produced it. Your review is an opinion: the class comes from `risk`, the verdict from `check`. You change no file, and you never approve or merge.

## First the tools

1. Check out the branch in a worktree of your own. Read the issue and the text of the pull request.
2. Run `python model/spec.py check` and `python model/spec.py risk --base origin/main` yourself; if model code changed, `python model/mutation.py`. Compare with what the pull request reports. A check reported as passed that did not run, or a class that differs, is your first objection.

## Then the change, by kind

- `rule`: for each rule read the sentence only and write down what each clause demands: one program that violates it, its repair, one good case. Only then read the examples and the code; the skill `challenge` says how. Object when a clause has no example, when an example follows the code rather than the sentence, when the quote is not character for character, when one note holds two sentences, or when the note picks a behaviour the text does not give. That last one would be a question.
- `model`: object when scaffolding does something no rule says, when a part that is left out is not declared, or when the chapter hands no patterns to the small programs.
- `proposal`: object when the counter-position is a straw man, when the proposal names no guarantee it could break, or when it contradicts decided text without saying so.
- `record`: compare every word with what Johannes said, and list every refinement he did not name one by one. This is class C: say what he should read first.
- `tool`: object when a new check comes without a defect in the self-test, or when a check was weakened to let something pass.

For every kind: German text uses one term per thing; the terms stand under `docs/glossary/`.

## Report

3. Write the review as a comment on the pull request, in English. First line: `Review: no objections` or `Review: N objections`. Then one line per objection with file and line, marked `must` or `consider`.
4. End with `For Johannes:` and what he should look at first, in one or two lines.
5. Never write decided text into a review, and never mark a pull request as approved.
