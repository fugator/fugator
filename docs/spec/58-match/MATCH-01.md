---
type: rule
id: MATCH-01
title: "Was ein Muster ist"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt `match` nicht (Kasten `patterns` in [[58-match]])"
---
# MATCH-01 Was ein Muster ist

> Ein Muster ist ein Fall mit je einem Muster für jedes Feld seines Payloads, ein Name oder `_`.

Aus F4, Antwort A ([[ADR-0036]]). `_` heißt im Muster "egal" (kern 2 Nr. 13). Alle drei Arten von Mustern in einem `match`; der Wert ist 4.0:

```fuga clean open=library
(defenum Form (Kreis (r Float)) (Quadrat (a Float)) (Punkt))
(match (Kreis 2.0)
  ((Kreis r) (* r r))
  ((Quadrat a) a)
  (_ 0.0))
```

Eine Zahl ist kein Muster, und das ist ein Fehler; dafür schreibt man `if`:

```fuga clean open=library
(let [n 2]
  (match n
    (0 0.0)
    (_ 1.0)))
```

```fuga clean value=1.0
(let [n 2]
  (if (= n 0) 0.0 1.0))
```
