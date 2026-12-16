---
type: rule
id: LET-16
title: "Ob der Ausdruck an `_` gerechnet wird"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell rechnet jeden Ausdruck eines `let` ([[LET-05]]), auch den an `_`; von kern 7 Nr. 13 trägt bisher nur [[IF-02]] einen Satz, den über Zweige"
---
# LET-16 Ob der Ausdruck an `_` gerechnet wird

> Ob der Ausdruck gerechnet wird, sagt kern 7 Nr. 13.

Der zweite Satz von P6 aus [[ADR-0036]]; „der Ausdruck“ ist der an `_` ([[LET-09]]). kern 7 Nr. 13: "Gerechnet wird nur, was in diesem Tick gebraucht wird: Von einer Senke, einer Wirkung oder einer Zelle, die in diesem Tick läuft, führt ein Weg dorthin, der durch keinen inaktiven Zweig geht." Und: "Ein Fehler in etwas, das in diesem Tick niemand braucht, existiert in diesem Tick nicht." Das spricht nach [[ADR-0019]] vom Rechnen; was der Prüfer im Ausdruck an `_` findet, meldet er ([[IF-03]]).

Niemand braucht `y`. Nach dem Satz wird es nicht gerechnet, und das Programm ergibt 1. Das Modell rechnet jeden Ausdruck eines `let`, auch an `_`, und hält an `y` an, das es nicht kennt (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(let [_ y]
  1)
```

So hält es auch an einer Bindung mit Namen, die niemand braucht; [[ADR-0019]] vermerkt das unter „Beleg“:

```fuga clean open=library
(let [x y]
  1)
```

In einem Zweig, der nicht läuft, rechnet es `y` nicht ([[IF-02]]):

```fuga clean open=library
(if true 1 y)
```

Eine Wirkung ist eine Wurzel dessen, was gerechnet wird; an `_` geschieht sie, auch wenn niemand ihren Wert braucht ([[EFFECT-08]]).
