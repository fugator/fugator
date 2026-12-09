#!/usr/bin/env python3
"""fuga_check.py: Machbarkeitsprobe "Regeln als ausfuehrbare Pruefung".

Kein Teil der Engine und kein Entwurf fuer `check`. Die Probe zeigt, wie weit man
mit drei Schritten kommt:

  1. Lesen       S-Ausdruecke, dazu die Umschreibung von `|>` (K2).
  2. Fakten      Ein Durchgang ueber den Baum sammelt, was die Regeln brauchen:
                 Bindungen, Zellen (`prev`), Aufrufe, `for-each`, Delegates, Islands,
                 und die *Art* jedes Werts (Raster, GpuValue, Pool, Liste, Events, Seq).
  3. Regeln      Jede Regel ist eine kleine Funktion ueber den Fakten und traegt den
                 Code aus `fehler/README.md` und die Quelle aus `kern.md`.

Aufruf:
  python3 fuga_check.py <korpus-ordner> [--json datei]
"""
import json
import re
import sys
from pathlib import Path

# ----------------------------------------------------------------------------
# 1 Lesen
# ----------------------------------------------------------------------------

TOKEN = re.compile(r'''\s+|;[^\n]*|"(?:\\.|[^"\\])*"|[()\[\]{}]|[^\s()\[\]{}";]+''')
CLOSE = {'(': ')', '[': ']', '{': '}'}


class Atom:
    __slots__ = ('t', 'line')

    def __init__(self, t, line):
        self.t, self.line = t, line

    def __repr__(self):
        return self.t


class Lst:
    __slots__ = ('br', 'items', 'line')

    def __init__(self, br, items, line):
        self.br, self.items, self.line = br, items, line

    def __repr__(self):
        return self.br + ' '.join(map(repr, self.items)) + CLOSE[self.br]


def read_all(text):
    stack, top, line = [], [], 1
    for m in TOKEN.finditer(text):
        t = m.group(0)
        here = line
        line += t.count('\n')
        if t.isspace() or t.startswith(';'):
            continue
        if t in CLOSE:
            stack.append(Lst(t, [], here))
        elif t in CLOSE.values():
            if not stack:
                raise SyntaxError(f'Zeile {here}: schliessende Klammer ohne oeffnende')
            done = stack.pop()
            if CLOSE[done.br] != t:
                raise SyntaxError(f'Zeile {here}: {done.br} von Zeile {done.line} endet mit {t}')
            (stack[-1].items if stack else top).append(done)
        else:
            (stack[-1].items if stack else top).append(Atom(t, here))
    if stack:
        raise SyntaxError(f'Klammer von Zeile {stack[-1].line} wird nicht geschlossen')
    return top


def is_atom(x): return isinstance(x, Atom)
def is_kw(x): return is_atom(x) and x.t.startswith(':') and len(x.t) > 1
def is_str(x): return is_atom(x) and x.t.startswith('"')
def is_num(x): return is_atom(x) and re.fullmatch(r'[-+]?(\d+\.?\d*|\.\d+)([a-z%]*)', x.t) is not None
def is_sym(x): return is_atom(x) and not is_kw(x) and not is_str(x) and not is_num(x)
def is_call(x, head=None):
    return (isinstance(x, Lst) and x.br == '(' and x.items and is_atom(x.items[0])
            and (head is None or x.items[0].t == head))
def head_of(x): return x.items[0].t if is_call(x) else None
def text(x): return repr(x)


def desugar(x):
    """K2: `(|> a (f b))` ist `(f a b)`; `(|> xs (for-each [x] k))` ist `(for-each [x xs] k)`."""
    if is_atom(x):
        return x
    items = [desugar(i) for i in x.items]
    if x.br == '(' and items and is_atom(items[0]) and items[0].t == '|>' and len(items) >= 2:
        acc = items[1]
        for step in items[2:]:
            if is_call(step, 'for-each') and len(step.items) > 1 and isinstance(step.items[1], Lst):
                vec = step.items[1].items
                pos = 1 if vec else 0          # hinter den ersten Namen
                newvec = Lst('[', vec[:pos] + [acc] + vec[pos:], step.items[1].line)
                acc = Lst('(', [step.items[0], newvec] + step.items[2:], step.line)
            elif is_call(step):
                acc = Lst('(', [step.items[0], acc] + step.items[1:], step.line)
            else:
                acc = Lst('(', [step, acc], getattr(step, 'line', x.line))
        return acc
    return Lst(x.br, items, x.line)


# ----------------------------------------------------------------------------
# 2 Fakten
# ----------------------------------------------------------------------------
# Art eines Werts (kern.md 5.1, 6.1, 6.2):
#   ('raster', groesse|None)  ('gpuval',)  ('pool', 'gpu'|'cpu', T)
#   ('list', T)  ('events', T)  ('seq', T)  ('cpu', T|None)  ('fn',)  ('kw', text)  ('unk',)

UNK = ('unk',)
CPU = ('cpu', None)
TEXEL_TYPES = {'Float', 'Int', 'Bool', 'Vec2', 'Vec3', 'Vec4', 'Color'}
VARIABLE_SIZE = {'Curve', 'List', 'String', 'Mesh', 'Map', 'Text', 'Geometry'}
KEY_OK = {'Int', 'String', 'Id', 'StrokeId'}

# Rechenzeichen und Mathematik: Texel-Operatoren, werden ueber Raster geliftet (E9 Regel 7).
TEXEL_OPS = set('''+ - * / = > < >= <= and or not min max abs mod sin cos tan exp fract round floor
ceil clamp mix lerp smoothstep step length normalize distance dot pow sqrt sign vec2 vec3 vec4 rgb
rgba hsv'''.split())

# Formen, die eine Zelle anlegen oder nur laufen, wenn eine Bedingung gilt (kern.md 1.1, 3.1).
STATE_FORMS = {'prev', 'every-when', 'hold-when', 'every'}

# Was es nicht gibt (kern.md 1.5).
GIBT_ES_NICHT = {
    'state': 'prev (E1)', 'reduce': 'fold oder Aggregat (E2)', 'scan': 'iterate-all (E10)',
    'lifecycle': '(when (entered?) …), falling, removed, retain (E7, E3)',
    'defprocess': 'defop; Form von Ablaeufen offen (W3, NI)', 'defsignal': 'Signal oder Trigger (W6)',
    'switch': 'match oder xfade (K3)', 'repeat': 'iterate oder for-each ueber (range n) (K3)',
    'loop': 'iterate-until mit :max (K3)', 'yield': 'der Wert des Koerpers (K3)',
    'defactor': 'Deklaration und Island (W5)', 'defstream': 'Deklaration (W5)',
    'defmessages': 'Deklaration (W5)', 'defbehaviour': 'Deklaration (W5)',
    'defsupervisor': 'Deklaration (W5)', 'defgenerator': 'Deklaration (W5)',
}

