"""Scratch: well typed delegates, with places, functions and keywords that calls and bindings give."""
import random, sys
sys.stdout.reconfigure(newline="")
R = random.Random(int(sys.argv[1])); N = int(sys.argv[2])
BIG = '1000000000000000000000.0'
class G:
    n = 0
    def new(s): s.n += 1; return f'v{s.n}'
    def e(s, t, d, env):
        have = [v for v, u in env if u == t]
        if t in 'FI' or t == 'B':
            pl = [v for v, u in env if u == 'P']
        if d <= 0 or R.random() < .15:
            if have and R.random() < .8: return R.choice(have)
            if t == 'F': return R.choice([f'{R.choice(pl)}.uvw.{R.choice("xyz")}', '0.5', '0.0', '-0.0', '1.0', '0.3', BIG])
            if t == 'I': return R.choice([f'{R.choice(pl)}.px.{R.choice("xy")}', f'{R.choice(pl)}.size.x', '0', '1', '2', '-7'])
            if t == 'B': return R.choice(['true', 'false', '(entered?)', 'even'])
            if t == 'P' and have: return R.choice(have)
            if t == 'K': return R.choice([':a', ':b'])
            if t == 'G': v = s.new(); return f'(fn [{v}] {s.e("F", d-1, env + [(v, "F")])})'
        if t in 'FIBK' and R.random() < .1: return f'(prev {dict(F="h", I="n", B="even", K="key")[t]} {s.e(t, d-1, env)})'
        k = R.random()
        if k < .16:
            v = s.new(); u = R.choice('FFIBPGK'); return f'(let [{v} {s.e(u, d-1, env)}] {s.e(t, d-1, env + [(v, u)])})'
        if k < .22: return f'(reset-when {s.e("B", d-1, env)} {s.e(t, d-1, env)})'
        if k < .40:
            # A function called at once through a name, whose body may not read all.
            f = s.new(); ps = [(s.new(), R.choice('FFFIBPGK')) for _ in range(R.choice([1, 2, 2]))]
            names = ' '.join(p for p, _ in ps)
            return f'(let [{f} (fn [{names}] {s.e(t, d-1, env + ps)})] ({f} ' + ' '.join(s.e(u, d-1, env) for _, u in ps) + '))'
        if t in 'FIB' and k < .55: return f'(if {s.e("B", d-1, env)} {s.e(t, d-1, env)} {s.e(t, d-1, env)})'
        g = [v for v, u in env if u == 'G']
        if t == 'F' and g and k < .75: return f'({R.choice(g)} {s.e("F", d-1, env)})'
        if t == 'F':
            if k < .82: return f'(first {s.e("F", d-1, env)} {s.e("F", d-1, env)})'
            return f'({R.choice(["+", "-", "*", "/", "*", "/"])} ' + ' '.join(s.e('F', d-1, env) for _ in range(R.choice([2, 2, 3]))) + ')'
        if t == 'I': return f'({R.choice(["+", "-", "*", "/", "mod"])} {s.e("I", d-1, env)} {s.e("I", d-1, env)})'
        if t == 'B':
            if k < .65: return f'(not {s.e("B", d-1, env)})'
            u = R.choice('FFI'); return f'({R.choice("<=")} {s.e(u, d-1, env)} {s.e(u, d-1, env)})'
        return s.e(t, 0, env)
for _ in range(N):
    g = G(); t = R.choice('FFFIB'); body = g.e(t, R.choice([3, 4, 5]), [('p', 'P'), ('h', 'F'), ('n', 'I'), ('key', 'K'), ('half', 'G')])
    pre = '(defop first [(x Float) (y Float)] -> Float x) ' if '(first' in body else ''
    if 'half' not in body: body = f'(let [w (half 1.0)] {body})'
    outer = '[count (+ (prev count 0) 1) even (= (mod count 2) 0) h (if even 0.25 0.7) n (- 3 count) key (if even :a :b) half (fn [x] (* x 0.5))]'
    sys.stdout.write(f'\x01? 3\n{pre}(let {outer} (generate (vox 3 2 1) (fn [p] {body})))')
