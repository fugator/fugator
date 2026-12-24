---
type: rule
id: PURE-59
title: "Die Vorgabe für die Tiefe ist 1000"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "noch keine: So tief rechnet das Modell nicht (Kasten `depth` in [[53-purity]], `below_the_limit` in [[PURE-30]])"
---
# PURE-59 Die Vorgabe für die Tiefe ist 1000

> Sagt die Island nichts anderes, liegt die Grenze der Rekursionstiefe bei 1000 Aufrufen: Der tausendste ineinander rechnet noch, der nächste erreicht die Grenze.

Satz N17 ([[ADR-0129]]), Karte zur Tiefe, „1000 Aufrufe“. Er gibt der großzügigen Vorgabe aus [[PURE-30]] ihre Zahl. Gezählt wird nach [[PURE-31]] jeder Aufruf eines Operators, der in einem Kreis liegt, und nur, wie viele ineinander stehen: `fib` ruft sich für `(fib 6)` 25-mal auf, nie tiefer als sechs Aufrufe:

```fuga clean value=8
(defop fib [(n Int)] -> Int (if (< n 2) n (+ (fib (- n 1)) (fib (- n 2)))))
(fib 6)
```

`(tief 10)` braucht elf Aufrufe ineinander, `(tief 999)` tausend; beide liegen unter der Grenze. `(tief 1000)` braucht einen mehr und scheitert ([[PURE-29]]). Das Modell rechnet nur das erste:

```fuga clean value=10
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 10)
```

```fuga clean open=depth
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 999)
```

```fuga clean open=depth
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(tief 1000)
```

Quicksort teilt eine gemischte Liste in Hälften und bleibt flach. Auf einer Liste, die schon sortiert ist, ruft es sich je Element einmal tiefer auf und scheitert ab etwa 1000 Elementen:

```fuga clean value=[1|2|3|4|5]
(defop sortiert [(xs (List Int))] -> (List Int)
  (match (first xs)
    ((None) xs)
    ((Some p)
      (let [rest (filter xs (fn [x] (not= x p)))]
        (append (append (sortiert (filter rest (fn [x] (< x p)))) [p])
                (sortiert (filter rest (fn [x] (< p x)))))))))
(sortiert [3 1 5 2 4])
```
