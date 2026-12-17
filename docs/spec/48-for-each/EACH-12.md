---
type: rule
id: EACH-12
title: "Zwei Formen des Zustands pro Element"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
---
# EACH-12 Zwei Formen des Zustands pro Element

> Zustand pro Element hat zwei Formen: eine Liste in einem `prev`, die überall stehen kann, und Zustand im Element-Körper eines `for-each`, als `prev` oder als Operator mit Zustand.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Zwei Formen: Liste im `prev` (überall) und Zustand im Element-Körper (`prev` oder Operator mit Zustand im `for-each`).“, mit der Quelle befunde E3. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E3 in `korpus/befunde.md`, wörtlich. kern 4.5 Nr. 1 sagt es ohne „(überall)“; wo kern anders lautet als die Befunde, gilt deren Wortlaut, und Z15 macht ihn zur Regel ([[ADR-0052]]).

Die erste Form: Eine Liste ist ein Wert wie jeder andere und kann in einer Zelle stehen, überall, auch außerhalb eines `for-each`. Hier wächst sie in jedem Tick um ein Element:

```fuga clean value=1,2,3
(let [xs (append (prev xs (list Int)) [1])]
  (count xs))
```

Die zweite Form: Zustand im Körper hat jedes Element für sich, ein `prev` ebenso wie ein Operator mit Zustand, den der Körper aufruft:

```fuga clean value=[1|2|3],[2|4|6],[3|6|9]
(for-each [x [1 2 3]]
  (let [n (+ (prev n 0) x)] n))
```

```fuga clean value=[1|1],[2|2],[3|3]
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(for-each [x [1 2]] (zaehle))
```

## Modell

Der Ort eines Elements ist der Ort des `for-each`, dahinter ein Schritt mit dem Schlüssel des Elements und seinem Rang unter den Elementen mit diesem Schlüssel ([[EACH-28]]). Der Körper liegt für jedes Element darunter; jede Zelle darin hat damit je Element ihren eigenen Ort.

```python
EACH = 'each'             # the step from a for-each to one of its elements: (EACH, key, rank)


def element(node, key, rank):
    """The place of an element: the for-each, then its key and its rank among the elements with that key."""
    return node.path + ((EACH, key, rank),)
```
