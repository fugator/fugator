#!/usr/bin/env python3
"""Fuga-Korpus -> Node-Graphen (SVG ueber graphviz dot) in einer HTML-Seite.

Entwurfswerkzeug, kein Teil der Engine. Die Abbildung Text -> Graph folgt den
Regeln des Kern-Entwurfs vom 30.11.2026:
  - Aufruf            -> Node; Literale stehen im Node, Ausdruecke sind Draehte
  - let               -> Name am Node (Label am Draht)
  - |>                -> Kette ueber den ersten Eingang
  - for-each, state, match, when, xfade, fn -> Region (Rahmen)
  - send, output, drive, run -> Effekt-Node mit Ordnungsnummer (Textreihenfolge)
  - control, port ... -> Quelle
  - Deklarationen und Typen stehen nicht im Graph, sondern als Karten daneben
"""
import html
import re
import subprocess
import sys
from pathlib import Path


# ---------------------------------------------------------------- Reader
class L(list): pass      # ( )
class V(list): pass      # [ ]
class M(list): pass      # { }
class S(str): pass       # "string"

TOKEN = re.compile(r'''\s*(;[^\n]*|"(?:\\.|[^"\\])*"|[()\[\]{}]|[^\s()\[\]{};"]+)''')


def read_all(text):
    toks = [t for t in TOKEN.findall(text) if not t.startswith(';')]
    pos = 0

    def read():
        nonlocal pos
        t = toks[pos]; pos += 1
        if t in '([{':
            close = {'(': ')', '[': ']', '{': '}'}[t]
            out = {'(': L, '[': V, '{': M}[t]()
            while toks[pos] != close:
                out.append(read())
            pos += 1
            return out
        if t.startswith('"'):
            return S(t[1:-1])
        return t

    forms = []
    while pos < len(toks):
        forms.append(read())
    return forms


def show(x, limit=None):
    if isinstance(x, S):
        s = '"' + str(x) + '"'
    elif isinstance(x, L):
        s = '(' + ' '.join(show(i) for i in x) + ')'
    elif isinstance(x, V):
        s = '[' + ' '.join(show(i) for i in x) + ']'
    elif isinstance(x, M):
        s = '{' + ' '.join(show(i) for i in x) + '}'
    else:
        s = str(x)
    if limit and len(s) > limit:
        s = s[:limit - 1] + '…'
    return s


def is_kw(x):
    return isinstance(x, str) and not isinstance(x, S) and x.startswith(':')


def is_sym(x):
    return isinstance(x, str) and not isinstance(x, S)


def is_cap(x):
    return is_sym(x) and x[:1].isupper()


# ---------------------------------------------------------------- Graph
COL = {
    'op':     ('#ffffff', '#444444'),
    'source': ('#e3f0fb', '#3b6ea5'),
    'effect': ('#fde3c8', '#b8621b'),
    'ctor':   ('#e6f4e1', '#4b8a3c'),
    'pin':    ('#efeaff', '#6a55b0'),
    'state':  ('#fff4bf', '#a08300'),
    'const':  ('#f2f2f2', '#888888'),
    'join':   ('#f2f2f2', '#888888'),
}
CL = {
    'island':  ('#fafafa', '#222222', 'solid'),
    'defop':   ('#fbfaff', '#6a55b0', 'solid'),
    'foreach': ('#f3f9f1', '#4b8a3c', 'solid'),
    'state':   ('#fffbe6', '#a08300', 'solid'),
    'match':   ('#f4f8fd', '#3b6ea5', 'solid'),
    'case':    ('#ffffff', '#9bb7d6', 'dashed'),
    'fn':      ('#ffffff', '#888888', 'dashed'),
    'when':    ('#f4f8fd', '#3b6ea5', 'solid'),
    'source':  ('#fff6ee', '#b8621b', 'solid'),
}


class Lit:
    def __init__(self, text): self.text = text


class Cluster:
    def __init__(self, cid, label, kind):
        self.id, self.label, self.kind = cid, label, kind
        self.nodes, self.subs = [], []


