---
type: rule
id: PORT-05
title: "Was ein Event-Port liest"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-05 Was ein Event-Port liest

> Ein Event-Port liest die Events, die diesem Tick zugestellt sind, in der Folge von ISLAND-08; ist ihm keines zugestellt, liest er keine.

Aus Z12 ([[ADR-0056]]), mit E2 („Events leben einen Tick, mit Position in der Tick-Ordnung“), E15 („Event-Ports wie in E2“) und [[ISLAND-03]].

`licht` aus F4 sendet in jedem Tick ein Event. `main` zählt in Tick 1 die Events der Ticks 0 und 1, in Tick 2 die der Ticks 2 und 3:

```fuga clean value=0,2,2
(defisland licht :tick 120 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(count (port licht e))
```

In der Folge von [[ISLAND-08]]: `fold` schreibt die Nummern der Ticks als Ziffern hintereinander, 0 und 1, dann 2 und 3, dann 4 und 5:

```fuga clean value=0,1,23,45
(defisland licht :tick 120 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(fold 0 (port licht e) (fn [s x] (+ (* s 10) x)))
```

Mit 30 Hz kommt nicht in jedem Tick von `main` ein Event an; dann liest er keines, nicht das vorige:

```fuga clean value=0,1,0,1,0
(defisland licht :tick 30 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(count (port licht e))
```

## Modell

Events sind im Modell eine Sammlung, aber keine Liste ([[48-for-each]]): die Werte in der Folge, in der der Tick sie liest. Ein `prev` über Events ist `E-ZUSTAND-01` ([[PREV-13]]). Sieht das Modell der Form des Ziels an, dass es Events sind (`has_events` in [[61-ports]]), meldet der Prüfer es, auch wo das `prev` nie rechnet. Sieht es der Form nicht an, dass es Events sind, etwa hinter einem Aufruf `(f es)`, meldet der Prüfer nichts. Dort hält das Modell an, sobald ein `prev` Events aus einem früheren Tick liest (`CARRIED` in [[TICK-01]]), am Kasten `signatures` in [[20-expressions]], an dem es auch hält, wo der Prüfer die Sammlung eines `for-each` nicht sieht ([[EACH-32]]). Liest das `prev` nie Events aus einem früheren Tick, etwa weil es im Zweig eines `if` steht, der nicht läuft, gibt das Modell einen Wert, wo der Satz einen Fehler verlangt; diesen Zweig rechnet es nur probeweise, und der Tick behält davon nichts außer den Arten, die die Probe einem `fn` gibt ([[ADR-0046]]). Das ist einer der bekannten Mängel im Kasten `signatures`. Was das Modell sonst mit Events tut, steht in [[61-ports]] unter „Lesen“.

```python
def carried_events(value):
    """A prev reads events of an earlier tick, which the checker did not see (PREV-13)."""
    if isinstance(value, Events):
        not_modelled('signatures', f'ein prev liest die Events {show_value(value)} aus einem früheren Tick')



CARRIED.append(carried_events)
```