# ---- Annahmen ueber die Bibliothek ----------------------------------------------------------
# Keine dieser Signaturen steht im Repo. Ohne sie sind die Regeln zu "hat Zustand", Lifting,
# Groessen und GPU nicht entscheidbar. Die Tabelle ist deshalb selbst ein Befund (Bericht, Teil 4).
LIB_STATE = set('''smooth shimmer trails retain rising falling changed? became? time-true first?
age added removed delay history feedback slew onset-detect nachleuchten'''.split())
LIB_RASTER_SOURCE = set('''noise2 noise3 fill generate draw draw-points draw-strokes draw-stroke
draw-instances draw-lines draw-text stack over video camera paper-grain'''.split())
LIB_RASTER_FILTER = set('''blur bloom trails shimmer hud tonemap resize shift-hue fade
gradient-map mips feedback nachleuchten'''.split())
LIB_AGGREGATE = set('sum mean count any all min-of max-of'.split())
LIB_SEQ = set('range neighbours bounded'.split())
LIB_KEEP_FIRST = set('append filter with remove-where update-where merge sort-by take'.split())
GPU_DELEGATE_OWNER = lambda h: h == 'generate' or h.startswith('draw')


def type_kind(t):
    """Typausdruck -> Art."""
    if is_atom(t):
        return ('cpu', t.t)
    h = head_of(t)
    arg = t.items[1].t if len(t.items) > 1 and is_atom(t.items[1]) else None
    if h in ('Texture', 'Volume'):
        return ('raster', None)
    if h == 'GpuValue':
        return ('gpuval',)
    if h == 'List':
        return ('list', arg)
    if h == 'Events':
        return ('events', arg)
    if h == 'Seq':
        return ('seq', arg)
    if h == 'Pool':
        return ('pool', 'gpu', arg)
    return ('cpu', h)


def elem_of(kind):
    if kind[0] in ('list', 'events', 'seq'):
        return kind[1]
    if kind[0] == 'pool':
        return kind[2]
    return None


class Binding:
    def __init__(self, name, line, kind=UNK, role='let', bodies=(), frame=None, index=None, elem=None):
        self.name, self.line, self.kind, self.role = name, line, kind, role
        self.bodies, self.frame, self.index = bodies, frame, index
        self.elem = elem            # Record-Typ des Elements, wenn bekannt
        self.deps = set()           # Bindungen, die der Ausdruck ohne prev liest
        self.calls = set()          # Operatoren, die im Ausdruck aufgerufen werden
        self.init = None
        self.island = None


class Body:
    """Koerper eines Delegates (fn), eines for-each oder eines Operators."""
    def __init__(self, sort, node, gpu=False, owner=None, branch_depth=0):
        self.sort, self.node, self.gpu, self.owner = sort, node, gpu, owner
        self.branch_depth = branch_depth
        self.state = []             # (zeile, was): eigener Zustand
        self.sends = []             # zeilen
        self.entered = []           # zeilen: (entered?) in eigenem Zweig


class Frame:
    def __init__(self):
        self.all, self.current = {}, None


class Cx:
    def __init__(self, island=None, bodies=(), gpu=False, branches=(), defining=(), top=True, op=None, start=False):
        self.island, self.bodies, self.gpu, self.branches = island, bodies, gpu, branches
        self.defining, self.top, self.op, self.start = defining, top, op, start

    def but(self, **kw):
        c = Cx(self.island, self.bodies, self.gpu, self.branches, self.defining, self.top, self.op, self.start)
        for k, v in kw.items():
            setattr(c, k, v)
        return c


