---
type: rule
id: NATIVE-07
title: "Das Alter einer Aktivierung"
status: decided
implementation: "`step_delay` in [[NATIVE-06]] mit `longer` aus [[STATE-20]]: Jede Aktivierung macht alles, was gehalten wird, um ihr `tick-dt` älter"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-07 Das Alter einer Aktivierung

> Das Alter einer Aktivierung ist die Summe von `tick-dt` über die Aktivierungen nach ihr.

Satz N7, die Antwort A auf Karte 1 ([[ADR-0131]]). Gezählt wird in Dauern, also ohne Drift, wie bei `time-true` ([[STATE-20]]). Die jetzige Aktivierung hat das Alter 0; die vorige hat das `tick-dt` von jetzt.

Im Körper eines `every-when` ist `tick-dt` die Zeit seit dessen letztem Lauf ([[EVERY-07]]). Hier läuft er in jedem zweiten Tick, und 0.05 Sekunden sind eineinhalb Läufe; mit 0.06 liegt der vorletzte Lauf am nächsten, mit 0.04 der letzte:

```fuga clean value=1,1,1,1,1,1,3,3,5
(let [t (+ (prev t 0) 1)]
  (every-when (= 1 (mod t 2)) (let [d t] (delay d 0.06))))
```

```fuga clean value=1,1,1,1,3,3,5,5,7
(let [t (+ (prev t 0) 1)]
  (every-when (= 1 (mod t 2)) (let [d t] (delay d 0.04))))
```