class Graph:
    def __init__(self):
        self.n = 0
        self.nodes = {}
        self.edges = []
        self.root = Cluster('root', '', 'root')
        self.effects = 0

    def cluster(self, parent, label, kind):
        self.n += 1
        c = Cluster(f'cluster_{self.n}', label, kind)
        parent.subs.append(c)
        return c

    def node(self, cl, title, kind='op', params=None):
        self.n += 1
        nid = f'n{self.n}'
        self.nodes[nid] = {'title': title, 'kind': kind, 'params': list(params or []), 'name': None}
        cl.nodes.append(nid)
        return nid

    def edge(self, a, b, label='', style='solid', constraint=True):
        self.edges.append((a, b, label, style, constraint))

    # -------- dot
    def node_dot(self, nid):
        n = self.nodes[nid]
        fill, border = COL[n['kind']]
        rows = ''
        if n['name']:
            rows += f'<TR><TD ALIGN="LEFT"><FONT POINT-SIZE="9" COLOR="#777777"><I>{html.escape(n["name"])} =</I></FONT></TD></TR>'
        rows += f'<TR><TD><B>{html.escape(n["title"])}</B></TD></TR>'
        for p in n['params']:
            rows += f'<TR><TD ALIGN="LEFT"><FONT POINT-SIZE="9" COLOR="#555555">{html.escape(p)}</FONT></TD></TR>'
        style = ' STYLE="ROUNDED"' if n['kind'] in ('pin', 'state', 'source', 'const', 'join') else ''
        return (f'{nid} [label=<<TABLE BORDER="1" CELLBORDER="0" CELLSPACING="0" CELLPADDING="3" '
                f'BGCOLOR="{fill}" COLOR="{border}"{style}>{rows}</TABLE>>];')

    def cluster_dot(self, c, ind='  '):
        out = []
        if c.kind != 'root':
            fill, border, st = CL[c.kind]
            out.append(f'{ind}subgraph {c.id} {{')
            out.append(f'{ind}  label=<<B>{html.escape(c.label)}</B>>; labeljust="l"; fontsize=11; '
                       f'style="rounded,filled,{st}"; fillcolor="{fill}"; color="{border}"; fontcolor="{border}";')
        for nid in c.nodes:
            out.append(ind + '  ' + self.node_dot(nid))
        for s in c.subs:
            out.extend(self.cluster_dot(s, ind + '  '))
        if c.kind != 'root':
            out.append(f'{ind}}}')
        return out

    def dot(self):
        out = ['digraph G {',
               '  rankdir=TB; compound=true; newrank=true; nodesep=0.35; ranksep=0.45;',
               '  node [shape=plain, fontname="Helvetica", fontsize=11];',
               '  edge [fontname="Helvetica", fontsize=9, color="#555555", fontcolor="#555555", arrowsize=0.7];']
        out.extend(self.cluster_dot(self.root))
        for a, b, label, style, constraint in self.edges:
            attrs = [f'style={style}']
            if label:
                attrs.append(f'label="{label}"')
            if not constraint:
                attrs.append('constraint=false')
                attrs.append('color="#a08300"')
            out.append(f'  {a} -> {b} [{", ".join(attrs)}];')
        out.append('}')
        return '\n'.join(out)


# ---------------------------------------------------------------- Uebersetzung
SOURCES = {'control', 'port', 'current', 'track', 'content', 'state-of', 'texture', 'pen-overlay'}
EFFECTS = {'send', 'output', 'drive', 'run'}
AMBIENT = {'now', 'tick-dt'}
LIT_RE = re.compile(r'^[-+]?[0-9]')


class Ctx:
    def __init__(self, g, scope_cluster):
        self.g = g
        self.scope = scope_cluster      # Island bzw. defop: hier liegen Quellen
        self.src = {}
        self.pending = {}               # Name -> prev-Nodes, die auf seine Definition warten


def lit_text(x):
    return show(x, 34)


def as_node(ctx, cl, r, title='Wert'):
    """Lit -> kleiner Konstanten-Node."""
    if isinstance(r, Lit):
        return ctx.g.node(cl, r.text, 'const')
    if isinstance(r, tuple) and r and r[0] == 'fn':
        return r[1]                      # Funktion als Wert: der Ergebnis-Node des fn-Rahmens
    return r


def source(ctx, text):
    if text not in ctx.src:
        ctx.src[text] = ctx.g.node(ctx.scope, text, 'source')
    return ctx.src[text]


