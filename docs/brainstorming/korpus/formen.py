"""formen.py: Inventar der Formen im Korpus.

Entwurfswerkzeug, kein Teil der Engine. Zaehlt fuer alle .fuga-Dateien unter
diesem Ordner, welche Koepfe `(kopf ...)` vorkommen, wie oft und in wie vielen
Dateien. Dient der Pruefung "jede Form, die der Korpus benutzt, steht in genau
einer Liste" (Kern, Umschreibung, Deklaration, Bibliothek).

Aufruf:  python3 formen.py [--json]
"""
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

KERN = ['module', 'use', 'defop', 'defrecord', 'defenum', 'definterface', 'instance',
        'defisland', 'fn', 'let', '|>', 'if', 'match', 'for-each', 'prev',
        'reset-when', 'every-when']

TOKEN = re.compile(r'''\s+|;[^\n]*|"(?:\\.|[^"\\])*"|[()\[\]{}]|[^\s()\[\]{}";]+''')
OPEN = {'(': ')', '[': ']', '{': '}'}


PARAM_HEADS = {'defop', 'defop-', 'fn', 'defnative', 'defprocess', 'defsignal'}


def scan(text):
    """Liefert Aufrufe (kopf, tiefe, wurzelkopf), Optionen (kopf, keyword) und
    Namen nach Rolle (param, field, port, case, member), die keine Aufrufe sind."""
    heads, opts, roles = [], [], []
    stack = []  # Rahmen als dict
    root = None
    for m in TOKEN.finditer(text):
        t = m.group(0)
        if t.isspace() or t.startswith(';'):
            continue
        if t in OPEN:
            par = stack[-1] if stack else None
            gp = stack[-2] if len(stack) >= 2 else None
            role = None
            if t == '(' and par:
                if par['br'] == '[' and gp and gp['br'] == '(':
                    if gp['head'] in PARAM_HEADS and par['idx'] <= 2:
                        role = 'param'
                    elif gp['head'] == 'defisland' and par['pre'] in (':in', ':out'):
                        role = 'port'
                elif par['br'] == '(':
                    if par['head'] == 'defrecord':
                        role = 'field'
                    elif par['head'] == 'defenum':
                        role = 'case'
                    elif par['role'] == 'case':
                        role = 'field'
                    elif par['head'] == 'definterface':
                        role = 'member'
            fr = {'br': t, 'head': None, 'n': 0, 'kw': False, 'last': None, 'role': role,
                  'idx': par['n'] if par else 0, 'pre': par['last'] if par else None}
            if par:
                par['n'] += 1
                par['kw'] = False
            stack.append(fr)
            continue
        if t in OPEN.values():
            if stack:
                stack.pop()
            if not stack:
                root = None
            continue
        if not stack:
            continue
        fr = stack[-1]
        if fr['br'] == '(' and fr['n'] == 0 and not t.startswith('"'):
            fr['head'] = t
            depth = sum(1 for f in stack if f['br'] == '(') - 1
            if depth == 0:
                root = t
            if fr['role']:
                roles.append((fr['role'], t))
            else:
                heads.append((t, depth, root))
            fr['n'] += 1
            fr['last'] = t
            continue
        if fr['br'] == '(' and fr['head'] and t.startswith(':') and not fr['kw']:
            opts.append((fr['head'], t))
            fr['kw'] = True
        else:
            fr['kw'] = False
        fr['n'] += 1
        fr['last'] = t
    return heads, opts, roles


def main():
    base = Path(__file__).parent
    files = sorted(base.rglob('*.fuga'))
    count, infiles = Counter(), defaultdict(set)
    top, in_decl, in_code = Counter(), Counter(), Counter()
    options = defaultdict(Counter)
    rolecount = defaultdict(Counter)
    for f in files:
        heads, opts, roles = scan(f.read_text(encoding='utf-8'))
        for r, name in roles:
            rolecount[r][name] += 1
        for h, depth, root in heads:
            count[h] += 1
            infiles[h].add(f.name)
            if h[:1].isupper():
                if depth == 0:
                    top[h] += 1
                elif root and root[:1].isupper():
                    in_decl[h] += 1
                else:
                    in_code[h] += 1
        for h, k in opts:
            options[h][k] += 1
    data = {
        'dateien': len(files),
        'koepfe': {h: [n, len(infiles[h])] for h, n in count.most_common()},
        'gross_oben': dict(top), 'gross_in_deklaration': dict(in_decl), 'gross_im_code': dict(in_code),
        'optionen': {h: dict(c) for h, c in options.items()},
        'rollen': {r: dict(c) for r, c in rolecount.items()},
    }
    if '--json' in sys.argv:
        print(json.dumps(data, ensure_ascii=False))
        return
    fmt = lambda items: '  '.join(f'{h}:{n}/{d}' for h, (n, d) in items)
    k = data['koepfe']
    print(f"Dateien: {len(files)}   verschiedene Koepfe: {len(k)}   (Angabe: Anzahl/Dateien)")
    print('\n== Kernformen ==\n' + fmt((h, k.get(h, [0, 0])) for h in KERN))
    print('\n== def-Formen ausserhalb des Kerns ==\n' + fmt((h, v) for h, v in k.items() if h.startswith('def') and h not in KERN))
    print('\n== Grossgeschrieben auf oberster Ebene (Deklarationen) ==\n' + '  '.join(f'{h}:{n}' for h, n in top.most_common()))
    print('\n== Grossgeschrieben nur innerhalb von Deklarationen ==\n' + '  '.join(f'{h}:{n}' for h, n in in_decl.most_common() if h not in top))
    only_code = [(h, n) for h, n in in_code.most_common() if h not in top and h not in in_decl]
    print(f'\n== Grossgeschrieben nur im Code (Typen, Konstruktoren): {len(only_code)} ==\n' + '  '.join(f'{h}:{n}' for h, n in only_code))
    low = [(h, v) for h, v in k.items() if not h[:1].isupper() and h not in KERN and not h.startswith('def')]
    print(f'\n== Kleingeschrieben ausserhalb des Kerns: {len(low)} ==\n' + fmt(low))
    print('\n== Namen, die keine Aufrufe sind ==')
    for r in ('param', 'field', 'port', 'case', 'member'):
        c = rolecount.get(r, Counter())
        print(f'{r}: {sum(c.values())} Vorkommen, {len(c)} verschiedene')
    print('Enum-Faelle: ' + '  '.join(sorted(rolecount.get('case', {}))))
    print('\n== Optionen (Keywords direkt im Aufruf) ==')
    wanted = KERN + [h for h in k if h.startswith('def') and h not in KERN] + [h for h, _ in top.most_common()] + [h for h, _ in in_decl.most_common() if h not in top][:25] + ['port', 'control', 'send', 'output', 'pool', 'readback', 'generate', 'fold', 'smooth', 'xfade', 'switch', 'draw-points', 'draw-strokes', 'texture', 'history', 'on-seek', 'try', 'wait', 'wait-for', 'emit', 'run', 'drive']
    seen = set()
    for h in wanted:
        if h in seen or not options.get(h):
            continue
        seen.add(h)
        print(f'{h}: ' + '  '.join(f'{o}:{n}' for o, n in options[h].most_common()))


if __name__ == '__main__':
    main()
