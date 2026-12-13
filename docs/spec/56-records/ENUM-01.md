---
type: rule
id: ENUM-01
title: "Ein Payload ohne Feldnamen"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt keine Enums (Kasten `enums` in [[56-records]])"
---
# ENUM-01 Ein Payload ohne Feldnamen

> Ein Payload darf ohne Feldnamen stehen: `(FromPen PenEvent)`.

Bestätigt als Z1 ([[ADR-0036]]), nach E17 Regel 7 in `korpus/befunde.md`: "Payloads ohne Feldnamen nach Position und Typ". Der zweite Satz von Z1 sagt, dass damit NR1 aus `formal.md` beantwortet ist. Der Fall `Zahl` hat einen Payload ohne Feldnamen, und der Wert ist 2.0:

```fuga clean open=library
(defenum Wert (Zahl Float) (Leer))
(match (Zahl 2.0)
  ((Zahl v) v)
  ((Leer) 0.0))
```

Mit Feldnamen ist es ebenso gültig, mit demselben Wert:

```fuga clean open=library
(defenum Wert (Zahl (v Float)) (Leer))
(match (Zahl 2.0)
  ((Zahl v) v)
  ((Leer) 0.0))
```