class Facts:
    def __init__(self, path, glob):
        self.path, self.glob = path, glob
        self.ops, self.records, self.islands = {}, {}, {}
        self.bindings, self.prevs, self.calls, self.foreachs, self.fns = [], [], [], [], []
        self.conds, self.sends, self.built, self.fwd, self.ambig = [], [], [], [], []
        self.fieldreads, self.sizes, self.loops, self.heads = [], [], [], []
        self.unknown_heads = set()
        self.annahmen = set()
        self.ifs = []
        self.refs = []                  # (Atom, Bindung): jede Stelle, die einen Namen meint
        self.scopes = []

    # -- Namen -------------------------------------------------------------------------------
    def resolve(self, name, in_prev=False):
        """kern.md 2 Nr. 1 und 4.1 Nr. 4: `let` bindet der Reihe nach; nur in `prev` darf ein Name
        gemeint sein, der im selben oder einem umgebenden `let` erst spaeter kommt."""
        if in_prev:
            for i in range(len(self.scopes) - 1, -1, -1):
                frame, table = self.scopes[i]
                if frame is not None and name in frame.all:
                    b = frame.all[name]
                    later = frame.current is not None and b.index >= frame.current
                    if later and any(name in t for _, t in self.scopes[:i]):
                        self.ambig.append((b, b.line))
                    return b, False
                if name in table:
                    return table[name], False
            return None, False
        for frame, table in reversed(self.scopes):
            if name in table:
                return table[name], False
        for frame, table in reversed(self.scopes):
            if frame is not None and frame.current is not None and name in frame.all \
                    and frame.all[name].index >= frame.current:
                return frame.all[name], True
        return None, False

    def stateful(self, h):
        b, _ = self.resolve(h)
        if b is not None and b.kind == ('cpu', 'Op'):     # uebergebener Operator mit Zustand (N24.1)
            return True
        if h in self.ops:
            return self.ops[h]['state']
        g = self.glob['ops'].get(h)
        if g is not None:
            return g['state']
        return h in LIB_STATE

    def op_info(self, h):
        return self.ops.get(h) or self.glob['ops'].get(h)

    def record(self, t):
        return self.records.get(t) or self.glob['records'].get(t)

    # -- Durchgang ---------------------------------------------------------------------------
    def body(self, forms, cx):
        k = UNK
        for f in forms:
            k = self.walk(f, cx)
        return k

    def note_state(self, cx, line, what, binding=None, expr=False):
        """Zustand gehoert jedem Koerper, in dem sein Name gebunden ist (kern.md 4.1 Nr. 2)."""
        for b in cx.bodies:
            if expr or binding is None or b in binding.bodies:
                b.state.append((line, what))

    def walk(self, x, cx):
        if is_atom(x):
            return self.atom(x, cx)
        if x.br != '(':
            for i in x.items:
                self.walk(i, cx)
            return CPU
        if not x.items:
            return UNK
        if not is_atom(x.items[0]):
            return self.body(x.items, cx)
        h = x.items[0].t
        self.heads.append((h, x.line))
        m = getattr(self, 'f_' + re.sub(r'\W', '_', h), None)
        if m is not None and h in FORMS:
            return m(x, cx)
        return self.call(x, cx)

    def atom(self, x, cx, in_prev=False):
        if is_num(x):
            return ('cpu', 'Float' if '.' in x.t else 'Int')
        if is_str(x):
            return ('cpu', 'String')
        if is_kw(x):
            return ('kw', x.t)
        base, *fields = x.t.split('.')
        b, forward = self.resolve(base, in_prev)
        if b is None:
            return UNK
        self.refs.append((x, b))
        if not in_prev:
            for d in cx.defining:
                d.deps.add(b)
            if forward:
                self.fwd.append((cx.defining[-1] if cx.defining else None, b, x.line))
        if not fields:
            return b.kind
        ft = self.field_type(b, fields)
        if cx.gpu:
            self.fieldreads.append((b, fields, ft, x.line, cx.bodies))
        return ('cpu', ft)

    def field_type(self, b, fields):
        t = b.elem or (b.kind[1] if b.kind[0] == 'cpu' else None)
        for f in fields:
            rec = self.record(t) if t else None
            if rec is None or f not in rec:
                t = None
                continue
            ft = rec[f]
            t = ft.t if is_atom(ft) else head_of(ft)
        if t is None and fields[-1] in ('x', 'y', 'z', 'w'):
            self.annahmen.add('.x .y .z .w am Ende eines Feldpfads sind Float (Komponente eines Vektors)')
            return 'Float'
        return t

    # -- Formen ------------------------------------------------------------------------------
    def f_let(self, x, cx):
        vec = x.items[1].items if len(x.items) > 1 and isinstance(x.items[1], Lst) else []
        frame, table = Frame(), {}
        pairs = [(vec[i], vec[i + 1]) for i in range(0, len(vec) - 1, 2)]
        for i, (n, e) in enumerate(pairs):
            if is_sym(n):
                b = Binding(n.t, n.line, bodies=cx.bodies, frame=frame, index=i)
                b.init, b.island, b.atom = e, cx.island, n
                frame.all[n.t] = b
                self.bindings.append(b)
        self.scopes.append((frame, table))
        for i, (n, e) in enumerate(pairs):
            frame.current = i
            b = frame.all.get(n.t) if is_sym(n) else None
            k = self.walk(e, cx.but(defining=cx.defining + ((b,) if b else ())))
            if b:
                b.kind = k
                if k[0] in ('list', 'events', 'seq', 'pool'):
                    b.elem = elem_of(k)
                table[n.t] = b
        frame.current = None
        k = self.body(x.items[2:], cx)
        self.scopes.pop()
        return k

    def f_fn(self, x, cx, owner=None, gpu=False, elem=None):
        body = Body('fn', x, gpu=gpu or cx.gpu, owner=owner or getattr(self, 'decl', None), branch_depth=len(cx.branches))
        self.fns.append(body)
        table = {}
        params = x.items[1].items if len(x.items) > 1 and isinstance(x.items[1], Lst) else []
        bodies = cx.bodies + (body,)
        for p in params:
            if is_sym(p):
                table[p.t] = Binding(p.t, p.line, kind=('cpu', elem), role='param', bodies=bodies, elem=elem)
        self.scopes.append((None, table))
        self.body(x.items[2:], cx.but(bodies=bodies, gpu=body.gpu, top=False))
        self.scopes.pop()
        return ('fn',)

    def branch(self, x, forms, i, cx, table=None):
        self.scopes.append((None, table or {}))
        k = self.body(forms, cx.but(branches=cx.branches + ((id(x), i),)))
        self.scopes.pop()
        return k

    def f_if(self, x, cx):
        ck = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        self.conds.append(('if', ck, x.line, cx))
        self.ifs.append((x.line, len(x.items) - 2))
        ks = [self.branch(x, [e], i, cx) for i, e in enumerate(x.items[2:])]
        return next((k for k in ks if k != UNK), UNK)

    def f_when(self, x, cx):
        ck = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        self.conds.append(('when', ck, x.line, cx))
        self.branch(x, x.items[2:], 0, cx)
        return ('cpu', 'Unit')

    def f_match(self, x, cx):
        vk = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        self.conds.append(('match', vk, x.line, cx))
        ks = []
        for i, case in enumerate(x.items[2:]):
            if not (isinstance(case, Lst) and case.items):
                continue
            table = {}

            def bind(p, first=True):
                if is_sym(p) and p.t != '_' and not p.t[0].isupper() and not first:
                    table[p.t] = Binding(p.t, p.line, kind=CPU, role='pattern', bodies=cx.bodies)
                elif isinstance(p, Lst):
                    for j, q in enumerate(p.items):
                        bind(q, first=(j == 0 and is_sym(q) and q.t[0].isupper()))
            bind(case.items[0], first=is_atom(case.items[0]))
            ks.append(self.branch(x, case.items[1:], i, cx, table))
        return next((k for k in ks if k != UNK), UNK)

    def f_for_each(self, x, cx):
        vec = x.items[1].items if len(x.items) > 1 and isinstance(x.items[1], Lst) else []
        binders, opts, i = [], {}, 0
        while i < len(vec):
            v = vec[i]
            if is_kw(v):
                opts[v.t] = vec[i + 1] if i + 1 < len(vec) else None
                i += 2
            elif is_sym(v) and i + 1 < len(vec) and not is_kw(vec[i + 1]):
                binders.append((v, vec[i + 1]))
                i += 2
            else:
                binders.append((v, None))
                i += 1
        kinds = [self.walk(c, cx) if c is not None else UNK for _, c in binders]
        gpu = cx.gpu or any(k[0] == 'pool' and k[1] == 'gpu' for k in kinds)
        body = Body('each', x, gpu=gpu, branch_depth=len(cx.branches))
        bodies, table = cx.bodies + (body,), {}
        for (n, _), k in zip(binders, kinds):
            if is_sym(n):
                table[n.t] = Binding(n.t, n.line, kind=('cpu', elem_of(k)), role='element',
                                     bodies=bodies, elem=elem_of(k))
        if ':index' in opts and is_sym(opts[':index']):
            table[opts[':index'].t] = Binding(opts[':index'].t, x.line, kind=('cpu', 'Int'), role='index',
                                              bodies=bodies)
        self.scopes.append((None, table))
        inner = cx.but(bodies=bodies, gpu=gpu, top=False)
        key = opts.get(':key')
        key_type = None
        if key is not None:
            kk = self.walk(key, inner)
            key_type = kk[1] if kk[0] == 'cpu' else None
        bk = self.body(x.items[2:], inner)
        self.scopes.pop()
        self.foreachs.append(dict(line=x.line, kinds=kinds, colls=[c for _, c in binders], key=key,
                                  key_type=key_type, body=body, body_kind=bk, cx=cx, opts=opts,
                                  last=x.items[-1] if len(x.items) > 2 else None))
        k0 = kinds[0] if kinds else UNK
        if k0[0] in ('pool', 'seq'):
            return k0 if bk[0] != 'cpu' or not bk[1] else k0[:-1] + (bk[1],)
        return ('list', bk[1] if bk[0] == 'cpu' else None)

    def f_prev(self, x, cx):
        target = x.items[1] if len(x.items) > 1 else None
        start = x.items[2] if len(x.items) > 2 and not is_kw(x.items[2]) else None
        b, fields, tk = None, [], UNK
        if is_sym(target):
            base, *fields = target.t.split('.')
            b, _ = self.resolve(base, in_prev=True)
            if b is not None:
                self.refs.append((target, b))
        elif target is not None:
            tk = self.walk(target, cx)          # prev ueber einem Ausdruck: der Ausdruck laeuft normal
        sk = self.walk(start, cx.but(start=True)) if start is not None else UNK
        for extra in x.items[3:]:
            self.walk(extra, cx)
        kind = sk if sk != UNK else (b.kind if b is not None and not fields else tk)
        self.prevs.append(dict(line=x.line, binding=b, fields=fields, target=target, start=start,
                               start_text=text(start) if start is not None else None, kind=kind, cx=cx))
        self.note_state(cx, x.line, f'prev {text(target)}', binding=b, expr=not is_sym(target))
        return kind

    def f_send(self, x, cx):
        val = x.items[1] if len(x.items) > 1 else None
        port = x.items[3] if len(x.items) > 3 else None
        k = self.walk(val, cx) if val is not None else UNK
        self.sends.append(dict(line=x.line, value=val, kind=k, port=port.t if is_atom(port) else None, cx=cx))
        for b in cx.bodies:
            b.sends.append(x.line)
        return ('cpu', 'Unit')

    def f_port(self, x, cx):
        isl = x.items[1].t if len(x.items) > 2 and is_atom(x.items[1]) else None
        name = x.items[2].t if len(x.items) > 2 and is_atom(x.items[2]) else None
        out = self.islands.get(isl, {}).get('out', {}).get(name)
        return out['kind'] if out else ('unk', 'port')

    def f_control(self, x, cx):
        """Der Name eines Controls ist kein Ausdruck; `(let [wobble (control wobble)] …)` ist kein Kreis."""
        for a in x.items[2:]:
            self.walk(a, cx)
        return CPU

    def f_entered_(self, x, cx):
        for b in cx.bodies:
            if b.sort == 'fn' and len(cx.branches) > b.branch_depth:
                b.entered.append(x.line)
        return ('cpu', 'Bool')

    def f_every_when(self, x, cx):
        self.note_state(cx, x.line, head_of(x), expr=True)
        ck = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        self.conds.append((head_of(x), ck, x.line, cx))
        return self.body(x.items[2:], cx)

    f_hold_when = f_every = f_every_when

    def f_reset_when(self, x, cx):
        ck = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        self.conds.append(('reset-when', ck, x.line, cx))
        return self.body(x.items[2:], cx)

    def f_do(self, x, cx):
        return self.body(x.items[1:], cx)

    # -- Aufrufe -----------------------------------------------------------------------------
    def call(self, x, cx):
        h = x.items[0].t
        args = x.items[1:]
        pos, kw, i = [], {}, 0
        gpu_owner = GPU_DELEGATE_OWNER(h)
        first_coll = None

        def one(a):
            if is_call(a, 'fn'):
                return self.f_fn(a, cx, owner=h, gpu=gpu_owner, elem=first_coll)
            return self.walk(a, cx)
        while i < len(args):
            a = args[i]
            if is_kw(a) and i + 1 < len(args):
                kw[a.t] = (args[i + 1], one(args[i + 1]))
                i += 2
            else:
                k = one(a)
                if first_coll is None and elem_of(k):
                    first_coll = elem_of(k)
                pos.append((a, k))
                i += 1
        kinds = [k for _, k in pos] + [k for _, k in kw.values()]
        op = self.op_info(h)
        stateful = self.stateful(h)
        lifted = False
        for d in cx.defining:
            d.calls.add(h)
        if stateful:
            self.note_state(cx, x.line, f'Operator {h} mit Zustand', expr=True)

        # Art des Ergebnisses
        rasters = [k for k in kinds if k[0] == 'raster']
        if op is not None:
            lifted = op['texel'] and bool(rasters)
            ret = ('raster', self.same_size(x, rasters)) if lifted else op['ret']
        elif h in TEXEL_OPS:
            lifted = bool(rasters)
            ret = ('raster', self.same_size(x, rasters)) if rasters else \
                  ('gpuval',) if any(k[0] == 'gpuval' for k in kinds) else CPU
        elif h in LIB_AGGREGATE:
            k0 = kinds[0] if kinds else UNK
            ret = ('gpuval',) if k0[0] in ('raster', 'gpuval') or (k0[0] == 'pool' and k0[1] == 'gpu') else CPU
        elif h == 'readback':
            ret = CPU
        elif h in ('fill', 'generate'):
            ret = ('raster', text(pos[0][0]) if pos else None)
        elif h == 'resize':
            ret = ('raster', text(pos[1][0]) if len(pos) > 1 else None)
        elif h == 'select':
            ret = ('raster', self.same_size(x, rasters))
        elif h in LIB_RASTER_FILTER and rasters:
            ret = rasters[0]
        elif h in LIB_RASTER_SOURCE or h in LIB_RASTER_FILTER:
            ret = ('raster', None)
        elif h == 'pool':
            dom = kw.get(':domain', (None, UNK))[0]
            ret = ('pool', 'cpu' if is_atom(dom) and dom.t == ':cpu' else 'gpu',
                   pos[0][0].t if pos and is_atom(pos[0][0]) else None)
        elif h == 'list':
            ret = ('list', pos[0][0].t if pos and is_sym(pos[0][0]) and pos[0][0].t[0].isupper() else None)
        elif h in LIB_SEQ:
            ret = ('seq', None)
        elif h in LIB_KEEP_FIRST or h in ('smooth', 'delay', 'slew'):
            ret = kinds[0] if kinds else UNK
        elif h in ('iterate', 'iterate-until', 'fold', 'iterate-all'):
            ret = kinds[0] if kinds else UNK
        elif h in ('control', 'seconds', 'stored', 'format', 'random', 'hash'):
            ret = CPU
        elif h[0].isupper():
            ret = ('cpu', h)
            self.built.append(dict(head=h, kw=kw, pos=pos, line=x.line, cx=cx))
        else:
            if not (h in LIB_STATE or h.startswith('def') or self.resolve(h)[0] is not None):
                self.unknown_heads.add(h)
            ret = rasters[0] if rasters and kinds and kinds[0][0] == 'raster' else UNK

        if h in ('iterate', 'iterate-until', 'fold', 'iterate-all'):
            self.loops.append(dict(head=h, pos=pos, kw=kw, line=x.line, cx=cx))
        self.calls.append(dict(head=h, pos=pos, kw=kw, line=x.line, cx=cx, lifted=lifted,
                               stateful=stateful, kinds=kinds, ret=ret))
        return ret

    def same_size(self, x, rasters):
        """kern.md 6.2 Nr. 4: Zwei Groessen sind gleich, wenn sie derselbe Ausdruck sind."""
        sizes = sorted({k[1] for k in rasters if k[1] is not None})
        if len(sizes) > 1:
            self.sizes.append((sizes, x.line))
        return sizes[0] if sizes else None

    # -- oberste Ebene -----------------------------------------------------------------------
    def top(self, forms):
        main = dict(name='main', opts={}, out={}, inp={}, line=0)
        self.islands['main'] = main
        for f in forms:                         # erst Definitionen, damit (port …) Arten kennt
            if is_call(f, 'defisland'):
                self.read_island(f)
        self.scopes.append((None, {}))
        for f in forms:
            h = head_of(f)
            if h in ('module', 'use', 'defrecord', 'defenum', 'definterface', 'derive'):
                continue
            if h in ('defop', 'defop-'):
                self.walk_op(f)
            elif h == 'defisland':
                self.walk_island(f)
            elif h == 'instance':
                for m in f.items[3:]:
                    if isinstance(m, Lst) and len(m.items) > 1:
                        fn = Lst('(', [Atom('fn', m.line)] + m.items[1:], m.line)
                        self.f_fn(fn, Cx(island=None, op='instance'), owner='instance')
            elif h is not None and (h[0].isupper() or h.startswith('def')):
                self.heads.append((h, f.line))
                self.decl = h
                self.body(f.items[1:], Cx(island='(deklaration)', top=False))
                self.decl = None
            else:
                self.walk(f, Cx(island='main'))
        self.scopes.pop()

    def read_island(self, f):
        name = f.items[1].t
        isl = dict(name=name, opts={}, out={}, inp={}, line=f.line, body=[])
        i = 2
        while i + 1 < len(f.items) and is_kw(f.items[i]):
            isl['opts'][f.items[i].t] = f.items[i + 1]
            i += 2
        isl['body'] = f.items[i:]
        for side, key in (('inp', ':in'), ('out', ':out')):
            v = isl['opts'].get(key)
            for p in (v.items if isinstance(v, Lst) else []):
                if isinstance(p, Lst) and len(p.items) >= 2 and is_atom(p.items[0]):
                    o = {p.items[j].t: p.items[j + 1] for j in range(2, len(p.items) - 1, 2) if is_kw(p.items[j])}
                    isl[side][p.items[0].t] = dict(kind=type_kind(p.items[1]), opts=o, line=p.line)
        self.islands[name] = isl

    def walk_island(self, f):
        isl = self.islands[f.items[1].t]
        table = {n: Binding(n, p['line'], kind=p['kind'], role='port', elem=elem_of(p['kind']))
                 for n, p in isl['inp'].items()}
        self.scopes.append((None, table))
        self.body(isl['body'], Cx(island=isl['name']))
        self.scopes.pop()

    def walk_op(self, f):
        name = f.items[1].t
        info = self.ops[name]
        body = Body('op', f, owner=name)
        table = {}
        for p, t in info['params']:
            k = type_kind(t) if t is not None else UNK
            table[p] = Binding(p, f.line, kind=k, role='param', bodies=(body,), elem=elem_of(k))
        self.scopes.append((None, table))
        self.body(info['body'], Cx(island=None, bodies=(body,), op=name, gpu=info['gpu']))
        self.scopes.pop()
        info['bodyfacts'] = body


