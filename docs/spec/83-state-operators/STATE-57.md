---
type: rule
id: STATE-57
title: "Wohin ein `prev` geht"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# STATE-57 Wohin ein `prev` geht

> Wohin der Wert eines `prev` geht, verfolgt der Prüfer für diesen Hinweis durch `+`, `*`, `max` und `min`, durch `-` und `/`, wo er vorn steht, durch `let` und `do` und durch Aufrufe eines `defop` oder `fn`.

Satz H3 ([[ADR-0181]]), gebaut wie [[STATE-51]] für die Zeit. Auch hier verklingt etwas mit jedem Bild:

```fuga finding=W-HINWEIS-39@1,W-HINWEIS-39@2,W-HINWEIS-39@3
(let [x (* 0.9 (max 0.1 (min 2.0 (prev x 1.0))))
      y (* 0.9 (- (+ (prev y 1.0) 0.5) 0.25))
      z (max 0.1 (/ (* (prev z 1.0) 0.8 2.0) 2.0))]
  (+ x y z))
```

```fuga finding=W-HINWEIS-39@1
(defop halb [(v Float)] -> Float (* 0.5 v))
(let [vorher (fn [v] (+ v 0.0))
      x      (max 0.1 (halb (vorher (prev x 1.0))))]
  x)
```

Wo der vorige Wert abgezogen wird, gleitet der neue auf etwas zu; dafür gibt es `smooth`, das mit der Zeit rechnet ([[STATE-24]]), und `pow` an dieser Stelle rechnete etwas anderes:

```fuga clean
(let [y (+ (prev y 0.0) (* 0.1 (- 1.0 (prev y 0.0))))] y)
```

```fuga clean
(let [y (* 0.5 (/ 1.0 (+ 1.0 (prev y 0.0))))] y)
```

Durch andere Operatoren verfolgt er ihn nicht:

```fuga clean
(let [x (max 0.1 (* 0.9 (sin (prev x 1.0))))] x)
```

## Modell

```python
GROWS_LESS = {'+': None, '*': None, 'max': None, 'min': None, '-': 1, '/': 1}     # None: from every place
```
