---
type: rule
id: FAIL-19
title: "Mehrere Fehler in einem Ausdruck"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`all_of` in [[20-expressions]] rechnet alle und nimmt den ersten"
---
# FAIL-19 Mehrere Fehler in einem Ausdruck

> Fehlen einem Ausdruck mehrere Werte, gilt der Fehler dessen, der im Text zuerst steht; ein Name zählt dort, wo er benutzt wird.

Satz S7c zu P7 ([[ADR-0125]]). Gerechnet werden trotzdem alle ([[INCR-03]]):

```fuga clean value="a"
(match (catch (+ 1 (raise "a") (raise "b"))) ((Ok v) "ok") ((Err f) f.text))
```

`b` steht in der Summe vor `a`, auch wenn `a` weiter oben gebunden ist:

```fuga clean value="b"
(match (catch (let [a (+ 0 (raise "a")) b (+ 0 (raise "b"))] (+ 0 b a)))
  ((Ok v) "ok")
  ((Err f) f.text))
```

Bei `|>` kommt der Wert an die erste Stelle ([[DEFOP-31]]), und die Reihenfolge ist dieselbe wie im Text:

```fuga clean value="a"
(match (catch (|> (+ 1 (raise "a")) (+ (raise "b")))) ((Ok v) "ok") ((Err f) f.text))
```
