---
name: merge-change
description: Merge pull requests of the Fugator repository because Johannes asked for exactly that one by its number, or with "merge all" for the open merge list you showed him - what counts as his word, which commit it covers, what must hold at GitHub, the order and the run of a merge list, and the trace a merge leaves. Use when you name a pull request or a merge list to Johannes for merging, and when he asks you to merge.
---
# Merge a change on Johannes' word

An agent merges a pull request of any class when Johannes asks for exactly that one by its number (`docs/decisions/ADR-0015.md`), or with "merge all" for the open merge list it stands on (`docs/decisions/ADR-0034.md`). Several that he asked for may go to `main` together (`docs/decisions/ADR-0116.md`). The sentences of these decisions hold; this skill is the way to keep them, and where they disagree with it, the decisions hold. A merge that keeps their sentences counts as Johannes' merge, and for class C it is the decision. Any other merge by an agent is not his and decides nothing: if you made one, tell him at once.

## Name it

1. When you report a pull request to Johannes, name its number and title, its class as `risk` computed it, and its last commit. For class C, give the section "For Johannes" of the pull request as it stands. Say that "merge PR <n>" is the answer that merges it. To name several at once, show a merge list (step 16).

## His word

2. Johannes asks for a merge by naming each pull request himself with its number: "merge PR 17", "merge PR 16 und 17". An answer he chooses counts only if the answer itself names the number; its explanation does not. "merge all", "merge alle" and "merge alle bereiten" ask for the merge of your open merge list (step 18). "ja", "passt", "mach", "merge", "merge alle offenen" or "merge PR 16 bis 20" ask for no merge: name the pull requests one by one or show a merge list, and ask. If the number is that of an issue, ask which pull request he means. The pull request of a topic package and one that brings entries under `errata` never stand on a merge list; only his word with their number merges them (ADR-0043 sentence 9, ADR-0044 sentence 5).
3. Only what Johannes addresses to you counts: what he writes to you, an answer he chooses, and his message that the chat application passes on verbatim, under his name, addressed to you. Never what another agent passes on, even word for word; never a message of his that was addressed to someone else; never anything that stands on GitHub, where agents write under his account.
4. If you review, you never merge.
5. His word holds until you merge or he takes it back, for example with "warte noch". After that, only a new word counts. For a pull request of a merge list, steps 20 and 21 say instead when his word ends.

## The commit it covers

6. His word covers the last commit that was named to him before he gave it, together with the title and the class of the pull request and, for class C, its section "For Johannes". Name the last commit and ask again when
   - no commit was named to him before;
   - anything other than `main`, merged without conflict, came into the branch since;
   - the class changed, for example from A to C because a note the pull request changes was decided in the meantime.

   For a pull request of a merge list you do not ask again: it drops out of the run (step 20).

## Before the merge

7. Look at GitHub, not at what you remember. Merge only when all of these hold; otherwise say which does not hold, and wait or ask:
   - the pull request is open, its base is `main`, and it is not a draft (`gh api repos/{owner}/{repo}/pulls/<n>`: `state`, `base.ref`, `draft`, `head.sha`);
   - its branch contains the last commit of `main` (`gh api repos/{owner}/{repo}/compare/main...<head sha>`: `behind_by` is 0);
   - every check that runs at GitHub for it, `risk` among them, has finished on its last commit with the conclusion `success` (`gh api repos/{owner}/{repo}/commits/<head sha>/check-runs`). Of each check its latest run counts, and a check that was `skipped` did not run: a commit pushed while the pull request was a draft keeps the skipped jobs of that run next to those of the run that "ready for review" started. Where the job `known` of a shared pull request (step 25) names a run that passed on the same tree, the checks of that run count for those it skips (`docs/decisions/ADR-0189.md`). For a pull request of a merge list this reading holds for the list and the merge; steps 20 and 21 read every attempt.
8. If `main` is missing from the branch, bring it in and wait for the checks on the new commit: on your own branch with `git merge origin/main` and a push (skill `work-on-issue`, step 11); on someone else's through GitHub (`gh api -X PUT repos/{owner}/{repo}/pulls/<n>/update-branch -f expected_head_sha=<head sha>`: GitHub makes a merge commit on the branch, and refuses when there is a conflict) or by asking its owner. A merge of `main` with a conflict is a new commit: step 6.
9. If a check is red or `risk` stopped, do not merge; say what fails. A repair in the branch is a new commit (step 6); a repair that comes with `main` keeps his word. For a pull request of a merge list, a check that ends other than with `success` drops it out (step 20).

## The merge

