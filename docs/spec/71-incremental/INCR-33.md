---
type: rule
id: INCR-33
title: "Kleines auf der GPU rechnet mit seinem Verbraucher"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "`value_of` in [[INCR-10]]: Ein Raster aus einer Bindung zählt mit den Eingängen ihres Ausdrucks"
---
# INCR-33 Kleines auf der GPU rechnet mit seinem Verbraucher

> Ein kleines Ergebnis auf der GPU, das ein Verbraucher braucht, der nicht klein ist, rechnet die Runtime mit diesem Verbraucher, und die Eingänge des Verbrauchers sind dann die Eingänge seiner kleinen Teile.

Neuer Wortlaut N6, Karte F2, Antwort A ([[ADR-0085]]). `(generate …)` ist feste Arbeit je Texel und klein ([[INCR-15]]); die Liste, die es braucht, ist nicht klein und hat `k` als Eingang. Sie steht, solange sich `k` nicht ändert, obwohl `generate` ein Raster liefert, das nach [[INCR-11]] als geändert gälte, rechnete die Runtime es für sich:

```fuga clean value=[2x1[0.0;0.0]],[2x1[0.0;0.0]],[2x1[0.0;0.0]],[2x1[0.0;0.0]] size=2x1
(let [n (+ (prev n 0) 1)
      k (if (< n 3) 1.0 2.0)
      b (generate (rel 1.0) (fn [p] (* 0.0 k)))]
  [b])
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       k (if (< n 3) 1.0 2.0)
...       b (generate (rel 1.0) (fn [p] (* 0.0 k)))]
...   [b])''', size=(2, 1))
L S L S  [b]
```