def read_defs(forms):
    """Definitionen einer Datei: Operatoren und Records."""
    ops, records = {}, {}
    for f in forms:
        h = head_of(f)
        if h in ('defop', 'defop-') and len(f.items) > 2 and is_atom(f.items[1]):
            params, i = [], 2
            if isinstance(f.items[2], Lst) and f.items[2].br == '[':
                for p in f.items[2].items:
                    if isinstance(p, Lst) and p.items and is_atom(p.items[0]):
                        params.append((p.items[0].t, p.items[1] if len(p.items) > 1 else None))
                i = 3
            ret = UNK
            if i + 1 < len(f.items) and is_atom(f.items[i]) and f.items[i].t == '->':
                ret = type_kind(f.items[i + 1])
                i += 2
            flags = set()
            while i < len(f.items) and is_kw(f.items[i]):
                if f.items[i].t in (':pure', ':gpu'):
                    flags.add(f.items[i].t)
                    i += 1
                else:
                    i += 2
            body = f.items[i:]
            texel = bool(params) and all(t is not None and is_atom(t) and t.t in TEXEL_TYPES for _, t in params)
            ops[f.items[1].t] = dict(name=f.items[1].t, params=params, ret=ret, body=body, line=f.line,
                                     flags=flags, texel=texel, gpu=':gpu' in flags, state=False)
        elif h == 'defrecord' and len(f.items) > 1 and is_atom(f.items[1]):
            records[f.items[1].t] = {p.items[0].t: p.items[1] for p in f.items[2:]
                                     if isinstance(p, Lst) and len(p.items) > 1 and is_atom(p.items[0])}
    return ops, records