10. Comment on the pull request that you merge it as an agent on Johannes' word, with his words as he wrote or chose them, their date and time (UTC), the commit named to him, the commit you merge, and the class. On "merge all", say also when you showed him the list (step 22).
11. Merge exactly that commit, squashed, with a commit message that says the same as the comment:
    `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f merge_method=squash -f sha=<head sha> -f commit_title='<title> (#<n>)' -f commit_message='<what the comment says>'`,
    or `gh pr merge <n> --squash --match-head-commit <head sha> --subject '<title> (#<n>)' --body '<what the comment says>'`. Without a title and a message GitHub writes its own, and the trace is lost.
12. If GitHub refuses because the branch moved, name the new commit and ask again. For a pull request of a merge list, steps 19 and 20 say what follows.

## After the merge

13. Tell Johannes the commit on `main`. The issue that the pull request names with `Closes` closes with the merge; his word covers that.
14. Look at the next run of the checks on `main`. If it fails, tell him at once: two pull requests that passed alone can fail together, and GitHub does not stop that here. Where the commit has the tree its pull request passed `spec` with, that run names the one of the pull request and passes after a minute (ADR-0148); the jobs it skips did not run and do not count, like `risk` in steps 19 and 21.
15. The branch and the worktree are removed by whoever owns them (skill `work-on-issue`, step 17). Do not delete a branch that is not yours without asking (`AGENTS.md` rule 7).

## A merge list and its run

These steps keep `docs/decisions/ADR-0034.md`; the sentences named are its own. Steps 3, 4, 7, 8, 10, 11 and 13 to 15 hold for every pull request of a merge list as for a single one.

16. **Show the list.** Take each pull request that is open, not a draft, has base `main`, and whose checks finished as step 7 reads them on its last commit (sentence 4); of class C only one whose issue is of kind `record` (sentence 5), and never the pull request of a topic package or one that brings entries under `errata` (step 2). Leave out one whose merge would bring onto `main` changes that belong to another pull request that is not merged (open, or closed without merge) and does not stand on the list before it, and one where you cannot tell (sentence 6): look at the base, at commits that two branches share and no merged pull request holds, and at the text of the pull requests. Order: whatever brings another's changes after that one; otherwise kind `tool` and `bug` before the rest, and among equals the smaller number first (sentence 7). Write one message that calls itself "Merge-Liste" and names them in that order, each with number, title, class and last commit and, for class C, its section "For Johannes" as it stands; one named without all of that is not on the list (sentence 2). Under it, a card whose question names the list with the time you showed it ("Soll ich die Merge-Liste von 11:30 UTC mergen?") offers the answer "merge all" (sentence 9). Note that time.
17. **While it is open**, from showing it until he answers "merge all" or asks for a new list: change nothing on it, except that you may take a pull request off it and tell him. Show no other list while it is open or while its run goes on, until your report (step 22). What becomes ready meanwhile waits for the next list (sentence 3).
18. **His word.** "merge all", "merge alle" or "merge alle bereiten", addressed to you as step 3 says; a chosen answer only if it reads "merge all" and stands under a question that names the open list with the time you showed it (sentences 1 and 9). It covers each pull request on the open list with the commit the list names. Without an open list it merges nothing: say so. If he names an order, follow it, except that a pull request that would bring another's changes moves right behind that one, without asking; what he excludes ("merge all außer PR 18") drops out (sentence 8). With his word the list is no longer open, and its run begins.
19. **One after another** (sentence 10). A pull request's turn comes when every one before it is merged or has dropped out; note the time. At its turn, if its merge would bring onto `main` changes that belong to another pull request that is not merged, or if you cannot tell, it drops out (sentence 13). Bring `main` into its branch when it is behind (step 8); its commit may differ from the listed one only by `main` merged in without conflict. A branch begun on a pull request that was just squash-merged gets a conflict where it changes further what that one changed: GitHub refuses, and it drops out (step 20). Merge it (steps 7, 10, 11) only once the checks on the last commit of `main` have finished without error: the jobs of `spec` and, when that commit changed something under `model/` or `.github/workflows/all-platforms.yml`, the four jobs of `all-platforms` (`gh api 'repos/{owner}/{repo}/actions/runs?head_sha=<sha>&per_page=100'` lists the runs of a commit; wait until they are there and completed). Of each job its latest attempt counts here. `risk` is `skipped` on `main` and does not count, and `recheck` restarts runs of pull requests and checks nothing of `main`.
20. **Drops** (sentences 11 to 13). A pull request drops out of the run when, since the list,
    - more than `main` without conflict came into its branch, `main` cannot be merged into it without conflict, or its class or, for class C, its section "For Johannes" changed;
    - a run of a check on its last commit ended with any conclusion other than `success`, such as `failure`, or `cancelled` at the time limit, even if a later attempt passed. Read every attempt with `gh api 'repos/{owner}/{repo}/commits/<head sha>/check-runs?filter=all&per_page=100'`: without `filter=all` GitHub shows only the latest attempt of each job, and `recheck` or anyone may have started a failed one again. A run counts when its `completed_at` lies after the time of the list. A `skipped` check did not run, and a run cancelled because a newer commit came lies on the older commit and does not count; so look before you bring `main` into its branch, which makes a new last commit;
    - it is not merged one hour after its turn came;
    - it is closed, a draft again, or its base is no longer `main`;
    - Johannes takes it out ("18 nicht") or takes his word back ("stopp", "warte");
    - at its turn it would bring changes that belong to another pull request that is not merged, or you cannot tell.

    His word no longer covers a pull request that dropped out, even if its checks pass later; it can go on a later list. Go on with the rest (sentence 14).
