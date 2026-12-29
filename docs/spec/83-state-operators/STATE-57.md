---
type: rule
id: STATE-57
title: "Wohin ein `prev` geht"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# STATE-57 Wohin ein `prev` geht

> Wohin der Wert eines `prev` geht, verfolgt der Prüfer für diesen Hinweis durch `+`, `*`, `max` und `min`, durch `-`, `/` und `clamp`, wo er vorn steht, durch `let` und `do`, durch die Zweige von `if`, `cond` und `match` und durch Aufrufe eines `defop` oder `fn`.

Satz H3 ([[ADR-0181]]), gebaut wie [[STATE-52]] für die Zeit. Auch hier verklingt etwas mit jedem Bild:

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

Springt etwas hoch und verklingt dann, steht das Verklingen oft in einem Zweig, wie in `nachleuchten` aus SZ-10, bevor es mit der Zeit rechnete:

```fuga finding=W-HINWEIS-39@4,W-HINWEIS-39@5
(defenum Lage (An) (Aus))
(let [n    (+ (prev n 0) 1)
      lage (if (= n 1) (An) (Aus))
      a    (if (= n 1) 1.0 (* 0.9 (prev a 0.0)))
      b    (match lage ((An) 1.0) ((Aus) (clamp (* 0.8 (prev b 0.0)) 0.0 1.0)))]
  (+ a b))
```

```fuga finding=W-HINWEIS-39@1,W-HINWEIS-39@2
(let [a (match (Some 1.0) ((Some s) (* 0.8 (prev a s))) ((None) 1.0))
      b (if (> a 0.5) (* 0.9 (prev b 1.0)) 1.0)]
  (+ a b))
```

```fuga finding=W-HINWEIS-39@2
(let [x 1.0
      y (let [alt (* 0.9 (prev y 0.0))] (cond ((< alt x) x) :else alt))]
  y)
```

Was nur gefragt wird, geht nicht hinein. Hier zählt etwas bis 8 und beginnt von vorn:

```fuga clean
(let [n (if (< (* 0.5 (prev n 0.0)) 4.0) (+ (prev n 0.0) 1.0) 0.0)] n)
```

```fuga clean
(let [x (match (Some (* 0.5 (prev x 0.0))) ((Some _) 1.0) ((None) 0.0))] x)
```

Wo der vorige Wert abgezogen wird, gleitet der neue auf etwas zu; dafür gibt es `smooth`, das mit der Zeit rechnet ([[STATE-24]]), und `pow` an dieser Stelle rechnete etwas anderes:

```fuga clean
(let [y (+ (prev y 0.0) (* 0.1 (- 1.0 (prev y 0.0))))] y)
```

```fuga clean
(let [y (- (prev y 0.0) (* 0.05 (- (prev y 0.0) 1.0)))] y)
```

```fuga clean
(let [y (* 0.5 (/ 1.0 (+ 1.0 (prev y 0.0))))] y)
```

Durch andere Operatoren verfolgt er ihn nicht:

```fuga clean
(let [x (max 0.1 (* 0.9 (sin (prev x 1.0))))] x)
```

```fuga clean
(let [phase (+ (prev phase 0.0) (sin (* 0.5 (prev phase 0.0))))] phase)
```

## Modell

```python
def faded_on(place, calls, facts):
    """The place of the form that hands on what fades at this place, also as one of its branches; None where the checker does
    not follow it, as in a * or / that computes with the time (STATE-58)."""
    over, at = node_at(facts, place[:-1]), place[-1]
    head = built_in(over, facts)
    if head in ('*', '/') and any(by_the_time(x, calls, facts) for i, x in enumerate(over.items) if i not in (0, at)):
        return None
    if head in ('*', '+', 'max', 'min') or head in ('-', '/', 'clamp') and at == 1 or head == 'if' and at > 1:
        return over.path
    return place[:-2] if any(m.path == place[:-2] and place[-2] > 1 for m in facts.notes.get('matches', [])) else None
```
