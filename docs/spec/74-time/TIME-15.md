---
type: rule
id: TIME-15
title: "Eine Duration vor einer ShowTime mit +"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "`time_pair` und `time_value` in [[TIME-05]]: `+` mit einer `Duration` vorn und einer `ShowTime` hinten hat den Typ und den Wert von `(+ t d)`"
---
# TIME-15 Eine `Duration` vor einer `ShowTime` mit `+`

> `(+ d t)` mit einer `Duration` `d` und einer `ShowTime` `t` ist `(+ t d)`.

Aus F1, Teil 1, Antwort (a) ([[ADR-0099]], ohne Karte; beantwortet Teil 1 von [[NR-68]]): Bei `+` meint ein Mensch dasselbe in beiden Reihenfolgen. [[TIME-05]] nennt die Reihenfolge nicht; mit `-` gilt [[TIME-16]].

```fuga clean value=0.01666666753590107,0.03333333507180214,0.05000000074505806
(seconds (+ tick-dt now))
```

```fuga clean value=true,true,true
(= (+ tick-dt now) (+ now tick-dt))
```

Eine `Duration` vor einer `Duration` ist weiter eine `Duration` ([[TIME-05]]):

```fuga clean value=0.03333333507180214
(seconds (+ tick-dt tick-dt))
```
