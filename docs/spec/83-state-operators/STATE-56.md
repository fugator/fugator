---
type: rule
id: STATE-56
title: "Kein Hinweis im Körper eines every-when"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`once_a_picture` in [[STATE-55]]"
---
# STATE-56 Kein Hinweis im Körper eines every-when

> Im Körper eines `every-when` gibt `check` den Hinweis `W-HINWEIS-39` nicht.

Satz H2 ([[ADR-0181]]), wie [[INCR-30]]. Wie oft der Körper läuft, sagt seine Bedingung und nicht der Bildschirm. Hier verklingt etwas 30-mal in der Sekunde, auf jedem Schirm:

```fuga clean
(every-when (pulse-rate 30)
  (let [x (max 0.1 (* 0.9 (prev x 1.0)))] x))
```

```fuga clean
(defop halo [(x Float)] -> Float
  (let [g (max x (* 0.95 (prev g 0.0)))] g))
(every-when (pulse-rate 30) (halo 1.0))
```

An der Bedingung selbst steht der Hinweis:

```fuga finding=W-HINWEIS-39@1
(every-when (let [x (max 0.1 (* 0.9 (prev x 1.0)))] (< x 0.5)) 1)
```
