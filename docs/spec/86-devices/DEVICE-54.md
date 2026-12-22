---
type: rule
id: DEVICE-54
title: "Ein Gerät, das der Host neu öffnen muss"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-54 Ein Gerät, das der Host neu öffnen muss

> Muss der Host ein Gerät nach einem Swap neu öffnen, verschwindet es für das Programm und kommt wieder.

Satz N54 zu E18 Regel 3 ([[ADR-0124]]). Es lässt los, was gehalten war ([[DEVICE-42]]), und kommt gleich wieder. Neu öffnen muss der Host es, wenn sich etwas ändert außer `:out`, `:in` und `:timeout`; hier hört der Taster auf einen anderen Pin:

```pycon
>>> def after_swap(before, after, lines, ticks=4):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(9) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:ticks]
>>> after_swap('(Gpio k :pin 17)\n(port k held)', '(Gpio k :pin 18)\n[(count (port k released)) (if (port k held) 1 0) (if (ok? k) 1 0)]', '\n;; @ 1 k held true')
['[0|1|1]', '[1|0|1]', '[0|0|1]', '[0|0|1]']
>>> after_swap('(Gpio k :pin 17)\n(port k held)', '(Gpio k :pin 17 :timeout 2.0)\n(count (port k released))', '\n;; @ 1 k held true')
['0', '0', '0', '0']
```

## Modell

```python
def opened_again(islands, g, now):
    """At the time of the swap the device disappears and comes back, with the declaration it has now."""
    k = first_from(SHOW, now)
    for written_ in (':gone', ':back'):
        deliver(islands, ScriptLine(k, 0, 'device', g, written_, None))
```
