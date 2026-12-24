"""gen603.py SEED N: random programs with rasters over the names of 78-math (#603)."""
import json, random, sys
R = random.Random(int(sys.argv[1])); N = int(sys.argv[2]); WRONG = float(sys.argv[3]) if len(sys.argv) > 3 else 0.0
T = ['F', 'I', 'B', 'V2', 'V3', 'C']
FS = ['0.0', '1.0', '0.5', '2.0', '0.1', '3.7', '0.25', '10.0', '100000000000.0', '0.0000001', '-1.0', '-0.5', '-2.5', 'pi', 'tau', '0.3', '7.0', '1234.5', '-0.0', '6.0', '-3.0',
      '340000000000000000000000000000000000000.0', '0.9999', '88.0', '-100.0', '3.14159']
class G:
    def __init__(s): s.env = {t: [] for t in T}; s.n = 0; s.lets = []
    def lit(s, t):
        if s.env[t] and R.random() < .5: return R.choice(s.env[t])
        if t == 'F': return R.choice(FS) if R.random() < .7 else f'{R.uniform(-4, 4):.{R.randint(1, 4)}f}'
        if t == 'I': return str(R.choice([0, 1, 2, 3, 5, 12, 13, -1, 7, 100, 2147483647]))
        if t == 'B': return R.choice(['true', 'false'])
        if t == 'V2': return f"(vec2 {s.lit('F')} {s.lit('F')})"
        if t == 'V3': return f"(vec3 {s.lit('F')} {s.lit('F')} {s.lit('F')})"
        if t == 'C': return R.choice(['(rgb 0.2 0.5 0.9)', '(rgb 1.0 0.0 0.0)', '(rgb 0.5 0.5 0.5)', f"(rgb {R.random():.2f} {R.random():.2f} {R.random():.2f})", f"(rgba {R.random():.2f} {R.random():.2f} {R.random():.2f} {R.random():.2f})", f"(rgb {s.lit('F')} {s.lit('F')} 0.4)"])
    def fold(s, d):
        first, k = s.e('F', d - 1), R.choice([1, 2, 3, s.lit('I') if R.random() < .1 else 2])
        s.n += 1; a, b = f's{s.n}', f'i{s.n}'
        old = {t: list(v) for t, v in s.env.items()}
        s.env['F'] += [a, a, a]; s.env['I'] += [b]
        x = s.e('F', d - 1); s.env = old
        return f"(fold {first} (range {k}) (fn [{a} {b}] {x}))"
    def e(s, t, d):
        if R.random() < WRONG: t = R.choice(T)
        if d <= 0 or R.random() < .12: return s.lit(t)
        E = lambda t: s.e(t, d - 1)
        def named(head, p):
            o = []
            if R.random() < .6: o.append(f":seed {E('I')}")
            if head == 'fbm' and R.random() < .6: o.append(f":octaves {E('I')}")
            if WRONG and R.random() < WRONG: o.append(R.choice([':seed 1', ':octaves 2', ':foo 1', ':seed', '3']))
            R.shuffle(o); return f"({' '.join([head, p] + o)})"
        c = {
         'F': lambda: R.choice([
            lambda: f"({R.choice(['sin', 'cos', 'tan', 'asin', 'acos', 'atan', 'exp', 'log'])} {E('F')})",
            lambda: f"({R.choice(['atan2', 'pow', 'step'])} {E('F')} {E('F')})",
            lambda: f"(smoothstep {E('F')} {E('F')} {E('F')})",
            lambda: f"(angle-of {E('V2')})", lambda: f"(luma {E('C')})",
            lambda: named('noise2', E('V2')), lambda: named('noise3', E('V3')), lambda: named('fbm', E(R.choice(['V2', 'V3']))),
            lambda: f"({R.choice('+-*')} {E('F')} {E('F')})", lambda: f"(if {E('B')} {E('F')} {E('F')})",
            lambda: s.fold(d), lambda: f"(clamp {E('F')} -1.0 1.0)", lambda: f"(length {E(R.choice(['V2', 'V3']))})",
            ])(),
         'I': lambda: R.choice([lambda: f"(floor-int {E('F')})", lambda: f"(+ {E('I')} {E('I')})", lambda: f"(hash {E('F')} {E('I')})"])(),
         'B': lambda: R.choice([lambda: f"(not= {(x := R.choice(T), E(x))[1]} {E(x)})", lambda: f"(< {E('F')} {E('F')})", lambda: f"(not {E('B')})"])(),
         'V2': lambda: R.choice([lambda: f"(unit-circle {E('F')})", lambda: f"(rotate {E('V2')} {E('F')})", lambda: f"(limit-length {E('V2')} {E('F')})", lambda: f"(vec2 {E('F')} {E('F')})", lambda: f"(* {E('V2')} {E('F')})"])(),
         'V3': lambda: R.choice([lambda: f"(limit-length {E('V3')} {E('F')})", lambda: f"(vec3 {E('V2')} {E('F')})", lambda: f"(+ {E('V3')} {E('V3')})"])(),
         'C': lambda: R.choice([lambda: f"(fade {E('C')} {E('F')})", lambda: f"(shift-hue {E('C')} {E('F')})", lambda: f"(gradient-map {E('F')} {' '.join(E('C') for _ in range(R.choice([2, 2, 3, 4, 5] if not WRONG else [1, 2, 3])))})", lambda: f"(over {E('C')} {E('C')})", lambda: f"(rgb {E('F')} {E('F')} {E('F')})"])(),
        }[t]
        if WRONG and R.random() < WRONG:
            r = c()
            return R.choice([r, r[:-1] + ' ' + s.lit(R.choice(T)) + ')', '_', '(foo 1)', r])
        return c()
