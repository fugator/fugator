---
name: challenge
description: Try to refute a proposal, a rule or a chapter of the Fuga specification before Johannes decides - look for logic and design errors, contradictions with decided text, and programs that behave differently from what the sentence says. Use when Johannes asks to think something through again, and before a proposal of weight goes to him.
---
# Challenge

The task is to break it, not to like it. It works best when done by an agent that did not write what is challenged.

## Steps

1. **Read the sentences only:** the proposed or decided wording and the decided text it rests on. Do not read the model code yet.
2. **Predict before you run.** For each sentence write small programs at its edges and write down what the sentence says must happen: the smallest case, each clause violated on its own, two rules meeting in one program, nesting, the first tick and the tick after it, the same program with other names.
3. **Run them** one by one with `python model/spec.py run PROGRAM` (add `--with ADR-<nnnn>` for a proposal).
4. **Compare.** Every difference between prediction and result is one of three things, and you say which:
   - the sentence can be read in two ways: a question (skill `open-question`);
   - the model misreads the sentence: the program becomes an example of the rule, then the code is fixed;
   - your prediction was wrong although the sentence is clear to others: say so anyway, since the sentence may be hard to read.
5. **Look for contradictions.** Search rules and decisions for sentences about the same forms. Name both sides of a contradiction with their ids.
6. **Look at the guarantees.** Which ones can it break? Read the lines of the drivers in `python model/spec.py check --with ADR-<nnnn>`.
7. **Look at the design, not only the logic.** Is there a smaller rule that does the same? Does it add a special case? What will a person writing Fuga at a show stumble over?
8. **Report in this order:** what breaks, what is unclear, what you checked and found sound, what you did not check. Do not soften the first two.
