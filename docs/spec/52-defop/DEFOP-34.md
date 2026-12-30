---
type: rule
id: DEFOP-34
title: "Argumente, die nicht passen"
status: decided
diagnostic: E-AUFRUF-01
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0092]]"
  - "[[ADR-0107]]"
  - "[[ADR-0112]]"
  - "[[ADR-0113]]"
  - "[[ADR-0195]]"
---
# DEFOP-34 Argumente, die nicht passen

> Passen die Argumente eines Aufrufs nicht zu den Parametern und nennt keine Regel einen anderen Code dafür, ist es `E-AUFRUF-01`: ein positionelles Argument fehlt oder ist zu viel, ein Keyword ist kein Parameter, ein benannter Parameter steht zweimal oder ohne Wert, oder ein benannter Parameter ohne Vorgabe fehlt.

N10 zu P5 ([[ADR-0063]]). Ein Argument zu viel an `range` ([[COLL-01]]):

```fuga finding=E-AUFRUF-01@1
(range 0 6)
```

Ebenso an `append`, das zwei nimmt ([[COLL-22]]):

```fuga finding=E-AUFRUF-01@1
(append [1] [2] [3])
```

Ein benannter Parameter ohne Vorgabe, der fehlt:

```fuga finding=E-AUFRUF-01@2
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0)
```

Ein benannter Parameter zweimal, einer ohne Wert, ein Keyword, das kein Parameter ist, und ein positionelles Argument zu viel:

```fuga finding=E-AUFRUF-01@2
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0 :k 2.0 :k 3.0)
```

```fuga finding=E-AUFRUF-01@2
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0 :k)
```

```fuga finding=E-AUFRUF-01@2
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0 :k 2.0 :j 1.0)
```

```fuga finding=E-AUFRUF-01@2
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0 :k 2.0 :j (fn [y] y))
```

```fuga finding=E-AUFRUF-01@2
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0 2.0 :k 2.0)
```

Mit `:k`, einmal und mit Wert, passt der Aufruf:

```fuga clean value=3.0
(defop f [(x Float) :k (k Float)] -> Float (+ x k))
(f 1.0 :k 2.0)
```

Nennt eine Regel einen anderen Code, gilt er: ein Delegate an einem Aggregat ist `E-SAMMLUNG-07` ([[COLL-47]]):

```fuga finding=E-SAMMLUNG-07@1
(sum (list 1 2) (fn [x] x))
```

Daneben bleibt, was keine Regel anders nennt. So gebaut wie `26-schwarm` in Zeile 36 hat `mean` einen Delegate ([[COLL-47]]), kein `:else` ([[COLL-49]]) und die Angabe `:empty`, die es nicht nimmt; das sind drei Befunde:

```fuga finding=E-SAMMLUNG-01@1,E-SAMMLUNG-07@1,E-AUFRUF-01@1
(mean (list 1.0) (fn [x] x) :empty 0.0)
```

## Modell

```python
@rule('DEFOP-34')
def arguments_do_not_fit(facts):
    return typed_findings(facts, 'E-AUFRUF-01')
```
