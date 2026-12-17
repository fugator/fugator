---
type: rule
id: INCR-28
title: "Hinweis, wenn etwas in jedem Tick läuft"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "keiner: Die Raten beginnen bei `now`, `random`, `new-id` und nativem Code, und an ihnen hält das Modell an (Kästen `time-values` und `library`)"
---
# INCR-28 Hinweis, wenn etwas in jedem Tick läuft

> Hat etwas, das nicht klein ist, nach den Raten die Rate "in jedem Tick", gibt `check` den Hinweis `W-KOSTEN-02`.

Neuer Wortlaut N1 nach `nf-abschluss.md` Abschnitt 5, Punkt 11 ([[ADR-0085]], F3). Die Raten und dass jeder Teilausdruck das Maximum der Raten seiner Eingänge bekommt, sind dort entschieden: `now`, `random`, `new-id` und nativer Code, der außerhalb seiner Argumente liest, haben die Rate „in jedem Tick“ ([[INCR-13]]), und die Rate geht durch jede Rechnung hindurch, auch durch einen Operator. Von Hand: In 01-julia, Zeile 55, und in `projekt/lib/pinsel` läuft etwas, das nicht klein ist, „in jedem Tick, wegen `now`“, und `check` gibt dort `W-KOSTEN-02`; ebenso `(grow tiefe (floor (/ (seconds now) 5.0)))`, obwohl der Baum nur alle fünf Sekunden neu gebaut wird, denn Raten sagen, wie oft sich etwas höchstens ändern kann. Das Modell hält an `now` an:

```fuga clean open=time-values
(fold 0.0 [1.0 2.0] (fn [a x] (+ a (* x now))))
```
