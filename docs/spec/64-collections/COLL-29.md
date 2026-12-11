---
type: rule
id: COLL-29
title: "Der Delegate ist rein"
status: decided
source: "kern 5.3 Nr. 1 (E2, E10, F10)"
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus [[FN-02]]: Ein Delegate ist ein `fn`, und der Prüfer meldet ihn als Delegate (`scan_operation` in [[64-collections]])"
---
# COLL-29 Der Delegate ist rein

> Der Delegate ist rein.

Der zweite Satz von kern 5.3 Nr. 1, wörtlich ([[ADR-0052]], Z15). Welche Codes ein Delegate bekommt, der nicht rein ist, sagt [[COLL-30]]. Ein `prev` im Delegate legt eine Zelle an:

```fuga finding=E-REIN-01@1
(fold 0 [1 2] (fn [a x] (+ a (prev x 0))))
```

```fuga clean value=3
(fold 0 [1 2] (fn [a x] (+ a x)))
```