def ev(x, env, cl, ctx):
    g = ctx.g
    if isinstance(x, S):
        return Lit(show(x, 34))
    if is_sym(x):
        if x in env:
            return env[x]
        if '.' in x and not LIT_RE.match(x):
            base, _, field = x.partition('.')
            if base in env and not isinstance(env[base], Lit):
                key = ('member', env[base], field)
                if key not in ctx.src:
                    nid = g.node(cl, '.' + field, 'join')
                    g.edge(env[base], nid)
                    ctx.src[key] = nid
                return ctx.src[key]
        if x in AMBIENT:
            return source(ctx, x)
        return Lit(x)
    if isinstance(x, V):
        if all(isinstance(ev_peek(i, env), Lit) for i in x):
            return Lit(lit_text(x))
        nid = g.node(cl, 'Liste', 'join')
        for i in x:
            r = ev(i, env, cl, ctx)
            g.edge(as_node(ctx, cl, r), nid)
        return nid
    if isinstance(x, M):
        return Lit(lit_text(x))
    if isinstance(x, L):
        if not x:
            return Lit('()')
        return call(x, env, cl, ctx, None)
    return Lit(str(x))


def ev_peek(x, env):
    """Grobe Vorabpruefung: ist x ein Literal?"""
    if isinstance(x, (S, M)):
        return Lit('')
    if is_sym(x):
        if x in env or x.partition('.')[0] in env or x in AMBIENT:
            return None
        return Lit('')
    if isinstance(x, V):
        return Lit('') if all(isinstance(ev_peek(i, env), Lit) for i in x) else None
    return None


def body(forms, env, cl, ctx):
    r = Lit('()')
    for f in forms:
        r = ev(f, env, cl, ctx)
    return r


def generic(head, args, env, cl, ctx, first, kind='op', title=None):
    g = ctx.g
    nid = g.node(cl, title or head, kind)
    ins = []
    if first is not None:
        ins.append((None, first))
    i = 0
    pos_index = 0
    while i < len(args):
        a = args[i]
        if is_kw(a) and i + 1 < len(args):
            ins.append((a[1:], ev(args[i + 1], env, cl, ctx)))
            i += 2
        elif a == '->' and i + 1 < len(args):
            i += 2
        else:
            ins.append((None, ev(a, env, cl, ctx)))
            i += 1
    wires = [(k, r) for k, r in ins if not isinstance(r, Lit) and k is None]
    number = len(wires) > 1
    n = 0
    for k, r in ins:
        if isinstance(r, Lit):
            g.nodes[nid]['params'].append(f'{k}: {r.text}' if k else r.text)
        elif isinstance(r, tuple) and r[0] == 'fn':
            g.edge(r[1], nid, k or 'fn', 'dashed')
        else:
            if k is None:
                n += 1
                g.edge(r, nid, str(n) if number else '')
            else:
                g.edge(r, nid, k)
    return nid