def body(t, d, pre={}):
    g = G()
    for k, v in pre.items(): g.env[k] += v
    if R.random() < .5:
        x = R.choice(T); g.lets.append(f"v {g.e(x, d - 1)}"); g.env[x].append('v')
    r = g.e(t, d)
    return f"(let [{' '.join(g.lets)}] {r})" if g.lets else r
out = []
while len(out) < N:
    k = R.random()
    if k < .45: p = body(R.choice(T), R.choice([1, 2, 2, 3]))
    elif k < .55:
        t = R.choice(T)
        p = f"(for-each [x [{' '.join(R.choice(FS) for _ in range(R.randint(2, 4)))}]] {body(t, 2, {'F': ['x', 'x', 'x']})})"
    elif k < .75:   # in a body on the GPU
        t = R.choice(['F', 'C', 'F', 'C', 'B', 'I', 'V2'])
        p = f"(generate (rel 1.0) (fn [p] {body(t, R.choice([1, 2, 3]), {'V2': ['p.uv', 'p.uv', '(* p.uv 5.0)'], 'F': ['p.uv.x', 'p.uv.y'], 'I': ['p.px.x']})}))"
    elif k < .9:    # lifted
        a, b = R.choice(['F', 'C']), 'F'
        pre = {'F': [], 'C': [], 'V2': []}
        b1 = {'F': body('F', 1, {'F': ['p.uv.x', 'p.uv.y']}), 'C': '(rgb p.uv.x p.uv.y 0.5)', 'V2': 'p.uv'}
        x = R.choice(['F', 'C', 'V2']); pre[x].append('r')
        p = f"(let [r (generate (rel 1.0) (fn [p] {b1[x]}))] {body(R.choice(['F', 'C', 'V2']), R.choice([1, 2, 2]), pre)})"
    else:
        img = R.choice(['(generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y 0.5)))', f"(fill (rel 1.0) {body('C', 1)})", '(generate (rel 1.0) (fn [p] (fade (rgb p.uv.x 1.0 0.3) p.uv.y)))'])
        o = f" :scale {body('F', R.choice([0, 1]))}" if R.random() < .6 else ''
        if WRONG and R.random() < WRONG * 3: o = R.choice([' :seed 1', ' 3.0', ' :scale', ' :scale 1'])
        if WRONG and R.random() < WRONG: img = body(R.choice(T), 1)
        p = f"(paper-grain {img} {body('F', 1)}{o})"
        if R.random() < .3: p = f"(|> {img} (paper-grain {body('F', 1)}{o}))"
        if WRONG and R.random() < WRONG * 2: p = f"(generate (rel 1.0) (fn [p] {p}))"
        if R.random() < .3: p = f"(let [g {p}] (luma g))"
    if 'generate' not in p and 'grain' not in p and 'fill' not in p: continue
    out.append(json.dumps(['h', 'x', p, 2, R.choice([[5, 3], [4, 4], [7, 5]]), ['values', [], [], []]]))
print('\n'.join(out))
