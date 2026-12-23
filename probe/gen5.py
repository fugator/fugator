"""Scratch: programs that compute over whole rasters: operators, select, defop, names, sizes; some of them wrong."""
import random, sys
R = random.Random(int(sys.argv[1])); N = int(sys.argv[2]); WRONG = float(sys.argv[3]) if len(sys.argv) > 3 else .03
KEYS = 'aaaaabcv'
class G:
    def __init__(s): s.n = 0; s.defs = []; s.lines = R.random() < .3
    def new(s): s.n += 1; return f'v{s.n}'
    def sp(s): return '\n' if s.lines and R.random() < .15 else ' '
    def call(s, *a): return '(' + s.sp().join(a) + ')'
    # scalars
    def e(s, t, d, env):
        if R.random() < WRONG / 2: t = R.choice('FIB')
        have = [v for v, u in env if u == t]; pl = [v for v, u in env if u == 'P']
        if d <= 0 or R.random() < .2:
            if have and R.random() < .7: return R.choice(have)
            if pl and t == 'F' and R.random() < .7: return f'{pl[-1]}.{"uvw" if s.vol else "uv"}.{R.choice("xy")}'
            if pl and t == 'I' and R.random() < .7: return f'{pl[-1]}.{R.choice(["px","size"])}.{R.choice("xy")}'
            if t == 'F': return R.choice(['0.5', '1.0', '2.0', '-0.25', '0.0', '1.5', '3.0', '1.0', '7.0', '1'])
            if t == 'I': return R.choice(['0', '1', '2', '-3', '5'])
            return R.choice(['true', 'false'])
        k = R.random()
        if k < .12:
            v = s.new(); u = R.choice('FIB'); return s.call('let', f'[{v} {s.e(u, d-1, env)}]', s.e(t, d-1, env + [(v, u)]))
        if k < .25: return s.call('if', s.e('B', d-1, env), s.e(t, d-1, env), s.e(t, d-1, env))
        ds = [f for f in s.defs if f[2] == t]
        if ds and k < .4: return s.dcall(R.choice(ds), lambda u: s.e(u, d-1, env))
        if t == 'F': return s.call(R.choice('+-*/+*'), *[s.e('F', d-1, env) for _ in range(R.choice([2, 2, 2, 3]))])
        if t == 'I': return s.call(R.choice(['+', '-', '*', '/', 'mod']), s.e('I', d-1, env), s.e('I', d-1, env))
        if R.random() < .3: return s.call('not', s.e('B', d-1, env))
        u = R.choice('FFI'); return s.call(R.choice('<<='), s.e(u, d-1, env), s.e(u, d-1, env))
    def dcall(s, f, arg):
        name, ps, _, named = f
        a = [arg(u) for u in ps]
        if named and R.random() < .6: a += [':w', arg(named)]
        if R.random() < WRONG / 2 and a: a.pop()
        return s.call(name, *a)
    # rasters of elements t and size k
    def size(s, k, d, env):
        rs = [v for v, u in env if len(u) == 2 and u[1] == k]
        if rs and R.random() < .4: return s.call('size-of', R.choice(rs))
        if d > 0 and R.random() < .1: return s.call('size-of', s.r(R.choice('FIB'), k, d-1, env))
        return {'a': R.choice(['(rel 1.0)', '(rel 1.0)', '(rel 1.00)']), 'b': '(rel 0.5)', 'c': '(rel k)', 'v': R.choice(['(vox 2 1 2)', '(vox 2 1 2)', '(vox (+ 1 1) 1 2)'])}[k]
    def r(s, t, k, d, env):
        if R.random() < WRONG: t = R.choice('FIB')
        if R.random() < WRONG: k = R.choice(KEYS)
        have = [v for v, u in env if u == t + k]
        if d <= 0 or R.random() < .1:
            if have and R.random() < .9: return R.choice(have)
            v = R.choice(['p', 'o']); size = s.size(k, d, env); s.vol = k == 'v'; return s.call('generate', size, f'(fn [{v}] {s.e(t, 1, [x for x in env if len(x[1]) == 1] + [(v, "P")])})')
        x = R.random()
        def mix(kinds):
            """arguments of these kinds, at least one of them a raster"""
            must = R.randrange(len(kinds))
            return [s.r(u, k, d-1, env) if i == must or R.random() < .45 else s.e(u, d-2, env) for i, u in enumerate(kinds)]
        if x < .12:
            v = s.new(); u = R.choice('FFIB'); r = R.random() < .7
            return s.call('let', f'[{v} {s.r(u, k, d-1, env) if r else s.e(u, d-1, env)}]', s.r(t, k, d-1, env + [(v, u + k if r else u)]))
        if x < .18: return s.call('if', s.e('B', d-1, env), s.r(t, k, d-1, env), s.r(t, k, d-1, env))
        if x < .2: return s.call('prev', *(R.sample(have, 1) if have else ['h']), s.r(t, k, d-1, env))
        if x < .36: return s.call('select', *mix(['B', t, t]))
        ds = [f for f in s.defs if f[2] == t and f[1]]
        if ds and x < .62:
            f = R.choice(ds); a = mix(f[1])
            if f[3] and R.random() < .6: a += [':w', s.r(f[3], k, d-1, env) if R.random() < .3 else s.e(f[3], d-2, env)]
            return s.call(f[0], *a)
        if t == 'F': return s.call(R.choice('+-*/+*'), *mix('F' * R.choice([2, 2, 2, 3])))
        if t == 'I': return s.call(R.choice(['+', '-', '*', '/', 'mod']), *mix('II'))
        if R.random() < .3: return s.call('not', s.r('B', k, d-1, env))
        return s.call(R.choice('<<='), *mix(R.choice('FFI') * 2))
    def program(s):
        out = []
        for i in range(R.choice([0, 1, 2, 2, 3])):
            ps = [R.choice('FFFIB') for _ in range(R.choice([1, 1, 2]))]; t = R.choice('FFIB'); w = R.choice([None, None, None, 'F'])
            names = [('xyz'[j], u) for j, u in enumerate(ps)] + ([('w', w)] if w else [])
            full = dict(F='Float', I='Int', B='Bool'); f = f'd{i}'
            x = R.random()
            if x < .04: body = f'(let [s (prev s {s.e(t, 0, [])})] {s.e(t, 1, names)})'
            elif x < .07: body = f'(if (entered?) {s.e(t, 1, names)} {s.e(t, 1, names)})'
            elif x < .09: body = f'(if (= "a" "b") {s.e(t, 1, names)} {s.e(t, 1, names)})'
            elif x < .11: s.defs.append((f, ps, t, w)); body = s.e(t, 2, names)
            else: body = s.e(t, R.choice([1, 2, 3]), names)
            decl = ' '.join(f'({n} {full[u]})' for n, u in zip('xyz', ps)) + (f' :w (w Float :default 0.5)' if w else '')
            out.append(f'(defop {f} [{decl}] -> {full[t]} {body})')
            if (f, ps, t, w) not in s.defs: s.defs.append((f, ps, t, w))
        env = [('t', 'I'), ('h', 'F'), ('n', 'I'), ('q', 'B')]
        binds = ['t (+ (prev t 0) 1)', f'k {R.choice(["0.5", "0.5", "(if (< t 2) 0.5 0.25)"])}', 'h 0.75', 'n 3', 'q (< t 2)']
        for i in range(R.choice([1, 2, 3])):
            u, key = R.choice('FFIB'), R.choice(KEYS); v = f'r{i}'
            binds.append(f'{v} {s.r(u, key, R.choice([0, 0, 1, 2]), env)}'); env = env + [(v, u + key)]
        k = R.choice(KEYS); d = R.choice([1, 2, 2, 3])
        last = s.r(R.choice('FIB'), k, d, env) if R.random() < .93 else s.call('if', s.r('B', k, d, env), s.e('F', 1, env), s.e('F', 1, env))
        inner = '(let [' + ('\n' if s.lines else ' ').join(binds) + '] ' + last + ')'
        pass
        return '\n'.join(out + [inner])
for _ in range(N):
    sys.stdout.write('4x2\n' + G().program() + '\n----\n')
