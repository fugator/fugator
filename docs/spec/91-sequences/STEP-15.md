---
type: rule
id: STEP-15
title: "Wie lange ein stay bleibt"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`wait_on` in [[STEP-09]]"
---
# STEP-15 Wie lange ein stay bleibt

> `(stay k :for t)` wartet wie `(wait t)`, `(stay k :until c)` wie `(wait-for c)`, mit beidem bis zum ersten von beiden, und `(stay k)` endet nie.

S15 des Pakets ([[ADR-0134]], Karte 1).

```fuga clean value=1,1,1,2,2
(sequence (stay 1 :for 0.05) (stay 2))
```

```fuga clean value=1,1,2,2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 1 :until (= n 2)) (stay 2)))
```

Mit beidem endet es, sobald eines von beiden es tut:

```fuga clean value=1,1,1,1,2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 1 :for 0.2 :until (= n 4)) (stay 2)))
```

```fuga clean value=1,1,1,2,2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 1 :for 0.05 :until (= n 4)) (stay 2)))
```
