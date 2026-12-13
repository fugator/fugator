"""PROBE ONLY (issue #169), not for merging: one spawned process judges every n-th small program.

Started by model/drivers/small.py with the start method 'spawn', the only one Windows has: the process loads the
vault itself, wraps the guarantees in its own counters and sends back what run() of small.py adds up.
"""
import itertools
import runpy
import time
import types
from pathlib import Path


def work(k, n, root, limit, conn):
    t0 = time.perf_counter()
    import spec as tool
    spec = tool.Spec(str(Path(root) / 'docs'), ())
    spec.load()
    api = types.SimpleNamespace(**spec.ns, SMALL=spec.small(), SMALL_TOP=spec.small_top(), CORPUS=tool.CORPUS,
                                EXPECTS=spec.expectations())
    cases = {}
    guarantees = dict(spec.ns.get('GUARANTEES', {}))

    def counted(ident, about, holds):
        def check(*case):
            cases[ident][0] += 1
            result = holds(*case)
            if result is None and about == 'program':
                cases[ident][2] += 1
                return True
            if not result:
                cases[ident][1] += 1
            return result
        return check

    for ident, (about, holds) in guarantees.items():
        cases[ident] = [0, 0, 0]
        guarantees[ident] = (about, counted(ident, about, holds))
    api.GUARANTEES = guarantees
    driver = runpy.run_path(str(Path(root) / 'model' / 'drivers' / 'small.py'))
    loaded = time.perf_counter() - t0
    programs = enumerate(driver['all_programs'](api))
    if limit:
        programs = itertools.islice(programs, limit)
    mine = ((i, p) for i, p in programs if i % n == k)
    result = driver['_examine'](api, mine)
    conn.send((result, cases, loaded, time.perf_counter() - t0))
    conn.close()
