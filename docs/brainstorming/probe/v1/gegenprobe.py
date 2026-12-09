#!/usr/bin/env python3
"""gegenprobe.py: zwei Pruefungen der Probe selbst.

1. Reparatur. Jeder Fehlerfall wird so geaendert, wie seine Meldung es vorschlaegt. Der erwartete
   Code muss danach verschwinden. Sonst haette die Regel nur zufaellig angeschlagen.
2. Eigenschaft statt Einzelfall. "Eine let-Bindung umzubenennen aendert kein Urteil." Geprueft an
   jeder Datei des Korpus: alle let-Namen bekommen einen neuen Namen, die Funde muessen nach Code
   und Zeile dieselben bleiben.

Aufruf: python3 gegenprobe.py <korpus-ordner>
"""
import sys
from pathlib import Path

import fuga_check as C

REPARATUR = {
    'F01': [('b (* a 0.5)', 'b (* (prev a 0.0) 0.5)')],
    'F02': [('w   (* cur 0.5)', 'w   (* (prev cur 0.0) 0.5)')],
    'F03': [('(prev x 0.0)', 'x')],
    'F04': [('(do (send x -> o) (+ acc x))', '(+ acc x)')],
    'F05': [('(prev strokes (list))', '(prev strokes (list Stroke))')],
    'F06': [('b (fill (rel 0.5) 0.5)', 'b (fill (rel 1.0) 0.5)')],
    'F07': [(':replicate :exact', ':replicate :visual')],
    'F08': [('(smooth n.vel 0.1)', 'n.vel')],
    'F09': [('(if (> a 0.5)', '(select (> a 0.5)')],
    'F10': [('(fn [g] (< (abs (- (* g g) x)) 0.0001)))', '(fn [g] (< (abs (- (* g g) x)) 0.0001)) :max 32)')],
    'F11': [('(hysterese (noise2 :scale 3.0) 0.4 0.6)', '(> (noise2 :scale 3.0) 0.5)')],
    'F12': [('(traege b)', '(traege (prev b 0.0))')],
    'F13': [('(prev lvl 1.0)', '(prev lvl 0.0)')],
    'F14': [(' :key p.id', '')],
    'F15': [(':key b.pos.x', ':key b.id')],
    'F16': [('n (round (* 8.0 (mean a)))', 'n 4')],
    'F17': [('(> (length-of s.curve) 100.0)', '(> s.width 2.0)')],
    'F18': [(':freunde (for-each [o nb] o.pos)', ':freunde (count nb)')],
    'F19': [('(echo (prev x 0.0) (- n 1))', '(echo x (- n 1))')],
    'F20': [('(defisland b :tick 60 :out [(pegel Float :to mix)] (send 0.7 -> pegel))',
             '(defisland b :tick 60 :out [(pegel-b Float :to mix)] (send 0.7 -> pegel-b))')],
    'W01': [('(match (control modus)\n          ((Ruhe) (shimmer (noise2 :scale 2.0) 1.0))\n          ((Wild) (shimmer (noise2 :scale 2.0) 0.3)))',
             '(shimmer (noise2 :scale 2.0) (match (control modus) ((Ruhe) 1.0) ((Wild) 0.3)))')],
    'W02': [('[b (port kinect bodies)]', '[b (port kinect bodies) :key b.id]')],
    'W03': [('(for-each [s (port world strokes)] (|> (draw-stroke s) (blur 2.0)))',
             '(|> (draw-strokes (port world strokes)) (blur 2.0))'), ('(stack layers)', 'layers')],
    'W04': [('[dx (- (control pos) (prev (control pos) 0.0))]', '[pos (control pos)\n      dx (- pos (prev pos 0.0))]')],
    'W05': [(' :key b.id', '')],
    'W06': [('(prev drawn (list Stroke))', '(prev strokes (list Stroke))')],
}


def library(root):
    glob = dict(ops={}, records={}, allrecords=[])
    for p in sorted(root.rglob('*.fuga')):
        if 'fehler' in p.parts:
            continue
        ops, recs = C.read_defs([C.desugar(f) for f in C.read_all(p.read_text(encoding='utf-8'))])
        glob['ops'].update(ops)
        glob['records'].update(recs)
        glob['allrecords'].extend(recs.values())
    C.derive_state(glob['ops'])
    return glob


def forms_of(src):
    return [C.desugar(f) for f in C.read_all(src)]


def reparatur(root, glob):
    ok, rows = 0, []
    for p in sorted((root / 'fehler').glob('*.fuga')):
        key = p.name[:3]
        src = p.read_text(encoding='utf-8')
        code = C.expected(p)[1]
        for old, new in REPARATUR[key]:
            assert src.count(old) == 1, (key, old)
            src = src.replace(old, new)
        _, found = C.analyse_forms(forms_of(src), p, glob)
        rest = sorted({f['code'] for f in found})
        weg = code not in rest
        ok += weg
        rows.append((key, code, 'verschwindet' if weg else 'BLEIBT', rest))
    return ok, rows


def umbenennen(root, glob):
    n, namen, abweichung = 0, 0, []
    for p in sorted(root.rglob('*.fuga')):
        src = p.read_text(encoding='utf-8')
        forms = forms_of(src)
        F, vorher = C.analyse_forms(forms, p, glob)
        neu = {}
        for b in F.bindings:
            neu[b] = b.name + '-umbenannt'
            b.atom.t = neu[b]
        for atom, b in F.refs:
            if b in neu:
                rest = atom.t.split('.', 1)
                atom.t = neu[b] + ('.' + rest[1] if len(rest) > 1 else '')
        _, nachher = C.analyse_forms(forms, p, glob)
        a = [(f['code'], f['zeile']) for f in vorher]
        z = [(f['code'], f['zeile']) for f in nachher]
        n += 1
        namen += len(neu)
        if a != z:
            abweichung.append((str(p.relative_to(root)), sorted(set(a) ^ set(z))))
    return n, namen, abweichung


if __name__ == '__main__':
    root = Path(sys.argv[1])
    glob = library(root)
    ok, rows = reparatur(root, glob)
    print('== Reparatur ==')
    for key, code, urteil, rest in rows:
        print(f'{key} {code:16} {urteil:13} uebrig: {rest}')
    print(f'{ok} von {len(rows)}')
    n, namen, abw = umbenennen(root, glob)
    print('\n== Umbenennen aendert kein Urteil ==')
    print(f'{n} Dateien, {namen} Bindungen umbenannt, Abweichungen: {len(abw)}')
    for datei, diff in abw:
        print('  ', datei, diff)
