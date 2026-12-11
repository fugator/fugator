---
type: rule
id: LET-14
title: "do"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt `do` nicht und hält dort an wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# LET-14 `do`

> `(do a …)` steht für `(let [] a …)`.

Aus P2 ([[ADR-0041]]), als Satz N6: eine Umschreibung wie die in kern 1.2, auf ein `let` ohne Bindung ([[LET-13]]). Ein Körper nimmt mehrere Ausdrücke, ein Zweig eines `if` nur einen; mit `do` stehen auch dort Wirkungen vor einem Wert. Was ein Schritt eines Ablaufs ist, etwa `(do (Go Licht :cue 2))` in 21-ablauf, entscheidet weiter NI.

`(do 1)` steht für `(let [] 1)`, und der Wert ist 1. Das Modell hält heute an `do` an:

```fuga clean open=library
(do 1)
```

Im Zweig eines `if` sendet das Programm nach dem Satz in jedem Tick 1 an `p`, und sein Wert ist 1:

```fuga clean open=library
(if true
  (do (send 1 -> p) 1)
  0)
```

Für den Körper eines `do` gilt, was für jeden Körper gilt: `(do 1 2)` steht für `(let [] 1 2)`, und beide sind nach [[LET-12]] ein Fehler am ersten Ausdruck. Das Modell hält heute an `do` und am Körper mit zwei Ausdrücken an:

```fuga clean open=library
(do 1 2)
```

```fuga clean open=effects
(let [] 1 2)
```
