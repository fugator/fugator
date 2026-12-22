---
type: rule
id: STATE-07
title: "Über einem Raster"
status: decided
diagnostic: E-LIFT-02
decisions:
  - "[[ADR-0113]]"
---
# STATE-07 Über einem Raster

> Über einem Raster sind `changed?` und `debounce` `E-LIFT-02`.

Satz N7 zu W2 ([[ADR-0113]]). Beide vergleichen, was auf der CPU liegt; eine Antwort über einen Wert der GPU gäbe es erst nach einem `readback`.

```fuga finding=E-LIFT-02@1 size=2x1
(changed? (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga finding=E-LIFT-02@1 size=2x1
(debounce (generate (rel 1.0) (fn [p] 1.0)) 0.5)
```

Auch ein Raster mit null Dimensionen ist eines ([[GPU-02]]):

```fuga finding=E-LIFT-02@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (changed? (count ps)))
```

Mit einem `readback` dazwischen liegt der Wert auf der CPU ([[GPU-49]]):

```fuga clean value=false,true,false
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (changed? (readback (count ps) 0)))
```

`rising`, `falling` und `time-true` nehmen ein `Bool` und müssten über ein Raster geliftet werden; das ist derselbe Fehler nach [[GPU-31]] ([[STATE-02]]). Was `changed?` und `debounce` über einem Pool auf der GPU geben, fragt [[NR-121]].

## Modell

```python
@rule('STATE-07')
def state_over_raster(facts):
    return typed_findings(facts, 'E-LIFT-02')
```
