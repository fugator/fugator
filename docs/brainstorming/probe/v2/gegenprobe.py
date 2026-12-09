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
    # ---- Fassung 2: Faelle zu den Regeln nach dem Entscheidungsstand vom 03.12. ----
    'F21': [('      a 2.0]', '      b 2.0]')],
    'F22': [('form (if (> w 0.5) (fn [x] (* x x)) (fn [x] x))]', 'form (fn [x] (if (> w 0.5) (* x x) x))]')],
    'F23': [('(list (fn [x] x) (fn [x] (* x x)))', '(list 1.0 2.0)')],
    'F24': [('g (prev f (fn [x] x))]', 'g f]')],
    'F25': [('(defop behalte [(x t)] -> t', '(defop behalte [(x (Fn [Float] Float))] -> (Fn [Float] Float)')],
    'F26': [('(= f g)', '(= (f 1.0) (g 1.0))')],
    'F27': [('(Op [Voice] Float)', '(Fn [Voice] Float)')],
    'F28': [('(* w (control traegheit))', 'w')],
    'F29': [(':born now', ':born 0.0')],
    'F30': [('(every-when (> (port ohr pegel) 0.5) (schlaege))', '(schlaege)')],
    'F31': [('(every-when (> (port ohr pegel) 0.5) (zaehle))', '(zaehle)')],
    'F32': [(':pure true)', ':pure true :deterministic true)')],
    'F33': [(':else (control breite)', ':else 1.0')],
    'F34': [('(> (last trace) (control schwelle))', '(> (last trace) 3.9)')],
    'F35': [('(smooth (control helligkeit) 0.2)', '(control helligkeit)')],
    'F36': [(':replicate :exact', ':replicate :visual')],
    'F37': [('(div! 1.0 p.uv.x)', '(/ 1.0 (max p.uv.x 0.001))')],
    'F38': [('(potenz p.uv.x 3.0)', '(* p.uv.x (* p.uv.x p.uv.x))')],
    'F39': [('(schubse t.pos)', '(+ t.pos (vec2 0.01 0.0))')],
    'F40': [('(fill (rel 1.0) (port welt zahl))', '(fill (rel 1.0) (port welt zahl :init 0.0))')],
    'F41': [('(port welt zahlen)', '(port welt zahl)')],
    'F42': [('(mische 0.2 :gewicht 0.3)', '(mische 0.2 0.8 :gewicht 0.3)')],
    'F43': [('(Branch :len 1.0 :turn 0.2)', '(Branch 1.0 0.2)')],
    'F44': [('(Dot :id 1)', '(Dot :id 1 :pos (vec2 0.5 0.5))')],
    'F45': [(' :replicate :exact', '')],
    'F46': [('(> x (port welt pos :read :interpolated))', '(> x (port welt pos))')],
    'F47': [(':hold 0.0', ':else 0.0')],
    'F48': [('  :const true\n', '')],
    'F49': [('(let [x 1.0]', '(let [aussen 1.0]')],
    'F50': [('(if (entered?) (+ acc 10.0) (+ acc x))', '(+ acc x)')],
    'F51': [('(+ (prev x) 1.0)', '(+ (prev x 0.0) 1.0)')],
    'F52': [('(fn [t] (blur t 1.0)))', '(fn [t] (blur t 1.0)) :max 16)')],
    'F53': [('(Boid2 :pos b.pos :alter 0.0)', '(Boid :pos b.pos)')],
    'F54': [('(reduce + 0.0 xs)', '(sum xs)')],
    'F55': [('(prev x (smooth (control ziel) 0.2))', '(prev x (control ziel))')],
    'F56': [('  :pure\n', '')],
    'F57': [('(pool Teilchen :capacity 1000)', '(pool Teilchen :capacity 1000 :domain :cpu)')],
    'F58': [('(pool Teilchen :capacity 1000)', '(pool Teilchen :capacity 1000 :domain :cpu)')],
    'F59': [('(for-each [p a q b] (Teilchen :pos (+ p.pos q.pos)))', '(for-each [p a] (Teilchen :pos p.pos))')],
    'F60': [('(for-each [p ps] (send p.pos.x -> treffer))', '(send (readback (count ps) 0) -> treffer)')],
    'F61': [('(readback (mean pic :else 0.0))', '(readback (mean pic :else 0.0) 0.0)')],
    'F62': [('(mean xs)', '(mean xs :else 0.0)')],
    'F63': [('(if (> (control a) 0.5) 1.0)', '(if (> (control a) 0.5) 1.0 0.0)')],
    'W07': [('(fn [p] (+ p (* v (seconds tick-dt))))', '(fn [p dt] (+ p (* v dt)))'),
            ('(schritt (prev pos 0.0))', '(schritt (prev pos 0.0) (seconds tick-dt))')],
    'W08': [('(readback (mean pic :else 0.0) 0.5)', '(readback (mean pic :else 0.0) 0.5 :delay 2)')],
    'F64': [('(pool Teilchen :capacity 100)', '(pool Teilchen :capacity 100 :domain :cpu)')],
    'F65': [(' :replicate :exact', '')],
    'F66': [(' :replicate :exact', '')],
    'F67': [(':snapshot false', ':snapshot true')],
    'F68': [('(form (Fn [Float] Float))', '(form Float)')],
    'F69': [('  :pure\n', '')],
    'F70': [(':out [(zahl Float)]', ':out [(zahl Float :init 0.0)]')],
    # ---- nach dem Gegenzaehlen gegen kern 9.1 und 9.2 (zeilenprobe.py) ----
    'F71': [('(do (send 1.0 -> start) 0.0)', '0.0')],
    'F72': [('(every-when (pulse-every 4) (control ziel))', '(control ziel)')],
    'F73': [('(do (send (Warn "Schritt") -> pult) (+ 1 (zaehle (- n 1))))', '(+ 1 (zaehle (- n 1)))')],
    'F74': [('  (do (send (Warn "geprueft") -> pult) x))', '  x)')],
    'F75': [('(iterate-until a (fn [t i] (blur t 1.0)) (fn [t] (< (mean t :else 0.0) 0.1)) :max 8)',
             '(iterate a 8 (fn [t i] (blur t 1.0)))')],
    'F76': [('(spur (List Vec2))', '(alt Vec2)')],
    'F77': [('(count (format "{}" p.uv.x))', 'p.uv.x')],
    'F78': [('(if (> bild 0.5)', '(select (> bild 0.5)')],
    'F79': [('(fold 0.0 quellen', '(fold 0.0 (bounded quellen 8)')],
    'F80': [('(* p.uv.x (count schlaege))', '(* p.uv.x n)'),
            ('      pic      (generate', '      n        (count schlaege)\n      pic      (generate')],
    'F81': [('(sum (list p.uv.x p.uv.y))', '(+ p.uv.x p.uv.y)')],
}

