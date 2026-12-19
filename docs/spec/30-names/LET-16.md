---
type: rule
id: LET-16
title: "Ob der Ausdruck an `_` gerechnet wird"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "`waiting` in [[INCR-01]] und `eval_let` in [[LET-05]]: Ein Ausdruck an `_`, in dem keine Zelle entsteht und keine Wirkung steht, wartet, und niemand liest ihn"
---
# LET-16 Ob der Ausdruck an `_` gerechnet wird

> Ob der Ausdruck gerechnet wird, sagt kern 7 Nr. 13.

Der zweite Satz von P6 aus [[ADR-0036]]; „der Ausdruck“ ist der an `_` ([[LET-09]]). kern 7 Nr. 13: "Gerechnet wird nur, was in diesem Tick gebraucht wird: Von einer Senke, einer Wirkung oder einer Zelle, die in diesem Tick läuft, führt ein Weg dorthin, der durch keinen inaktiven Zweig geht." Und: "Ein Fehler in etwas, das in diesem Tick niemand braucht, existiert in diesem Tick nicht." Das spricht nach [[ADR-0019]] vom Rechnen; was der Prüfer im Ausdruck an `_` findet, meldet er ([[IF-03]]).

Niemand braucht den Ausdruck an `_`; nach dem Satz wird er nicht gerechnet ([[INCR-01]]), und das Programm ergibt 1, obwohl sein Wert nicht endlich wäre:

```fuga clean value=1,1,1,1
(let [_ (* 340282346638528859811704183484516925440.0 2.0)]
  1)
```

Niemand braucht `y`. Das Modell hält trotzdem an `y` an, das es nicht kennt, denn schon der Prüfer der Typen braucht seinen Typ (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(let [_ y]
  1)
```

So hält es auch an einer Bindung mit Namen, die niemand braucht; [[ADR-0019]] vermerkt das unter „Beleg“, damals, weil das Modell jede Bindung rechnete:

```fuga clean open=library
(let [x y]
  1)
```

In einem Zweig, der nicht läuft, rechnet es `y` nicht ([[IF-02]]):

```fuga clean open=library
(if true 1 y)
```

Eine Wirkung ist eine Wurzel dessen, was gerechnet wird; an `_` geschieht sie, auch wenn niemand ihren Wert braucht ([[EFFECT-08]]).