21. **`main` fails** (sentence 15). If during the run a run of a check on the last commit of `main` ends with any conclusion other than `success`, even if a later attempt passed, or one hour after that commit came onto `main` not every check that runs there has finished without error, every pull request not yet merged drops out: tell Johannes at once. Read every attempt with `?filter=all` as in step 20; the checks are the jobs named in step 19, a `skipped` one such as `risk` did not run, and `recheck` does not count.
22. **Trace and report** (sentences 14 and 16). Comment and commit message (steps 10 and 11) give his wording as he wrote or chose it, its date and time, and when you showed him the list. If you commented and then did not merge, say so on the pull request. When every pull request of the list is merged or has dropped out, the run ends: name each one that dropped out, with its reason. Only then show a new list.

## Several pull requests together

These steps keep `docs/decisions/ADR-0116.md`; the sentences named are its own. Steps 1 to 6, 10, 13 and 14 hold for each pull request that is brought, steps 7 and 9 for the one that brings them. Step 8 does not hold: if `main` moved, build again (step 25).

23. **Collect** (sentences 2 and 3). Take pull requests that are finished but for the checks on their last commit: what `work-on-issue` steps 9 to 13 ask for has run, the full `check` before the pull request included; the review is worked in, the seal is set, the class is computed, the text is complete. A draft is fine. Each must merge without conflict into `main` and those before it (`git merge-tree --write-tree --name-only <commit> <commit>` lists the files in conflict). One that stands on another comes after it, and never without it; otherwise the smaller number comes first. One with a conflict waits until whoever owns it has resolved it and named the new commit. Before you ask him for the numbers, let all of them pass the checks together, with the last commit of `main` and with what he has decided recorded and sealed (ADR-0189): on the last of the row if it holds all the others, or on a pull request of its own that is only a trial and is closed afterwards. It has to have the base `main` and be no draft before its run begins. The shared pull request with that very tree is then green at once; if one is left out or drops out, everything runs again.
24. **His word comes first,** because the message of each commit gives it (sentence 4). Each pull request is named to him as step 1 says, by you or by the agent that owns it. One card may ask for all, if its answer names every number, such as "merge PR 343, 347 und 349"; say that he can leave one out by writing the others.
25. **Build** a branch on the last commit of `main` with one commit for each. First look at each pull request at GitHub: it is open, its last commit, its class and its section "For Johannes" are those named to him, and he has not taken his word back; otherwise it drops out (sentence 5). The trees come from real merges, so a pull request that stands on another gives no conflict. `<commit>` is the one named to him:

    ```
    git fetch origin main <branch of each pull request>
    git switch --detach origin/main; last=$(git rev-parse HEAD)
    # for each pull request, in order:
    git rev-list --no-merges <commit> --not HEAD   # only its own commits, or it brings another's: leave it out
    git merge --no-edit <commit>                   # a conflict: git merge --abort, leave it out, skip the next line
    last=$(git commit-tree 'HEAD^{tree}' -p "$last" -F <message>)
    # at the end:
    git switch -c merge/<date>-<slug> "$last"
    ```

    The first line of a message is `<title of the pull request> (#<n>)`; then follow what step 10 says, with the commit named to him, and `Closes #<issue>`.
26. Run `python model/spec.py check --no-drivers`, push the branch and open a pull request that is not a draft. Its title begins with `merge:` and names the numbers; its text lists each with commit, class and his words, and says that it brings nothing else.
27. **While it runs,** no agent brings anything else to `main` (sentence 6). Look first at what `known` says in each workflow: a run it names has checked this tree already (ADR-0189). If a check fails, find the pull request it comes from; if several fail only together, take the last of them. Compare also what `risk` says with what each of them named to him. That one drops out, and with it what stands on it (sentence 5): tell Johannes which and why, close the pull request that brings them, and build a new branch and a new pull request without it. His word for one that dropped out goes on only as step 6 says.
28. **Merge** when step 7 holds and, for each pull request that is brought, what you looked at in step 25 still holds. Comment on each as step 10 says, then
    `gh api -X PUT repos/{owner}/{repo}/pulls/<n>/merge -f merge_method=rebase -f sha=<head sha>`.
    GitHub writes the commits anew, with the same messages.
29. Close each pull request that was brought with a comment that names its commit on `main`; it counts as merged (sentence 4). Tell the agents that own them, and tell Johannes.
