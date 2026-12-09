#!/usr/bin/env python3
"""mutation.py: Wie fest halten die Faelle die Regeln?

Jede Mutante aendert in einer Regel genau ein Zeichen der Logik (and/or, ==/!=, in/not in, Vergleich,
is None, continue). Laeuft danach der ganze Korpus (Fehlerfaelle, Gutfaelle, Programme) mit denselben
Funden durch, hat kein Fall die Aenderung bemerkt: Die Mutante ueberlebt.

Aufruf: python3 mutation.py <korpus-ordner> [anzahl] [seed]
Ohne Anzahl laufen alle Orte (rund eine halbe Minute); mit Anzahl eine Stichprobe.
"""
import importlib.util, io, random, sys, tokenize
from pathlib import Path

HERE = Path(__file__).parent
SRC = (HERE / 'fuga_check.py').read_text(encoding='utf-8')
LINES = SRC.split('\n')
A = next(i for i, l in enumerate(LINES) if l.startswith('# 3 Regeln')) + 1
Z = next(i for i, l in enumerate(LINES) if l.startswith('# ---- Wortlaut:')) + 1

SWAP = {'and': 'or', 'or': 'and', '==': '!=', '!=': '==', '>': '<=', '<': '>=', '>=': '<', '<=': '>'}


def sites():
    out = []
    toks = list(tokenize.generate_tokens(io.StringIO(SRC).readline))
    for k, t in enumerate(toks):
        (r, c), s = t.start, t.string
        if not (A < r <= Z):
            continue
        nxt = toks[k + 1].string if k + 1 < len(toks) else ''
        if t.type == tokenize.NAME and s in ('and', 'or'):
            out.append((r, c, s, SWAP[s]))
        elif t.type == tokenize.OP and s in ('==', '!=', '>', '<', '>=', '<='):
            out.append((r, c, s, SWAP[s]))
        elif t.type == tokenize.NAME and s == 'not' and nxt == 'in':
            out.append((r, c, 'not in', 'in'))
        elif t.type == tokenize.NAME and s == 'not' and nxt != 'in':
            out.append((r, c, 'not ', ''))
        elif t.type == tokenize.NAME and s == 'is' and nxt == 'None':
            out.append((r, c, 'is None', 'is not None'))
        elif t.type == tokenize.NAME and s == 'is' and nxt == 'not':
            out.append((r, c, 'is not None', 'is None'))
        elif t.type == tokenize.NAME and s == 'continue':
            out.append((r, c, 'continue', 'pass'))
    return out


def load(src, name):
    spec = importlib.util.spec_from_loader(name, loader=None)
    m = importlib.util.module_from_spec(spec)
    m.__dict__['__file__'] = str(HERE / 'fuga_check.py')
    exec(compile(src, name, 'exec'), m.__dict__)
    return m


def signatur(m, root):
    res = m.main(root)
    sig = {}
    for teil in ('fehler', 'gut', 'programme'):
        for r in res.get(teil, []):
            sig[r['datei']] = sorted((f['code'], f['zeile']) for f in r['funde'])
    return sig


if __name__ == '__main__':
    root = Path(sys.argv[1])
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 10 ** 9
    random.seed(int(sys.argv[3]) if len(sys.argv) > 3 else 1)
    alle = sites()
    wahl = alle if len(alle) <= n else sorted(random.sample(alle, n))
    basis = signatur(load(SRC, 'basis'), root)
    tot = ueber = 0
    rest = []
    for (r, c, alt, neu) in wahl:
        zeile = LINES[r - 1]
        if not zeile[c:].startswith(alt):
            continue
        mut = LINES[:r - 1] + [zeile[:c] + neu + zeile[c + len(alt):]] + LINES[r:]
        tot += 1
        try:
            sig = signatur(load('\n'.join(mut), f'mut{tot}'), root)
            lebt = sig == basis
        except Exception:
            lebt = False
        if lebt:
            ueber += 1
            rest.append((r, alt, neu, zeile.strip()[:110]))
    print(f'Orte in den Regeln: {len(alle)}; geprueft: {tot}; bemerkt: {tot - ueber}; ueberlebt: {ueber}')
    for x in rest:
        print('  Z%d  %s -> %s   | %s' % x)
