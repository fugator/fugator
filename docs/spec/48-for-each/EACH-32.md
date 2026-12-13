---
type: rule
id: EACH-32
title: "Jeder andere Zustand über Events ist ebenso ein Fehler"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Events kommen aus Ports, und die kennt das Modell nicht (Kasten `ports` in [[60-islands]])"
---
# EACH-32 Jeder andere Zustand über Events ist ebenso ein Fehler

> Ebenso jeder andere Zustand: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig, nativer Zustand.

Der zweite Satz von Z5 ([[ADR-0052]]). Was Zustand hat, sagt ADR-0042 Z1. Das Modell hält am Port an:

```fuga clean open=library
(let [noten (port midi noten)]
  (for-each [n noten]
    (if (< 0 n) (entered?) false)))
```

```fuga clean open=library
(let [pen (port stift pen)]
  (for-each [e pen] (every-when true 1)))
```
