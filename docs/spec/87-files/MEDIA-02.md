---
type: rule
id: MEDIA-02
title: "Eine Quelle, die erst ein Swap bringt"
status: proposed
decisions:
  - "[[ADR-0165]]"
---
# MEDIA-02 Eine Quelle, die erst ein Swap bringt

> Eine Quelle aus einer Datei, die erst ein Swap bringt, gibt im ersten Tick danach, was sie im ersten Tick nach einem Start gäbe.

Satz 2 von [[ADR-0165]]. Das gilt für ihren Inhalt und dafür, ob sie da ist. Wer ein Foto live dazuschreibt, sieht es sofort, ohne dass es einen Tick lang fehlt. Der Host liest die Datei dafür vor dem Swap ([[FILE-40]]); bei einer großen kommt der Swap später, und so lange läuft die alte Fassung. `swapped_with_files` tauscht das Programm nach zwei Ticks; was in den neuen Dateien steht, sagt das Drehbuch der neuen Fassung:

```pycon
>>> def after_swap(before, after, shows=show_value):
...     s = begin(read(before), {}, text=before)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = swapped_with_files(s, after)
...     return [shows(v) for _ in range(6) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:2]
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
```

Zuletzt liest `zahl` nach dem Swap einmal eine andere Datei und ist damit eine neue Quelle, einmal dieselbe, und ihr Inhalt bleibt ([[DEVICE-53]]). Ändert sich eine Datei nach dem Swap, kommt das wie immer als Nachricht an ([[FILE-65]]).

## Modell

```python
def sources_kept(before, after):
    """The sources from a file that a swap leaves as they were (DEVICE-53)."""
    old = before.heads.devices
    return {g for g, tree in after.heads.devices.items() if from_a_file(tree) and same_source(old.get(g), before.trees, tree, after.trees)}


def swapped_with_files(s, text):
    """A swap to a program whose new sources the host has read before it: the script of the text says what stands in them."""
    new, fresh = SWAPS[0](s, read(text), False), begin(read(text), {}, text=text).islands
    for g in {g for g, tree in new.islands.heads.devices.items() if from_a_file(tree)} - sources_kept(s.islands, new.islands):
        new.islands.present[g] = fresh.present[g]
        new.islands.loaded.update({q: content for q, content in fresh.loaded.items() if q == g})
    return new
```
