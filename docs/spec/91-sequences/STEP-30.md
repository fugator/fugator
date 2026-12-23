---
type: rule
id: STEP-30
title: "Ein Weg ohne Wert"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "der Kasten `holes` in [[58-match]]; das Modell kennt noch keinen Ausdruck ohne Wert"
---
# STEP-30 Ein Weg ohne Wert

> Hat eine Bedingung, ein Gegenstand oder der Ausdruck einer Bindung, an dem der Ablauf ankommt, keinen Wert, bleibt er dort und fragt im nächsten Tick wieder; einen Wert hat ein Ablauf in diesen Ticks nur, wenn er vom Typ `Unit` ist.

S30 des Pakets ([[ADR-0134]], P10). In Tick 0 hat ein Sensor noch nichts gemeldet; der Ablauf steht vor dem `if`, fragt in Tick 1 wieder und sendet nach dem Satz in Tick 4. Das Modell kennt noch keinen Ausdruck ohne Wert, es hält an dem Loch an (Kasten `holes` in [[58-match]]):

```fuga clean open=holes
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (< (if (= n 0) _ 1) 2)
      (do (wait 0.05) (send 1 -> p))
      (nothing))))
```

Ist der Wert da, geht er weiter:

```fuga clean effects=-,-,-,1->p
(let [n (+ (prev n -1) 1)]
  (sequence
    (if (< (if (= n 0) 1 1) 2)
      (do (wait 0.05) (send 1 -> p))
      (nothing))))
```
