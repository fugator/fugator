---
type: rule
id: READ-24
title: "Die Zeile eines Lesefehlers"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "jeder `ReadError` in [[READ-01]], [[READ-10]] und [[READ-19]] nennt sie"
---
# READ-24 Die Zeile eines Lesefehlers

> Ein Fehler beim Lesen steht in der Zeile des Zeichens, an dem das Lesen ihn findet.

Satz S4e zu P4 ([[ADR-0109]]). Bei einer falschen Klammer ist es diese Klammer, nicht die, zu der sie nicht passt:

```fuga finding=E-READ-01@2
(
]
```

```fuga finding=E-READ-01@2
(+ 1 2)
)
```

Bei einer Folge, die es in einem String nicht gibt, ist es der Backslash ([[READ-10]]), auch wenn der String früher beginnt:

```fuga finding=E-READ-01@2
"a
b\q"
```

Fehlt am Ende etwas, gibt es kein solches Zeichen; dann gilt [[READ-25]].
