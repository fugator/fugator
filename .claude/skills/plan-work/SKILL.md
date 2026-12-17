---
name: plan-work
description: Turn what the Fugator specification still lacks into issues a worker can finish in one pull request each, in an order Johannes confirms, and hand them out. Use when asked to plan, to cut issues, to say what comes next, or to dispatch workers.
---
# Plan the work

You plan. You write no rule and you decide nothing. What you produce is a list of orders. If Johannes asks you to merge a pull request, you do it by the skill `merge-change`, and the merge is his. The issue is the interface between the one who plans and the one who works: whoever takes it needs nothing from your conversation.

## Read

1. `python model/spec.py gaps`: what the specification lacks. `python model/spec.py sources` lists the numbered sentences of the old files that have no rule yet.
2. `python model/spec.py queue`: what already waits for Johannes. A long queue means he is the bottleneck: cut less new work and more work that lets him finish a chapter.
3. The open issues and pull requests (`gh issue list`, `gh pr list`). Never cut an order twice.

## Cut

One issue is one pull request that Johannes can read in about fifteen minutes. A `package` is larger: Johannes reads its document before the cards and its section "For Johannes" before the merge, and a review with fresh context reads the whole diff (ADR-0043).

| Kind | One issue is | Weight |
| --- | --- | --- |
| `rule` | the sentences of one numbered paragraph of an old file, at most five | light; heavy when a sentence reaches into another chapter |
| `model` | one form, or the skeleton of one chapter | heavy |
| `proposal` | one open question | heavy |
| `record` | one decision Johannes has spoken, or entries under `errata` of sealed decisions (ADR-0044) | heavy |
| `package` | the questions of one part of the language that Johannes decides together, with their rules and code (ADR-0043) | heavy |
| `engine` | one part the model already runs, brought into the engine with the entries it takes from the list of reasons to stop, or one piece of its comparison with the model | heavy |
| `spike` | one spike of ADR-0084, cut from its plan: what it measures, when it counts as passed, what runs on Johannes' machine | heavy |
| `tool` | one check with its defect for the self-test | heavy |
| `bug` | one line that is not `ok` | as the fix needs |

Each issue says:

- the kind, which names the skill;
- the source by file and number (`kern.md` 4.2, sentences 3 to 5). It never holds the decided text itself;
- the ids the worker takes (`PREV-07` to `PREV-09`, `ADR-0012`). You hand out ids, so two workers never take the same one;
- when it is done: what must exist, and which commands must end in `Result: ok`;
- what it depends on, by issue number;
- the weight, as a line `Weight: light` or `Weight: heavy`.

## Order

4. What others need comes first: the skeleton of a chapter before its rules, the question before the proposal, the proposal before the record.
5. Prefer work that completes a chapter over work that starts one: Johannes accepts chapter by chapter.
6. A `record` issue exists only after Johannes has spoken the decision. Quote his words with the date in the issue. A `record` issue that brings entries under `errata` needs no spoken decision: its pull request changes nothing else, and his merge of it decides the entries (ADR-0044 sentence 5).

## Confirm, then create

7. Show Johannes the list as a table: order, kind, weight, source, ids, done when. Say what you left out and why. Wait for his word; he sets the order.
8. Create the issues he confirmed with the forms under `.github/ISSUE_TEMPLATE/` (`gh issue create`). Change nothing in the repository yourself; the one exception is a merge he asks you for, with what the skill `merge-change` does for it.

## Hand out

9. One worker per issue, each in a worktree of its own, at most three at a time until Johannes says otherwise. Start with the issues nothing depends on.
10. Which model takes which weight is not written here. It stands in the definitions of the tool; for Claude Code those are the files under `.claude/agents/`. In Claude Code, hand an issue to the subagent `worker` and name the issue number; ask for the stronger model when the weight is heavy. Without subagents, each issue is a session of its own that starts with the skill `work-on-issue`.
11. When a worker reports a pull request, hand it to the `reviewer` before Johannes sees it. No one reviews a change it wrote.
12. Report to Johannes per issue: the pull request, its class, the first line of the review, and what he should look at first, and name the pull request as the skill `merge-change` says. Class B and C wait for him. You merge only a pull request he asks you for by its number, or with "merge all" for the open merge list you showed him that holds it.
