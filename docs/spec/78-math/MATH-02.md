---
type: rule
id: MATH-02
title: "Die Operatoren sind umgebungsfrei"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Kein Name dieses Kapitels zählt zu dem, was liest ([[PORT-22]], [[RAND-07]]): Sie stehen nicht unter den Namen, die Tick und Kontext lesen (`READ_NAMES`, `SITES`), und jeder rechnet nur aus seinen Argumenten."
---
# MATH-02 Die Operatoren sind umgebungsfrei

> Die Operatoren dieses Teils sind umgebungsfrei.

Satz N2 zu P1 ([[ADR-0107]]). Ein `:init` muss umgebungsfrei sein ([[PORT-22]]) und darf sie rufen, wie `hash` ([[RAND-07]]); `n` beginnt bei `(noise2 (vec2 0.5 0.5))`, das ist 0.25 ([[MATH-33]]):

```fuga clean value=0.25,1.0,1.0
(defisland a :tick 120 :out [(n Float :init (noise2 (vec2 0.5 0.5)))] (send 1.0 -> n))
(port a n)
```

```fuga clean value=0.5
(defisland a :tick 120 :out [(n Float :init (smoothstep 0.0 1.0 0.5))] (send 1.0 -> n))
(port a n)
```

Ein Operator mit `:pure` darf sie rufen ([[PURE-18]]):

```fuga clean value=0.84375
(defop kante [(x Float)] -> Float :pure (smoothstep 0.0 1.0 x))
(kante 0.75)
```
