#!/usr/bin/env python3
"""vorgelegt.py: einen Vorschlag durch die Probe schicken, bevor er entschieden ist.

Hier: nf-abschluss.md Abschnitt 6 (NF Schritt 3, zweiter Teil), Punkt 2: die Angabe :work an einer Island.
Die Regeln stehen nicht in fuga_check.py, weil der Vorschlag nicht entschieden ist.

Aufruf: python3 vorgelegt.py <korpus-ordner> <nf-abschluss.md>
"""
import re, sys
from pathlib import Path
import fuga_check as C


def arbeit(F, isl):
    o = isl['opts'].get(':work')
    return C.is_atom(o) and o.t == 'true'


def v_arbeit_fehler(F):
    """Punkt 2: Fehler beim Uebersetzen."""
    for isl in F.islands.values():
        if not arbeit(F, isl):
            continue
        o = isl['opts']
        t, r, ov = o.get(':tick'), o.get(':replicate'), o.get(':on-overrun')
        if C.is_atom(r) and r.t == ':exact':
            yield isl['line'], f"Arbeits-Island '{isl['name']}' ist :exact"
        if C.is_atom(ov) and ov.t == ':catch-up':
            yield isl['line'], f"Arbeits-Island '{isl['name']}' mit :on-overrun :catch-up"
        if C.is_atom(t) and t.t == ':display':
            yield isl['line'], f"Arbeits-Island '{isl['name']}' im Bildtakt"
        if ':block' in o:
            yield isl['line'], f"Arbeits-Island '{isl['name']}' im Sample-Takt"
        if C.is_call(t, 'block'):
            yield isl['line'], f"Arbeits-Island '{isl['name']}' im Block-Takt"


def v_arbeit_hinweise(F):
    """Punkt 2: Hinweise. 'Logik fuer Geraete' liest die Probe als: Events von ausserhalb, in Zustand gefaltet."""
    for c in F.calls:
        isl = F.islands.get(c['cx'].island)
        if isl is None or not arbeit(F, isl):
            continue
        if c['head'] == 'output':
            yield c['line'], f"output in der Arbeits-Island '{isl['name']}'"
        if c['ret'][0] in ('raster', 'gpuval') or (c['ret'][0] == 'pool' and c['ret'][1] == 'gpu'):
            yield c['line'], f"Pass auf der GPU in der Arbeits-Island '{isl['name']}' ({c['head']}); der Vorrang gilt dort nicht"
    for b in F.bindings:
        isl = F.islands.get(b.island)
        if isl is None or not arbeit(F, isl) or not C.is_call(b.init, 'fold'):
            continue
        von_aussen = [z for z in b.deps if z.role == 'port' and z.kind[0] == 'events'
                      and not (C.is_atom(isl['inp'].get(z.name, {}).get('opts', {}).get(':from'))
                               and isl['inp'][z.name]['opts'][':from'].t in F.islands)]
        if von_aussen:
            yield b.line, f"Zustand ueber Events von aussen ({von_aussen[0].name}) in der Arbeits-Island '{isl['name']}'"


def pruefe(src, name, glob):
    forms = [C.desugar(f) for f in C.read_all(src)]
    F, found = C.analyse_forms(forms, Path(name), glob)
    extra = [('V-ARBEIT-FEHLER', l, m) for l, m in v_arbeit_fehler(F)] + [('V-ARBEIT-HINWEIS', l, m) for l, m in v_arbeit_hinweise(F)]
    return found, extra


if __name__ == '__main__':
    root, nf = Path(sys.argv[1]), Path(sys.argv[2])
    import gegenprobe as G
    glob = G.library(root)
    KOPF = '''(defenum Tree (Leaf) (Branch (len Float) (kids (List Tree))))
(Control tiefe :default 5 :range [1 7])
(Control saat :default 1)
'''
    faelle = {
        'bau aus Abschnitt 6': KOPF + '''(defisland bau :tick 30 :work true
  :out [(baum Tree)]
  (send (grow (control tiefe) (control saat)) -> baum))
(let [baum (port bau baum :init (Leaf))]
  (output main (draw-tree baum)))''',
        'bau, Leser ohne :init': KOPF + '''(defisland bau :tick 30 :work true
  :out [(baum Tree)]
  (send (grow (control tiefe) (control saat)) -> baum))
(output main (draw-tree (port bau baum)))''',
        'mit :exact': KOPF + '''(defisland bau :tick 30 :work true :replicate :exact
  :out [(baum Tree :init (Leaf))]
  (send (grow (control tiefe) (control saat)) -> baum))''',
        'im Bildtakt': KOPF + '''(defisland bau :tick :display :work true
  :out [(baum Tree :init (Leaf))]
  (send (grow (control tiefe) (control saat)) -> baum))''',
        'mit :catch-up': KOPF + '''(defisland bau :tick 30 :work true :on-overrun :catch-up
  :out [(baum Tree :init (Leaf))]
  (send (grow (control tiefe) (control saat)) -> baum))''',
        'im Sample-Takt': KOPF + '''(defisland bau :tick 48000 :block 256 :work true
  :out [(baum Tree :init (Leaf))]
  (send (grow (control tiefe) (control saat)) -> baum))''',
        'mit output und Raster': KOPF + '''(defisland bau :tick 30 :work true
  :out [(n Int :init 0)]
  (let [pic (blur (noise2 :scale 2.0) 4.0)]
    (output vorschau pic)
    (send 1 -> n)))''',
        'Geraet in Zustand gefaltet': KOPF + '''(defisland bau :tick 30 :work true
  :in  [(tasten (Events Float) :from pult)]
  :out [(summe Float :init 0.0)]
  (let [summe (fold (prev summe 0.0) tasten (fn [acc t] (+ acc t)))]
    (send summe -> summe)))''',
    }
    print('== Punkt 2 an eigenen Faellen ==')
    for name, src in faelle.items():
        found, extra = pruefe(src, name, glob)
        print(f'{name:28}', [(f['code'], f['zeile']) for f in found], [(c, m[:60]) for c, _, m in extra])
    # 35 mit der Angabe, wie Abschnitt 6 es vorschlaegt
    p35 = root / '35-speichern.fuga'
    src = p35.read_text(encoding='utf-8')
    assert src.count('(defisland archiv :tick 10') == 1
    found, extra = pruefe(src.replace('(defisland archiv :tick 10', '(defisland archiv :tick 10 :work true'), '35 mit :work', glob)
    print('\n== 35 mit der Angabe ==')
    print([(f['code'], f['zeile'], f['text'][:70]) for f in found], extra)
    # die Skizzen aus Abschnitt 6
    text = nf.read_text(encoding='utf-8')
    sec = text[text.index('## 6 Schritt 3, zweiter Teil'):]
    print('\n== Skizzen aus Abschnitt 6 ==')
    for k, m in enumerate(re.finditer(r'```\n(.*?)```', sec, re.S), 1):
        block = '\n'.join(l[3:] if l.startswith('   ') else l for l in m.group(1).split('\n'))
        block = block.replace('…', 'und-so-weiter')
        try:
            found, extra = pruefe(block, f'Skizze {k}', glob)
            print(f'Skizze {k}:', len(block.split(chr(10))), 'Zeilen;', [(f['code'], f['zeile'], f['text'][:66]) for f in found], [(c, m_[:50]) for c, _, m_ in extra])
        except SyntaxError as e:
            print(f'Skizze {k}: LESEFEHLER', e)
