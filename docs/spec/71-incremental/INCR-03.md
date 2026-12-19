---
type: rule
id: INCR-03
title: "Ein Operator braucht alle seine Argumente"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "NE 5.2b Regel 2 (ne-abschluss.md), zitiert in nf-abschluss.md Abschnitt 5 und in kern.md 7 Nummer 13"
implementation: "kein eigener Code: Ein Aufruf rechnet seine Argumente, bevor die Instanz rechnet ([[DEFOP-02]], [[FN-03]]), und liest dabei jeden Namen, der darin steht ([[LET-05]])"
---
# INCR-03 Ein Operator braucht alle seine Argumente

> Ein Operator braucht alle seine Argumente.

NE 5.2b Regel 2, wie `kern.md` 7 Nr. 13 ihn nach dem Semikolon zitiert, ohne die Klammer mit der Quelle am Ende, wie bei [[PREV-01]] ([[ADR-0085]], Z1). Die erste Hälfte des Satzes, „Eine Form braucht ihre Bedingung und nur den Zweig oder Körper, der läuft“, trägt [[IF-02]] (Z3).

`eins` liest sein Argument nicht, braucht es aber; dessen Wert ist nicht endlich:

```fuga clean open=non-finite
(defop eins [(x Float)] -> Int 1)
(eins (* 340282346638528859811704183484516925440.0 2.0))
```

Über einen Namen ebenso: Wer ihn einem Operator gibt, braucht ihn.

```fuga clean open=non-finite
(defop eins [(x Float)] -> Int 1)
(let [x (* 340282346638528859811704183484516925440.0 2.0)]
  (eins x))
```