def call(x, env, cl, ctx, first):
    g = ctx.g
    head, args = x[0], list(x[1:])
    if not is_sym(head):
        return Lit(lit_text(x))

    if head == 'let':
        env = dict(env)
        binds = args[0]
        for i in range(0, len(binds) - 1, 2):
            name, expr = binds[i], binds[i + 1]
            r = ev(expr, env, cl, ctx)
            if not isinstance(r, Lit) and not isinstance(r, tuple) and g.nodes[r]['name'] is None \
                    and g.nodes[r]['kind'] not in ('pin',):
                g.nodes[r]['name'] = name
            env[name] = r
            if is_sym(name) and name in ctx.pending:
                tgt = as_node(ctx, cl, r)
                for pid in ctx.pending.pop(name):
                    g.edge(tgt, pid, 'nächster Tick', 'dashed', False)
        return body(args[1:], env, cl, ctx)

    if head == '|>':
        acc = ev(args[0], env, cl, ctx)
        for step in args[1:]:
            if isinstance(step, L):
                acc = call(step, env, cl, ctx, as_node(ctx, cl, acc))
            else:
                acc = generic(step, [], env, cl, ctx, as_node(ctx, cl, acc))
        return acc

    if head == 'fn':
        params = args[0]
        c = g.cluster(cl, 'fn ' + show(params), 'fn')
        env2 = dict(env)
        for p in params:
            env2[p] = g.node(c, p, 'pin')
        r = body(args[1:], env2, c, ctx)
        return ('fn', as_node(ctx, c, r))

    if head == 'for-each':
        bind = args[0]
        rest = args[1:]
        elem = bind[0]
        coll = None
        opts = []
        extra = []                       # weitere (Name, Sammlung)-Paare und :index
        index_name = None
        j = 1
        if j < len(bind) and not is_kw(bind[j]):
            coll = bind[j]; j += 1
        while j + 1 < len(bind) and not is_kw(bind[j]):
            extra.append((bind[j], bind[j + 1])); j += 2
        while j + 1 < len(bind) + 0 and is_kw(bind[j]):
            if bind[j] == ':index':
                index_name = bind[j + 1]
            opts.append(f'{bind[j]} {show(bind[j + 1], 24)}'); j += 2
        acc = None
        until = None
        while rest and is_kw(rest[0]):
            if rest[0] == ':accumulate':
                acc = rest[1]
            elif rest[0] == ':until':
                until = rest[1]
            else:
                opts.append(f'{rest[0]} {show(rest[1], 24)}')
            rest = rest[2:]
        src = first if coll is None else as_node(ctx, cl, ev(coll, env, cl, ctx))
        accinit = None
        if acc is not None:
            accinit = as_node(ctx, cl, ev(acc[1], env, cl, ctx))
        label = 'for-each' + (' :accumulate' if acc is not None else '') + (' ' + ' '.join(opts) if opts else '')
        c = g.cluster(cl, label, 'foreach')
        env2 = dict(env)
        e = g.node(c, show(elem), 'pin', ['Element'])
        if isinstance(elem, V):
            for part in elem:
                if is_sym(part):
                    pn = g.node(c, part, 'pin')
                    g.edge(e, pn)
                    env2[part] = pn
        else:
            env2[elem] = e
        if src is not None:
            g.edge(src, e, 'jedes')
        for nm, cl2 in extra:
            s2 = as_node(ctx, cl, ev(cl2, env, cl, ctx))
            pn = g.node(c, show(nm), 'pin', ['Element'])
            g.edge(s2, pn, 'jedes')
            if is_sym(nm):
                env2[nm] = pn
        if index_name is not None and is_sym(index_name):
            env2[index_name] = g.node(c, index_name, 'pin', ['Index'])
        for o in opts:
            if o.startswith(':linger'):
                env2['alive'] = g.node(c, 'alive', 'pin', ['implizit'])
        if acc is not None:
            a = g.node(c, acc[0], 'state', ['Akkumulator'])
            env2[acc[0]] = a
            g.edge(accinit, a, 'Start')
        if until is not None:
            u = as_node(ctx, c, ev(until, env2, c, ctx))
            stop = g.node(c, ':until', 'join')
            g.edge(u, stop)
        r = as_node(ctx, c, body(rest, env2, c, ctx))
        if acc is not None:
            out = g.node(c, acc[0] + '′', 'state', ['nach letztem Element'])
            g.edge(r, out)
            g.edge(out, a, 'nächstes Element', 'dashed', False)
        else:
            out = g.node(c, 'Liste', 'join', ['in Elementreihenfolge'])
            g.edge(r, out)
        return out

    if head == 'prev':
        # (prev x init [:reset c]) : ein Node, Draht zurueck von der Definition von x
        src = args[0]
        init = ev(args[1], env, cl, ctx) if len(args) > 1 else Lit('?')
        label = 'prev ' + (src if is_sym(src) else '…')
        nid = g.node(cl, label, 'state', ['voriger Tick'])
        if isinstance(init, Lit):
            g.nodes[nid]['params'].append('init: ' + init.text)
        else:
            g.edge(init, nid, 'init')
        k = 2
        while k + 1 < len(args) and is_kw(args[k]):
            r = ev(args[k + 1], env, cl, ctx)
            if isinstance(r, Lit):
                g.nodes[nid]['params'].append(f'{args[k][1:]}: {r.text}')
            else:
                g.edge(r, nid, args[k][1:])
            k += 2
        if is_sym(src) and src not in env and src.partition('.')[0] not in env:
            ctx.pending.setdefault(src, []).append(nid)
        else:
            r = as_node(ctx, cl, ev(src, env, cl, ctx))
            g.edge(r, nid, 'nächster Tick', 'dashed', False)
        return nid

    if head == 'reset-when':
        cond = as_node(ctx, cl, ev(args[0], env, cl, ctx))
        c = g.cluster(cl, 'reset-when', 'when')
        pin = g.node(c, 'reset', 'pin')
        g.edge(cond, pin)
        return body(args[1:], env, c, ctx)

    if head == 'state':
        name = args[0]
        opt = {}
        k = 1
        while k + 1 < len(args) + 0 and is_kw(args[k]):
            opt[args[k]] = args[k + 1]; k += 2
        init = as_node(ctx, cl, ev(opt.get(':init', '?'), env, cl, ctx))
        c = g.cluster(cl, f'state {name}', 'state')
        old = g.node(c, name, 'state', ['voriger Tick'])
        g.edge(init, old, 'init')
        env2 = dict(env); env2[name] = old
        nxt = as_node(ctx, c, ev(opt.get(':next', name), env2, c, ctx))
        new = g.node(c, name + '′', 'state', ['dieser Tick'])
        g.edge(nxt, new)
        g.edge(new, old, 'nächster Tick', 'dashed', False)
        return new

    if head in ('match', 'xfade'):
        sel = as_node(ctx, cl, ev(args[0], env, cl, ctx)) if first is None else first
        rest = args[1:]
        opts = []
        while rest and is_kw(rest[0]):
            opts.append(f'{rest[0]} {show(rest[1], 16)}'); rest = rest[2:]
        c = g.cluster(cl, head + (' ' + ' '.join(opts) if opts else ''), 'match')
        m = g.node(c, 'Auswahl', 'join')
        g.edge(sel, m)
        out = g.node(c, 'Ergebnis', 'join')
        for case in rest:
            pat, cbody = case[0], case[1:]
            cc = g.cluster(c, show(pat, 30), 'case')
            env2 = dict(env)
            entered = False
            if isinstance(pat, L):
                for b in pat[1:]:
                    if is_sym(b) and b != '_':
                        env2[b] = g.node(cc, b, 'pin')
                        g.edge(m, env2[b]); entered = True
            r = as_node(ctx, cc, body(cbody, env2, cc, ctx))
            if not entered and r is not None:
                g.edge(m, r, '', 'dotted')
            g.edge(r, out)
        return out

    if head == 'when':
        cond = as_node(ctx, cl, ev(args[0], env, cl, ctx))
        c = g.cluster(cl, 'when', 'when')
        gate = g.node(c, 'wenn wahr', 'join')
        g.edge(cond, gate)
        r = body(args[1:], env, c, ctx)
        if not isinstance(r, Lit):
            g.edge(gate, r, '', 'dotted')
        return r

    if head == 'Source':
        c = g.cluster(cl, 'Source ' + show(args[0]) + ' ' + ' '.join(show(a) for a in args[1:3]), 'source')
        return body(args[3:], env, c, ctx)

    if head in SOURCES:
        return source(ctx, head + ' ' + ' '.join(show(a) for a in args))

    if head in EFFECTS:
        g.effects += 1
        num = '①②③④⑤⑥⑦⑧⑨'[min(g.effects, 9) - 1]
        if head == 'send':
            nid = g.node(cl, f'{num} send → {show(args[-1])}', 'effect')
            g.edge(as_node(ctx, cl, ev(args[0], env, cl, ctx)), nid)
            return nid
        if head == 'output':
            nid = g.node(cl, f'{num} output {show(args[0])}', 'effect')
            g.edge(as_node(ctx, cl, ev(args[1], env, cl, ctx)), nid)
            return nid
        if head == 'drive':
            nid = g.node(cl, f'{num} drive {show(args[0])}', 'effect')
            g.edge(as_node(ctx, cl, ev(args[1], env, cl, ctx)), nid)
            return nid
        return generic(head, args, env, cl, ctx, first, 'effect', f'{num} {head}')

    if is_cap(head):
        return generic(head, args, env, cl, ctx, first, 'ctor')
    return generic(head, args, env, cl, ctx, first)


