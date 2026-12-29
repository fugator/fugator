---
type: rule
id: DEVICE-47
title: "age"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-TYP-09
implementation: "`eval_age` hier; `(age g)` ist für den Prüfer eine `Duration`, und `E-TYP-09` meldet er wie an jedem Paar, das [[TIME-05]] nicht nennt"
---
# DEVICE-47 age

> `(age g)` ist die Zeit des Ticks minus die Sendezeit der letzten Nachricht von `g`, die in diesem oder einem früheren Tick zugestellt ist, eine `Duration`.

Satz N47 zu P10 ([[ADR-0124]]). Die Nachricht trägt die Zeit 3/120 s und kommt in Tick 2 an, der bei 4/120 s liegt:

```fuga clean value=0,2,1,3
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(round-int (* 120.0 (seconds (age sensor))))
;; @ 3 sensor abstand 0.8
```

In Sekunden sind das 0, 2/120, 1/120 und 3/120, als `Float` gerundet:

```fuga clean value=0.0,0.01666666753590107,0.008333333767950535,0.02500000037252903
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(seconds (age sensor))
;; @ 3 sensor abstand 0.8
```

Eine `Duration` ist keine Zahl ([[TIME-05]]); eine Zahl in Sekunden macht `seconds` daraus:

```fuga finding=E-TYP-09@2
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(> (age sensor) 0.5)
```

## Modell

```python
@form('age')
def eval_age(node, env, run):
    turn, g = run.island, node.items[1].text
    heard = since_heard(turn, g)
    return time_counted(Duration, turn.clock.time(turn.k) - turn.islands.since[g] if heard is None else heard)      # TIME-49
```
