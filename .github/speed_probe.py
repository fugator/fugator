"""Times the examples and a fixed sample of small programs (two passes, so that a JIT can warm up)."""
import os, sys, time, random, runpy, platform
sys.path.insert(0, 'model')
import spec as S
t = time.perf_counter(); sp = S.Spec('docs'); sp.load(); r = sp.run_examples(); te = time.perf_counter() - t
ok = sum(1 for x in r if x[2] in ('ok', 'no expectation'))
api = sp.api(); d = runpy.run_path('model/drivers/small.py')
progs = list(d['all_programs'](api)); random.seed(1)
items = [(i, a, b) for i, (a, b) in random.sample(list(enumerate(progs)), 3000)]
passes = []
for _ in range(3):
    t = time.perf_counter(); counts, q, f = d['examine'](api, items); passes.append(time.perf_counter() - t)
jit = getattr(sys, '_jit', None)
print(f"{platform.python_implementation()} {platform.python_version()} JIT={jit.is_enabled() if jit else '-'} "
      f"PYTHON_JIT={os.environ.get('PYTHON_JIT')}: examples {te:.1f} s ({ok} of {len(r)} pass), "
      f"3000 small programs {' / '.join(f'{p:.1f}' for p in passes)} s, {counts}, {len(f)} found, {len(progs)} programs")
