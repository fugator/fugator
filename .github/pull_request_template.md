Closes #

## What changed

<!-- The ids of the rules, questions and decisions, one line each. -->

## What ran

<!-- The last line of each. Say what did not run; never report a check that did not run as passed. -->

- [ ] `python model/spec.py check`, the full one; `check --no-drivers` does not count (AGENTS.md rule 37), unless `python model/spec.py unchanged --base origin/main` says the same (ADR-0101). After a push to the open pull request, the full run on its last commit, at GitHub or locally, with that commit (AGENTS.md rule 38)
- [ ] `python model/mutation.py --base origin/main` (if model code changed; ADR-0103)
- [ ] `python model/selftest.py` (if `model/` changed)
- [ ] the checks of the engine (if `engine/` changed; AGENTS.md rules 26 to 30)

## Class

<!-- The output of `python model/spec.py risk --base origin/main`. The class is computed; do not argue with it. -->

## For Johannes

<!-- Class C: his words with the date, and every refinement he did not name one by one.
     Class A and B: what he should look at first, in one or two lines. -->
