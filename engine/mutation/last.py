"""last.py: which run of engine-mutation-nightly.yml over the engine on main was the last that came to its end.

    python engine/mutation/last.py REF [COMMIT RUN KIND]

The workflow asks it (ADR-0205). A run that came to its end leaves an artifact, `engine-mutation-all` if it computed
every fault and `engine-mutation-night` otherwise; the last one is that of the newest state of REF, not the one that
ended last: an older run can be started again after it. At one state a run over every fault counts as the later one.
COMMIT RUN KIND say of a run that has not left its artifact yet what it will leave. It prints `last=` and `kind=`, the
number of the last run and `all` or `night`, and `whole=`, the last run over every fault; each is empty if there is
none.
"""
import json
import os
import subprocess
import sys

KINDS = ('all', 'night')


def said(*command):
    return subprocess.run(command, text=True, stdout=subprocess.PIPE, check=True).stdout


def main(ref, *own):
    ended = {}                        # (commit, kind) -> run
    if own:
        commit, run, kind = own
        ended[commit, kind] = run
    for kind in KINDS:
        there = json.loads(said('gh', 'api', f'repos/{os.environ["GITHUB_REPOSITORY"]}/actions/artifacts'
                                             f'?name=engine-mutation-{kind}&per_page=100'))['artifacts']
        for artifact in sorted(there, key=lambda artifact: artifact['created_at'], reverse=True):
            run = artifact['workflow_run']
            # A pull request from a fork could bring one of that name from a branch it calls main.
            if (not artifact['expired'] and run['head_branch'] == 'main'
                    and run['head_repository_id'] == run['repository_id']):
                ended.setdefault((run['head_sha'], kind), run['id'])
    runs = [(ended[commit, kind], kind) for commit in said('git', 'rev-list', '--first-parent', ref).split()
            for kind in KINDS if (commit, kind) in ended]
    last, kind = runs[0] if runs else ('', '')
    print(f'last={last}\nkind={kind}\nwhole={next((run for run, kind in runs if kind == "all"), "")}')


if __name__ == '__main__':
    main(*sys.argv[1:])
