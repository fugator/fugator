---
type: rule
id: STATE-02
title: "Was Zustand hat"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-02 Was Zustand hat

> `rising`, `falling`, `changed?`, `became?`, `added`, `removed`, `first?`, `time-true`, `since-enter`, `smooth`, `debounce`, `history`, `gather`, `pulse-every` und `pulse-rate` haben Zustand.

Satz N2 zu P2 ([[ADR-0113]]). Damit gilt für sie, was für jeden Operator mit Zustand entschieden ist (Z1 und Z2 dort). In einem `fn` stehen sie nicht ([[FN-02]]):

```fuga finding=E-REIN-01@1
(let [f (fn [x] (falling x))] (f true))
```

```fuga finding=E-REIN-01@2
(defenum Farbe (Nass) (Trocken))
(let [f (fn [x] (became? x Nass))] (f (Nass)))
```

```fuga finding=E-REIN-01@1
(let [f (fn [] (first?))] (f))
```

```fuga finding=E-REIN-01@1
(let [f (fn [] (since-enter))] (seconds (f)))
```

Nicht im Startwert eines `prev` ([[PREV-09]]), nicht unter `:pure` ([[PURE-19]]) und nicht hinter `:key` ([[COLL-58]]):

```fuga finding=E-REIN-05@1
(let [a (prev a (changed? 1))] a)
```

```fuga finding=E-REIN-06@2
(defop f [(x Float)] -> Float :pure
  (smooth x 0.1))
(f 1.0)
```

```fuga finding=E-REIN-01@1
(for-each [x [1 2] :key (if (first?) x x)] (prev x 0))
```

Zwei Aufrufe sind zwei Instanzen, und im `for-each` hat jedes Element seine eigene ([[EACH-12]]). Hier kommt im dritten Tick die 3 dazu und fängt für sich an:

```fuga clean value=[true|true],[false|false],[false|false|true]
(let [t (+ (prev t 0) 1)]
  (for-each [x (if (< t 3) [1 2] [1 2 3]) :key x] (first?)))
```

Ein Reset setzt sie zurück ([[RESET-02]]), auch in einem Operator, den der Körper aufruft:

```fuga clean value=true,false,true,false
(defop neu [] -> Bool (first?))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (neu)))
```

Ein Operator mit Zustand über ein Raster geliftet ist ein Fehler ([[GPU-31]]); das gilt auch für die der Bibliothek:

```fuga finding=E-LIFT-02@1 size=2x1
(rising (generate (rel 1.0) (fn [p] (< 0.5 p.uv.x))))
```

Ein Swap findet ihren Zustand wieder wie den eines `prev` über einem Ausdruck: Die Zelle hat keinen eigenen Namen ([[SWAP-18]], [[SWAP-19]]). Hier steht nach dem Swap an derselben Stelle wieder ein `history`:

```fuga clean value=[1|1],[2|1],[3|2],[40|3]
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (history t :depth 2) [0]))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (history (* 10 t) :depth 2) [0]))
```

Steht dort ein anderer, ist er verloren, und ohne `confirm` lehnt der Swap ab ([[SWAP-12]]):

```fuga clean value=[1|1],[2|1],[3|2],[4|3]
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (history t :depth 2) [0]))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (removed [t] :key (fn [x] x)) [0]))
```

Stehen zwei nebeneinander, unterscheidet sie der Text, und was in ihnen steht, geht mit ihnen ([[SWAP-20]]). Der Swap vertauscht die beiden, und jedes `n` zählt in seinem `history` weiter:

```fuga clean value=[[1|1]|[10|10]],[[2|1]|[20|10]],[[3|2]|[30|20]],[[40|30]|[4|3]]
[(history (+ 0 (let [n (+ (prev n 0) 1)] n)) :depth 2)
 (history (* 1 (let [n (+ (prev n 0) 10)] n)) :depth 2)]
;; === swap 3
[(history (* 1 (let [n (+ (prev n 0) 10)] n)) :depth 2)
 (history (+ 0 (let [n (+ (prev n 0) 1)] n)) :depth 2)]
```

`ease-in`, `ease-out` und `ease-in-out` stehen nicht in der Liste; sie merken sich nichts und dürfen in einen `fn`:

```fuga clean value=0.25
(let [f (fn [x] (ease-in x))] (f 0.5))
```

## Modell

Was ein Operator sich merkt, liegt in einer Zelle am Ort seines Aufrufs (`state_operator` in [[83-state-operators]]); dass sie dort liegt, fragen die Regeln über Zustand an `CELLS` ([[40-state]]).

```python
CELLS.append(lambda facts: facts.notes.get('state-calls', []))
```
