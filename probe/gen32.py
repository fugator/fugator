"""gen30.py SEED N: delegates whose loops keep rasters, times and records with them; lists from outside whose elements
hold rasters, lists, times and texts; and lists beside one that a filter in the body leaves (#517)."""
import json, random, sys
seed, n = int(sys.argv[1]), int(sys.argv[2]); R = random.Random(seed)
c = R.choice
class G:
    def __init__(s): s.k = 0; s.loops = 0
    def name(s, b='v'): s.k += 1; return f'{b}{s.k}'
    def f(s, d, env):
        vs = [x for x, t in env if t == 'F']
        if d <= 0 or R.random() < .15:
            return c(vs + ['h', 'p.uvw.x', '0.5', '2.0', '(float t)', '(float p.px.x)', 'e1.x'])
        k = R.randrange(20)
        if k == 17: return f'(/ 1.0 {s.f(d-1,env)})'
        if k == 18: return f'(first-of {s.r(d-1,env)} p.px)'
        if k == 19: return f'(let [w q2 u (if {s.b(d-1,env)} g1 g2)] (+ u.x (texel {c(["w.x","u.v.y","u.v.x","g1.v.x"])} p.px)))'
        if k < 2: return f'({c(["+","-","*"])} {s.f(d-1,env)} {s.f(d-1,env)})'
        if k == 2: return f'(if {s.b(d-1,env)} {s.f(d-1,env)} {s.f(d-1,env)})'
        if k in (3, 4): return f'(texel {s.r(d-1,env)} {c(["p.px","(vec3 0 0 0)","p.px"]) if False else "p.px"})'
        if k in (5, 6): return f'(seconds {s.t(d-1,env)})'
        if k in (7, 8): return f'{s.e(d-1,env)}' if False else s.let(d, env, 'E', lambda v: f'(+ {v}.x (texel {v}.r p.px))')
        if k == 9: return s.let(d, env, 'E', lambda v: f'(if (= {v}.d {c(["d1","d2","e1.d"])}) {v}.x {s.f(d-2,env)})')
        if k in (10, 11, 12): return s.each(d, env)
        if k == 13: return s.vec(d, env)
        if k == 14: return s.loop(d, env, 'F')
        if k == 15: return f'(float {s.i(d-1,env)})'
        v = s.name(); return f'(let [{v} {s.f(d-1,env)}] {s.f(d-1,env+[(v,"F")])})'
    def let(s, d, env, ty, use):
        v = s.name(); return f'(let [{v} {s.of(ty,d-1,env)}] {use(v)})'
    def i(s, d, env):
        vs = [x for x, t in env if t == 'I']
        if d <= 0 or R.random() < .4: return c(vs * 2 + ['p.px.x', 't', '1', '2', '0', 'p.px.y'])
        k = R.randrange(4)
        if k == 0: return f'(+ {s.i(d-1,env)} {s.i(d-1,env)})'
        if k == 1: return f'(mod {s.i(d-1,env)} {c([2,3])})'
        if k == 2: return f'(if {s.b(d-1,env)} {s.i(d-1,env)} {s.i(d-1,env)})'
        return f'(count {s.lst(d-1,env)[0]})'
    def b(s, d, env):
        k = R.randrange(5)
        if k == 0: return f'(< {s.f(d-1,env)} {s.f(d-1,env)})'
        if k == 1 and d > 0: return f'(< {s.t(d-1,env)} {s.t(d-1,env)})'
        if k == 2 and d > 0: return f'(= {s.t(d-1,env)} {s.t(d-1,env)})'
        return f'({c(["<","="])} {s.i(d-1,env)} {s.i(d-1,env)})'
    def loop(s, d, env, ty):
        a, i = s.name('a'), s.name('i')
        n = c(['1', '2', '3', 'p.px.x', '(mod t 3)', '(mod (+ t p.px.x) 3)'])
        m = '' if n in '123' else ' :max 3'
        body = s.of(ty, d-1, env + [(a, ty), (a, ty), (i, 'I')])
        return f'(iterate {s.of(ty,d-1,env)} {n} (fn [{a} {i}] {body}){m})'
    def of(s, ty, d, env): return {'F': s.f, 'R': s.r, 'T': s.t, 'E': s.e, 'I': s.i}[ty](d, env)
    def r(s, d, env):
        vs = [x for x, t in env if t == 'R'] + [x + '.r' for x, t in env if t == 'E']
        if d <= 0 or R.random() < .3: return c(vs * 2 + ['r1', 'r2', 'r3', 'e1.r', 'q.y'])
        k = R.randrange(7)
        if k == 0: return f'(if {s.b(d-1,env)} {s.r(d-1,env)} {s.r(d-1,env)})'
        if k == 4: return f'(prev {c(["r1","r3","e1.r","q.y","e2.r"])} {s.r(d-1,env)})'
        if k == 5: a, x = s.name('a'), s.name('x'); return f'(fold {s.r(d-1,env)} {c(["(bounded rs 3)","(bounded (prev rs rs) 3)"])} (fn [{a} {x}] {s.r(d-1,env+[(a,"R"),(x,"R"),(x,"R")])}))'
        if k == 6: a, x = s.name('a'), s.name('x'); return f'(fold {s.r(d-1,env)} (for-each [{x} fs] {s.f(d-1,env+[(x,"F")])}) (fn [{a} {x}] {s.r(d-1,env+[(a,"R"),(x,"F")])}))'
        if k == 1: return s.let(d, env, 'E', lambda v: f'{v}.r')
        return s.loop(d, env, 'R')
    def t(s, d, env):
        vs = [x for x, t in env if t == 'T'] + [x + '.d' for x, t in env if t == 'E']
        if d <= 0 or R.random() < .3: return c(vs * 2 + ['d1', 'd2', 'e1.d', '(seconds 0.25)'])
        k = R.randrange(6)
        if k == 5: return f'(prev {c(["d1","d2","e1.d"])} {s.t(d-1,env)})'
        if k == 0: return f'(if {s.b(d-1,env)} {s.t(d-1,env)} {s.t(d-1,env)})'
        if k == 1: return f'({c(["+","-"])} {s.t(0,env)} {s.t(0,env)})'
        if k == 2: return f'(* 2 {s.t(0,env)})'
        return s.loop(d, env, 'T')
    def e(s, d, env):
        vs = [x for x, t in env if t == 'E']
        if d <= 0 or R.random() < .2: return c(vs * 2 + ['e1', 'e2'])
        k = R.randrange(7)
        if k == 6: return f'(prev {c(["e1","e2"])} {s.e(d-1,env)})'
        if k == 0: return f'(if {s.b(d-1,env)} {s.e(d-1,env)} {s.e(d-1,env)})'
        if k == 1: return f'(E :r {s.r(d-1,env)} :d {s.t(d-1,env)} :x {s.f(d-1,env)})'
        if k == 2: return f'(with {s.e(d-1,env)} :{c(["x "+s.f(d-1,env), "d "+s.t(d-1,env), "r "+s.r(d-1,env)])})'
        return s.loop(d, env, 'E')
    def lst(s, d, env, gaps=None):
        """a list and the type of its elements"""
        if gaps is None: gaps = R.random() < .4
        if gaps:
            l, ty = s.lst(0, env, False); v = s.name('x')
            cond = s.b(1, env + [(v, ty)])
            return f'(bounded (filter {l} (fn [{v}] {cond})) {c([2,3,4])})', ty
        return c([('(range 3)', 'I'), ('fs', 'F'), ('fs', 'F'), ('(bounded es 3)', 'E'), ('(bounded es 2)', 'E'),
                  ('(bounded rs 3)', 'R'), ('(bounded ll 3)', 'L'), ('(bounded vs 3)', 'V'), ('is', 'I')])
    def each(s, d, env):
        many = c([1, 2, 2, 3, 3]); g = R.randrange(many) if R.random() < .7 else -1
        heads, inner = [], list(env)
        for k in range(many):
            l, ty = s.lst(d-1, env, k == g); v = s.name('x')
            heads.append(f'{v} {l}'); inner.append((v, ty))
            if ty in 'FIRE': inner.append((v, ty))
        opt = ''
        if R.random() < .5 and many > 1 and g < 1: opt = ' :wrap true'
        if R.random() < .4: v = s.name('i'); opt += f' :index {v}'; inner.append((v, 'I'))
        extra = [f'(sum (bounded {v} 3))' for v, ty in inner if ty == 'L'] + [f'(- {v}.x {v}.y)' for v, ty in inner if ty == 'V']
        body = s.f(d-2, inner)
        for x in extra: body = f'(+ {body} (* 0.5 {x if x.startswith("(-") else f"(float {x})"}))'
        fe = f'(for-each [{" ".join(heads)}{opt}] {body})'
        k = R.randrange(5)
        if k == 0: return f'(mean {fe} :else {s.f(0,env)})'
        if k == 1: a, x = s.name('a'), s.name('y'); return f'(fold {s.f(0,env)} {fe} (fn [{a} {x}] (+ (* 0.5 {a}) {x})))'
        if k == 2: return f'(max-of {fe} :else {s.f(0,env)})'
        return f'(sum {fe})'
    def vec(s, d, env):
        v, x = s.name('w'), s.name('x')
        l = c(['(bounded vs 3)', f'(bounded (filter (bounded vs 3) (fn [z] (< z.x {s.f(0,env)}))) 3)'])
        agg = c([f'(sum (for-each [{x} {l}] (* {x} {s.f(d-2,env)})))', f'(mean {l} :else (vec2 {s.f(0,env)} 1.0))'])
        return f'(let [{v} {agg}] (- (* 2.0 {v}.x) {v}.y))'