def heads_in(x, acc):
    if isinstance(x, Lst):
        if is_call(x):
            acc.add(x.items[0].t)
        for i in x.items:
            heads_in(i, acc)
    return acc


def derive_state(ops, more=None):
    """kern.md 3 Nr. 1: Ein Operator hat Zustand, wenn in seinem Koerper eine Zelle entsteht oder
    wenn er einen Operator mit Zustand aufruft. Kleinster Fixpunkt."""
    more = more or {}
    for o in ops.values():
        o['heads'] = set()
        for b in o['body']:
            heads_in(b, o['heads'])
    changed = True
    while changed:
        changed = False
        for o in ops.values():
            if o['state']:
                continue
            for h in o['heads']:
                other = ops.get(h) or more.get(h)
                if h in STATE_FORMS or h == 'entered?' or (other and other['state']) or \
                        (other is None and h in LIB_STATE):
                    o['state'] = True
                    changed = True
                    break


FORMS = {'let', 'fn', 'if', 'when', 'match', 'for-each', 'prev', 'send', 'port', 'control', 'entered?',
         'every-when', 'hold-when', 'every', 'reset-when', 'do'}


# ----------------------------------------------------------------------------
# 3 Regeln
# ----------------------------------------------------------------------------
REGELN = []


def regel(code, quelle, art='Fehler'):
    def deco(fn):
        REGELN.append(dict(code=code, quelle=quelle, art=art, fn=fn, name=fn.__name__))
        return fn
    return deco


def cycles(bindings):
    """Starke Zusammenhangskomponenten mit Kreis (Tarjan)."""
    index, low, on, stack, out, n = {}, {}, set(), [], [], [0]

    def visit(v):
        index[v] = low[v] = n[0]
        n[0] += 1
        stack.append(v)
        on.add(v)
        for w in v.deps:
            if w.frame is None:
                continue
            if w not in index:
                visit(w)
                low[v] = min(low[v], low[w])
            elif w in on:
                low[v] = min(low[v], index[w])
        if low[v] == index[v]:
            comp = []
            while True:
                w = stack.pop()
                on.discard(w)
                comp.append(w)
                if w is v:
                    break
            if len(comp) > 1 or v in v.deps:
                out.append(comp)
    for b in bindings:
        if b not in index:
            visit(b)
    return out


@regel('E-KAUSAL-01', 'kern 4.1 Nr. 5 (E1)')
def kreis_ohne_prev(F):
    for comp in cycles(F.bindings):
        if not any(F.stateful(h) for b in comp for h in b.calls):
            names = ' -> '.join(b.name for b in reversed(comp))
            yield min(b.line for b in comp), f'Kreis ohne prev: {names} -> {comp[-1].name}'


@regel('E-KAUSAL-02', 'kern 4.1 Nr. 5 (E1)')
def kreis_ueber_operator(F):
    for comp in cycles(F.bindings):
        ops = sorted({h for b in comp for h in b.calls if F.op_info(h) or F.stateful(h)})
        if any(F.stateful(h) for h in ops):
            yield min(b.line for b in comp), f"Kreis ueber die Operatoren {', '.join(ops)}; innere Verzoegerung zaehlt nicht"


@regel('E-NAME-01', 'kern 4.1 Nr. 4 (E1, E5)')
def vorwaerts_ausserhalb_prev(F):
    im_kreis = {b for comp in cycles(F.bindings) for b in comp}
    seen = set()
    for src, dst, line in F.fwd:
        if (src in im_kreis and dst in im_kreis) or (dst, line) in seen:
            continue
        seen.add((dst, line))
        yield line, f"Name '{dst.name}' wird vor seiner Definition benutzt; das geht nur in prev"


@regel('(ohne Code) mehrdeutig', 'kern 2 Nr. 1 (W10, E5)')
def vorwaerts_mehrdeutig(F):
    for b, line in F.ambig:
        yield line, f"(prev {b.name} …) meint den spaeteren Namen im selben let, aussen gibt es denselben Namen"


