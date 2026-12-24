---
type: rule
id: STATE-30
title: "Plätze ohne Wert"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "`step_history` in [[STATE-29]]: Die Zelle hält die Werte, die es gab, höchstens n"
---
# STATE-30 Plätze ohne Wert

> Gab es noch keine n Werte, steht auf jedem übrigen Platz der älteste.

Satz N30, die Antwort A auf Karte 5 ([[ADR-0113]]). `kern.md` K6 ließ offen, „womit die Plätze gefüllt sind, bevor n Werte da waren“. Die Liste hat immer n Elemente.

```fuga clean value=[7|7|7|7],[7|7|7|7]
(history 7 :depth 4)
```

```fuga clean value=4,4,4
(let [t (+ (prev t 0) 1)]
  (count (history t :depth 4)))
```

Nach einem Reset beginnt es von vorn:

```fuga clean value=[1|1|1],[2|1|1],[3|3|3],[4|3|3]
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (history t :depth 3)))
```

Macht ein Swap die Tiefe größer, gibt es für die neuen Plätze keine Werte; auf ihnen steht der älteste, den die Zelle hält. Macht er sie kleiner, fallen die ältesten weg.

```fuga clean value=[1|1],[2|1],[3|2|1|1],[4|3|2|1] ticks=4
(let [t (+ (prev t 0) 1)
      h (history t :depth 2)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      h (history t :depth 4)]
  h)
```

```fuga clean value=[1|1|1],[2|1|1],[3|2],[4|3] ticks=4
(let [t (+ (prev t 0) 1)
      h (history t :depth 3)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      h (history t :depth 2)]
  h)
```

Ändert er den Typ der Werte, sagt E17, was mit der Zelle wird ([[SWAP-11]]):

```fuga clean open=shapes ticks=3
(let [h (history 1 :depth 2)] h)
;; === swap 2
(let [h (history 1.5 :depth 2)] h)
```
