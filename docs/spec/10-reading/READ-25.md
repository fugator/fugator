---
type: rule
id: READ-25
title: "Was am Ende noch offen ist"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "in [[READ-01]] und [[READ-05]]"
---
# READ-25 Was am Ende noch offen ist

> Was am Ende des Textes noch offen ist, steht in der Zeile, in der es beginnt, bei mehreren Klammern die innerste.

Satz S4f zu P4 ([[ADR-0109]]). Beim vergessenen `)` in Zeile 2 von vierzig nennt der Befund die Klammer und nicht das Ende des Textes:

```fuga finding=E-READ-01@1
(
(
)
```

```fuga finding=E-READ-01@2
(
(
```

Ein String steht in der Zeile, in der er beginnt:

```fuga finding=E-READ-01@1
"a
b
```

Ebenso, wenn am Ende ein Backslash steht: Es gibt kein Zeichen nach ihm, also keine Folge, die verboten sein könnte; es fehlt das Anführungszeichen:

```fuga finding=E-READ-01@1
"a
b\
```