@regel('E-REIN-01', 'kern 3 Nr. 4, 9.1 (E2, E5)')
def zustand_im_delegate(F):
    for fn in F.fns:
        for line, what in fn.state:
            yield line, f'{what} in einem Delegate (fn) von {fn.owner}'


@regel('E-REIN-02', 'kern 3 Nr. 4, 9.1 (E2)')
def send_im_delegate(F):
    for fn in F.fns:
        for line in fn.sends:
            yield line, f'send in einem Delegate (fn) von {fn.owner}'


@regel('(ohne Code) entered? im Delegate', 'kern 4.4 Nr. 5, 9.1 (E7)')
def entered_im_delegate(F):
    for fn in F.fns:
        for line in fn.entered:
            yield line, '(entered?) in einem eigenen Zweig eines Delegates'


@regel('E-TYP-01', 'kern 3 Nr. 7 (E1)')
def startwert_ohne_typ(F):
    for p in F.prevs:
        s = p['start']
        if is_call(s, 'list') and len(s.items) == 1:
            yield p['line'], 'Der Startwert (list) hat keinen Elementtyp'


@regel('(ohne Code) Startwert fehlt', 'kern 4.1 Nr. 1 (E1)')
def prev_ohne_startwert(F):
    for p in F.prevs:
        if p['start'] is None:
            yield p['line'], f"(prev {text(p['target'])}) ohne Startwert"


@regel('E-TYP-02', 'kern 4.5 Nr. 3 (E3)')
def schluessel_typ(F):
    for fe in F.foreachs:
        if fe['key'] is not None and fe['key_type'] == 'Float':
            yield fe['line'], f"Schluessel {text(fe['key'])} vom Typ Float"


@regel('E-GROESSE-01', 'kern 6.2 Nr. 3 und 4 (E9 Regeln 5, 12)')
def groessen_ungleich(F):
    for sizes, line in F.sizes:
        if all(re.fullmatch(r'\((rel|px)( [-\d.]+)+\)', s) for s in sizes):
            yield line, f"Groessen ungleich: {' und '.join(sizes)}"


@regel('E-EXAKT-01', 'kern 9.2, 6.3 Nr. 4 (E10, E11, W7)')
def exact_auf_gpu(F):
    def exact(cx):
        o = F.islands.get(cx.island, {}).get('opts', {}).get(':replicate')
        return is_atom(o) and o.t == ':exact'
    for p in F.prevs:
        k = p['kind']
        if exact(p['cx']) and (k[0] in ('raster', 'gpuval') or (k[0] == 'pool' and k[1] == 'gpu')):
            yield p['line'], f"Island '{p['cx'].island}' ist :exact, haelt aber Zustand auf der GPU (prev {text(p['target'])})"
    for c in F.calls:
        if c['head'] == 'readback' and exact(c['cx']):
            yield c['line'], f"readback in der :exact-Island '{c['cx'].island}'"


@regel('E-ZUSTAND-01', 'kern 4.5 Nr. 4 (E3)')
def zustand_ueber_events(F):
    for fe in F.foreachs:
        if fe['body'].state and any(k[0] == 'events' for k in fe['kinds']):
            yield fe['line'], f"Zustand im Koerper eines for-each ueber Events ({fe['body'].state[0][1]})"


@regel('E-LIFT-01', 'kern 6.2 Nr. 3 (E9 Regel 8)')
def if_ueber_raster(F):
    for form, kind, line, cx in F.conds:
        if form in ('if', 'match', 'when') and kind[0] == 'raster':
            yield line, f'Bedingung von {form} ist ein Raster; {form} wird nicht geliftet'


@regel('E-LIFT-02', 'kern 6.2 Nr. 3, 9.2 (E9 Regel 9)')
def zustand_geliftet(F):
    for c in F.calls:
        if c['lifted'] and c['stateful']:
            yield c['line'], f"Operator '{c['head']}' hat Zustand und wird nicht ueber Raster geliftet"


@regel('E-SCHLEIFE-01', 'kern 5.3 Nr. 1 (E2)')
def iterate_until_ohne_max(F):
    for lp in F.loops:
        if lp['head'] == 'iterate-until' and ':max' not in lp['kw']:
            yield lp['line'], 'iterate-until ohne :max'


@regel('E-GPU-01', 'kern 5.2 Nr. 4, 9.2 (E3, E11)')
def key_auf_gpu(F):
    for fe in F.foreachs:
        if fe['key'] is not None and any(k[0] == 'pool' and k[1] == 'gpu' for k in fe['kinds']):
            yield fe['line'], ':key an einem for-each ueber einen GPU-Pool'


@regel('E-GPU-02', 'kern 6.3 Nr. 2 (E10)')
def gpu_wert_steuert_passes(F):
    for lp in F.loops:
        pos = lp['pos']
        if lp['head'] == 'iterate' and len(pos) > 1 and pos[0][1][0] == 'raster' and lp['cx'].top \
                and pos[1][1][0] in ('gpuval', 'raster'):
            yield lp['line'], 'Die Schrittzahl von iterate ueber Raster haengt an einem GPU-Wert'


@regel('(ohne Code) :max fehlt', 'kern 6.3 Nr. 2 (E10)')
def schrittzahl_ohne_max(F):
    for lp in F.loops:
        pos = lp['pos']
        if lp['head'] == 'iterate' and len(pos) > 1 and pos[0][1][0] == 'raster' \
                and not is_num(pos[1][0]) and ':max' not in lp['kw']:
            yield lp['line'], 'iterate ueber Raster: Schrittzahl ist kein Literal und :max fehlt'


@regel('E-GPU-03', 'kern 6.4 Nr. 1, 9.2 (E12)')
def feld_wechselnder_groesse(F):
    seen = set()
    for b, fields, ft, line, bodies in F.fieldreads:
        if not any(x.sort == 'fn' and x.gpu for x in bodies) or b.role != 'param':
            continue
        f, where = fields[0], 'Record bekannt'
        t = None
        rec = F.record(b.elem) if b.elem else None
        if rec and f in rec:
            t = rec[f]
        elif not b.elem:                       # Elementtyp unbekannt: Feldname im ganzen Korpus suchen
            alle = [r[f] for r in list(F.records.values()) + F.glob['allrecords'] if f in r]
            namen = {(a.t if is_atom(a) else head_of(a)) for a in alle}
            if alle and namen <= VARIABLE_SIZE:
                t, where = alle[0], 'Typ des Elements steht nicht in der Datei; Feld in den Records des Korpus gesucht'
        tn = (t.t if is_atom(t) else head_of(t)) if t is not None else None
        if tn in VARIABLE_SIZE and (line, f) not in seen:
            seen.add((line, f))
            yield line, f"Feld '{f}' ({tn}) hat wechselnde Groesse und ist im GPU-Delegate nicht lesbar [{where}]"


@regel('E-GPU-04', 'kern 5.1, 9.2 (E11)')
def anlegen_im_gpu_koerper(F):
    for r in F.built:
        if r['cx'].gpu:
            for k, (node, kind) in r['kw'].items():
                if kind[0] in ('seq', 'list'):
                    yield r['line'], f"Feld {k} von {r['head']} soll im GPU-Koerper eine Folge speichern"


