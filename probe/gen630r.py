"""gen_r.py SEED N: smooth and the curves over rasters, in branches, resets, operators and swaps; one JSON line [text, ticks, size]."""
import random, sys, json
R = random.Random(int(sys.argv[1])); N = int(sys.argv[2])
def f(d=1):
    c = ['0.0', '-0.0', '1.0', '0.5', 'p.uv.x', 'p.uv.y', '(float t)', '(float p.px.x)', '3.0', '(* (float t) p.uv.x)', '(* p.uv.x -0.0)', '(if (< t 3) 0.5 p.uv.x)', '(if (< p.px.x (mod t 2)) -0.0 0.0)', '100000.0', '0.1']
    return R.choice(c) if d <= 0 or R.random() < .7 else f'({R.choice("+*-")} {f(d - 1)} {f(d - 1)})'
def el(k): return f() if k == 'F' else f'(vec{k[1]} {" ".join(f(0) for _ in range(int(k[1])))})'
def t(): return R.choice(['0.0', '0.1', '0.02', '0.05', '-1.0', '0.016666668', '(* 0.05 (float t))', '(if (= (mod t 2) 0) 0.0 0.1)', '1.0', '(seconds tick-dt)', '1000.0'])
def b(): return R.choice(['(= t 2)', '(< t 3)', '(= (mod t 2) 0)', '(< 2 t)', 'false', 'true'])
def r(k, d):
    x = R.random()
    if d <= 0 or x < .15: return f'(generate (rel 1.0) (fn [p] {el(k)}))'
    if x < .5: return f'(smooth {r(k, d - 1)} {t()})'
    if x < .6 and k == 'F': return f'(ease-{R.choice(["in", "out", "in-out"])} {r(k, d - 1)})'
    if x < .68: return f'(if {b()} {r(k, d - 1)} {r(k, d - 1)})'
    if x < .74: return f'(reset-when {b()} {r(k, d - 1)})'
    if x < .8: return f'(every-when {b()} {r(k, d - 1)})'
    if x < .86: return f'({R.choice("+*-")} {r(k, d - 1)} {r(k, d - 1) if R.random() < .5 else R.choice(["0.5", "2.0"]) if k == "F" else r(k, d - 1)})'
    if x < .92: s = R.randint(1, 99); return f'(let [z{s} {r(k, d - 1)}] (prev z{s} {r(k, 0)}))'
    if x < .96: return f'(o{k} {r(k, d - 1)})'
    return f'(let [y {r(k, d - 1)}] (smooth y {t()}))'
def program():
    k = R.choice(['F', 'F', 'F', 'V2', 'V3', 'V4']); x = r(k, R.randint(1, 4))
    if 'smooth' not in x and 'ease' not in x: return program()
    T = 'Float' if k == 'F' else 'Vec' + k[1]
    pre = f'(defop o{k} [(a (Raster2D {T}))] -> (Raster2D {T}) (smooth a 0.04))\n' if f'(o{k} ' in x else ''
    if R.random() < .2: x = R.choice([f'(sum {x})', f'(sample {x} (vec2 0.5 0.5))', f'(texel {x} (ivec2 0 0))'])
    if R.random() < .06 and k == 'F': x = R.choice([f'(changed? {x})', f'(debounce {x} 0.1)', f'(history {x} :depth 2)', f'(smooth 1.0 {x})', f'(smooth {x} 0.1 1)', f'(rising (< 0.5 {x}))', f'(time-true (< 0.5 {x}))'])
    p = f'{pre}(let [t (+ (prev t 0) 1)]\n  {x})'
    return [p, R.choice([4, 5]), R.choice([[2, 1], [3, 2], [1, 1], [2, 2]])]
seen = set()
while len(seen) < N:
    q = json.dumps(program())
    if q not in seen: seen.add(q); print(q)
