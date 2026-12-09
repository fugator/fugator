#!/usr/bin/env python3
"""fuga_check.py: Machbarkeitsprobe "Regeln als ausfuehrbare Pruefung".

Fassung 2 (03.12.2026): nachgezogen auf den Entscheidungsstand vom 03.12. (NE Schritt 1 bis 4,
NF Schritt 1 bis 3 erster Teil). Jede Regel traegt jetzt den Wortlaut, auf den sie sich stuetzt
(WORTLAUT, geprueft von lint_wortlaut), und das Datum, seit dem sie gilt.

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
  python3 fuga_check.py --lint <ordner mit kern.md> [--stand wortlaut_stand.json]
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
# 'try:hold' steht fuer (try e :hold start): eine Zelle (NE 5.2b).
STATE_FORMS = {'prev', 'every-when', 'hold-when', 'every', 'try:hold'}

# Was "lesen" heisst (kern.md 3 Nr. 8). Die Liste der Leseformen gehoert NG (K22); hier steht, was der
# Korpus benutzt (abgleich.md: control, port, texture, track, content, pen-overlay, current, state-of)
# und was kern.md nennt (stored, random, new-id, rel, now, tick-dt, tick-rate, entered?).
READ_HEADS = {'control', 'port', 'texture', 'track', 'content', 'pen-overlay', 'current', 'state-of',
              'stored', 'random', 'new-id', 'rel', 'entered?'}
READ_ATOMS = {'now', 'tick-dt', 'tick-rate'}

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
    if h == 'Fn':
        return ('fn',)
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
        self.ew = ()                # every-when-Koerper, in denen die Bindung entsteht
        self.fnbody = None          # Koerper, wenn die Bindung ein fn ist
        self.cxsig = ((), (), ())   # Kontext, in dem der fn steht


class Body:
    """Koerper eines Delegates (fn), eines for-each oder eines Operators."""
    def __init__(self, sort, node, gpu=False, owner=None, branch_depth=0):
        self.sort, self.node, self.gpu, self.owner = sort, node, gpu, owner
        self.branch_depth = branch_depth
        self.state = []             # (zeile, was): eigener Zustand
        self.sends = []             # zeilen
        self.entered = []           # zeilen: (entered?) in eigenem Zweig
        self.reads = []             # (zeile, was): was der Koerper liest (kern 3 Nr. 8)
        self.cap_events = set()     # Namen von Events, die ein fn von aussen einfaengt
        self.reads_events = []      # zeilen: Events aus einem Port gelesen


class Frame:
    def __init__(self):
        self.all, self.current = {}, None


class Cx:
    def __init__(self, island=None, bodies=(), gpu=False, branches=(), defining=(), top=True, op=None, start=False,
                 ew=(), frei=None, kausal=True):
        self.island, self.bodies, self.gpu, self.branches = island, bodies, gpu, branches
        self.defining, self.top, self.op, self.start = defining, top, op, start
        self.ew = ew                # umgebende every-when-Koerper (kern 7 Nr. 9)
        self.frei = frei            # Ort, der umgebungsfrei sein muss (kern 9.1), sonst None
        self.kausal = kausal        # False unter readback: zaehlt fuer Kreise wie prev (kern 4.1 Nr. 5)

    def but(self, **kw):
        c = Cx(self.island, self.bodies, self.gpu, self.branches, self.defining, self.top, self.op, self.start,
               self.ew, self.frei, self.kausal)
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
        # --- Fassung 2 ---
        self.dups = []                  # (name, zeile): Name zweimal im selben let
        self.start_viol = []            # (zeile, was): eigener Zustand oder send im Startwert eines prev
        self.gpu_string = []            # (zeile, was): Liste, String oder Events in einem GPU-Koerper
        self.begrenzt = set()           # Atome, die als erstes Argument von bounded stehen (E11)
        self.fnvals = []                # (zeile, ort, text): Funktionswert, wo keiner stehen darf
        self.portreads = []             # dict je (port insel name …)
        self.frei_viol = []             # (ort, zeile, text): Verstoss gegen "umgebungsfrei"
        self.decl_state = []            # (zeile, was, deklaration): Zustand in einer Deklaration
        self.decl_sends = []            # (zeile, deklaration)
        self.ew_events = []             # (zeile, text): Events in einem every-when-Koerper
        self.gpu_fail = []              # (zeile, kopf): etwas, das scheitern kann, im GPU-Koerper
        self.typen = []                 # (typausdruck, zeile, ort)
        self.enums, self.recopts, self.natives = {}, {}, {}
        self.decl_heads = set()
        self.last_fn = None
        self.decl = None
        self.kws = []                   # (keyword, zeile): jedes Keyword der Datei
        self.kontext = []               # (zeile, name, was): Funktion liest Kontext und wird woanders aufgerufen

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
        # kern 4.2 Nr. 1: Der Startwert hat keinen eigenen Zustand. prev auf einen Namen von aussen
        # bleibt hier ohne Fund (im fn ist es erlaubt, 3 Nr. 4; fuer den Startwert sagt der Text nichts).
        if cx.start and (expr or binding is None or getattr(binding, 'im_start', False)):
            self.start_viol.append((line, what))
        im_fn = any(b.sort == 'fn' for b in cx.bodies)
        if cx.frei and not im_fn:
            self.frei_viol.append((cx.frei, line, f'hat Zustand ({what})'))
        elif cx.island == '(deklaration)' and not cx.bodies:
            self.decl_state.append((line, what, self.decl))

    def note_read(self, cx, line, what):
        """kern.md 3 Nr. 8: Lesen ist ein Eingang am Ort des Aufrufs."""
        for b in cx.bodies:
            b.reads.append((line, what))
        if cx.frei:
            self.frei_viol.append((cx.frei, line, f'liest {what}'))

    def is_op_name(self, name):
        return name in self.ops or name in self.glob['ops']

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
            if cx.gpu:
                self.gpu_string.append((x.line, f'String {x.t}'))
            return ('cpu', 'String')
        if is_kw(x):
            return ('kw', x.t)
        base, *fields = x.t.split('.')
        b, forward = self.resolve(base, in_prev)
        if b is None:
            if base in READ_ATOMS:
                self.note_read(cx, x.line, base)
                return ('cpu', 'Float')
            if not fields and self.is_op_name(base):
                return ('fn',)      # der blosse Name eines Operators ist ein Funktionswert (kern 3 Nr. 4)
            return UNK
        self.refs.append((x, b))
        if not in_prev:
            if cx.kausal:           # unter readback zaehlt ein Lesen nicht als Kante (kern 4.1 Nr. 5)
                for d in cx.defining:
                    d.deps.add(b)
            if forward:
                self.fwd.append((cx.defining[-1] if cx.defining else None, b, x.line))
        if b.kind[0] == 'events':
            if cx.ew and len(b.ew) < len(cx.ew):
                self.ew_events.append((x.line, f"Events '{b.name}' im Koerper eines every-when gelesen"))
            for body in cx.bodies:
                if body.sort == 'fn' and body not in b.bodies:
                    body.cap_events.add(b.name)
        if not fields:
            if cx.gpu and id(x) not in self.begrenzt and \
                    (b.kind[0] in ('list', 'events') or b.kind == ('cpu', 'String')):
                aussen = next((q for q in cx.bodies if q.gpu), None)
                if aussen is not None and aussen not in (b.bodies or ()):
                    art = {'list': 'Liste', 'events': 'Events'}.get(b.kind[0], 'String')
                    weg = '; eine Liste geht als (bounded liste n)' if art == 'Liste' else ''
                    self.gpu_string.append((x.line, f"{art} '{b.name}' von aussen gelesen{weg}"))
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
                if n.t in frame.all and n.t != '_':
                    self.dups.append((n.t, n.line))
                b = Binding(n.t, n.line, bodies=cx.bodies, frame=frame, index=i)
                b.init, b.island, b.atom = e, cx.island, n
                b.im_start = cx.start
                b.ew = cx.ew
                frame.all[n.t] = b
                self.bindings.append(b)
        self.scopes.append((frame, table))
        for i, (n, e) in enumerate(pairs):
            frame.current = i
            b = frame.all.get(n.t) if is_sym(n) else None
            k = self.walk(e, cx.but(defining=cx.defining + ((b,) if b else ())))
            if b:
                b.kind = k
                if k == ('fn',) and is_call(e, 'fn'):
                    b.fnbody = self.last_fn
                    b.cxsig = (cx.ew, cx.branches, cx.bodies)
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
        self.body(x.items[2:], cx.but(bodies=bodies, gpu=body.gpu, top=False, start=False))
        self.scopes.pop()
        self.last_fn = body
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
        if any(k == ('fn',) for k in ks):
            self.fnvals.append((x.line, 'zweig', 'if liefert eine Funktion'))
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
        if any(k == ('fn',) for k in ks):
            self.fnvals.append((x.line, 'zweig', 'match liefert eine Funktion'))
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
        if bk == ('fn',):
            self.fnvals.append((x.line, 'liste', 'for-each liefert je Element eine Funktion'))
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
                               start_text=text(start) if start is not None else None, kind=kind, cx=cx,
                               sk=sk, tk=tk))
        self.note_state(cx, x.line, f'prev {text(target)}', binding=b, expr=not is_sym(target))
        return kind

    def f_send(self, x, cx):
        val = x.items[1] if len(x.items) > 1 else None
        port = x.items[3] if len(x.items) > 3 else None
        k = self.walk(val, cx) if val is not None else UNK
        self.sends.append(dict(line=x.line, value=val, kind=k, port=port.t if is_atom(port) else None, cx=cx))
        for b in cx.bodies:
            b.sends.append(x.line)
        if cx.start:                            # 9.1: der Startwert ist rein
            self.start_viol.append((x.line, 'send'))
        if k == ('fn',):
            self.fnvals.append((x.line, 'port', 'eine Funktion wird gesendet'))
        im_fn = any(b.sort == 'fn' for b in cx.bodies)
        if cx.frei and not im_fn:
            self.frei_viol.append((cx.frei, x.line, 'sendet'))
        elif cx.island == '(deklaration)' and not cx.bodies:
            self.decl_sends.append((x.line, self.decl))
        return ('cpu', 'Unit')

    def f_port(self, x, cx):
        isl = x.items[1].t if len(x.items) > 2 and is_atom(x.items[1]) else None
        name = x.items[2].t if len(x.items) > 2 and is_atom(x.items[2]) else None
        opts, i = {}, 3
        while i < len(x.items):                 # Angaben am Leser: :read, :init, :lag (E15, N11)
            if is_kw(x.items[i]) and i + 1 < len(x.items):
                opts[x.items[i].t] = x.items[i + 1]
                self.walk(x.items[i + 1], cx)
                i += 2
            else:
                self.walk(x.items[i], cx)
                i += 1
        known = isl in self.islands and isl != 'main'
        out = self.islands.get(isl, {}).get('out', {}).get(name)
        kind = out['kind'] if out else ('unk', 'port')
        self.note_read(cx, x.line, f'(port {isl} {name})')
        rd = opts.get(':read')
        if is_atom(rd) and rd.t == ':interpolated':     # zaehlt als Zustand (kern 3 Nr. 8)
            self.note_state(cx, x.line, f'(port {isl} {name} :read :interpolated)', expr=True)
        if kind[0] == 'events':
            for b in cx.bodies:
                b.reads_events.append(x.line)
            if cx.ew:
                self.ew_events.append((x.line, f'Events aus (port {isl} {name}) im Koerper eines every-when gelesen'))
        self.portreads.append(dict(line=x.line, isl=isl, name=name, opts=opts, known=known, out=out, kind=kind, cx=cx))
        return kind

    def f_control(self, x, cx):
        """Der Name eines Controls ist kein Ausdruck; `(let [wobble (control wobble)] …)` ist kein Kreis."""
        for a in x.items[2:]:
            self.walk(a, cx)
        self.note_read(cx, x.line, f"(control {x.items[1].t if len(x.items) > 1 and is_atom(x.items[1]) else '?'})")
        return CPU

    def f_entered_(self, x, cx):
        for b in cx.bodies:
            if b.sort == 'fn' and len(cx.branches) > b.branch_depth:
                b.entered.append(x.line)
        self.note_read(cx, x.line, '(entered?)')
        return ('cpu', 'Bool')

    def f_every_when(self, x, cx):
        self.note_state(cx, x.line, head_of(x), expr=True)
        ck = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        self.conds.append((head_of(x), ck, x.line, cx))
        if head_of(x) in ('every-when', 'every'):       # langsamer Kontext (kern 7 Nr. 9)
            k = self.body(x.items[2:], cx.but(ew=cx.ew + (x,)))
        else:
            k = self.body(x.items[2:], cx)
        if k == ('fn',):
            self.fnvals.append((x.line, 'form', f'{head_of(x)} liefert eine Funktion'))
        return k

    f_hold_when = f_every = f_every_when

    def f_reset_when(self, x, cx):
        ck = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        self.conds.append(('reset-when', ck, x.line, cx))
        k = self.body(x.items[2:], cx)
        if k == ('fn',):
            self.fnvals.append((x.line, 'form', 'reset-when liefert eine Funktion'))
        return k

    def f_try(self, x, cx):
        """(try e :else y), (try e :hold start): Umschreibungen auf catch (kern 1.1, NE 5.2b)."""
        k = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        i = 2
        while i < len(x.items):
            if is_kw(x.items[i]) and i + 1 < len(x.items):
                if x.items[i].t == ':hold':                 # eine Zelle
                    self.note_state(cx, x.line, 'try … :hold', expr=True)
                self.walk(x.items[i + 1], cx)
                i += 2
            else:
                self.walk(x.items[i], cx)
                i += 1
        if k == ('fn',):
            self.fnvals.append((x.line, 'form', 'try liefert eine Funktion'))
        return k

    def f_catch(self, x, cx):
        k = self.walk(x.items[1], cx) if len(x.items) > 1 else UNK
        if k == ('fn',):
            self.fnvals.append((x.line, 'form', 'catch faengt eine Funktion'))
        return ('cpu', 'Result')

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
            if h == 'bounded' and not pos and is_atom(a):   # (bounded liste n) macht aus der Liste eine Seq (E11)
                self.begrenzt.add(id(a))
            if h == 'readback' and not pos:     # readback zaehlt fuer die Kausalitaet wie prev (kern 4.1 Nr. 5)
                return self.walk(a, cx.but(kausal=False))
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

        # ---- Fassung 2 ----
        if h in READ_HEADS:                                  # (rel …), (random …), (texture …), (stored …)
            self.note_read(cx, x.line, f'({h} …)')
        if cx.frei and op is not None:
            if op.get('reads'):
                self.frei_viol.append((cx.frei, x.line, f"ruft '{h}' auf, und das liest: {', '.join(sorted(op['reads']))}"))
            if op.get('sends'):
                self.frei_viol.append((cx.frei, x.line, f"ruft '{h}' auf, und das sendet"))
        if cx.gpu and h == 'format':                         # 9.2: Strings im GPU-Koerper
            self.gpu_string.append((x.line, 'format baut einen String'))
        if cx.gpu and h == 'list':                           # 9.2: etwas anlegen im GPU-Koerper
            self.gpu_string.append((x.line, 'list legt eine Liste an'))
        if cx.gpu and (h == 'raise' or h.endswith('!')):     # nichts scheitert in einem GPU-Koerper (NE 5.2b)
            self.gpu_fail.append((x.line, h))
        fn_pos = [a for a, k in pos if k == ('fn',)]
        fn_kw = [k_ for k_, (a, k) in kw.items() if k == ('fn',)]
        if h == 'list' and fn_pos:
            self.fnvals.append((x.line, 'liste', 'eine Funktion als Element einer Liste'))
        if h == 'append' and len(pos) > 1 and pos[1][1] == ('fn',):
            self.fnvals.append((x.line, 'liste', 'eine Funktion wird an eine Liste gehaengt'))
        if h in ('=', '<', '>', '<=', '>=') and fn_pos:
            self.fnvals.append((x.line, 'vergleich', f'Funktionen lassen sich nicht vergleichen ({h})'))
        if h[0].isupper() and (fn_pos or fn_kw) and cx.island != '(deklaration)':
            wo = ', '.join(fn_kw) or 'Payload'
            self.fnvals.append((x.line, 'record', f'eine Funktion in einem Wert vom Typ {h} ({wo})'))
        lop = self.ops.get(h) or self.glob.get('gruppe', {}).get(str(self.path), {}).get('ops', {}).get(h)
        if lop is not None and lop.get('params'):
            for (pname, ptype), (a, k) in zip([q for q in lop['params'] if q[0] not in lop.get('named', ())], pos):
                if k == ('fn',) and is_atom(ptype) and ptype.t[:1].islower():
                    self.fnvals.append((x.line, 'typvariable',
                                        f"Parameter '{pname}' von {h} hat den Typ {ptype.t}; eine Typvariable steht nie fuer eine Funktion"))
        lb, lfwd = self.resolve(h)
        if lb is not None:                       # der Aufruf einer Funktion an einem Namen meint diesen Namen
            self.refs.append((x.items[0], lb))
            if cx.kausal:
                for d in cx.defining:
                    d.deps.add(lb)
            if lfwd:
                self.fwd.append((cx.defining[-1] if cx.defining else None, lb, x.line))
        if lb is not None and lb.fnbody is not None:
            zeit = sorted({w for _, w in lb.fnbody.reads if w in ('tick-dt', 'tick-rate')})
            ort = sorted({w.split(' ')[0].strip('()') for _, w in lb.fnbody.reads
                          if w == '(entered?)' or w.startswith('(random') or w.startswith('(new-id')})
            ew0, br0, bo0 = lb.cxsig
            was = (zeit if cx.ew != ew0 else []) + (ort if (cx.branches != br0 or cx.bodies != bo0 or cx.ew != ew0) else [])
            if was:
                self.kontext.append((x.line, h, ', '.join(was)))
        if cx.ew and lb is not None and lb.fnbody is not None and len(lb.ew) < len(cx.ew) \
                and (lb.fnbody.cap_events or lb.fnbody.reads_events):
            self.ew_events.append((x.line, f"Funktion '{h}' von aussen faengt Events ein und wird im Koerper eines every-when aufgerufen"))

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
        elif h in LIB_RASTER_SOURCE or h in LIB_RASTER_FILTER or h == 'texture':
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
        elif h == 'format':
            ret = ('cpu', 'String')
        elif h in ('control', 'seconds', 'stored', 'random', 'hash'):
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
                               stateful=stateful, kinds=kinds, ret=ret, args=args))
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
        for name, isl in self.glob.get('ext_islands', {}).get(str(self.path), {}).items():
            self.islands[name] = dict(isl, extern=True)
        for f in forms:                         # erst Definitionen, damit (port …) Arten kennt
            if is_call(f, 'defisland'):
                self.read_island(f)
        self.scopes.append((None, {}))
        for f in forms:
            h = head_of(f)
            if h in ('defrecord', 'defenum'):       # :else an einem Feld ist umgebungsfrei (kern 9.1, N11)
                self.walk_felder(f)
                continue
            if h in ('module', 'use', 'definterface', 'derive'):
                continue
            if h in ('defop', 'defop-'):
                self.walk_op(f)
            elif h == 'defisland':
                self.walk_island(f)
            elif h == 'instance':
                for m in f.items[3:]:
                    if isinstance(m, Lst) and len(m.items) > 1:
                        fn = Lst('(', [Atom('fn', m.line)] + m.items[1:], m.line)
                        self.f_fn(fn, Cx(island=None, op='instance', frei='Methode eines Interface'), owner='instance')
            elif h is not None and (h[0].isupper() or h.startswith('def')):
                self.heads.append((h, f.line))
                self.decl = h
                self.decl_heads.add(h)
                self.walk_decl(f)
                self.decl = None
            else:
                self.walk(f, Cx(island='main'))
        self.scopes.pop()

    def walk_felder(self, f):
        def feld(q):
            for j in range(2, len(q.items) - 1):
                if is_kw(q.items[j]) and q.items[j].t == ':else':
                    self.walk(q.items[j + 1], Cx(island='(deklaration)', top=False, frei=':else an einem Feld'))
        for q in f.items[2:]:
            if not isinstance(q, Lst):
                continue
            if head_of(f) == 'defrecord':
                feld(q)
            else:                                   # defenum: Felder im Payload eines Falls
                for r in q.items[1:]:
                    if isinstance(r, Lst):
                        feld(r)

    def walk_decl(self, f):
        """Deklaration (W6). Ausdruecke und Delegates darin sind rein; :run ist seit NF Schritt 1 ein Koerper
        mit eigener Island; :expect an Test, :else an Stored und Migrate sind umgebungsfrei (kern 9.1)."""
        h = head_of(f)
        base = Cx(island='(deklaration)', top=False)
        items, i = f.items[1:], 0
        while i < len(items):
            a = items[i]
            if is_kw(a) and i + 1 < len(items):
                v = items[i + 1]
                if a.t == ':run' and not is_call(v, 'fn'):
                    self.scopes.append((None, {}))
                    self.walk(v, Cx(island=f'({h} :run)'))
                    self.scopes.pop()
                elif a.t == ':expect' and h == 'Test':
                    self.walk(v, base.but(frei='Delegate in Test :expect'))
                elif a.t == ':else' and h == 'Stored':
                    self.walk(v, base.but(frei=':else an Stored'))
                else:
                    self.walk(v, base)
                i += 2
            else:
                self.walk(a, base.but(frei='Migrate') if h == 'Migrate' else base)
                i += 1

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


def read_more(forms):
    """Fassung 2: Enums (Fall -> Felder), Angaben an Record-Feldern, native Operatoren."""
    enums, recopts, natives = {}, {}, {}
    for f in forms:
        h = head_of(f)
        if h == 'defenum' and len(f.items) > 1 and is_atom(f.items[1]):
            for c in f.items[2:]:
                if isinstance(c, Lst) and c.items and is_atom(c.items[0]):
                    enums[c.items[0].t] = dict(enum=f.items[1].t, line=c.line, felder=[
                        (q.items[0].t if isinstance(q, Lst) and q.items and is_atom(q.items[0]) else None)
                        for q in c.items[1:]],
                        ohne_namen=[q for q in c.items[1:] if not isinstance(q, Lst)])
        elif h == 'defrecord' and len(f.items) > 1 and is_atom(f.items[1]):
            recopts[f.items[1].t] = {}
            for q in f.items[2:]:
                if isinstance(q, Lst) and len(q.items) > 1 and is_atom(q.items[0]):
                    o = {q.items[j].t: q.items[j + 1] for j in range(2, len(q.items) - 1) if is_kw(q.items[j])}
                    recopts[f.items[1].t][q.items[0].t] = dict(opts=o, typ=q.items[1], line=q.line)
        elif h == 'defnative' and len(f.items) > 1 and is_atom(f.items[1]):
            o, i = {}, 2
            while i < len(f.items):
                if is_kw(f.items[i]) and i + 1 < len(f.items):
                    o[f.items[i].t] = f.items[i + 1]
                    i += 2
                else:
                    i += 1
            natives[f.items[1].t] = dict(name=f.items[1].t, opts=o, line=f.line)
    return enums, recopts, natives


def read_defs(forms):
    """Definitionen einer Datei: Operatoren und Records."""
    ops, records = {}, {}
    for f in forms:
        h = head_of(f)
        if h in ('defop', 'defop-') and len(f.items) > 2 and is_atom(f.items[1]):
            params, i = [], 2
            named, named_kw = set(), set()
            if isinstance(f.items[2], Lst) and f.items[2].br == '[':
                vec = f.items[2].items
                for j, p in enumerate(vec):
                    if isinstance(p, Lst) and p.items and is_atom(p.items[0]):
                        params.append((p.items[0].t, p.items[1] if len(p.items) > 1 else None))
                        if j > 0 and is_kw(vec[j - 1]):       # K1 Regel 1: benannt
                            named.add(p.items[0].t)
                            named_kw.add(vec[j - 1].t)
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
                                     flags=flags, texel=texel, gpu=':gpu' in flags, state=False,
                                     named=named, named_kw=named_kw, npos=len(params) - len(named),
                                     sig=f.items[2] if isinstance(f.items[2], Lst) and f.items[2].br == '[' else None,
                                     retnode=f.items[i - 1] if ret != UNK or (i >= 2 and is_atom(f.items[i - 2]) and f.items[i - 2].t == '->') else None)
        elif h == 'defrecord' and len(f.items) > 1 and is_atom(f.items[1]):
            records[f.items[1].t] = {p.items[0].t: p.items[1] for p in f.items[2:]
                                     if isinstance(p, Lst) and len(p.items) > 1 and is_atom(p.items[0])}
    return ops, records


def collect_types(forms):
    """Jeder Typausdruck mit seinem Ort: 'signatur', 'record:Name', 'enum:Name', 'port'."""
    out = []
    for f in forms:
        h = head_of(f)
        if h in ('defop', 'defop-', 'defnative') and len(f.items) > 2:
            vec = f.items[2]
            if isinstance(vec, Lst) and vec.br == '[':
                for q in vec.items:
                    if isinstance(q, Lst) and len(q.items) > 1:
                        out.append((q.items[1], q.line, 'signatur'))
            for j, a in enumerate(f.items):
                if is_atom(a) and a.t == '->' and j + 1 < len(f.items):
                    out.append((f.items[j + 1], f.line, 'signatur'))
        elif h == 'defrecord' and len(f.items) > 1:
            for q in f.items[2:]:
                if isinstance(q, Lst) and len(q.items) > 1:
                    out.append((q.items[1], q.line, 'record:' + text(f.items[1])))
        elif h == 'defenum' and len(f.items) > 1:
            for c in f.items[2:]:
                if isinstance(c, Lst):
                    for q in c.items[1:]:
                        if isinstance(q, Lst) and len(q.items) > 1:
                            out.append((q.items[1], q.line, 'enum:' + text(f.items[1])))
        elif h == 'defisland':
            for j, a in enumerate(f.items):
                if is_kw(a) and a.t in (':in', ':out') and j + 1 < len(f.items) and isinstance(f.items[j + 1], Lst):
                    for q in f.items[j + 1].items:
                        if isinstance(q, Lst) and len(q.items) > 1:
                            out.append((q.items[1], q.line, 'port'))
    return out


def type_heads(t, acc=None):
    acc = set() if acc is None else acc
    if is_atom(t):
        acc.add(t.t)
    elif isinstance(t, Lst):
        for i in t.items:
            type_heads(i, acc)
    return acc


def heads_in(x, acc):
    if isinstance(x, Lst):
        if is_call(x):
            acc.add(x.items[0].t)
            if x.items[0].t == 'try' and any(is_kw(i) and i.t == ':hold' for i in x.items):
                acc.add('try:hold')
        for i in x.items:
            heads_in(i, acc)
    elif is_atom(x) and x.t.split('.')[0] in READ_ATOMS:
        acc.add('@' + x.t.split('.')[0])            # lesendes Atom, als '@now' gefuehrt
    return acc


def entered_im_zweig(x, im_zweig=False):
    """kern 3 Nr. 1: (entered?) in einem eigenen Zweig ist Zustand. Die Bedingung eines if, when oder
    match gehoert zum Kontext davor; dort ist (entered?) Lesen am Kontext des Aufrufs (3 Nr. 8)."""
    if not isinstance(x, Lst):
        return False
    if is_call(x, 'entered?'):
        return im_zweig
    if is_call(x) and x.items[0].t in ('if', 'when', 'match'):
        return (len(x.items) > 1 and entered_im_zweig(x.items[1], im_zweig)) or \
            any(entered_im_zweig(i, True) for i in x.items[2:])
    return any(entered_im_zweig(i, im_zweig) for i in x.items)


def derive_state(ops, more=None):
    """kern.md 3 Nr. 1: Ein Operator hat Zustand, wenn in seinem Koerper eine Zelle entsteht oder
    wenn er einen Operator mit Zustand aufruft. Kleinster Fixpunkt."""
    more = more or {}
    for o in ops.values():
        o['heads'] = set()
        for b in o['body']:
            heads_in(b, o['heads'])
        if any(entered_im_zweig(b) for b in o['body']):
            o['heads'].add('entered?:zweig')
    changed = True
    while changed:
        changed = False
        for o in ops.values():
            if o['state']:
                continue
            for h in o['heads']:
                other = ops.get(h) or more.get(h)
                if h in STATE_FORMS or h == 'entered?:zweig' or (other and other['state']) or \
                        (other is None and h in LIB_STATE):
                    o['state'] = True
                    changed = True
                    break
    # Fassung 2: "liest" und "sendet" (kern 9.4), ebenfalls durch Aufrufe hindurch.
    for o in ops.values():
        o['reads'] = {h for h in o['heads'] if h in READ_HEADS} | {h[1:] for h in o['heads'] if h.startswith('@')}
        o['sends'] = 'send' in o['heads']
    changed = True
    while changed:
        changed = False
        for o in ops.values():
            for h in o['heads']:
                other = ops.get(h) or more.get(h)
                if other is None or other is o:
                    continue
                neu = other.get('reads', set()) - o['reads']
                if neu:
                    o['reads'] |= neu
                    changed = True
                if other.get('sends') and not o['sends']:
                    o['sends'] = True
                    changed = True


FORMS = {'let', 'fn', 'if', 'when', 'match', 'for-each', 'prev', 'send', 'port', 'control', 'entered?',
         'every-when', 'hold-when', 'every', 'reset-when', 'do', 'try', 'catch'}


# ----------------------------------------------------------------------------
# 3 Regeln
# ----------------------------------------------------------------------------
REGELN = []


def regel(code, quelle, art='Fehler', seit=None):
    """seit: None fuer Regeln der ersten Fassung (Stand 02.12.), sonst das Datum der Entscheidung."""
    def deco(fn):
        REGELN.append(dict(code=code, quelle=quelle, art=art, fn=fn, name=fn.__name__, seit=seit))
        return fn
    return deco


def reach_ops(F, h, seen=None):
    """Alle Koepfe, die ein Aufruf von h erreicht (durch Operatoren des Korpus hindurch)."""
    seen = set() if seen is None else seen
    o = F.op_info(h)
    if o is None or h in seen:
        return seen
    seen.add(h)
    for g in o.get('heads', ()):
        if F.op_info(g) is not None:
            reach_ops(F, g, seen)
        else:
            seen.add(g)
    return seen


def island_exact(F, cx):
    o = F.islands.get(cx.island, {}).get('opts', {}).get(':replicate')
    return is_atom(o) and o.t == ':exact'


def lokal(F, key):
    """Definitionen des Programms: der Datei, bei einem Projekt aller seiner Dateien. Nicht des ganzen
    Korpus: Dort tragen verschiedene Programme denselben Namen fuer Verschiedenes (bloom, Go, Blob)."""
    d = dict(F.glob.get('gruppe', {}).get(str(F.path), {}).get(key, {}))
    d.update(getattr(F, key))
    return d


def natives_of(F):
    n = dict(F.glob.get('natives', {}))
    n.update(F.natives)
    return n


def nicht_klein(F, c):
    """kern.md 7 Nr. 15, grob: rechnet ueber eine Sammlung oder ein Raster, hat eine Schleife, baut einen
    String oder ruft nativen Code. Genauer geht es erst mit Typen."""
    h = c['head']
    if h in ('fold', 'iterate', 'iterate-until', 'iterate-all', 'filter', 'format') or h in LIB_AGGREGATE:
        return True
    if c['ret'][0] in ('raster', 'list', 'pool', 'seq') or c['ret'] == ('cpu', 'String'):
        return True
    return h in natives_of(F)


def fn_nutzt_parameter(x):
    """Liest der Koerper eines (fn [p …] …) einen seiner Parameter?"""
    if not (is_call(x, 'fn') and len(x.items) > 2 and isinstance(x.items[1], Lst)):
        return False
    namen = {p.t for p in x.items[1].items if is_sym(p)}

    def drin(y):
        if is_atom(y):
            return is_sym(y) and y.t.split('.')[0] in namen
        return any(drin(i) for i in y.items)
    return any(drin(b) for b in x.items[2:])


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


@regel('E-NAME-03', 'kern 2 Nr. 1 (W10, E5)')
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


@regel('E-REIN-04', 'kern 4.4 Nr. 5, 9.1 (E7)')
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


@regel('E-ZUSTAND-02', 'kern 4.1 Nr. 1 (E1)')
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
    # Fassung 2 (NF Schritt 2): gilt durch Operatoren hindurch; der Fehler steht am Aufruf und nennt den Weg.
    gpu_ops = {p['cx'].op for p in F.prevs if p['cx'].op and (
        p['kind'][0] in ('raster', 'gpuval') or (p['kind'][0] == 'pool' and p['kind'][1] == 'gpu'))}
    for c in F.calls:
        if not exact(c['cx']) or F.op_info(c['head']) is None:
            continue
        weg = reach_ops(F, c['head'])
        if 'readback' in weg:
            yield c['line'], f"Aufruf von '{c['head']}' in der :exact-Island '{c['cx'].island}' erreicht readback"
        for h in sorted(weg & gpu_ops):
            yield c['line'], f"Aufruf von '{c['head']}' in der :exact-Island '{c['cx'].island}' erreicht GPU-Zustand in '{h}'"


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
        if lp['head'] == 'iterate-until' and len(pos) > 2 and pos[0][1][0] == 'raster' and lp['cx'].top \
                and fn_nutzt_parameter(pos[2][0]):
            yield lp['line'], 'Der Abbruch von iterate-until ueber Raster haengt an GPU-Daten'


@regel('E-SCHLEIFE-02', 'kern 6.3 Nr. 2 (E10)')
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
    seen = set()
    for line, what in F.gpu_string:
        if line not in seen:
            seen.add(line)
            yield line, f"{what}: in einem GPU-Koerper gibt es keine Listen, Strings und Events"


@regel('E-TYP-05', 'kern 3 Nr. 7 (E1)')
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
        if o['name'] in reach(o, set()) and (o['state'] or o.get('sends')):
            was = 'hat Zustand' if o['state'] else 'sendet'
            yield o['line'], f"Operator '{o['name']}' ruft sich selbst auf und {was}"


@regel('E-FORM-01', 'kern 1.5')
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
    for kw_, line in F.kws:                       # Fassung 2
        if kw_ == ':const':
            yield line, '`:const` gibt es nicht; gebacken wird beim Export (kern 7 Nr. 19)'
    for r in F.portreads:
        if ':start' in r['opts']:
            yield r['line'], '`:start` am Port heisst `:init` (N11)'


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


@regel('W-HINWEIS-01', 'kern 4.5 Nr. 3, 9.3 (E3; NF Schritt 3 erster Teil)', 'Hinweis')
def key_ohne_zustand(F):
    for fe in F.foreachs:
        if fe['key'] is None or fe['body'].state:
            continue
        # Nachtrag vom 03.12.: gilt nicht, wenn im Koerper etwas je Element stehen bleibt (nicht klein).
        steht = any(fe['body'] in c['cx'].bodies and nicht_klein(F, c) for c in F.calls) or \
            any(fe['body'] in g['cx'].bodies for g in F.foreachs if g is not fe)
        if not steht:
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

@regel('E-REIN-05', 'kern 4.2 Nr. 1, 9.1 (E6)')
def startwert_mit_zustand(F):
    seen = set()
    for line, what in F.start_viol:
        if (line, what) not in seen:
            seen.add((line, what))
            yield line, f"{what} im Startwert eines prev; der Startwert ist rein (Lesen ist erlaubt)"


@regel('E-REIN-06', 'kern 3 Nr. 2, 9.1 (W3)')
def pure_verletzt(F):
    for o in F.ops.values():
        b = o.get('bodyfacts')
        if ':pure' in o['flags'] and (o['state'] or o.get('sends') or (b and b.sends)):
            yield o['line'], f"Operator '{o['name']}' sagt :pure zu, hat aber Zustand oder sendet"


@regel('E-GPU-08', 'kern 9.2 (E11, W7)')
def id_im_gpu_pool(F):
    for c in F.calls:
        r = c['ret']
        if c['head'] == 'pool' and r[1] == 'gpu' and r[2]:
            rec = F.record(r[2]) or {}
            ids = [f for f, t in rec.items() if is_atom(t) and t.t == 'Id']
            if ids:
                yield c['line'], f"Feld {', '.join(ids)} vom Typ Id im Element eines GPU-Pools ({r[2]})"


@regel('E-GPU-09', 'kern 5.3 Nr. 4, 9.2 (E11)')
def fold_ueber_gpu_pool(F):
    for lp in F.loops:
        if lp['head'] == 'fold' and len(lp['pos']) > 1 and lp['pos'][1][1][:2] == ('pool', 'gpu'):
            yield lp['line'], 'fold ueber einen GPU-Pool'


@regel('E-GPU-10', 'kern 5.2 Nr. 4, 9.2 (E11)')
def foreach_ueber_zwei_pools(F):
    for fe in F.foreachs:
        if sum(1 for k in fe['kinds'] if k[0] == 'pool') > 1:
            yield fe['line'], 'for-each ueber zwei Pools'


@regel('E-SAMMLUNG-02', 'kern 5.1 (E11)', seit='30.11.2026; ohne Regel in Fassung 1')
def pool_record_wechselnder_groesse(F):
    for c in F.calls:
        r = c['ret']
        if c['head'] == 'pool' and r[2]:
            rec = F.record(r[2]) or {}
            var = [f for f, t in rec.items() if (t.t if is_atom(t) else head_of(t)) in VARIABLE_SIZE]
            if var:
                yield c['line'], f"Feld {', '.join(var)} wechselnder Groesse im Element eines Pools ({r[2]}); ein Pool traegt Records fester Groesse"


@regel('(ohne Code) :key am Pool', 'kern 5.2 Nr. 4 (E11); anders 9.2')
def key_am_cpu_pool(F):
    for fe in F.foreachs:
        if fe['key'] is not None and any(k[:2] == ('pool', 'cpu') for k in fe['kinds']):
            yield fe['line'], ':key an einem for-each ueber einen CPU-Pool'


@regel('E-GPU-12', 'kern 9.2 (E11)')
def send_im_gpu_koerper(F):
    for s in F.sends:
        if s['cx'].gpu and s['cx'].bodies and s['cx'].bodies[-1].sort == 'each':
            yield s['line'], 'send pro Element im GPU-Koerper'


@regel('E-GPU-13', 'kern 6.3 Nr. 4 (E10)')
def readback_form(F):
    for c in F.calls:
        if c['head'] == 'readback':
            if len(c['pos']) < 2:
                yield c['line'], 'readback ohne Startwert'
            if not c['cx'].top:
                yield c['line'], 'readback steht nicht auf oberster Ebene'


@regel('E-SAMMLUNG-01', 'kern 5.3 Nr. 3 (E2, E9 Regel 16, E11, N11)')
def aggregat_form(F):
    for c in F.calls:
        if c['head'] not in LIB_AGGREGATE:
            continue
        if any(k == ('fn',) for _, k in c['pos']):
            yield c['line'], f"Aggregat {c['head']} mit Delegate"
        if c['head'] in ('mean', 'min-of', 'max-of') and ':else' not in c['kw']:
            alt = ' (steht als :empty da)' if ':empty' in c['kw'] else ''
            yield c['line'], f"{c['head']} ohne :else{alt}"


@regel('E-FORM-02', 'kern 10.2 K4')
def if_zwei_zweige(F):
    for line, n in F.ifs:
        if n != 2:
            yield line, f'if mit {n} statt zwei Zweigen'



# ---- Fassung 2: Regeln nach dem Entscheidungsstand vom 03.12.2026 -------------------------------------------

@regel('E-NAME-02', 'kern 2 Nr. 1 (W10)', seit='01.12.2026; ohne Regel in Fassung 1')
def name_doppelt(F):
    for name, line in F.dups:
        yield line, f"Name '{name}' wird im selben let zweimal gebunden"


@regel('E-FUNKTION-01', 'kern 3 Nr. 4 (NF Schritt 1)', seit='03.12.2026')
def funktion_aus_form(F):
    for line, ort, msg in F.fnvals:
        if ort in ('zweig', 'form'):
            yield line, msg + '; eine Form liefert nie eine Funktion, ausser let und fn'


@regel('E-FUNKTION-02', 'kern 3 Nr. 4 (NF Schritt 1)', seit='03.12.2026')
def funktion_als_datum(F):
    for line, ort, msg in F.fnvals:
        if ort in ('liste', 'record', 'port'):
            yield line, msg + '; Funktionen sind Programm, keine Daten'
    for p in F.prevs:
        b = p['binding']
        if p['sk'] == ('fn',) or p['tk'] == ('fn',) or (b is not None and not p['fields'] and b.kind == ('fn',)):
            yield p['line'], f"eine Funktion in einer Zelle (prev {text(p['target'])}); Funktionen sind Programm, keine Daten"
    for t, line, ort in F.typen:
        if 'Fn' not in type_heads(t):
            continue
        if ort == 'port':
            yield line, f'Funktionstyp {text(t)} an einem Port; Funktionen gehen nicht ueber Ports'
        elif ort.startswith('enum:'):
            yield line, f"Funktionstyp {text(t)} im Payload von {ort[5:]}"
        elif ort.startswith('record:') and ort[7:] not in F.decl_heads:
            yield line, f"Funktionstyp {text(t)} in einem Feld von {ort[7:]}; das geht nur in Feldern von Deklarationen"


@regel('E-FUNKTION-03', 'kern 3 Nr. 4 (NF Schritt 1)', seit='03.12.2026')
def funktion_typvariable(F):
    for line, ort, msg in F.fnvals:
        if ort == 'typvariable':
            yield line, msg


@regel('E-FUNKTION-04', 'kern 3 Nr. 4 (NF Schritt 1)', seit='03.12.2026')
def funktion_vergleich(F):
    for line, ort, msg in F.fnvals:
        if ort == 'vergleich':
            yield line, msg


@regel('E-TYP-03', 'kern 3 Nr. 4 (NF Schritt 1); v0.2 InstanceMap', seit='03.12.2026')
def typ_gibt_es_nicht(F):
    for t, line, ort in F.typen:
        for name in sorted(type_heads(t) & {'Op', 'InstanceMap'}):
            yield line, f"Typ {name} gibt es nicht ({text(t)}); Zustand je Element schreibt das Programm mit for-each … :key"


@regel('E-FREI-01', 'kern 9.1, 3 Nr. 1 bis 3 (NF Schritt 2)', seit='03.12.2026')
def umgebungsfrei_verlangt(F):
    seen = set()
    for ort, line, msg in F.frei_viol:
        if (ort, line, msg) not in seen:
            seen.add((ort, line, msg))
            yield line, f'{ort} muss umgebungsfrei sein, {msg}'


@regel('E-REIN-03', 'kern 9.1, 1.4 (W3, W5, W8; NF Schritt 1)', seit='01.12.2026; ohne Regel in Fassung 1')
def zustand_in_deklaration(F):
    for line, what, decl in F.decl_state:
        if decl not in GIBT_ES_NICHT:
            yield line, f'{what} in der Deklaration {decl}, ausserhalb eines Koerpers mit eigener Island'
    for line, decl in F.decl_sends:
        if decl not in GIBT_ES_NICHT:
            yield line, f'send in der Deklaration {decl}, ausserhalb eines Koerpers mit eigener Island'


@regel('E-TAKT-01', 'kern 7 Nr. 9 (E14; NF Schritt 2)', seit='30.11.2026, durch Operatoren hindurch seit 03.12.2026')
def events_in_every_when(F):
    for line, msg in F.ew_events:
        yield line, msg
    for c in F.calls:
        if not c['cx'].ew:
            continue
        for h in sorted(reach_ops(F, c['head'])):
            o = F.ops.get(h)
            b = o.get('bodyfacts') if o else None
            if b is not None and b.reads_events:
                yield c['line'], f"Aufruf von '{c['head']}' im Koerper eines every-when; '{h}' liest Events"


@regel('E-TAKT-02', 'kern 7 Nr. 5 (E13)', seit='30.11.2026; ohne Regel in Fassung 1')
def bildtakt_exact(F):
    for isl in F.islands.values():
        t, r = isl['opts'].get(':tick'), isl['opts'].get(':replicate')
        if is_atom(t) and t.t == ':display' and is_atom(r) and r.t == ':exact':
            yield isl['line'], f"Island '{isl['name']}' laeuft im Bildtakt und ist :exact"


@regel('E-GPU-05', 'kern 1.1 Nachtrag, 10.3 (NE Schritt 1)', seit='02.12.2026')
def scheitern_im_gpu_koerper(F):
    for line, h in F.gpu_fail:
        yield line, f"'{h}' kann scheitern und steht in einem GPU-Koerper; dort scheitert nichts"


@regel('E-GPU-06', 'kern 9.2 (N31.2)', seit='01.12.2026; ohne Regel in Fassung 1')
def rekursion_im_gpu_koerper(F):
    def rek(h):
        o = F.op_info(h)
        return o is not None and any(h in reach_ops(F, g) for g in o.get('heads', ()) if F.op_info(g) is not None)
    for c in F.calls:
        if c['cx'].gpu and rek(c['head']):
            yield c['line'], f"rekursiver Operator '{c['head']}' in einem GPU-Koerper"
    for o in F.ops.values():
        if o['gpu'] and rek(o['name']):
            yield o['line'], f"Operator '{o['name']}' sagt :gpu zu und ruft sich selbst auf"


@regel('E-GPU-07', 'kern 9.2 (E3)', seit='01.12.2026; ohne Regel in Fassung 1')
def nativ_pro_element(F):
    nat = natives_of(F)
    for c in F.calls:
        if c['head'] in nat and c['cx'].gpu and c['cx'].bodies:
            yield c['line'], f"nativer Operator '{c['head']}' je Element in einem GPU-Koerper"


@regel('E-EXAKT-02', 'kern 9.4 (N23.5, N23.6; NF Schritt 2)', seit='03.12.2026')
def nativ_in_exact(F):
    nat = natives_of(F)

    def wahr(n, key):
        v = n['opts'].get(key)
        return is_atom(v) and v.t == 'true'
    for c in F.calls:
        if not island_exact(F, c['cx']):
            continue
        for h in sorted({c['head']} | reach_ops(F, c['head'])):
            n = nat.get(h)
            if n is None:
                continue
            if not wahr(n, ':deterministic'):
                yield c['line'], f"nativer Operator '{h}' weist sich nicht als deterministisch aus und laeuft in der :exact-Island '{c['cx'].island}'"
            elif ':state' in n['opts'] and not wahr(n, ':snapshot'):
                yield c['line'], f"nativer Operator '{h}' hat Zustand ohne Snapshot und laeuft in der :exact-Island '{c['cx'].island}'"


@regel('E-PORT-02', 'kern 7 Nr. 7 (E15, N11)', seit='30.11.2026; ohne Regel in Fassung 1')
def port_ohne_startwert(F):
    for r in F.portreads:
        if not r['known'] or r['out'] is None or r['kind'][0] == 'events':
            continue
        if ':init' in r['opts'] or ':init' in r['out']['opts']:
            continue
        yield r['line'], f"(port {r['isl']} {r['name']}) hat vor der ersten Nachricht keinen Wert: :init fehlt am Leser und am Port"
    for isl in F.islands.values():
        if isl.get('extern'):
            continue
        for n, p in isl['inp'].items():
            src = p['opts'].get(':from')
            if not is_atom(src) or src.t not in F.islands:
                continue
            out = F.islands[src.t]['out'].get(n)
            if out is None or p['kind'][0] == 'events' or ':init' in p['opts'] or ':init' in out['opts']:
                continue
            yield p['line'], f"Eingang '{n}' der Island '{isl['name']}' aus '{src.t}' hat vor der ersten Nachricht keinen Wert: :init fehlt"


@regel('E-PORT-03', 'nd-abschluss (Nachtrag zu E19 Regel 2; NF Schritt 2)', seit='03.12.2026')
def port_gibt_es_nicht(F):
    for r in F.portreads:
        if r['known'] and r['out'] is None:
            yield r['line'], f"Island '{r['isl']}' hat keinen Ausgang '{r['name']}'"


@regel('E-AUFRUF-01', 'kern 10.2 K1 Regeln 1 und 2', seit='01.12.2026; ohne Regel in Fassung 1')
def zahl_der_argumente(F):
    ops = lokal(F, 'ops')
    for c in F.calls:
        o = ops.get(c['head'])
        if o is None or o.get('sig') is None:
            continue
        args, npos, named = c['args'], o['npos'], set(o['named_kw'])
        if len(args) < npos:
            yield c['line'], f"'{c['head']}' hat {npos} positionelle Parameter, bekommt {len(args)}"
            continue
        rest, i, falsch = args[npos:], 0, None
        while i < len(rest):
            if is_kw(rest[i]) and rest[i].t in named and i + 1 < len(rest):
                i += 2
            else:
                falsch = rest[i]
                break
        if falsch is not None:
            was = f"das Keyword {falsch.t} ist kein Parameter" if is_kw(falsch) else 'ein Argument ist ueberzaehlig'
            yield c['line'], f"'{c['head']}' hat {npos} positionelle Parameter und die benannten {sorted(named) or 'keine'}; {was}"


@regel('E-AUFRUF-02', 'kern 10.2 K1 Regel 7 (W10)', seit='01.12.2026; ohne Regel in Fassung 1')
def enum_payload(F):
    enums = lokal(F, 'enums')
    recs = set(lokal(F, 'records'))
    for b in F.built:
        e = enums.get(b['head'])
        if e is None or b['head'] in recs:
            continue
        if b['kw']:
            yield b['line'], f"Payload von {b['head']} nach Namen ({', '.join(b['kw'])}); der Payload eines Enum-Falls ist positionell"
        elif len(b['pos']) != len(e['felder']):
            yield b['line'], f"{b['head']} hat {len(e['felder'])} Felder im Payload, bekommt {len(b['pos'])}"


@regel('E-TYP-04', 'kern 10.2 K1 Regel 7; nd-abschluss N11 (E17)', seit='01.12.2026; ohne Regel in Fassung 1')
def record_vollstaendig(F):
    recopts = lokal(F, 'recopts')
    for b in F.built:
        felder = recopts.get(b['head'])
        if felder is None:
            continue
        given = {k[1:] for k in b['kw']}
        if b['pos']:
            yield b['line'], f"Record {b['head']} wird nach Feldnamen gebaut, nicht positionell"
        fehlt = [f for f, d in felder.items() if f not in given and ':else' not in d['opts']]
        if fehlt and not b['pos']:
            yield b['line'], f"Record {b['head']} ist unvollstaendig: {', '.join(fehlt)} fehlt"
        fremd = sorted(given - set(felder))
        if fremd:
            yield b['line'], f"Record {b['head']} hat kein Feld {', '.join(fremd)}"



@regel('W-HINWEIS-03', 'kern 3 Nr. 4; nf-abschluss Abschnitt 3 (NF Schritt 1)', 'Hinweis', seit='03.12.2026')
def funktion_liest_kontext(F):
    for line, name, was in F.kontext:
        yield line, f"Funktion '{name}' liest {was} dort, wo sie steht, und wird in einem anderen Kontext aufgerufen"


@regel('W-HINWEIS-04', 'nd-abschluss (N19; readback in einer replizierten :visual-Island)', 'Hinweis', seit='01.12.2026; ohne Regel in Fassung 1')
def readback_latest_repliziert(F):
    for c in F.calls:
        o = F.islands.get(c['cx'].island, {}).get('opts', {}).get(':replicate')
        if c['head'] == 'readback' and is_atom(o) and o.t == ':visual' and ':delay' not in c['kw']:
            yield c['line'], (f"readback ohne :delay in der replizierten :visual-Island '{c['cx'].island}': :delay k haelt den Zeitpunkt "
                              "auf allen Rechnern gleich; was gemeinsam gelten soll, geht als Nachricht an eine :exact-Island")


# ---- Wortlaut: worauf sich jede Regel stuetzt (formal.md KR6) ---------------------------------------------------
WORTLAUT = {
    'kreis_ohne_prev': [('kern.md', 'Ein Kreis im Graph muss durch ein `prev` laufen.')],
    'kreis_ueber_operator': [('kern.md', 'dass ein Operator innen verzögert, zählt nicht')],
    'vorwaerts_ausserhalb_prev': [('kern.md', 'Vorwärtsverweise gibt es nur in `prev`')],
    'vorwaerts_mehrdeutig': [('kern.md', 'außer ein Vorwärtsverweis in `prev` würde dadurch mehrdeutig')],
    'zustand_im_delegate': [('kern.md', 'jeder Delegate (`fn`): kein eigener Zustand, kein `send`')],
    'send_im_delegate': [('kern.md', 'jeder Delegate (`fn`): kein eigener Zustand, kein `send`')],
    'entered_im_delegate': [('kern.md', 'In einem eigenen Zweig eines Delegates oder Texel-Operators ist `(entered?)` nicht erlaubt')],
    'startwert_ohne_typ': [('kern.md', 'Der Startwert eines `prev` bestimmt den Typ der Zelle')],
    'prev_ohne_startwert': [('kern.md', 'beim ersten Mal und nach einem Reset ist es `start`')],
    'schluessel_typ': [('kern.md', 'Schlüssel sind Ganzzahl, String, `Id` oder Enum.')],
    'groessen_ungleich': [('kern.md', 'Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind; sonst prüft die Laufzeit.')],
    'exact_auf_gpu': [('kern.md', 'GPU-Zustand, GPU-Pool oder `readback` in einer `:exact`-Island'),
                      ('kern.md', 'in einer `:exact`-Island gilt 9.2 durch Operatoren hindurch')],
    'zustand_ueber_events': [('kern.md', 'Zustand im Körper eines `for-each` über Events ist ein Fehler')],
    'if_ueber_raster': [('kern.md', '`if` und `match` werden nicht geliftet')],
    'zustand_geliftet': [('kern.md', 'Operator mit Zustand geliftet')],
    'iterate_until_ohne_max': [('kern.md', '`iterate-until` (erst prüfen, `:max` ist Pflicht)')],
    'key_auf_gpu': [('kern.md', '`:key` am `for-each` über einen GPU-Pool')],
    'gpu_wert_steuert_passes': [('kern.md', 'Schrittzahl oder Abbruch auf oberster Ebene nach einem GPU-Wert'),
                                ('kern.md', 'Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler')],
    'schrittzahl_ohne_max': [('kern.md', 'Ist die Schrittzahl kein Literal, ist `:max` Pflicht.')],
    'feld_wechselnder_groesse': [('kern.md', 'Feld wechselnder Größe im GPU-Delegate lesen')],
    'anlegen_im_gpu_koerper': [('kern.md', 'etwas anlegen oder speichern im GPU-Körper (`Seq` in ein Feld)'),
                               ('kern.md', 'Strings, Maps, Listen wechselnder Länge im GPU-Körper')],
    'zelle_und_wert': [('kern.md', 'Der Startwert eines `prev` bestimmt den Typ der Zelle')],
    'zwei_schreiber': [('kern.md', 'Ein Wert-Port hat genau einen Schreiber, ein Event-Port beliebig viele')],
    'rekursion_mit_zustand': [('kern.md', 'Rekursion ist nur reinen Operatoren auf der CPU erlaubt')],
    'form_gibt_es_nicht': [('kern.md', '### 1.5 Was es nicht gibt'), ('kern.md', '`:const` gibt es nicht; gebacken wird beim Export'),
                           ('nd-abschluss.md', '`:start` am Port (E15) wird `:init`')],
    'zustand_in_mehreren_zweigen': [('kern.md', 'Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt')],
    'index_bei_wechselnder_laenge': [('kern.md', 'Ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge')],
    'textur_pro_element': [('kern.md', 'W-KOSTEN-01 (W03, Textur pro Element)')],
    'prev_ohne_namen': [('kern.md', '`prev` über einem Ausdruck ohne Namen gibt eine Warnung')],
    'key_ohne_zustand': [('kern.md', '`:key` ohne Zustand im Körper gibt einen Hinweis (W05)'),
                         ('kern.md', 'W05 gilt nicht, wenn im Körper etwas je Element stehen bleibt')],
    'prev_zwei_startwerte': [('kern.md', 'Verschiedene Startwerte pro Leser sind erlaubt, `check` gibt einen Hinweis')],
    'vergessener_zustand': [('kern.md', 'W-ZUSTAND-04 (W06, vergessener Zustand)')],
    'startwert_mit_zustand': [('kern.md', 'Quellen sind erlaubt, Operatoren mit Zustand nicht'),
                              ('kern.md', 'Der Startwert ist ein fauler Ausdruck ohne eigenen Zustand'),
                              ('kern.md', 'Startwert eines `prev`; `:init` einer Sammlung | rein; Lesen ist erlaubt (E6)')],
    'pure_verletzt': [('kern.md', '`:pure` und `:gpu` am `defop` sind freiwillige, geprüfte Zusagen; verletzt der Körper sie, steht der Fehler an der Definition'),
                      ('kern.md', 'Rein ist er ohne Zustand und ohne `send`')],
    'id_im_gpu_pool': [('kern.md', 'Feld vom Typ `Id` im Element eines GPU-Pools')],
    'pool_record_wechselnder_groesse': [('kern.md', 'feste Zahl Plätze, belegt oder leer, Records fester Größe')],
    'fold_ueber_gpu_pool': [('kern.md', '`fold` über einen GPU-Pool')],
    'foreach_ueber_zwei_pools': [('kern.md', '`for-each` über zwei Pools')],
    'key_am_cpu_pool': [('kern.md', 'kein `:key`, nie über zwei Pools')],
    'send_im_gpu_koerper': [('kern.md', '`send` pro Element im GPU-Körper')],
    'readback_form': [('kern.md', '`(readback g start)` steht nur auf oberster Ebene')],
    'aggregat_form': [('kern.md', 'Aggregate nehmen genau eine Sammlung und keinen Delegate'),
                      ('kern.md', '`:else` ist Pflicht bei `mean`, `min-of`, `max-of`')],
    'if_zwei_zweige': [('kern.md', '`if` hat zwei Zweige gleichen Typs.')],
    'name_doppelt': [('kern.md', 'Jeder Name wird in einem `let` genau einmal gebunden')],
    'funktion_aus_form': [('kern.md', 'Eine Form liefert nie eine Funktion, außer `let` und `fn`.')],
    'funktion_als_datum': [('kern.md', 'steht nur an einem Namen, als Argument, als Vorgabe eines Parameters, als Ergebnis eines Operators oder eines `fn` und in einem Eintrag einer Deklaration'),
                           ('kern.md', 'Funktionstypen stehen nur in Signaturen und in Feldern von Deklarationen')],
    'funktion_typvariable': [('kern.md', 'keine Typvariable steht für einen')],
    'funktion_vergleich': [('kern.md', 'Funktionen lassen sich nicht vergleichen')],
    'typ_gibt_es_nicht': [('kern.md', 'Einen zweiten Typ gibt es nicht.')],
    'umgebungsfrei_verlangt': [('kern.md', '| Methoden von Interfaces | umgebungsfrei |'),
                               ('kern.md', '| `Migrate` | umgebungsfrei |'),
                               ('kern.md', '`:else` an einem Feld (`defrecord`, `defenum`) und an `Stored` | umgebungsfrei'),
                               ('kern.md', 'Delegates in `Test … :expect` | umgebungsfrei')],
    'zustand_in_deklaration': [('kern.md', 'Ausdrücke und Delegates in Deklarationen; ausgenommen der Körper einer Deklaration mit eigener Island')],
    'events_in_every_when': [('kern.md', 'Events direkt im Körper zu lesen ist ein Fehler'),
                             ('kern.md', 'Der Fehler gilt durch Operatoren hindurch')],
    'bildtakt_exact': [('kern.md', 'Eine Island im Bildtakt ist nie `:exact`.')],
    'scheitern_im_gpu_koerper': [('kern.md', 'nichts scheitert in einem GPU-Körper')],
    'rekursion_im_gpu_koerper': [('kern.md', '| Rekursion im GPU-Körper | `iterate` |')],
    'nativ_pro_element': [('kern.md', '| nativer Operator pro Element | Operator über die ganze Sammlung |')],
    'nativ_in_exact': [('kern.md', 'nativer Code läuft dort nur, wenn er sich als deterministisch ausweist')],
    'port_ohne_startwert': [('kern.md', 'vor der ersten Nachricht gilt ein Startwert am Leser oder am Port (`:init`, N11), sonst ist es ein Fehler')],
    'port_gibt_es_nicht': [('nd-abschluss.md', 'Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen')],
    'zahl_der_argumente': [('kern.md', 'Beim Aufruf stehen zuerst die positionellen Argumente, vollständig')],
    'enum_payload': [('kern.md', 'Der Payload eines Enum-Falls ist positionell, im Muster ebenso')],
    'record_vollstaendig': [('kern.md', 'Records werden nach Feldnamen gebaut, vollständig'),
                            ('nd-abschluss.md', 'Der Konstruktor eines Records bleibt vollständig')],
    'funktion_liest_kontext': [('kern.md', 'liest eine Funktion dort, wo sie steht, nicht dort, wo sie aufgerufen wird'),
                               ('nf-abschluss.md', '`check` gibt einen Hinweis, wenn eine Funktion etwas liest, das am Kontext hängt, und in einem anderen Kontext aufgerufen wird, als sie steht')],
    'readback_latest_repliziert': [('nd-abschluss.md', '`readback … :latest` ist in einer replizierten `:visual`-Island erlaubt')],
}


def absatz_hash(text_, frag):
    """Fingerabdruck des Absatzes (der Zeile), in dem der Wortlaut steht. kern.md haengt Nachtraege an
    denselben Absatz; aendert er sich, soll die Regel geprueft werden, auch wenn ihr Satz noch dasteht."""
    import hashlib
    i = text_.find(frag)
    if i < 0:
        return None
    a = text_.rfind('\n', 0, i) + 1
    b = text_.find('\n', i)
    return hashlib.sha1(text_[a:b if b >= 0 else len(text_)].encode('utf-8')).hexdigest()[:12]


def wortlaut_stand(doku):
    """Der heutige Stand: je Regel und Wortlaut der Fingerabdruck des Absatzes."""
    doku = Path(doku)
    cache, stand = {}, {}
    for name, frags in WORTLAUT.items():
        for datei, frag in frags:
            if datei not in cache:
                q = doku / datei
                cache[datei] = q.read_text(encoding='utf-8') if q.exists() else ''
            stand[f'{name}|{datei}|{frag}'] = absatz_hash(cache[datei], frag)
    return stand


def lint_wortlaut(doku, stand=None):
    """Prueft, dass der Wortlaut jeder Regel noch so in der Datei steht. doku: Ordner mit kern.md usw.
    Mit stand (aus wortlaut_stand, als JSON abgelegt) meldet er auch Absaetze, die sich geaendert haben."""
    doku = Path(doku)
    cache, out = {}, []
    for r in REGELN:
        frags = WORTLAUT.get(r['name'])
        if not frags:
            out.append((r['code'], r['name'], None, 'kein Wortlaut hinterlegt'))
            continue
        for datei, frag in frags:
            if datei not in cache:
                q = doku / datei
                cache[datei] = q.read_text(encoding='utf-8') if q.exists() else None
            if cache[datei] is None:
                out.append((r['code'], r['name'], datei, 'Datei fehlt'))
            elif frag not in cache[datei]:
                out.append((r['code'], r['name'], datei, 'steht nicht mehr so da: ' + frag[:70]))
            elif stand is not None:
                alt = stand.get(f"{r['name']}|{datei}|{frag}")
                if alt is not None and alt != absatz_hash(cache[datei], frag):
                    out.append((r['code'], r['name'], datei, 'Absatz geaendert, Regel pruefen: ' + frag[:60]))
    return out


# ----------------------------------------------------------------------------
# Lauf
# ----------------------------------------------------------------------------

def analyse(path, glob):
    return analyse_forms([desugar(f) for f in read_all(path.read_text(encoding='utf-8'))], path, glob)


def analyse_forms(forms, path, glob):
    F = Facts(path, glob)
    F.ops, F.records = read_defs(forms)
    F.enums, F.recopts, F.natives = read_more(forms)
    F.typen = collect_types(forms)

    def alle_kw(x):
        if is_kw(x):
            F.kws.append((x.t, x.line))
        elif isinstance(x, Lst):
            for i in x.items:
                alle_kw(i)
    for f in forms:
        alle_kw(f)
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
    glob = dict(ops={}, records={}, allrecords=[], enums={}, recopts={}, natives={}, ext_islands={})
    doppelt = {}
    gruppen = {}
    for p in files:                                  # Bibliothek aus dem Korpus selbst
        if 'fehler' in p.parts or 'neu' in p.parts or 'gut' in p.parts:
            continue
        forms = [desugar(f) for f in read_all(p.read_text(encoding='utf-8'))]
        ops, recs = read_defs(forms)
        for n, o in ops.items():
            o['file'] = p.name
            if n in glob['ops']:
                doppelt.setdefault(n, [glob['ops'][n]['file']]).append(p.name)
            glob['ops'][n] = o
        glob['records'].update(recs)
        glob['allrecords'].extend(recs.values())
        en, ro, na = read_more(forms)
        glob['enums'].update(en)
        glob['recopts'].update(ro)
        glob['natives'].update(na)
        if 'projekt' in p.parts:                     # ein Projekt aus mehreren Dateien: Definitionen gelten gemeinsam
            tmp = Facts(p, glob)
            for f in forms:
                if is_call(f, 'defisland'):
                    tmp.read_island(f)
            g = gruppen.setdefault('projekt', dict(islands={}, ops={}, enums={}, recopts={}, records={}))
            g['islands'].update(tmp.islands)
            g['ops'].update(ops)
            g['enums'].update(en)
            g['recopts'].update(ro)
            g['records'].update(recs)
    glob['gruppe'] = {}
    for p in files:
        if 'projekt' in p.parts:
            glob['ext_islands'][str(p)] = gruppen.get('projekt', {}).get('islands', {})
            glob['gruppe'][str(p)] = gruppen.get('projekt', {})
    derive_state(glob['ops'])
    result = dict(fehler=[], programme=[], gut=[], doppelt=doppelt, unbekannt={}, annahmen=set(), regeln=[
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
        elif 'gut' in p.parts:                           # Gutfaelle: muessen ohne Fund durchgehen
            result['gut'].append(dict(datei=rel, urteil='ohne Fund' if not found else 'MIT FUND', funde=found))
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
    if result['gut']:
        print('\n== Gutfaelle ==')
        for r in result['gut']:
            print(f"{r['urteil']:12} {Path(r['datei']).name}")
            for f in r['funde']:
                print(f"{'':14}+ {f['code']} Z{f['zeile']}: {f['text']}")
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
    if '--lint' in sys.argv:                 # python3 fuga_check.py --lint <ordner mit kern.md> [--stand datei.json]
        doku = sys.argv[sys.argv.index('--lint') + 1]
        sf = Path(sys.argv[sys.argv.index('--stand') + 1]) if '--stand' in sys.argv else None
        stand = json.loads(sf.read_text(encoding='utf-8')) if sf and sf.exists() else None
        befunde = lint_wortlaut(doku, stand)
        print(f'{len(REGELN)} Regeln, {sum(len(v) for v in WORTLAUT.values())} Belege; Befunde: {len(befunde)}')
        for b in befunde:
            print('  ', b)
        if sf and not sf.exists():
            sf.write_text(json.dumps(wortlaut_stand(doku), indent=1, ensure_ascii=False), encoding='utf-8')
            print('Stand angelegt:', sf)
        sys.exit(1 if befunde else 0)
    out = sys.argv[sys.argv.index('--json') + 1] if '--json' in sys.argv else None
    show(main(sys.argv[1], out))
