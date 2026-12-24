---
type: rule
id: TEXT-03
title: "Kein Operator außer `at!` scheitert"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "Kein Code dieses Kapitels und von [[85-data]] lässt einen Ausdruck scheitern außer `at!`; dort hält das Modell am Kasten `failure` in [[50-fn]] an."
---
# TEXT-03 Kein Operator außer `at!` scheitert

> Kein Operator für Text und Daten außer `at!` scheitert an seinen Argumenten.

Satz N3 zu P1 und W5 ([[ADR-0112]]). Wo es keine Antwort gibt, sagt eine Regel, was herauskommt: `(None)` ([[TEXT-26]], [[DATA-26]], [[DATA-12]]) oder die Liste, wie sie ist ([[DATA-32]]).

```fuga clean value=-1
(or-else (parse-int "zwölf") -1)
```

```fuga clean value=0
(or-else (at [10 20 30] 7) 0)
```

`at!` scheitert an einem Platz, den es nicht gibt ([[DATA-30]]):

```fuga clean open=failure
(at! [10 20 30] 7)
```
