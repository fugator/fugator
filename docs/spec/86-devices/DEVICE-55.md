---
type: rule
id: DEVICE-55
title: "Ein neuer Eintrag nach einem Swap"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-55 Ein neuer Eintrag nach einem Swap

> Ein Eintrag unter `:out`, den ein Swap bringt oder dessen Typ er ändert, beginnt mit seinem `:init`.

Satz N55 zu E18 Regel 2 ([[ADR-0124]]). Ein Eintrag, der bleibt, behält seinen Wert, auch wenn neben ihm einer dazukommt. Heißt danach eine Island wie das Gerät, liest an ihr niemand, was das Gerät geliefert hat:

```pycon
>>> def after_swap(before, after, lines, ticks=4):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(9) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:ticks]
>>> a = '(OscIn s :port 9000 :out [(x Float :init 3.0)])\n(port s x)'
>>> after_swap(a, '(OscIn s :port 9000 :out [(x Float :init 3.0) (y Float :init 7.0)])\n[(port s x) (port s y)]', '\n;; @ 1 s x 0.5', 2)
['[0.5|7.0]', '[0.5|7.0]']
>>> after_swap(a, '(OscIn s :port 9000 :out [(x Int :init 9)])\n(port s x)', '\n;; @ 1 s x 0.5', 2)
['9', '9']
>>> b = '(defrecord R (n Int))\n(OscIn s :port 9000 :out [(r R :init (R :n 1))])\n(let [r (port s r)] r.n)'
>>> after_swap(b, b.replace('(n Int)', '(n Int) (m Int)').replace(':n 1', ':n 5 :m 6'), '\n;; @ 1 s r (R :n 2)', 2)
['5', '5']
>>> after_swap(a.replace(')])', ') (y Int :init 1)])'), a, '\n;; @ 1 s x 0.5\n;; @ 1 s y 4', 2)
['0.5', '0.5']
>>> after_swap(a, '(defisland s :tick 60 :out [(x Float :init -1.0)] 1)\n(port s x)', '\n;; @ 1 s x 0.5', 2)
['-1.0', '-1.0']
```

Auch einer, den ein Swap entfernt und der nächste wieder bringt, beginnt neu:

```pycon
>>> def after_swaps(programs, lines):
...     s = begin(read(programs[0]), {}, text=programs[0] + lines)
...     for program in programs[1:]:
...         done = s.done['main'] + 2
...         while s.done['main'] < done:
...             next_instant(s.islands, s.cells, s.done)
...         s = SWAPS[0](s, read(program), False)
...     return [show_value(v) for _ in range(4) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:2]
>>> ohne = '(OscIn s :port 9000 :out [(x Float :init 3.0)])\n(port s x)'
>>> mit = '(OscIn s :port 9000 :out [(x Float :init 3.0) (y Int :init 7)])\n[(port s x) (port s y)]'
>>> after_swaps([mit, ohne, mit], '\n;; @ 1 s x 0.5\n;; @ 1 s y 4'), after_swaps([mit, mit, mit], '\n;; @ 1 s x 0.5\n;; @ 1 s y 4')
(['[0.5|7]', '[0.5|7]'], ['[0.5|4]', '[0.5|4]'])
```

## Modell

```python
def same_output(s, new, key):
    """Has an output of a device the same type in both versions, the records and enums it names included?"""
    before, after = s.islands.heads.outside.get(key), new.islands.heads.outside.get(key)
    if after is None:
        return False
    typ = text_of(after.type)
    return text_of(before.type) == typ and named_definitions(s.islands.trees, typ) == named_definitions(new.islands.trees, typ)
```
