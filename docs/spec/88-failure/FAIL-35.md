---
type: rule
id: FAIL-35
title: "Der Name eines `defop` sagt darüber nichts"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "kein Befund fragt nach einem `!` im Namen eines `defop`"
---
# FAIL-35 Der Name eines `defop` sagt darüber nichts

> Der Name eines `defop` sagt darüber nichts: Er darf auf `!` enden und muss es nicht.

Satz S2b, Johannes' Antwort auf Karte 2 ([[ADR-0125]]); „darüber“ ist, ob ein Aufruf scheitern kann ([[FAIL-34]]). Baust du tief unten ein `at!` ein, ändert sich darüber kein Name:

```fuga clean value=1
(defop erster [(xs (List Int))] -> Int (at! xs 0))
(erster [1 2])
```

```fuga clean value=2
(defop paar! [(a Int)] -> Int (+ a a))
(paar! 1)
```