HEAD = '''(defop first-of [(r (Volume Float)) (q IVec3)] -> Float (if (= q.x 1) (texel r q) 0.5))
(defrecord G (v (Volume Vec2)) (x Float))
(defrecord E (r (Volume Float)) (d Duration) (x Float))
(let [t (+ (prev t 0) 1) h (* 0.25 (float t))
  r1 (generate (vox 3 1 1) (fn [p] (+ h p.uvw.x))) r2 (generate (vox 2 2 1) (fn [p] (float (- p.px.x t))))
  r3 (if (= (mod t 2) 0) r1 r2) q (generate (vox 2 1 1) (fn [p] (vec2 h p.uvw.x)))
  d1 (seconds 0.05) d2 (if (= (mod t 3) 0) d1 (seconds 0.1))
  e1 (E :r r3 :d d2 :x h) e2 (E :r q.x :d d1 :x 0.75)
  es (if (= (mod t 2) 0) [e1 e2] (if (= (mod t 3) 0) (list E) [e2 e1 e2]))
  rs (if (= (mod t 2) 0) [r1 r2 r1] (if (= (mod t 3) 0) (list (Volume Float)) [r3]))
  ll (if (= (mod t 2) 0) [[1 2] [t] [t 5 6]] [[7]]) vs (if (= (mod t 2) 0) [(vec2 h 2.0) (vec2 -1.0 0.25)] [(vec2 3.0 h)])
  q2 (generate (vox 3 2 1) (fn [p] (vec2 p.uvw.x h))) g1 (G :v q :x 1.0) g2 (G :v q2 :x h)
  fs [0.5 h 2.0 1.5] is [3 t 1]]
  (generate (vox %d 2 1) (fn [p] %s)))'''
for _ in range(n):
    while True:
        g = G(); body = g.f(c([3, 4, 5]), [])
        if 60 < len(body) < 1500: break
    print(json.dumps(['h', 'x', HEAD % (c([2, 3, 4]), body), c([2, 3, 4, 7]), [3, 2], ['values', [], [], []]]))
