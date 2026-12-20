---
type: rule
id: INCR-15
title: "Was klein ist"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
implementation: "`not_small` in [[INCR-18]]"
---
# INCR-15 Was klein ist

> Klein ist auf der CPU eine Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus, ohne Schleife, ohne Rekursion und ohne nativen Code, der sich nicht als klein ausweist; auf der GPU feste Arbeit je Texel oder je Element.

Der zweite Satz von kern 7 Nr. 15, wörtlich ([[ADR-0085]]). Ob ein Ausdruck klein ist, hängt an dem, was er selbst rechnet, nicht an seinen Teilen (P2): `(+ (fold 0 xs f) 1)` ist klein, der `fold` darin nicht. `let`, `if`, `match`, ein Name und ein `fn` rechnen nichts Eigenes; was sie weiterreichen, steht dort, wo es gerechnet wird.

```fuga clean value=4,4,4,4
(let [xs [1 2]]
  (+ (fold 0 xs (fn [a x] (+ a x))) 1))
```

```pycon
>>> report('(let [xs [1 2]] (+ (fold 0 xs (fn [a x] (+ a x))) 1))')
L S S S  [1 2]
L S S S  (fold 0 xs (fn [a x] (+ a x)))
```

Auf der GPU ist feste Arbeit je Texel klein, auch wenn sie ein ganzes Raster füllt (F2, Antwort A): `generate` mit einem Delegate fester Arbeit und was geliftet wird ([[67-rasters]]).

```pycon
>>> report('(* (generate (rel 1.0) (fn [p] 0.5)) 2.0)', ticks=2, size=(2, 1))
```

Ein Aufruf eines rekursiven Operators ist nicht klein ([[INCR-07]]); nativen Code kennt das Modell nicht (Kasten `library`). Ob eine Rechnung auf `Bool` klein ist, sagt [[INCR-34]].
