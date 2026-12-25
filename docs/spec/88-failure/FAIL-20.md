---
type: rule
id: FAIL-20
title: "Mehrere Fehler in einem `for-each`"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`eval_for_each` in [[48-for-each]]"
---
# FAIL-20 Mehrere Fehler in einem `for-each`

> Fehlt in einem `for-each` mehreren Elementen das Ergebnis, gilt der Fehler des ersten in der Reihenfolge der Sammlung.

Satz S7d zu P7 ([[ADR-0125]]); dass dann das Ergebnis des ganzen `for-each` fehlt, sagt [[EACH-37]]:

```fuga clean value="a"
(match (catch (for-each [x ["a" "b"]] (+ 0 (raise x)))) ((Ok v) "ok") ((Err f) f.text))
```

```fuga clean value="b"
(match (catch (for-each [x ["a" "b" "c"]] (if (= x "a") 0 (raise x)))) ((Ok v) "ok") ((Err f) f.text))
```
