---
type: rule
id: BYPASS-07
title: "Ein Name wie `when`"
status: decided
decisions:
  - "[[ADR-0132]]"
implementation: "`forms_at` in [[DEFOP-31]] und `scan` in [[20-expressions]], das `bypass` nur liest, wo keine Bindung den Namen verdeckt"
---
# BYPASS-07 Ein Name wie `when`

> `bypass` ist ein Name wie `when`: Eine Bindung verdeckt ihn.

Satz S7 ([[ADR-0132]]), wie [[LET-11]] es von den Köpfen der Umschreibungen sagt. Hier ist `bypass` die eigene Funktion, und sie gibt ihr zweites Argument:

```fuga clean value=6.0
(let [bypass (fn [c e] e)] (bypass true (* 3.0 2.0)))
```

Dann ist es auch in der Kette ein Aufruf wie jeder andere, und der Wert der Kette ist sein erstes Argument ([[DEFOP-31]]):

```fuga clean value=true
(let [bypass (fn [c e] c)] (|> true (bypass (* 3.0 2.0))))
```

Ein eigener `defop` verdeckt ihn ebenso ([[DEFOP-08]]):

```fuga clean value=5
(defop bypass [(a Int) (b Int)] -> Int (+ a b))
(bypass 2 3)
```