# ---------------------------------------------------------------- Datei -> Graph + Karten
TYPE_FORMS = {'defrecord', 'defenum', 'definterface', 'instance', 'derive'}


def pretty(x, indent=0, width=74):
    s = show(x)
    pad = ' ' * indent
    if len(s) + indent <= width or not isinstance(x, (L,)):
        return pad + s
    head = []
    rest = list(x)
    while rest and not isinstance(rest[0], L) or (rest and len(head) < 2 and not isinstance(rest[0], L)):
        head.append(rest.pop(0))
    # Kopf: alles bis zum ersten Listen-Kind, Schluesselwort-Paare bleiben beieinander
    line = pad + '(' + ' '.join(show(h) for h in head)
    lines = [line]
    i = 0
    while i < len(rest):
        r = rest[i]
        if is_kw(r) and i + 1 < len(rest):
            val = rest[i + 1]
            one = f'{pad}  {r} {show(val)}'
            if len(one) <= width:
                lines.append(one)
            else:
                lines.append(f'{pad}  {r}')
                lines.append(pretty(val, indent + 4, width))
            i += 2
        else:
            lines.append(pretty(r, indent + 2, width))
            i += 1
    lines[-1] += ')'
    return '\n'.join(lines)


def build(forms):
    g = Graph()
    types, decls, header = [], [], []
    main_forms = []

    def big_fn(v):
        return isinstance(v, L) and v and v[0] == 'fn' and len(show(v)) > 90

    for f in forms:
        if not isinstance(f, L) or not f:
            continue
        h = f[0]
        if h in ('module', 'use'):
            header.append(show(f))
        elif h in TYPE_FORMS:
            types.append(f)
        elif h == 'defop':
            name, pins = f[1], f[2]
            rest = list(f[3:])
            ret = ''
            if rest and rest[0] == '->':
                ret = show(rest[1]); rest = rest[2:]
            where = ''
            while rest and is_kw(rest[0]):
                where += f' {rest[0]} {show(rest[1])}'; rest = rest[2:]
            c = g.cluster(g.root, f'defop {name}' + where, 'defop')
            ctx = Ctx(g, c)
            env = {}
            for p in pins:
                env[p[0]] = g.node(c, p[0], 'pin', [show(p[1])])
            r = as_node(ctx, c, body(rest, env, c, ctx))
            out = g.node(c, '→ ' + (ret or 'Ergebnis'), 'pin')
            g.edge(r, out)
        elif h == 'defisland':
            name = f[1]
            rest = list(f[2:])
            opts, ins = [], []
            while rest and is_kw(rest[0]):
                if rest[0] == ':in':
                    ins = rest[1]
                elif rest[0] == ':out':
                    pass
                else:
                    opts.append(f'{rest[0]} {show(rest[1], 24)}')
                rest = rest[2:]
            c = g.cluster(g.root, f'Island {name}   {"  ".join(opts)}', 'island')
            ctx = Ctx(g, c)
            env = {}
            for p in ins:
                extra = [show(p[1], 30)] + [f'{p[i]} {show(p[i + 1])}' for i in range(2, len(p) - 1, 2)]
                env[p[0]] = g.node(c, 'Port ' + p[0], 'source', extra)
            g.effects = 0
            body(rest, env, c, ctx)
        elif is_cap(h):
            decls.append(f)
            for i in range(1, len(f) - 1):
                if is_kw(f[i]) and big_fn(f[i + 1]):
                    fn = f[i + 1]
                    c = g.cluster(g.root, f'{h} {show(f[1])} {f[i]}  fn {show(fn[1])}', 'defop')
                    ctx = Ctx(g, c)
                    env = {p: g.node(c, p, 'pin') for p in fn[1]}
                    r = as_node(ctx, c, body(fn[2:], env, c, ctx))
                    out = g.node(c, '→ Ergebnis', 'pin')
                    g.edge(r, out)
        else:
            main_forms.append(f)

    if main_forms:
        c = g.cluster(g.root, 'Island main   (implizit, Takt des Displays)', 'island')
        ctx = Ctx(g, c)
        g.effects = 0
        body(main_forms, {}, c, ctx)
    return g, header, types, decls


