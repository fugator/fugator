---
type: rule
id: NATIVE-11
title: "Eine Zeit, die keine Zahl ist"
status: decided
implementation: "keiner: Eine Zahl, die nicht endlich ist, kennt das Modell nicht (Kasten `non-finite` in [[20-expressions]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-11 Eine Zeit, die keine Zahl ist

> Ist t NaN, ist `(delay x t)` x.

Satz N11 zu P3, unter der Antwort A auf Karte 1 ([[ADR-0131]]). NaN entsteht etwa aus 0 geteilt durch 0. Keinem Alter ist es am nächsten, also braucht es einen Satz; ohne Verzögerung zu rechnen, ist das Unauffälligste. Das Modell hält schon an der Division an (Kasten `non-finite` in [[20-expressions]]):

```fuga clean open=non-finite
(let [null 0.0]
  (delay 1 (/ null null) :max 0.05))
```
