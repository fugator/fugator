---
type: rule
id: PURE-29
title: "An der Grenze der Tiefe scheitert der Aufruf"
status: decided
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Bis zur Grenze rechnet das Modell nicht (Kasten `depth` in [[53-purity]]), und es kennt kein Scheitern und kein `try` (Kasten `failure` in [[50-fn]])"
---
# PURE-29 An der Grenze der Tiefe scheitert der Aufruf

> Erreicht ein Aufruf die Grenze der Tiefe, scheitert er, und nach ne-abschluss 5.2b hat in diesem Tick alles keinen Wert, was seinen Wert braucht, außer `catch` oder `try` fängt es: Mit `(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))` ergibt `(try (tief 100000) :else -1)` -1, wenn die Grenze unter 100 000 liegt.

Z13 ([[ADR-0042]]). `kern.md` 3 Nr. 6 mit dem Nachtrag vom 02.12.2026: „die Tiefe ist zur Laufzeit begrenzt“; eine erreichte Grenze „ist ein Fehler; der Ausdruck hat in diesem Tick keinen Wert“. Wer die Grenze festlegt, sagt [[PURE-30]], die Vorgabe [[PURE-59]].

Die Vorgabe 1000 liegt unter 100 000 ([[PURE-59]]); der Satz verlangt also -1. Das Modell kennt `try` nicht (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(try (tief 100000) :else -1)
```

Ohne `try` hat der Ausdruck in diesem Tick keinen Wert, und was ihn braucht, auch nicht. Das Modell hält an, bevor es die Grenze erreicht ([[PURE-30]]):

```fuga open=depth
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(+ 1 (tief 100000))
```