def svg_of(dot):
    p = subprocess.run(['dot', '-Tsvg'], input=dot.encode(), capture_output=True)
    if p.returncode != 0:
        return '<pre>' + html.escape(p.stderr.decode()) + '</pre>'
    s = p.stdout.decode()
    s = s[s.index('<svg'):]
    s = re.sub(r'<svg width="[^"]+" height="[^"]+"', '<svg', s, count=1)
    return s


CSS = """
:root { color-scheme: light; }
body { font-family: Helvetica, Arial, sans-serif; margin: 0; background: #f4f4f2; color: #222; }
header { padding: 20px 32px 8px; }
h1 { font-size: 22px; margin: 0 0 6px; }
h2 { font-size: 18px; margin: 0 0 4px; }
p.lead { margin: 0 0 4px; color: #555; max-width: 900px; line-height: 1.45; }
nav { padding: 4px 32px 14px; font-size: 13px; }
nav a { margin-right: 12px; color: #3b6ea5; text-decoration: none; white-space: nowrap; }
section { background: #fff; margin: 0 20px 22px; padding: 18px 22px; border: 1px solid #ddd; border-radius: 8px; }
.purpose { color: #555; font-size: 13px; margin: 0 0 12px; white-space: pre-line; }
.graph { overflow: auto; border: 1px solid #e3e3e3; border-radius: 6px; background: #fdfdfd; padding: 8px; }
.graph svg { max-width: none; height: auto; }
.cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(380px, 1fr)); gap: 10px; margin-top: 12px; }
.card { border: 1px solid #d8d8d8; border-radius: 6px; padding: 8px 10px; background: #fbfbf9; }
.card.type { background: #f7f5ff; border-color: #cfc7ee; }
.card b { font-size: 12px; color: #555; display: block; margin-bottom: 4px; }
pre { margin: 0; font-size: 11.5px; line-height: 1.4; white-space: pre-wrap; word-break: break-word; font-family: Consolas, Menlo, monospace; }
details { margin-top: 12px; font-size: 13px; }
summary { cursor: pointer; color: #3b6ea5; }
.legend { display: flex; flex-wrap: wrap; gap: 8px 14px; font-size: 12px; padding: 0 32px 14px; }
.legend span { padding: 2px 8px; border-radius: 4px; border: 1px solid; }
h3 { font-size: 13px; margin: 14px 0 4px; color: #555; }
"""

