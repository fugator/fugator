---
type: rule
id: ISLAND-40
title: "Was hinter `:max-dt` steht"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# ISLAND-40 Was hinter `:max-dt` steht

> `:max-dt` nennt die Obergrenze in Sekunden, als Zahl über 0 im Text.

Satz N42 zu P13 ([[ADR-0113]]), wie an `:time` und `:for`: eine Zahl in Sekunden. Mit einer halben Sekunde ist das `tick-dt` einer Island mit 5 Hz ihre ganze Periode, und der Hinweis aus [[ISLAND-31]] fällt weg:

```fuga clean value=0.0,5.0,5.0
(defisland langsam :tick 5 :max-dt 0.5 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port langsam r)
```

Eine kleinere Grenze wirkt früher. Bei 10 Hz und einer Sechzehntelsekunde ist jedes `tick-dt` eine Sechzehntelsekunde, und der Hinweis nennt die Grenze:

```fuga finding=W-HINWEIS-09@1 value=0.0,16.0,16.0
(defisland a :tick 10 :max-dt 0.0625 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

Ohne Punkt sind es ebenso Sekunden, nicht Millisekunden:

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 1 :max-dt 50 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

In einer `:exact`-Island gilt die Obergrenze nicht ([[ISLAND-28]]):

```fuga clean value=0.0,5.0,5.0
(defisland a :tick 5 :replicate :exact :max-dt 0.05 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

Die Zahl wird zur Zeit wie in `(seconds x)` ([[TIME-11]]). 0.1 ist in binary32 ein wenig mehr als ein Zehntel; `:max-dt 0.1` liegt damit um 379 Einheiten, 1.5 Milliardstel einer Sekunde, über dem Standard von 100 ms:

```pycon
>>> [limit_of(island_heads(read(f'(defisland a :tick 5 {m} 1)'))['a']) for m in ('', ':max-dt 0.1', ':max-dt 2')]
[25401600000, 25401600379, 508032000000]
```

Eine Zahl über 0 kann so klein sein, dass sie zur Dauer 0 wird. `tick-dt` ist dann null, und einen Kehrwert hat es nicht; wer dort `tick-rate` liest, bekommt vom Modell keinen Wert (Kasten `non-finite` in [[20-expressions]]):

```fuga finding=W-HINWEIS-09@1 open=non-finite ticks=2
(defisland a :tick 60 :max-dt 0.0000000000001 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

`main` hat keinen Kopf und behält 100 ms.

## Modell

```python
SPAN_OF = []              # the function(number) that gives so many seconds as a Duration (74-time)


def limit_of(head):
    """What tick-dt of an island outside :exact is at most, in units of show time: 100 ms, or what :max-dt names."""
    written = head and head.get(':max-dt')
    return SPAN_OF[0](number_of(written)).units if written else MAX_DT
```
