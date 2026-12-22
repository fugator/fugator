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

## Modell

```python
OPENED_ANEW = (':out', ':in', ':timeout')      # what a swap may change without the host opening the device again


def opening(tree):
    """The kind of a device and what the host opens it with."""
    return tree.items[0].text, sorted((key.text, text_of(value)) for key, value in read_parts(tree, 1)[1] if key.text not in OPENED_ANEW)


def devices_after_swap(s, new):
    """What the devices of the new version bring along from the old one (SWAPPED in 69-swap)."""
    before, now = s.islands.heads, DISPLAY.begins(s.done['main'])
    new.islands.given = s.islands.given
    for g, tree in new.islands.heads.devices.items():
        old = before.devices.get(g)
        same_kind = old is not None and old.items[0].text == tree.items[0].text
        if same_kind:
            new.islands.since[g], new.islands.present[g] = s.islands.since[g], s.islands.present[g]
        for key in [key for key in new.islands.letters if key[0] == g]:
            if not (same_kind and (key[1] in (THERE, HEARD) or same_output(s, new, key))):
                del new.islands.letters[key]
        if same_kind and opening(old) != opening(tree):
            opened_again(new.islands, g, now)


SWAPPED.append(devices_after_swap)
```
