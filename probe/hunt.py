"""hunt.py COMPARE GEN SEED N: programs at which the shader compiler of this system breaks down, each made as small as
it gets; and those with other bits. Scratch."""
import json, re, subprocess, sys, tempfile, os, time

compare, gen, seed, n = sys.argv[1:5]
begun = time.time()

def run(texts):
    with tempfile.NamedTemporaryFile('w', suffix='.jsonl', delete=False, encoding='utf-8') as f:
        for t in texts:
            f.write((t if t.startswith('["h"') else json.dumps(['h', 'x', t, 2, [3, 2], ['values', [], [], []]])) + '\n')
    done = subprocess.run([compare, f.name], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=600)
    os.unlink(f.name)
    return done.returncode, done.stdout + done.stderr

def breaks(text):
    code, out = run([text])
    return code > 2 and 'Internal Compiler Error' in out

def parse(t):
    toks = re.findall(r'[()\[\]]|[^\s()\[\]]+', t)
    def go(i):
        if toks[i] in '([':
            out, close = [toks[i]], {'(': ')', '[': ']'}[toks[i]]
            i += 1
            while toks[i] != close:
                x, i = go(i)
                out.append(x)
            return out, i + 1
        return toks[i], i + 1
    return go(0)[0]

def show(x):
    if isinstance(x, str):
        return x
    return x[0] + ' '.join(map(show, x[1:])) + {'(': ')', '[': ']'}[x[0]]

def smaller(x):
    """Every tree with one part put in the place of the whole of it, or an argument less."""
    if isinstance(x, str):
        return
    if x[0] == '(' and len(x) > 2:
        for part in x[2:]:
            yield part
        if x[1] in ('+', '*', '/', '-', 'min', 'max') and len(x) > 4:
            for k in range(2, len(x)):
                yield x[:k] + x[k + 1:]
    for k in range(1, len(x)):
        for part in smaller(x[k]):
            yield x[:k] + [part] + x[k + 1:]

lines = subprocess.run([sys.executable, gen, seed, n], capture_output=True, text=True).stdout.splitlines()
texts = lines
found, other, rasters = [], 0, 0
def search(part):
    global other, rasters
    code, out = run(part)
    if code <= 2:
        rasters += int(re.search(r'(\d+) rasters, \d+ texels compared', out).group(1))
        if ', 0 with other bits' not in out:
            other += 1
            print('OTHER', out[:3000])
        return
    if len(part) == 1:
        found.append(part[0])
        why = re.search(r'error X.*', out)
        print('BREAKS', why and why.group(0)[:200], out[-600:], '\n  ', part[0], flush=True)
        return
    half = len(part) // 2
    search(part[:half]); search(part[half:])
for k in range(0, len(texts), 14):
    at = time.time()
    search(texts[k:k + 14])
    if time.time() - at > 30:
        print(f'  {time.time() - at:.0f} s', flush=True)
print(f'seed {seed}: {len(texts)} programs, {rasters} rasters compared, {len(found)} break the compiler, {other} parts with other bits')
for text in found[:4]:
    if '=== swap' in text:
        continue
    tree = parse(json.loads(text)[2])
    going = True
    while going and time.time() - begun < 900:
        going = False
        for less in smaller(tree):
            if isinstance(less, str) or len(show(less)) >= len(show(tree)):
                continue
            if 'generate' in show(less) and breaks(show(less)):
                tree, going = less, True
                break
    print('SMALL', show(tree), flush=True)
sys.exit(1 if found or other else 0)
