---
type: rule
id: DEVICE-53
title: "Ein Swap ohne Änderung am Gerät"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-53 Ein Swap ohne Änderung am Gerät

> Ändert ein Swap an einem Gerät nichts, bleiben sein letzter Wert und sein Status.

Satz N53 zu E18 Regel 2 ([[ADR-0124]]). Nur was sich ändert, beginnt neu. Eine Sitzung tauscht nach Tick 1 das Programm, die Zeilen des Drehbuchs stehen daneben; der Wert und der Status bleiben:

```pycon
>>> def after_swap(before, after, lines, ticks=4):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(9) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:ticks]
>>> geraet = '(OscIn s :port 9000 :out [(x Float :init 3.0)])\n'
>>> after_swap(geraet + '(port s x)', geraet + '(+ 0.0 (port s x))', '\n;; @ 1 s x 0.5')
['0.5', '0.5', '0.5', '0.5']
>>> after_swap(geraet + '(port s x)', geraet + '[(ok? s) (ready? s)]', '\n;; @ 1 s x 0.5\n;; @ 1 s :gone', 2)
['[false|true]', '[false|true]']
>>> after_swap(geraet + '(ok? s)', geraet + '(not (ok? s))', '\n;; @ 0 s :gone', 2)
['true', 'true']
```

Eine Quelle aus einer Datei behält ihren Inhalt, solange sie dieselbe Datei als dasselbe liest ([[ADR-0133]], Z7); ist die Datei oder der Typ ein anderer, ist sie eine neue Quelle, und was in der Datei steht, sagt erst das Drehbuch ([[MEDIA-02]]):

```pycon
>>> def after_swap(before, after, lines):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(6) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:2]
>>> datei = '(File a :file "a.json" :type Int :else 1 :watch true)\n'
>>> after_swap(datei + '(file a)', datei.replace(':else 1', ':else 2') + '(+ 0 (file a))', '\n;; @ 0 a 7')
['7', '7']
>>> after_swap(datei + '(file a)', datei.replace('a.json', 'b.json') + '(file a)', '\n;; @ 0 a 7')
['1', '1']
>>> after_swap(datei + '(file a)', datei.replace('Int', 'Float').replace('1 ', '1.5 ') + '(file a)', '\n;; @ 0 a 7')
['1.5', '1.5']
>>> after_swap(datei + '(file a)', datei.replace('a.json', './a.json') + '(file a)', '\n;; @ 0 a 7')
['7', '7']
```

Heißt der Typ gleich, sieht sein Record oder sein Enum aber anders aus, ist es nicht derselbe, wie an einem Ausgang ([[DEVICE-55]]):

```pycon
>>> def after_swap(before, after, lines):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(6) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:2]
>>> datei = '(File a :file "a.json" :type T :else (T :n 1) :watch true)\n(let [v (file a)] v.n)\n'
>>> alt, neu = '(defrecord T (n Int))\n', '(defrecord T (n Int :else 3))\n'
>>> [after_swap(alt + datei, danach + datei, '\n;; @ 0 a (T :n 7)') for danach in (alt, neu)]
[['7', '7'], ['1', '1']]
>>> datei = '(File a :file "a.json" :type W :else (A) :watch true)\n(file a)\n'
>>> after_swap('(defenum W (A) (B))\n' + datei, '(defenum W (A) (C))\n' + datei, '\n;; @ 0 a (B)')
['(A)', '(A)']
```

## Modell

```python
OPENED_ANEW = (':out', ':in', ':timeout')      # what a swap may change without the host opening the device again


def opening(tree, trees):
    """What the host opens a device with, or, of a source from a file, what it reads and as what."""
    if from_a_file(tree):
        options = read_parts(tree, 1)[1]
        paths = [plain_path(string_of(option(options, word).text)) for word in DEVICES[tree.items[0].text].needed]
        typ = ' '.join(text_of(typ) for typ in [option(options, ':type')] if typ is not None)
        return paths, typ, named_definitions(trees, typ)
    return {word: value for word, value in options_of(tree).items() if word not in OPENED_ANEW}


def from_a_file(tree):
    return DEVICES[tree.items[0].text].content is not None


def plain_path(path):
    """A path without what changes nothing in it."""
    return '/'.join(part for part in path.replace('\\', '/').split('/') if part not in ('', '.'))


def same_source(old, before, tree, trees):
    """Is this the device of the version before, or its source from the same file (Z7 in ADR-0133)?"""
    return old is not None and old.items[0].text == tree.items[0].text and not (from_a_file(tree) and opening(old, before) != opening(tree, trees))


def devices_after_swap(s, new):
    """What the devices of the new version bring along from the old one (SWAPPED in 69-swap)."""
    before, now = s.islands.heads, DISPLAY.begins(s.done['main'])
    new.islands.given = s.islands.given
    new.islands.letters = {(g, port): sent for (g, port), sent in new.islands.letters.items() if g not in before.devices or g in new.islands.heads.devices}
    for g, tree in new.islands.heads.devices.items():
        old = before.devices.get(g)
        same = same_source(old, s.islands.trees, tree, new.islands.trees)
        if same:
            new.islands.since[g], new.islands.present[g] = s.islands.since[g], s.islands.present[g]
            new.islands.loaded.update({q: content for q, content in s.islands.loaded.items() if q == g})
            new.islands.late.update({at: stands for at, stands in s.islands.late.items() if at[1] == g})
        for key in [key for key in new.islands.letters if key[0] == g]:
            if not (same and (key[1] in (THERE, HEARD) or same_output(s, new, key))):
                del new.islands.letters[key]
        if same and opening(old, s.islands.trees) != opening(tree, new.islands.trees):
            opened_again(new.islands, g, now)


SWAPPED.append(devices_after_swap)
```
