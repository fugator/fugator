---
type: rule
id: EACH-32
title: "Jeder andere Zustand über Events ist ebenso ein Fehler"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Dass die Sammlung eines `for-each` Events sind, sieht der Prüfer nicht, und dort hält das Modell an (Kasten `signatures` in [[20-expressions]])"
---
# EACH-32 Jeder andere Zustand über Events ist ebenso ein Fehler

> Ebenso jeder andere Zustand: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig, nativer Zustand.

Der zweite Satz von Z5 ([[ADR-0052]]). Was Zustand hat, sagt ADR-0042 Z1. Das Modell hält am Port an, denn `stift` ist ein Gerät und keine Island des Programms (Kasten `sources` in [[61-ports]]):

```fuga clean open=sources
(let [noten (port midi noten)]
  (for-each [n noten]
    (if (< 0 n) (entered?) false)))
```

```fuga clean open=sources
(let [pen (port stift pen)]
  (for-each [e pen] (every-when true 1)))
```
