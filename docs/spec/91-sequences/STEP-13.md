---
type: rule
id: STEP-13
title: "Mit Frist"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`wait_on` in [[STEP-09]], `answer` in [[STEP-14]]"
---
# STEP-13 Mit Frist

> Mit `:timeout t` endet ein `wait-for` oder ein `stay` mit `:until` spätestens, wenn `(wait t)` endete; ist `c` in demselben Tick wahr oder ein `(Some x)`, zählt `c`.

S13 des Pakets ([[ADR-0134]], Karte 5). Die Tür geht rechtzeitig zu, oder sie klemmt:

```fuga clean effects=-,-,1->p,-,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (wait-for (= n 2) :timeout 0.05)
      (send 1 -> p)
      (send 0 -> p))))
```

```fuga clean effects=-,-,-,0->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (wait-for (= n 9) :timeout 0.05)
      (send 1 -> p)
      (send 0 -> p))))
```

Beides in demselben Tick, dann zählt `c`:

```fuga clean effects=-,-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (wait-for (= n 3) :timeout 0.05)
      (send 1 -> p)
      (send 0 -> p))))
```

An einem `stay` ebenso:

```fuga clean value=1,1,1,3,3
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (stay 1 :until (= n 9) :timeout 0.05)
      (stay 2)
      (stay 3))))
```
