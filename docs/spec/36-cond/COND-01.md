---
type: rule
id: COND-01
title: "Mehrere Fälle untereinander"
status: decided
decisions:
  - "[[ADR-0135]]"
implementation: "`scan_cond` und `staircase` in [[36-cond]]; den Befund gibt [[FORM-01]]"
---
# COND-01 Mehrere Fälle untereinander

> Ein `cond` ist `(cond (bedingung wert) … :else wert)`: mindestens ein Fall als Paar aus Bedingung und Wert, und der letzte Fall am Ende.

S1 des Pakets ([[ADR-0135]], Karte 1). Das Saallicht aus SZ-07: Putzlicht, wenn der Schalter im Saal es sagt, sonst das Licht des Betriebs `b`. In Tick 6 schaltet jemand das Putzlicht ein:

```fuga clean value=0.800000011920929,0.0,0.30000001192092896,1.0,0.800000011920929,1.0
(let [t    (+ (prev t 0) 1)
      b    (mod t 5)
      saal (if (= t 6) 1 0)]
  (cond ((= saal 1) 1.0)
        ((= b 2)    0.0)
        ((= b 3)    0.3)
        ((= b 4)    1.0)
        :else       0.8))
```

Ein Fall genügt:

```fuga clean value=1,1,2
(let [t (+ (prev t 0) 1)]
  (cond ((< t 3) 1) :else 2))
```

Ein Fall ist ein Paar, auch wenn es aussieht wie ein Aufruf: `(hell 0.5)` ist die Bedingung `hell` und der Wert 0.5, wie der Zweig eines `match` ([[MATCH-09]]):

```fuga clean value=0.5,0.25
(let [t    (+ (prev t 0) 1)
      hell (= t 1)]
  (cond (hell 0.5) :else 0.25))
```

Braucht ein Fall mehrere Ausdrücke, stehen sie in einem `do`:

```fuga clean value=10,20 effects=1->p,-
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) (do (send 1 -> p) 10)) :else 20))
```

Wer den letzten Fall schreibt wie einen anderen, bekommt den Fehler aus [[COND-05]]: In `(:else 0.8)` steht `:else`, wo eine Bedingung stehen muss, und dem `cond` fehlt der letzte Fall:

```fuga finding=E-FORM-03@2,E-FORM-03@4
(let [t (+ (prev t 0) 1)]
  (cond
    ((= t 1) 1.0)
    (:else 0.8)))
```

`(else 0.8)` ist ein Paar mit einem Namen `else` als Bedingung, den hier nichts bindet; der letzte Fall fehlt auch hier:

```fuga finding=E-FORM-03@2 open=library
(let [t (+ (prev t 0) 1)]
  (cond ((= t 1) 1.0)
        (else    0.8)))
```
