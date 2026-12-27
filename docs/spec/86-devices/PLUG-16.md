---
type: rule
id: PLUG-16
title: "Ein Gerät, das erst ein Swap bringt"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Ob ein Gerät da ist, weiß der Host; das Modell nimmt ein neues als da"
---
# PLUG-16 Ein Gerät, das erst ein Swap bringt

> Ein Gerät, das erst die neue Fassung nennt, ist nach dem Swap da, bis der Host weiß, dass es fehlt.

Antwort 1 auf [[NR-242]] ([[ADR-0176]]). Der Swap wartet nicht darauf, dass ein Gerät antwortet; bei einem, das nicht antwortet, wären das Sekunden, in denen die Änderung nicht zu sehen ist. Fehlt es, verschwindet es ein paar Ticks später wie jedes andere:

```pycon
>>> def after_swap(before, after, lines):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(6) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:2]
>>> after_swap('false', '(Gpio knopf :pin 17)\n(ok? knopf)', '')
['true', 'true']
```

Beim Start ist es anders: Was dann fehlt, fehlt ab Tick 0 ([[DEVICE-52]]). Ist die Deklaration nicht vollständig, ist das Gerät auch nach einem Swap nicht da ([[DEVICE-58]]):

```fuga finding=W-HINWEIS-23@3 value=1,1,0
1
;; === swap 2
(Gpio knopf)
(if (ok? knopf) 1 0)
```
