"""gen50.py SEED N: rasters that go on over the ticks: `prev` over them, in chains and in circles, ticks in which nobody
reads one, `every-when` and `reset-when`, records and lists of them, other sizes, values read back; and swaps (#550)."""
import json, random, sys
seed, n = int(sys.argv[1]), int(sys.argv[2]); R = random.Random(seed)
c = R.choice
SIZES = {'A': 'vox 4 3 1', 'B': 'vox 2 2 1', 'C': 'vox 7 1 2'}
KINDS = 'FVIBE'
class G:
    def __init__(s, state):
        s.state = state; s.head = R.randrange(4); s.plan = []; s.at = 0; s.k = 0
        for k in range(R.randrange(3, 8)):
            s.plan.append((f'x{k}', c('AAABC'), c('FFFFFVIBEP')))
    def names(s, z, t, later=False):
        base = {'F': f'f{z}', 'V': f'v{z}', 'I': f'i{z}', 'B': f'b{z}', 'E': f'e{z}'}
        out = [base[t]] if t in base else []
        many = s.plan if later else s.plan[:s.at]
        out += [x for x, z2, t2 in many if (z2, t2) == (z, t)] * 3
        if t == 'F': out += [f'{x}.a' for x, z2, t2 in s.plan[:s.at] if (z2, t2) == (z, 'P')] + [f'{x}.x' for x, z2, t2 in s.plan[:s.at] if (z2, t2) == (z, 'V')]
        return out
    def cond(s): return c(['(= (mod t 2) 0)', '(= (mod t 3) 1)', '(< t 3)', '(< 4 t)', '(= t 5)', '(= (mod t 4) 2)'])
    def old(s, z, t):
        """The one of the tick before."""
        if not s.state: return c(s.names(z, t))
        x = c([x for x in s.names(z, t, True) if '.' not in x] or s.names(z, t))
        first = {'F': f'f{z}', 'V': f'v{z}', 'I': f'i{z}', 'B': f'b{z}', 'E': f'e{z}'}[t]
        return f'(prev {x} {first})'
    def scalar(s):
        if R.random() < .5 or not s.state: return c(['h', '0.5', '2.0', '-1.5', '(float t)', '(float (mod t 3))'])
        z = c('AB'); x = c([x for x in s.names(z, 'F')])
        of = c([f'(sum {x})', f'(mean {x} :else 0.0)', f'(texel {x} (ivec3 1 0 0))'])
        return f'(* 0.1 (readback {of} 1.0{c(["", " :delay 2", " :delay 3"])}))'
    def within(s, of):
        s.head = 2; return of()
    def r(s, z, t, d):
        k = R.randrange(10)
        if d <= 0 or k == 0: return c(s.names(z, t)) if R.random() < .7 else s.old(z, t)
        if k == 1: return f'(if {s.cond()} {s.r(z,t,d-1)} {s.r(z,t,d-1)})'
        if k == 2 and s.state and s.head == 0: return s.within(lambda: f'(every-when {s.cond()} {s.r(z,t,d-1)})')
        if k == 3 and s.state and s.head == 1:
            s.k += 1; u = f'u{s.k}'
            return s.within(lambda: f'(reset-when {s.cond()} (let [{u} {s.step(z,t,u,d-1)}] {u}))')
        if t == 'F' and k < 7:
            x, y = s.r(z, t, d-1), s.r(z, t, d-1) if R.random() < .6 else s.scalar()
            return c([f'(* 0.5 (+ {x} {y}))', f'(- {x} {y})', f'(+ {x} (* 0.25 {y}))', f'(+ {x} (* 0.125 (sum {c(s.names(z,"F"))})))'])
        if t == 'I' and k < 6: return f'(mod (+ {s.r(z,t,d-1)} {c(["t","1",s.r(z,t,d-1)])}) 7)'
        return f'(generate ({SIZES[z]}) (fn [p] {s.body(z, t, d)}))'
    def step(s, z, t, u, d):
        first = {'F': f'f{z}', 'V': f'v{z}', 'I': f'i{z}', 'B': f'b{z}', 'E': f'e{z}'}[t]
        x = f'(texel (prev {u} {first}) p.px)'
        b = {'F': f'(+ (* 0.5 {x}) {s.t(z,"F",0)})', 'I': f'(mod (+ {x} {s.t(z,"I",0)}) 11)', 'V': f'(+ (* 0.5 {x}) {s.t(z,"V",0)})',
             'B': f'(if {x} {s.t(z,"B",0)} (< p.uvw.x h))', 'E': f'(match {x} ((Dead) (Alive)) ((Alive) {s.t(z,"E",0)}))'}[t]
        return f'(generate ({SIZES[z]}) (fn [p] {b}))'
    def t(s, z, t, d):
        """A texel of a raster of this size, or a sample of another one."""
        if t == 'F' and R.random() < .3:
            z2 = c('ABC'); return f'(sample {c(s.names(z2,"F")) if R.random() < .6 else s.old(z2,"F")} p.uvw)'
        x = c(s.names(z, t)) if R.random() < .6 else s.old(z, t)
        return f'(texel {x} p.px)'
    def body(s, z, t, d):
        k = R.randrange(4)
        if k == 0: return f'(if {s.test(z)} {s.body(z,t,d-1) if d > 0 else s.t(z,t,0)} {s.t(z,t,0)})'
        if t == 'F': return c([f'(* 0.5 (+ {s.t(z,t,0)} {s.t(z,t,0)}))', f'(+ {s.t(z,t,0)} (* h p.uvw.x))', f'(float {s.t(z,"I",0)})', f'(let [w {s.t(z,"V",0)}] (- w.x w.y))'])
        if t == 'V': return c([f'(vec2 {s.t(z,"F",0)} h)', f'(* 0.5 {s.t(z,"V",0)})', f'(vec2 p.uvw.y {s.t(z,"F",0)})'])
        if t == 'I': return c([f'(+ {s.t(z,"I",0)} p.px.x)', f'(mod (* t (+ 1 {s.t(z,"I",0)})) 5)'])
        if t == 'B': return s.test(z)
        return f'(match {s.t(z,"E",0)} ((Dead) (if {s.test(z)} (Alive) (Dead))) ((Alive) {s.t(z,"E",0)}))'
    def test(s, z):
        return c([f'(< {s.t(z,"F",0)} {c(["1.0","h","p.uvw.x"])})', s.t(z, 'B', 0), f'(< p.px.x {c(["1","2","(mod t 3)"])})', f'(= {s.t(z,"I",0)} 1)'])
    def bound(s):
        return '\n  '.join(s.one(k) for k in range(len(s.plan)))
    def one(s, k):
        out = []; s.at = k
        for x, z, t in s.plan[k:k+1]:
            if t == 'P':
                of = f'(Two{z} :a {s.r(z,"F",2)} :b {s.r(z,"F",1)})' if False else f'(Two :a {s.r(z,"F",2)} :b {s.r(z,"F",1)})'
                if s.state and R.random() < .5: of = f'(let [o (prev {x} (Two :a f{z} :b f{z}))] (Two :a (* 0.5 (+ o.b {s.r(z,"F",1)})) :b (if {s.cond()} o.a {s.r(z,"F",1)})))'
            else: of = s.r(z, t, R.randrange(1, 4))
            out.append(f'{x} {of}'); s.at += 1
        s.at = len(s.plan); return out[0]
    def main(s):
        z = c('AAB'); F = lambda: c(s.names(z, 'F')[-6:])
        k = R.randrange(9)
        if k < 2: return F()
        if k == 2: return f'(+ {F()} {F()})'
        if k == 3: return f'[{F()} {F()} {s.r(z,"F",1)}]'
        if k == 4: return f'(sum {F()})'
        if k == 5: return f'(for-each [i (range {c([1,2,5])})] (+ {F()} (* (float i) {F()})))'
        if k == 6 and s.state: return f'(for-each [i (range (mod t 4) :max 4)] (let [s (* 0.5 (+ (prev s {F()}) (+ (float i) {F()})))] s))'
        if k == 7: return f'(for-each [e (if {s.cond()} [{F()} {F()}] [{F()}])] (+ e (sum e)))'
        t = c('VIBE'); return c(s.names(z, t)[-6:])
