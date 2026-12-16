---
type: rule
id: PORT-34
title: "Der Typ eines Ausgangs von main"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`main_port_type` in [[PORT-35]]: Der Typ eines Ausgangs von `main` ist der des ersten `send` an ihn"
---
# PORT-34 Der Typ eines Ausgangs von main

> Ein solcher Ausgang hat den Typ, den die `send` an ihn liefern.

N32 zu F9, Karte 9 ([[ADR-0073]]).

Aus [[EFFECT-13]]: In jedem Tick geht dieselbe Zahl an `p`, die das Programm ergibt; `p` hat den Typ `Int`:

```fuga clean value=1,2,3,4 effects=1->p,2->p,3->p,4->p
(let [n (+ (prev n 0) 1)]
  (send n -> p)
  n)
```

Zwei `send` mit Zahlen, die beide `Float` sein können:

```fuga clean value=(),() effects=1.0->p;1.5->p,1.0->p;1.5->p ticks=2
(send 1 -> p)
(send 1.5 -> p)
```
