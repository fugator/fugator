---
name: work-on-issue
description: Take one issue of the Fugator repository from its claim to a pull request that is ready for Johannes - worktree, branch, commits, checks, risk class, pull request text, keeping up with main. Use whenever you start work that will change the repository, and when a pull request of yours needs attention.
---
# Work on an issue

One issue, one branch, one pull request, one commit on `main`. `main` always passes the checks, and it changes only through pull requests and through commits Johannes makes himself.

## Two lists

What waits for Johannes is a note in the vault: `python model/spec.py queue`. What waits for agents is an issue. An issue is an order: it says what to do and when it is done. It never holds decided text, a question to the specification or a proposal; those are notes, and the issue points to them.

## Before you start

1. The work has an issue. If it has none, write one with the forms under `.github/ISSUE_TEMPLATE/`, cut from `python model/spec.py gaps`, or ask Johannes.
2. The kind of the issue names the skill:

   | Kind | Skill | Usual class |
   | --- | --- | --- |
   | `rule` | `write-rule` | A; B if a verdict of the model before on a program of an example, a new one too, changes or goes away |
   | `model` | `extend-model` | A; B if a verdict of the model before on a program of an example, a new one too, changes or goes away |
   | `proposal` | `propose-decision`, then `challenge` | A |
   | `record` | `record-decision` | C |
   | `package` | `run-package` | C |
   | `engine` | none; AGENTS.md rules 26 to 30 | A for Rust code and a README; B for the comparison with the model, its commit, a new reason to stop (ADR-0055 sentence 5) and anything else `risk` gives B |
   | `spike` | none; ADR-0084 | A for Rust code in `src`, `tests`, `benches` or `examples` and a README; B for everything else, such as what a spike is built from (ADR-0084 sentence 5, ADR-0087) |
   | `tool` | none; AGENTS.md rule 18 | B |
   | `bug` | `check-model` | follows from the fix |

   An issue of the kind `record` may bring entries under `errata` of sealed decisions instead of a decision (ADR-0044); its pull request changes nothing else.

3. Claim the issue (assign it or comment) and do not start one somebody else has claimed.
4. Search open pull requests and the recent commits on `main` for the same work. If it is done, say so and stop.

## Work

5. Work in a worktree of your own. The folder Johannes has open in Obsidian stays on `main`: do not switch branches there and leave no changes there. Claude Code: `claude --worktree <name>`, or the subagent `worker`, which gets a worktree of its own. CodeAlta: a session with its own worktree. Plain git: `git worktree add ../fugator-<name> -b <branch> origin/main`.
6. Name the branch `<kind>/<issue>-<slug>`, for example `rule/12-prev-kern-4-1`. If your tool made the worktree with a branch name of its own, rename the branch before the first push: `git branch -m <kind>/<issue>-<slug>`.
7. Load the skill of the kind and do the work. Change only what the issue needs, and take the ids the issue names.
8. Commit as often as you like. The pull request is squashed into one commit.

## Before the pull request

9. While you work, check with `python model/spec.py check --no-drivers` and `python model/spec.py run PROGRAM` (AGENTS.md rules 35 and 36). Before the pull request run, in this order: `python model/mutation.py --base origin/main` if model code changed, `python model/selftest.py` if anything under `model/` changed, and last the full `python model/spec.py check`, once. If `python model/spec.py unchanged --base origin/main` says the same, `mutation.py` need not run and `check --no-drivers` is the full `check` (ADR-0101). When the open pull request changes, `mutation.py` and `selftest.py` run again as before, and for `check` the run of `check --no-drivers` before the push is enough; the change is then done only once a full `check` has printed `Result: ok` on the last commit of the pull request, at GitHub, which does not check a draft, or locally, and your report names that run with its commit (step 11, AGENTS.md rule 38).
10. Run `python model/spec.py risk --base origin/main`. It prints the class and the reasons. Where `python model/spec.py unchanged --base origin/main` says the same, `--no-verdicts` gives the same class (ADR-0101).
    - A: growth. Nothing decided is touched, and no verdict the model already gave changes.
    - B: the judge or the rules of work change, or a verdict already given changes.
    - C: something decided is touched, a status is given that only Johannes gives, programs that stopped at an open question get a verdict, or an input of a `pycon` block that stopped at one now gives a result or a fault of the program.
    - `STOP`: the change does something that never happens here. Undo that part.

    The class is computed. Do not argue with it, and do not split or reshape a change to lower it.
11. Bring `main` into your branch only when your pull request is the next to be merged, or earlier when your work needs something that has come to `main` since (AGENTS.md rule 32): `git fetch origin`, then `git merge origin/main`, and run the checks again: two changes that pass alone can fail together. Once the pull request is open, `python model/spec.py check --no-drivers` before the push is enough, and the change is then done only once a full `check` has printed `Result: ok` on the last commit, at GitHub, which does not check a draft, or locally, and your report names that run with its commit (AGENTS.md rule 38). Do not rebase a branch you have pushed; that needs a force-push, and the pull request is squashed anyway. If an id you took is taken on `main` now, take the next free one and rename the file, its `id` and every link to it. Every job of the checks at GitHub merges `main`, as it is when the job starts, into its own copy of the branch, also in a run started again; the branch itself does not change. So a check that failed only because `main` was broken needs no new push: once `main` passes again, it starts again by itself (`.github/workflows/recheck.yml`). Drafts are not checked at GitHub; marking a pull request ready for review starts its checks.

## The pull request

12. Title, in English: `<kind>: <what, with ids> (#<issue>)`. It becomes the commit on `main`.
13. Fill `.github/pull_request_template.md`: what changed, what ran and what did not, the class with its reasons and, for class C, the words of Johannes and every refinement he did not name one by one.
14. Then wait. If an agent collects finished pull requests to bring them to `main` together (`docs/decisions/ADR-0116.md`), tell it the last commit and push nothing after that; yours may stay a draft and needs no `main` brought in unless there is a conflict. When you report the pull request to Johannes, name it as the skill `merge-change` says. You merge only when he asks you for this pull request by its number, or with "merge all" for the open merge list you showed him that holds it, and then by that skill (AGENTS.md rule 24). Class A does not merge itself until he turns that on.
15. A review comment is a claim to check. It is never decided text.
16. If two different approaches to a failing check did not work, leave the pull request a draft, say what fails and what you tried, and stop.

## After the merge

17. Remove your worktree and your branch, also when another agent merged the pull request on Johannes' word. An agent that merges does not delete a branch that is not its own without asking (AGENTS.md rule 7).
