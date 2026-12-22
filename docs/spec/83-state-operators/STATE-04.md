---
type: rule
id: STATE-04
title: "`rising`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-04 `rising`

> `(rising c)` ist wahr, wenn `c` wahr ist und bei der vorigen Aktivierung falsch war.

Satz N4 ([[ADR-0113]]), aus kern 4.4 Nr. 6. Es steht für `(and c (not (prev c c)))`, wo `c` ein Name ist.

```fuga clean value=false,false,true,false
(let [t (+ (prev t 0) 1)]
  (rising (< 2 t)))
```

Ist `c` von Anfang an wahr, feuert es nie ([[STATE-08]]):

```fuga clean value=false,false,false
(rising true)
```

Verglichen wird mit der vorigen Aktivierung, nicht mit dem vorigen Tick. In einem Zweig, der pausiert, feuert eine Kante, die in die Pause fiel, wenn er wieder läuft; hier läuft er in den Ticks 3 und 4 nicht, und `c` ist ab Tick 3 wahr:

```fuga clean value=false,false,false,false,true,false
(let [t (+ (prev t 0) 1)
      c (and (< 2 t) (< t 6))]
  (if (or (= t 3) (= t 4)) false (rising c)))
```

Im Körper eines `every-when` zählt der vorige Lauf:

```fuga clean value=false,false,false,true,true,false
(let [t (+ (prev t 0) 1)]
  (every-when (= 0 (mod t 2)) (rising (< 3 t))))
```

Nach einem Reset ist es wieder das erste Mal:

```fuga clean value=false,true,false,false,false,false
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4) (rising (< 1 t))))
```

Wer die Entstehung als Kante will, schreibt `(entered?)` dazu:

```fuga clean value=true,false,false
(or (entered?) (rising true))
```

Es nimmt ein `Bool`:

```fuga finding=E-TYP-09@1
(rising 1)
```

```fuga finding=E-AUFRUF-01@1
(rising true true)
```

## Modell

```python
@state_operator(Signature('rising', [BOOL], {}, BOOL, {}), 'hält die vorige Bedingung', not_lifted)
def step_rising(before, node, run, c):
    return c and before is False, c
```