# 3. Einstreuen. In jedes let und jeden fn des Korpus wird ein Verstoss gesetzt; die Regel muss ihn an
#    jedem Ort finden. Das prueft die Regeln an Orten, fuer die niemand einen Fall geschrieben hat.
EINSTREUEN_LET = {
    'E-KAUSAL-01': 'ein-a (+ ein-b 1.0) ein-b (* ein-a 0.5)',
    'E-NAME-01': 'ein-c (+ ein-d 1.0) ein-d 2.0',
    'E-NAME-02': 'ein-e 1.0 ein-e 2.0',
    'E-SCHLEIFE-01': 'ein-f (iterate-until 1.0 (fn [g] (< g 0.0)))',
    'E-FUNKTION-01': 'ein-g (if true (fn [x] x) (fn [x] x))',
    'E-FUNKTION-02': 'ein-h (list (fn [x] x))',
}
EINSTREUEN_FN = {
    'E-REIN-01': '(let [ein-z (prev ein-z 0.0)] @)',
    'E-REIN-02': '(let [ein-u (send 0.0 -> ein-port)] @)',
}


def library(root):
    glob = dict(ops={}, records={}, allrecords=[])
    for p in sorted(root.rglob('*.fuga')):
        if 'fehler' in p.parts or 'gut' in p.parts:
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


def nodes(x, head, acc):
    if isinstance(x, C.Lst):
        if C.is_call(x, head):
            acc.append(x)
        for i in x.items:
            nodes(i, head, acc)
    return acc


def set_line(x, line):
    x.line = line
    if isinstance(x, C.Lst):
        for i in x.items:
            set_line(i, line)


def fund_schluessel(found):
    return sorted((f['code'], f['zeile'], f['text']) for f in found)


def einstreuen(root, glob):
    """Je Ort und Verstoss ein Lauf. Erwartet: der Code erscheint neu, an der Zeile des Orts."""
    stat, luecken = {}, []
    for p in sorted(root.rglob('*.fuga')):
        if 'fehler' in p.parts or 'gut' in p.parts:
            continue
        src = p.read_text(encoding='utf-8')
        _, basis = C.analyse_forms(forms_of(src), p, glob)
        vorher = fund_schluessel(basis)
        n_let = len([x for f in forms_of(src) for x in nodes(f, 'let', []) if len(x.items) > 1 and isinstance(x.items[1], C.Lst)])
        n_fn = len([x for f in forms_of(src) for x in nodes(f, 'fn', []) if len(x.items) > 2])
        for art, table, n in (('let', EINSTREUEN_LET, n_let), ('fn', EINSTREUEN_FN, n_fn)):
            for code, snippet in table.items():
                for k in range(n):
                    forms = forms_of(src)
                    if art == 'let':
                        site = [x for f in forms for x in nodes(f, 'let', []) if len(x.items) > 1 and isinstance(x.items[1], C.Lst)][k]
                        neu = C.read_all(snippet)
                        for q in neu:
                            set_line(q, site.line)
                        site.items[1].items.extend(neu)
                    else:
                        site = [x for f in forms for x in nodes(f, 'fn', []) if len(x.items) > 2][k]
                        wrap = C.read_all(snippet)[0]
                        set_line(wrap, site.line)
                        wrap.items = [site.items[-1] if (C.is_atom(i) and i.t == '@') else i for i in wrap.items]
                        site.items[-1] = wrap
                    try:
                        _, found = C.analyse_forms(forms, p, glob)
                    except Exception as e:                      # ein Absturz der Probe ist auch ein Befund
                        luecken.append((code, str(p.relative_to(root)), site.line, 'ABSTURZ ' + type(e).__name__))
                        continue
                    neu_funde = [f for f in fund_schluessel(found) if f not in vorher]
                    ok = any(f[0] == code and f[1] == site.line for f in neu_funde)
                    a = stat.setdefault(code, [0, 0])
                    a[0] += 1
                    a[1] += ok
                    if not ok:
                        luecken.append((code, str(p.relative_to(root)), site.line, sorted({f[0] for f in neu_funde})))
    return stat, luecken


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
    stat, luecken = einstreuen(root, glob)
    print('\n== Einstreuen: jeder Verstoss an jedem Ort ==')
    for code, (n, ok) in sorted(stat.items()):
        print(f'{code:16} {ok} von {n} Orten gefunden')
    print('Orte: je Verstoss so viele let oder fn, wie der Korpus hat')
    print('nicht gefunden:', len(luecken))
    for l in luecken[:40]:
        print('  ', l)
