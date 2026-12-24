"""gen630.py SEED N: programs with the operators with state (#630), half over rasters, half over pools. Scratch."""
import json, os, subprocess, sys, tempfile
seed, n = int(sys.argv[1]), int(sys.argv[2]); here = os.path.dirname(os.path.abspath(__file__)); py = sys.executable
for line in subprocess.run([py, here + '/gen630r.py', str(seed), str(n // 2)], capture_output=True, text=True, check=True).stdout.splitlines():
    p, ticks, size = json.loads(line)
    print(json.dumps(['h', 'x', p, ticks, size, ['values', [], [], []]]))
f = os.path.join(tempfile.mkdtemp(), 'p.txt')
subprocess.run([py, here + '/gen630p.py', str(seed), str(n - n // 2), f], check=True, capture_output=True)
for t in open(f).read().split('\n----\n'):
    head, p = t.split('\n', 1)
    size, ticks = head.split('@')
    print(json.dumps(['h', 'x', p, int(ticks), [int(k) for k in size.split('x')], ['values', [], [], []]]))
