---
type: rule
id: FIND-09
title: "In einer falsch geschriebenen Form"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`apart` in [[20-expressions]] liest die Teile, `each_alone` in [[54-types]] bestimmt ihre Typen"
---
# FIND-09 In einer falsch geschriebenen Form

> Ist eine Form falsch geschrieben, die keine Namen bindet, prüft der Prüfer die Ausdrücke in ihr, jeden für sich.

Satz S5a zu P5 ([[ADR-0109]]). Falsch geschrieben heißt `E-FORM-02`, `E-FORM-03`, `E-FORM-04` oder `E-ZUSTAND-02`. Der Fehler in `(+ true 1)` bleibt, wenn das `if` repariert ist:

```fuga finding=E-FORM-02@1,E-TYP-09@1
(if (+ true 1) 2)
```

```fuga finding=E-ZUSTAND-02@1,E-TYP-09@1,W-ZUSTAND-03@1
(prev (+ true 1))
```

```fuga finding=E-FORM-03@1,E-TYP-09@1
(reset-when (+ true 1))
```

```fuga finding=E-FORM-03@1,E-TYP-09@1
(every-when (+ true 1))
```

```fuga finding=E-FORM-03@1,E-TYP-09@1
(every (+ 1 true))
```

Bei einem `send` ohne Namen als Ziel ist es der Wert, den es senden soll:

```fuga finding=E-FORM-03@1,E-TYP-09@1
(send (+ true 1)
  -> 5)
```

Bei `|>` sind es der Wert vorn und die Argumente in den Schritten; der letzte Schritt hier ist kein Aufruf ([[DEFOP-31]]):

```fuga finding=E-FORM-03@1,E-TYP-09@2,E-TYP-09@3
(|> 1
  (count [(not 1)])
  (count [(+ true 1)] 2)
  3)
```

Der Wert vorn ist ein ganzer Ausdruck. Ein Schritt ist keiner, denn `(+ 1)` fehlt noch der Wert, der hineinkommt:

```fuga finding=E-FORM-03@1,E-TYP-09@1
(|> (+ true 1)
  5)
```

```fuga finding=E-FORM-03@1
(|> 1
  (+ 1)
  5)
```

„Jeden für sich“ heißt: Die Form erwartet von ihren Teilen nichts mehr. Dass `1` keine Bedingung ist, kommt nicht dazu, denn vielleicht fehlt gerade die Bedingung:

```fuga finding=E-FORM-02@1
(if 1 2)
```

Richtig geschrieben ist dasselbe `if` ein Fehler der Typen:

```fuga finding=E-TYP-09@1
(if 1 2 3)
```

Ein Aufruf mit zu vielen oder zu wenigen Argumenten ist richtig geschrieben, falsch ist seine Zahl ([[DEFOP-34]]). Seine Argumente prüft der Prüfer weiter, wie `(entered? (+ 1 true))` in [[54-types]] zeigt, auch die, zu denen kein Parameter gehört:

```fuga finding=E-AUFRUF-01@2,E-TYP-09@2
(defop f [(x Int)] -> Int x)
(f 1 :k (not 1))
```

Ebenso neben einer Angabe ohne Wert; ein Typ am Kopf eines `pool` ist dabei kein Ausdruck ([[COLL-14]]):

```fuga finding=E-AUFRUF-01@2,E-TYP-09@2
(let [x 1]
  (count [(not x)] :k))
```

```fuga finding=E-AUFRUF-01@1
(pool Int 3 :k)
```

Fehlt ein Argument, kommt zu ihm nichts dazu:

```fuga finding=E-AUFRUF-01@1
(range)
```

Auch dass ein Raster keine Bedingung ist ([[GPU-30]]), kommt nicht dazu:

```fuga finding=E-FORM-02@1 size=2x1
(if (generate (rel 1.0) (fn [p] 1.0)) 2)
```

Fehlt in einem `is` der Wert oder in einem `|>` jeder Schritt, ist nicht sicher, dass der eine Teil ein Ausdruck ist. `Some` kann der Fall sein und `(+ 1)` ein Schritt, dem sein Wert noch fehlt:

```fuga finding=E-FORM-03@1
(is Some)
```

```fuga finding=E-FORM-03@1,E-TYP-09@1
(is (+ 1 true))
```

An der Stelle des Falls steht kein Ausdruck, und dort prüft der Prüfer nichts:

```fuga finding=E-FORM-03@1
(is 1 (+ 1 true))
```

Und der Schritt, dem sein Wert fehlt; was in ihm falsch ist, bleibt es:

```fuga finding=E-FORM-03@1
(|> (+ 1))
```

```fuga finding=E-FORM-03@1,E-TYP-09@1
(|> (+ 1 (not 1)))
```

Auch `(|> 2 (count))` ist hier ein Schritt, und `(count)` in ihm ein Schritt, dem sein Wert noch fehlt, kein Aufruf:

```fuga finding=E-FORM-03@1
(|> (|> 2 (count)))
```

```fuga finding=E-FORM-03@1,E-TYP-09@1
(|> (|> 2 (count (not 1))))
```