@regel('(ohne Code) Typ der Zelle', 'kern 3 Nr. 7 (E1)')
def zelle_und_wert(F):
    for p in F.prevs:
        b, k = p['binding'], p['kind']
        if b is None or p['fields'] or k[0] != 'pool' or not k[2]:
            continue
        bk = b.kind
        if bk[0] == 'pool' and bk[2] and bk[2] != k[2]:
            yield p['line'], f"Zelle '{b.name}' hat den Typ Pool von {k[2]} (Startwert), der neue Wert ist Pool von {bk[2]}"


@regel('E-PORT-01', 'kern 7 Nr. 7 (E15)')
def zwei_schreiber(F):
    ziel = {}
    for isl in F.islands.values():
        for n, p in isl['out'].items():
            to = p['opts'].get(':to')
            if p['kind'][0] != 'events' and to is not None:
                ziel.setdefault((text(to), n), []).append(isl['name'])
    for (to, n), wer in ziel.items():
        if len(wer) > 1:
            yield 0, f"Islands {', '.join(wer)} senden auf denselben Wert-Port '{n}' von {to}"


@regel('E-REKURSION-01', 'kern 3 Nr. 6 (N31.2)')
def rekursion_mit_zustand(F):
    def reach(o, seen):
        for h in o['heads']:
            p = F.ops.get(h)
            if p is not None and h not in seen:
                seen.add(h)
                reach(p, seen)
        return seen
    for o in F.ops.values():
        if o['name'] in reach(o, set()) and o['state']:
            yield o['line'], f"Operator '{o['name']}' ruft sich selbst auf und hat Zustand"


@regel('(ohne Code) gibt es nicht', 'kern 1.5')
def form_gibt_es_nicht(F):
    seen = set()
    for h, line in F.heads:
        if h in GIBT_ES_NICHT and h not in seen:
            seen.add(h)
            yield line, f"`{h}` gibt es nicht mehr; Ersatz: {GIBT_ES_NICHT[h]}"
    for fe in F.foreachs:
        for o in (':accumulate', ':until'):
            if o in fe['opts']:
                yield fe['line'], f'`{o}` am for-each gibt es nicht mehr (E2)'


@regel('W-ZUSTAND-01', 'kern 4.5 Nr. 5 (S5)', 'Warnung')
def zustand_in_mehreren_zweigen(F):
    by = {}
    for c in F.calls:
        if c['stateful'] and c['cx'].branches:
            form, idx = c['cx'].branches[-1]
            by.setdefault((form, c['head']), {}).setdefault(idx, c['line'])
    for (form, h), idxs in by.items():
        if len(idxs) > 1:
            yield min(idxs.values()), f'Derselbe Operator mit Zustand ({h}) steht in {len(idxs)} Zweigen'


@regel('W-ZUSTAND-02', 'kern 4.5 Nr. 3 (E3)', 'Warnung')
def index_bei_wechselnder_laenge(F):
    for fe in F.foreachs:
        k0 = fe['kinds'][0] if fe['kinds'] else UNK
        fest = k0[0] in ('pool', 'seq', 'raster') or (is_call(fe['colls'][0], 'range') if fe['colls'] else False)
        if fe['key'] is None and fe['body'].state and not fest and k0[0] != 'events':
            yield fe['line'], f"Zustand im for-each ohne :key ({fe['body'].state[0][1]}); er haengt am Index"


@regel('W-KOSTEN-01', 'kern 9.3 (K-Befunde)', 'Warnung')
def textur_pro_element(F):
    for fe in F.foreachs:
        k0 = fe['kinds'][0] if fe['kinds'] else UNK
        if fe['body_kind'][0] == 'raster' and k0[0] not in ('raster',):
            yield fe['line'], 'Im for-each entsteht ein Raster pro Element'


@regel('W-ZUSTAND-03', 'kern 4.1 Nr. 7 (E1)', 'Warnung')
def prev_ohne_namen(F):
    for p in F.prevs:
        if p['target'] is not None and not is_sym(p['target']):
            yield p['line'], f"prev ueber einem Ausdruck ohne Namen: {text(p['target'])}"


@regel('W-HINWEIS-01', 'kern 4.5 Nr. 3 (E3)', 'Hinweis')
def key_ohne_zustand(F):
    for fe in F.foreachs:
        if fe['key'] is not None and not fe['body'].state:
            yield fe['line'], ':key ist ueberfluessig: der Koerper hat keinen Zustand'


@regel('W-HINWEIS-02', 'kern 4.1 Nr. 3 (E5)', 'Hinweis')
def prev_zwei_startwerte(F):
    by = {}
    for p in F.prevs:
        if p['binding'] is not None and not p['fields'] and p['start_text']:
            by.setdefault(p['binding'], {}).setdefault(p['start_text'], p['line'])
    for b, starts in by.items():
        if len(starts) > 1:
            yield min(starts.values()), f"(prev {b.name} …) mit verschiedenen Startwerten: {', '.join(starts)}"


@regel('W-ZUSTAND-04', 'kern 9.3 (K2)', 'Warnung')
def vergessener_zustand(F):
    zellen = {p['binding'] for p in F.prevs if p['binding'] is not None}
    for b in F.bindings:
        e = b.init
        if b in zellen or not is_call(e, 'fold') or len(e.items) < 3 or not is_sym(e.items[1]):
            continue
        src, _ = F.resolve(e.items[1].t)
        src = src or next((z for z in zellen if z.name == e.items[1].t and z.frame is b.frame), None)
        ev = next((z for z in b.deps if z.kind[0] == 'events'), None)
        if src in zellen and ev is not None:
            yield b.line, (f"'{b.name}' faltet Events ({ev.name}) auf '{src.name}', die Zelle haengt aber an "
                           f"'{src.name}'; was die Events aendern, gilt nur einen Tick")


# ---- Regeln, die in kern.md stehen, im Fehlerkorpus aber noch keinen Fall haben ("fehlt") ----

@regel('(ohne Code) Startwert nicht rein', 'kern 4.2 Nr. 1, 9.1 (E6)')
def startwert_mit_zustand(F):
    for c in F.calls:
        if c['stateful'] and c['cx'].start:
            yield c['line'], f"Operator mit Zustand ({c['head']}) im Startwert eines prev"


@regel('(ohne Code) :pure verletzt', 'kern 3 Nr. 2, 9.1 (W3)')
def pure_verletzt(F):
    for o in F.ops.values():
        b = o.get('bodyfacts')
        if ':pure' in o['flags'] and (o['state'] or (b and b.sends)):
            yield o['line'], f"Operator '{o['name']}' sagt :pure zu, hat aber Zustand oder sendet"


@regel('(ohne Code) Id im GPU-Pool', 'kern 9.2 (E11, W7)')
def id_im_gpu_pool(F):
    for c in F.calls:
        r = c['ret']
        if c['head'] == 'pool' and r[1] == 'gpu' and r[2]:
            rec = F.record(r[2]) or {}
            ids = [f for f, t in rec.items() if is_atom(t) and t.t == 'Id']
            if ids:
                yield c['line'], f"Feld {', '.join(ids)} vom Typ Id im Element eines GPU-Pools ({r[2]})"


@regel('(ohne Code) fold ueber GPU-Pool', 'kern 5.3 Nr. 4, 9.2 (E11)')
def fold_ueber_gpu_pool(F):
    for lp in F.loops:
        if lp['head'] == 'fold' and len(lp['pos']) > 1 and lp['pos'][1][1][:2] == ('pool', 'gpu'):
            yield lp['line'], 'fold ueber einen GPU-Pool'