HEAD = '(defenum Cell (Dead) (Alive)) (defrecord Two (a (Volume Float)) (b (Volume Float)))\n(let [t (+ (prev t 0) 1) h (* 0.25 (float t))\n  ' + '\n  '.join(
    f'f{z} (generate ({of}) (fn [p] (+ (* h p.uvw.x) p.uvw.y))) v{z} (generate ({of}) (fn [p] (vec2 p.uvw.x h))) i{z} (generate ({of}) (fn [p] (+ p.px.x (* t p.px.y)))) '
    f'b{z} (generate ({of}) (fn [p] (< p.uvw.x (- h 0.25)))) e{z} (generate ({of}) (fn [p] (if (= (mod (+ p.px.x t) 2) 0) (Dead) (Alive))))' for z, of in SIZES.items())
def text(b, main): return f'{HEAD}\n  ' + '\n  '.join(b) + f']\n  {main})'
for _ in range(n):
    state = R.random() < .75; g = G(state)
    b = [g.one(k) for k in range(len(g.plan))]; m = g.main(); all = text(b, m)
    if not state:
        k = R.randrange(len(b)); two = b[:k] + [g.one(k)] + b[k+1:]
        two = text(two, g.main()) if R.random() < .3 else text(two, m)
        all = f'{all}\n;; === swap {c([2,3])}\n{two}' + (f'\n;; === swap 5\n{all}' if R.random() < .6 else '')
    print(json.dumps(['h', 'x', all, 8, [3, 2], ['values', [], [], []]]))
