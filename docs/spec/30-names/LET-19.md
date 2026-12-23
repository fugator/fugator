---
type: rule
id: LET-19
title: "Jede weitere Bindung ist ein Fehler"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "in [[LET-02]]"
---
# LET-19 Jede weitere Bindung ist ein Fehler

> Jede Bindung eines Namens nach der ersten im selben `let` ist `E-NAME-02`.

Satz S7 zu P7 ([[ADR-0109]]). [[LET-02]] sagt, dass ein Name einmal gebunden wird, dieser Satz, an welcher Bindung der Befund steht und wie viele es sind. Für Parameter ist es ebenso ([[FN-07]], [[DEFOP-10]]):

```fuga finding=E-NAME-02@1,E-NAME-02@1
(let [a 1 a 2 a 3] a)
```

```fuga finding=E-NAME-02@2,E-NAME-02@3
(let [a 1
      a 2
      a 3]
  a)
```