@regel('(ohne Code) zwei Pools', 'kern 5.2 Nr. 4, 9.2 (E11)')
def foreach_ueber_zwei_pools(F):
    for fe in F.foreachs:
        if sum(1 for k in fe['kinds'] if k[0] == 'pool') > 1:
            yield fe['line'], 'for-each ueber zwei Pools'


@regel('(ohne Code) :key am Pool', 'kern 5.2 Nr. 4 (E11); anders 9.2')
def key_am_cpu_pool(F):
    for fe in F.foreachs:
        if fe['key'] is not None and any(k[:2] == ('pool', 'cpu') for k in fe['kinds']):
            yield fe['line'], ':key an einem for-each ueber einen CPU-Pool'


@regel('(ohne Code) send im GPU-Koerper', 'kern 9.2 (E11)')
def send_im_gpu_koerper(F):
    for s in F.sends:
        if s['cx'].gpu and s['cx'].bodies and s['cx'].bodies[-1].sort == 'each':
            yield s['line'], 'send pro Element im GPU-Koerper'


@regel('(ohne Code) readback', 'kern 6.3 Nr. 4 (E10)')
def readback_form(F):
    for c in F.calls:
        if c['head'] == 'readback':
            if len(c['pos']) < 2:
                yield c['line'], 'readback ohne Startwert'
            if not c['cx'].top:
                yield c['line'], 'readback steht nicht auf oberster Ebene'


@regel('(ohne Code) Aggregat', 'kern 5.3 Nr. 3 (E2, E9 Regel 16, E11, N11)')
def aggregat_form(F):
    for c in F.calls:
        if c['head'] not in LIB_AGGREGATE:
            continue
        if any(k == ('fn',) for _, k in c['pos']):
            yield c['line'], f"Aggregat {c['head']} mit Delegate"
        if c['head'] in ('mean', 'min-of', 'max-of') and ':else' not in c['kw']:
            alt = ' (steht als :empty da)' if ':empty' in c['kw'] else ''
            yield c['line'], f"{c['head']} ohne :else{alt}"


@regel('(ohne Code) if', 'kern 10.2 K4')
def if_zwei_zweige(F):
    for line, n in F.ifs:
        if n != 2:
            yield line, f'if mit {n} statt zwei Zweigen'


# ----------------------------------------------------------------------------
# Lauf
# ----------------------------------------------------------------------------

def analyse(path, glob):
    return analyse_forms([desugar(f) for f in read_all(path.read_text(encoding='utf-8'))], path, glob)


def analyse_forms(forms, path, glob):
    F = Facts(path, glob)
    F.ops, F.records = read_defs(forms)
    derive_state(F.ops, glob['ops'])
    F.top(forms)
    found = []
    for r in REGELN:
        for line, msg in r['fn'](F):
            found.append(dict(code=r['code'], art=r['art'], quelle=r['quelle'], zeile=line, text=msg))
    return F, sorted(found, key=lambda d: (d['zeile'], d['code']))


def expected(path):
    m = re.search(r';;\s*ERWARTET:\s*(\S+)\s+(\S+)', path.read_text(encoding='utf-8'))
    return (m.group(1), m.group(2)) if m else None


def main(root, json_out=None):
    root = Path(root)
    files = sorted(root.rglob('*.fuga'))
    glob = dict(ops={}, records={}, allrecords=[])
    doppelt = {}
    for p in files:                                  # Bibliothek aus dem Korpus selbst
        if 'fehler' in p.parts:
            continue
        ops, recs = read_defs([desugar(f) for f in read_all(p.read_text(encoding='utf-8'))])
        for n, o in ops.items():
            o['file'] = p.name
            if n in glob['ops']:
                doppelt.setdefault(n, [glob['ops'][n]['file']]).append(p.name)
            glob['ops'][n] = o
        glob['records'].update(recs)
        glob['allrecords'].extend(recs.values())
    derive_state(glob['ops'])
    result = dict(fehler=[], programme=[], doppelt=doppelt, unbekannt={}, annahmen=set(), regeln=[
        dict(code=r['code'], quelle=r['quelle'], art=r['art'], name=r['name']) for r in REGELN])
    for p in files:
        try:
            F, found = analyse(p, glob)
        except SyntaxError as e:
            result['programme'].append(dict(datei=str(p.relative_to(root)), lesefehler=str(e), funde=[]))
            continue
        rel = str(p.relative_to(root))
        zahl = dict(prev=len(F.prevs), zellen=len({(id(q['binding']), tuple(q['fields'])) for q in F.prevs if q['binding']}),
                    foreach=len(F.foreachs), fn=len(F.fns), aufrufe=len(F.calls), bindungen=len(F.bindings),
                    operatoren=len(F.ops), mit_zustand=sorted(n for n, o in F.ops.items() if o['state']))
        result['annahmen'] |= F.annahmen
        for h in F.unknown_heads:
            result['unbekannt'].setdefault(h, set()).add(rel)
        if 'fehler' in p.parts:
            exp = expected(p)
            codes = [f['code'] for f in found]
            urteil = 'fehlt' if not exp or exp[1] not in codes else ('genau' if set(codes) == {exp[1]} else 'mit Beifang')
            result['fehler'].append(dict(datei=rel, erwartet=exp, urteil=urteil, funde=found, zahl=zahl))
        else:
            result['programme'].append(dict(datei=rel, funde=found, zahl=zahl))
    result['unbekannt'] = {h: sorted(v) for h, v in sorted(result['unbekannt'].items())}
    result['annahmen'] = sorted(result['annahmen'])
    if json_out:
        Path(json_out).write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding='utf-8')
    return result


def show(result):
    print('== Fehlerkorpus ==')
    for r in result['fehler']:
        exp = r['erwartet'][1] if r['erwartet'] else '?'
        print(f"{r['urteil']:12} {Path(r['datei']).name[:34]:36} erwartet {exp}")
        for f in r['funde']:
            if f['code'] != exp:
                print(f"{'':14}+ {f['code']} Z{f['zeile']}: {f['text']}")
    n = {u: sum(1 for r in result['fehler'] if r['urteil'] == u) for u in ('genau', 'mit Beifang', 'fehlt')}
    print(n)
    print('\n== Programme ==')
    for r in result['programme']:
        if r.get('lesefehler'):
            print(f"{r['datei']}: LESEFEHLER {r['lesefehler']}")
        for f in r['funde']:
            print(f"{r['datei']}:{f['zeile']}: {f['art']} {f['code']}: {f['text']}")
    z = [r['zahl'] for r in result['programme'] if 'zahl' in r]
    print('\nProgramme:', len(z), {k: sum(q[k] for q in z) for k in ('prev', 'zellen', 'foreach', 'fn', 'aufrufe', 'bindungen', 'operatoren')})
    print('Operatoren mit abgeleitetem Zustand:', sorted({n for q in z for n in q['mit_zustand']}))
    print('Annahmen:', result['annahmen'])
    print('Koepfe ohne Signatur:', len(result['unbekannt']))
    print('doppelt definiert:', result['doppelt'])


if __name__ == '__main__':
    out = sys.argv[sys.argv.index('--json') + 1] if '--json' in sys.argv else None
    show(main(sys.argv[1], out))
