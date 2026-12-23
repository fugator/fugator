---
type: rule
id: EACH-32
title: "Jeder andere Zustand über Events ist ebenso ein Fehler"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
implementation: "noch keine: Dass die Sammlung eines `for-each` Events sind, sieht der Prüfer nicht, und dort hält das Modell an (Kasten `signatures` in [[20-expressions]])"
---
# EACH-32 Jeder andere Zustand über Events ist ebenso ein Fehler

> Im Körper eines `for-each` über Events ist auch jeder andere Zustand `E-ZUSTAND-01`: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig und nativer Zustand.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Ebenso jeder andere Zustand: `every-when`, ein `for-each` mit Zustand, `(entered?)` in einem eigenen Zweig, nativer Zustand.“, aus [[ADR-0052]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Satz von Z5 ([[ADR-0052]]). Was Zustand hat, sagt ADR-0042 Z1. Dass die Sammlung Events sind, sieht der Prüfer am Körper noch nicht, und das Modell hält an, wo er Zustand hat ([[NR-54]]):

```fuga clean open=NR-54
(OscIn midi :port 9000 :out [(noten (Events Int))])
(let [noten (port midi noten)]
  (for-each [n noten]
    (if (< 0 n) (entered?) false)))
```

```fuga clean open=NR-54
(Pen stift)
(let [pen (port stift pen)]
  (for-each [e pen] (every-when true 1)))
```
