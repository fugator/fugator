---
type: rule
id: ISLAND-30
title: "tick-rate"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0159]]"
---
# ISLAND-30 `tick-rate`

> `tick-rate` ist der Kehrwert von `tick-dt` in Sekunden.

Aus P6 ([[ADR-0056]]), Satz N32. E14 sagt es für den Körper eines `every-when`: "`tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert." ([[EVERY-07]]); der Satz sagt es überall. `tick-rate` ist ein `Float` und nicht der Takt aus dem Kopf: Geht der Takt nicht im Raster auf, wechselt die Periode um eine Einheit ([[ISLAND-01]]), und mit ihr `tick-rate`, wo die eine Einheit bis zu einem anderen `Float` reicht.

Gerundet ist `tick-rate` wie jeder andere `Float` ([[ADR-0159]], [[NUM-02]]). Bei `:tick 165` ist die Periode 1.539.490.909 Einheiten und in jedem elften Tick eine mehr, vom Tick 10 zum Tick 11, vom Tick 21 zum Tick 22 und so weiter. Die Kehrwerte sind genau gerechnet etwa 165,0000000097 und 164,9999999026; der nächste `Float` ist für beide 165.0. `main` liest in Tick 1 und 2, was `a` in Tick 2 und 5 gesendet hat:

```fuga clean value=0.0,165.0,165.0
(defisland a :tick 165 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

```fuga clean value=false,true,true
(defisland a :tick 165 :out [(b Bool :init false)]
  (send (= tick-rate 165.0) -> b))
(port a b)
```

Bei einem schnellen Takt macht eine Einheit mehr aus als der Abstand zweier `Float`, und man sieht, dass die Periode wechselt. Bei `:tick 37000` ist sie 6.865.297 oder 6.865.298 Einheiten lang:

```fuga clean value=0.0,36999.99609375,37000.0
(defisland a :tick 37000 :out [(r Float :init 0.0)]
  (send tick-rate -> r))
(port a r)
```

Im Körper eines `every-when` ist es nicht anders. Läuft er bei 60 Hz jeden elften Tick, ist der Kehrwert 60/11, und der nächste `Float` liegt ein wenig darüber:

```fuga clean value=60.0,60.0,60.0,60.0,60.0,60.0,60.0,60.0,60.0,60.0,60.0,5.454545497894287
(let [t (+ (prev t -1) 1)]
  (every-when (= (mod t 11) 0) tick-rate))
```

Mit 120 Hz geht der Takt auf, und `tick-rate` ist 120.0 ([[ISLAND-27]]).

## Modell

Den Namen `tick-rate` liest das Modell, wo ihn kein `let` und kein Parameter bindet, als Kehrwert des `tick-dt` an seinem Ort ([[EVERY-07]]), einmal gerundet wie in [[NUM-10]].

```python
def tick_rate(node, run):
    return rounded(SECOND, tick_dt(node.path, run), False, f'tick-rate in Zeile {node.line}')     # by zero: infinite, box non-finite


NAMES['tick-rate'] = tick_rate
GIVEN['tick-rate'] = FLOAT
```
