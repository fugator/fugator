---
type: rule
id: PREV-11
title: "Der Startwert bestimmt den Typ der Zelle"
status: decided
source: "kern 3 Nr. 7"
decisions:
  - "[[ADR-0063]]"
implementation: "`type_prev` in [[54-types]]"
---
# PREV-11 Der Startwert bestimmt den Typ der Zelle

> Der Startwert eines `prev` bestimmt den Typ der Zelle (E1).

Z1.8 ([[ADR-0063]]). Mit `0` ist die Zelle ein `Int`; das ergibt 1, 2, 3, 4:

```fuga clean value=1,2,3,4
(let [x (+ (prev x 0) 1)] x)
```

Mit `0.0` ist sie ein `Float`, also auch `x` und die `1` ([[NUM-08]]); das ergibt 1.0, 2.0, 3.0, 4.0:

```fuga clean value=1.0,2.0,3.0,4.0
(let [x (+ (prev x 0.0) 1)] x)
```

Mit `true` ist sie ein `Bool`, und `(+ x 1)` passt nicht dazu, `E-TYP-09` ([[TYPE-04]]):

```fuga finding=E-TYP-09@2
(let [x (prev x true)
      y (+ x 1)]
  y)
```

Ist der Startwert ein Name, gibt ihm der Typ des Namens den Typ ([[TYPE-02]]); hier ist es der Typparameter `t`, den der Aufruf auf `Float` festlegt ([[TYPE-18]]), und das ergibt 1.5:

```fuga clean value=1.5
(defop halte [(x t)] -> t (prev x x))
(halte 1.5)
```

Dass nichts anderes in den Typ hineinwirkt, sagt [[PREV-07]]; was an dem Ausdruck gilt, den ein `prev` in die Zelle schreibt, [[PREV-12]].
