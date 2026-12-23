---
type: rule
id: NUM-08
title: "Literal ohne Punkt"
status: decided
decisions:
  - "[[ADR-0017]]"
implementation: "`typed` und `settle` in [[54-types]] geben jedem Literal ohne Punkt seinen Typ, `number_of` in [[20-expressions]] rechnet ihn"
---
# NUM-08 Literal ohne Punkt

> Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird, und sonst ein `Int`.

Ein Literal ohne Punkt passt sich an. In `(+ 1 0.5)` wird nach [[NUM-07]] für die `1` ein `Float` erwartet; sie ist also ein `Float`, und die Summe ist 1.5. Ebenso vergleicht `(< 1 0.5)` zwei `Float`, und `(/ 1 0.5)` ist 2.0.

```fuga clean value=1.5
(+ 1 0.5)
```

```fuga clean value=false
(< 1 0.5)
```

```fuga clean value=2.0
(/ 1 0.5)
```

Wo nichts einen `Float` erwartet, ist es ein `Int`:

```fuga clean value=1
1
```

Auch durch ein `for-each`, das ein Literal nur weitergibt, kommt an, dass ein `Float` erwartet wird:

```fuga clean value=3.5
(let [xs (for-each [x [1 2]] x)]
  (+ (sum xs) 0.5))
```

Ebenso im Startwert eines `prev`, wenn das `0.5` in ihm selbst steht:

```fuga clean value=1.5
(let [x (prev x (let [f (fn [xs] (sum xs))]
                  (+ (f [1]) 0.5)))]
  x)
```

Dass ein erwarteter Typ in eine Rechnung hineinwirkt, wie in `(rgb (+ 1 2) 0 0)`, sagt [[TYPE-01]]; wo sonst ein Typ erwartet wird, etwa am Parameter einer Funktion, [[TYPE-05]]. In den Startwert eines `prev` wirkt keine Erwartung ([[PREV-07]]); an dem, was in die Zelle kommt, wird ihr Typ erwartet ([[PREV-12]]).

Auch wo ein Parameter jeden Typ nimmt:

```fuga clean value=1
(let [h (fn [v] 1)] (h 1))
```
