---
type: rule
id: MATCH-09
title: "Zweige sind Paare"
status: decided
source: "kern 2 Nr. 5 (W10)"
decisions:
  - "[[ADR-0063]]"
implementation: "`match_parts` in [[58-match]]; den Befund gibt [[FORM-01]]"
---
# MATCH-09 Zweige sind Paare

> `(match wert ((Show l) ausdruck) (_ ausdruck))`: Zweige sind Paare (W10).

Z1.5 ([[ADR-0063]]). Jeder Zweig ist ein Muster und ein Ausdruck; der Wert ist 0.0:

```fuga clean value=0.0
(defenum Form (Kreis (r Float)) (Punkt))
(match (Punkt)
  ((Kreis r) r)
  ((Punkt) 0.0))
```

Ein Zweig mit zwei Ausdrücken ist kein Paar, und der Prüfer meldet `E-FORM-03` ([[FORM-01]]):

```fuga finding=E-FORM-03@2
(defenum Form (Kreis (r Float)) (Punkt))
(match (Punkt) ((Punkt) 0.0 1.0))
```
