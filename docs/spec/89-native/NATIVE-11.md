---
type: rule
id: NATIVE-11
title: "Eine Zeit, die keine Zahl ist"
status: decided
implementation: "`nearest_age` in [[NATIVE-06]]"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-11 Eine Zeit, die keine Zahl ist

> Ist t NaN, ist `(delay x t)` x.

Satz N11 zu P3, unter der Antwort A auf Karte 1 ([[ADR-0131]]). NaN entsteht etwa aus 0 geteilt durch 0. Keinem Alter ist es am nächsten, also braucht es einen Satz; ohne Verzögerung zu rechnen, ist das Unauffälligste.

```fuga clean value=1
(let [null 0.0]
  (delay 1 (/ null null) :max 0.05))
```

```fuga clean value=1,2,3,4,5
(let [t (+ (prev t 0) 1)]
  (delay t (/ 0.0 0.0) :max 0.05))
```