LEGEND = [
    ('Operator', 'op'), ('Quelle (Control, Port, …)', 'source'), ('Effekt mit Ordnungsnummer', 'effect'),
    ('Record-Konstruktor', 'ctor'), ('Pin / Element', 'pin'), ('Zustand', 'state'), ('Konstante / Hilfsknoten', 'const'),
]


def main(src_dir, out_file):
    files = sorted(Path(src_dir).glob('*.fuga'))
    parts, nav = [], []
    for f in files:
        text = f.read_text(encoding='utf-8')
        purpose = '\n'.join(l[2:].strip() for l in text.splitlines()[:4] if l.startswith(';;'))
        forms = read_all(text)
        g, header, types, decls = build(forms)
        svg = svg_of(g.dot()) if g.nodes else '<p><i>Kein Graph: Das Programm besteht nur aus Deklarationen.</i></p>'
        anchor = f.stem
        nav.append(f'<a href="#{anchor}">{html.escape(f.stem)}</a>')
        cards = ''
        for t in types:
            cards += f'<div class="card type"><b>Typ</b><pre>{html.escape(pretty(t))}</pre></div>'
        dcards = ''
        for d in decls:
            dcards += f'<div class="card"><b>Deklaration · {html.escape(d[0])}</b><pre>{html.escape(pretty(d))}</pre></div>'
        parts.append(
            f'<section id="{anchor}"><h2>{html.escape(f.name)}</h2>'
            f'<p class="purpose">{html.escape(purpose)}</p>'
            f'<div class="graph">{svg}</div>'
            + (f'<h3>Typen</h3><div class="cards">{cards}</div>' if cards else '')
            + (f'<h3>Deklarationen (Daten, nicht im Graph; später eigene Editoren)</h3><div class="cards">{dcards}</div>' if dcards else '')
            + f'<details><summary>Quelltext</summary><pre>{html.escape(text)}</pre></details></section>')
    legend = ''.join(f'<span style="background:{COL[k][0]};border-color:{COL[k][1]}">{html.escape(n)}</span>'
                     for n, k in LEGEND)
    page = (f'<!DOCTYPE html><html lang="de"><head><meta charset="utf-8"><title>Fuga-Korpus als Node-Graphen</title>'
            f'<style>{CSS}</style></head><body><header><h1>Fuga-Korpus als Node-Graphen</h1>'
            f'<p class="lead">Automatisch aus den <code>.fuga</code>-Dateien erzeugt, Fluss von oben nach unten. '
            f'Rahmen sind Regions. Gelbe Nodes <code>prev</code> sind Zustand; die gestrichelte Kante dorthin ist der Draht zurück (Wert für den nächsten Tick). '
            f'Gestrichelte graue Kanten sind Delegates (fn). Literale stehen im Node, nicht als Draht. '
            f'Das Layout stammt von graphviz und ist kein Vorschlag für das spätere Editor-Layout.</p></header>'
            f'<div class="legend">{legend}</div><nav>{"".join(nav)}</nav>{"".join(parts)}</body></html>')
    Path(out_file).write_text(page, encoding='utf-8')
    print('ok', len(files), 'Dateien ->', out_file)


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
