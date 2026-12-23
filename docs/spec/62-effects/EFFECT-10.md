---
type: rule
id: EFFECT-10
title: "Ein verspäteter Tick"
status: decided
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keinen Rückstand (Kasten `overrun` in [[60-islands]])"
---
# EFFECT-10 Ein verspäteter Tick

> Von einem verspäteten Tick verwirft die Runtime nur Bilder und Klang-Blöcke.

Bestätigt als Z3, zweiter Satz ([[ADR-0041]]); den ersten trägt [[EFFECT-09]]. Aus N19 Punkt 2 (`brainstorming/nd-abschluss.md`, entschieden am 01.12.2026): "Wird ein Tick zum ersten Mal gerechnet, aber verspätet (Rückstand nach E13), werden seine Wirkungen ausgeführt; verworfen werden dort nur verspätete Bilder und Klang-Blöcke."

Kommt ein Tick dieses Programms zu spät, geht 1 trotzdem an `p`; verworfen wird nur das Bild, das er ausgibt. Einen Rückstand kennt das Modell nicht; hier kommt jeder Tick zur rechten Zeit:

```fuga clean value=() effects=1->p;2x1[1.0;1.0]->main size=2x1
(send 1 -> p)
(output main (generate (rel 1.0) (fn [p] 1.0)))
```
