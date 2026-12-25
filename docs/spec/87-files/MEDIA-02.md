---
type: rule
id: MEDIA-02
title: "Eine Quelle, die erst ein Swap bringt"
status: proposed
decisions:
  - "[[ADR-0165]]"
---
# MEDIA-02 Eine Quelle, die erst ein Swap bringt

> Von einer Quelle aus einer Datei, die erst ein Swap bringt, sieht schon der erste Tick danach, was in der Datei steht und ob sie da ist, wie nach einem Start.

Satz 2 von [[ADR-0165]]. Wer ein Foto live dazuschreibt, sieht es sofort, ohne dass es einen Tick lang fehlt. Der Host liest die Datei dafür vor dem Swap ([[FILE-40]]); bei einer großen kommt der Swap später, und so lange läuft die alte Fassung. Was der Host auch nach einem Start erst später lädt, mit `:on-use` oder `:on-cue`, kommt auch hier erst dann. `swapped_with_files` tauscht das Programm nach zwei Ticks; was dann in den neuen Dateien steht, sagen Zeilen `;; @ 0` der neuen Fassung:

```pycon
>>> def after_swap(before, after):
...     s = begin(read(before), {}, text=before)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = swapped_with_files(s, after)
...     return [show_value(v) for _ in range(6) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:2]
>>> texte = '''(File texte :file "texte.json" :type (List String) :else (list "leer"))
... (file texte)'''
>>> after_swap('1', texte + '\n;; @ 0 texte (list "Akt 1" "Akt 2")')
['["Akt 1"|"Akt 2"]', '["Akt 1"|"Akt 2"]']
>>> foto = '(Image foto :file "foto.jpg")\n(if (ok? foto) 1 0)'
>>> after_swap('1', foto + '\n;; @ 0 foto (Image :size 1 1)'), after_swap('1', foto)
(['1', '1'], ['0', '0'])
>>> zahl = '(File zahl :file "a.json" :type Int :else 1)\n(file zahl)\n;; @ 0 zahl 7'
>>> after_swap(zahl, zahl.replace('a.json', 'b.json').replace('zahl 7', 'zahl 8')), after_swap(zahl, zahl.replace('zahl 7', 'zahl 8'))
(['8', '8'], ['7', '7'])
>>> after_swap('(let [n (+ (prev n 0) 1)] n)', zahl)
['3', '4']
>>> after_swap(zahl, zahl.replace(';; @ 0', ';; @ 1'))
Traceback (most recent call last):
    ...
ValueError: Zeile 3: nach dem Swap kommt nichts mehr, nur was mit ihm da ist, @ 0
```

`zahl` liest nach dem Swap einmal eine andere Datei und ist damit eine neue Quelle, einmal dieselbe, und ihr Inhalt bleibt ([[DEVICE-53]]). Ginge bei dem Swap etwas verloren wie der Zähler `n`, rechnet die alte Fassung weiter ([[SWAP-14]]). Der Inhalt einer neuen Quelle ist mit dem Swap angekommen, und seitdem zählt `age` ([[FILE-71]]). Ein Film ohne Zeit zeigt auch nach dem Swap das Bild, das zur Zeit der Show gehört ([[FILE-02]]), nicht das erste:

```pycon
>>> def after_swap(before, after):
...     s = begin(read(before), {}, text=before)
...     while s.done['main'] < 60:
...         next_instant(s.islands, s.cells, s.done)
...     s = swapped_with_files(s, after)
...     return [v for _ in range(6) for n, v, e in next_instant(s.islands, s.cells, s.done, (1, 1)) if n == 'main'][:2]
>>> after_swap('1', '(Image foto :file "foto.jpg")\n(round-int (* 60.0 (seconds (age foto))))\n;; @ 0 foto (Image :size 1 1)')
[0, 1]
>>> film = '(Video film :file "wal.mp4")\n(texture film)\n;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)'
>>> [max(v.texels[0].channels[:3]) for v in after_swap('1', film)]
[25.0, 25.0]
>>> [max(v.texels[0].channels[:3]) for v in after_swap('1', film + '\n;; @ 0 film :late 25 :shows 24')]
[24.0, 25.0]
```

Ändert sich eine Datei nach dem Swap, kommt das wie immer als Nachricht an ([[FILE-65]]).

## Modell

```python
def sources_kept(before, after):
    """The sources from a file that a swap leaves as they were (DEVICE-53)."""
    old = before.heads.devices
    return {g for g, tree in after.heads.devices.items() if from_a_file(tree) and same_source(old.get(g), before.trees, tree, after.trees)}


def swapped_with_files(s, text):
    """A swap to a program whose new sources the host has read before it: the lines ;; @ 0 of its text say what is there with the swap."""
    new, fresh = SWAPS[0](s, read(text), False), begin(read(text), {}, text=text).islands
    later = next((line for line in fresh.script if line.k > 0), None)
    if later is not None:
        raise ValueError(f'Zeile {later.line}: nach dem Swap kommt nichts mehr, nur was mit ihm da ist, @ 0')
    for g in {g for g, tree in new.islands.heads.devices.items() if from_a_file(tree)} - sources_kept(s.islands, new.islands):
        new.islands.present[g] = fresh.present[g]
        new.islands.loaded.update({q: content for q, content in fresh.loaded.items() if q == g})
        new.islands.late.update({(at_show(DISPLAY.begins(s.done['main'])), q, picture): stands for (_, q, picture), stands in fresh.late.items() if q == g})
    return new
```
