---
type: rule
id: NUM-22
title: "NaN und Unendlich im Tick"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "kein eigener Code: So rechnen `divide` in [[20-expressions]] und `float_result` in [[NUM-11]]"
---
# NUM-22 NaN und Unendlich im Tick

> Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754.

Satz N17 zu P1 ([[ADR-0162]]), wörtlich der erste Punkt von `ne-abschluss.md` 6.5. Hier teilt Tick 30 durch 0.0, und Tick 31 geht weiter:

```pycon
>>> werte = run_ticks(read('(let [n (+ (prev n 0) 1)] (/ 1.0 (- 30.0 (float n))))'), 32)
>>> [show_value(v) for v, effects in werte[28:]]
['1.0', 'inf', '-1.0', '-0.5']
```

```fuga clean value=[NaN|inf|-inf|-inf]
[(/ 0.0 0.0) (/ 1.0 0.0) (/ -1.0 0.0) (/ 1.0 -0.0)]
```

Mit Unendlich rechnet man weiter; wo IEEE 754 keinen Wert kennt, wird es NaN:

```fuga clean value=[NaN|NaN|inf|0.0]
(let [u (/ 1.0 0.0)] [(* 0.0 u) (- u u) (+ u 1.0) (/ 1.0 u)])
```

Zu groß für binary32 wird Unendlich ([[NUM-11]]):

```fuga clean value=inf
(* 340282346638528859811704183484516925440.0 2.0)
```

Der Wert von `main`, den ein Beispiel und `run` zeigen, ist der gerechnete. Was ein Ausgang daraus macht, sagen [[DEVICE-97]] bis [[DEVICE-99]]; was eine Zelle daraus macht, sagt [[98-finite]].
