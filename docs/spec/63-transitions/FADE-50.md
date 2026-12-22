---
type: rule
id: FADE-50
title: "Die Zeit entscheidet"
status: decided
decisions:
  - "[[ADR-0108]]"
implementation: "`eval_retain` in [[FADE-43]]"
---
# FADE-50 Die Zeit entscheidet

> Wann ein fehlendes Element wegfällt, sagt allein die Zeit, auch wo sein Gewicht früher oder später 0 erreicht.

Aus P4 ([[ADR-0108]]); der Satz beantwortet [[NR-97]] mit Antwort 2. Bleibt t gleich, enden beide mit genauen Zahlen zugleich; das Gewicht rechnet aber Tick für Tick in binary32 ([[FADE-44]], [[NUM-11]]) und erreicht 0 manchmal einen Tick früher oder später.

Mit `:for 0.06666667` ist das Gewicht im vierten Tick, in dem die 1 fehlt, schon 0, die Summe von `tick-dt` aber 4/60 s und damit kleiner als t, 0.06666667014360428. Das Element ist noch da:

```fuga clean value=[1.0|1.0],[1.0|1.0],[1.0|0.75],[1.0|0.5],[1.0|0.25],[1.0|0.0],[1.0]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    r.weight))
```

Ändert sich t, während ein Element fehlt, enden sie auch mit genauen Zahlen nicht zugleich: Das Gewicht sinkt je Tick mit dem t dieses Ticks ([[FADE-44]]), die Summe fragt nur das t von jetzt ([[FADE-43]]). Hier fehlt die 1 im sechsten Tick seit 4/60 s, t fällt von 0.2 auf 0.05, und sie verschwindet, obwohl ihr Gewicht im Tick davor noch 0.75 war:

```fuga clean value=[1.0|1.0],[1.0|1.0],[1.0|0.9166666865348816],[1.0|0.8333333730697632],[1.0|0.7500000596046448],[1.0]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for (if (< t 6) 0.2 0.05))]
    r.weight))
```

Ist t höchstens 0, ist die Summe schon im ersten Tick nicht kleiner, und das Element fällt sofort weg, ohne ein Gewicht:

```fuga clean value=[1|2],[1|2],[2],[2],[2],[2]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.0)]
    r.value))
```

```fuga clean value=[1|2],[1|2],[2],[2]
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for -1.0)]
    r.value))
```

Mit `:for 2.0` fällt es bei 60 Hz im 120. Tick weg, in dem es fehlt, hier dem 122.; sein Gewicht steht im Tick davor noch bei 0.0083:

```pycon
>>> werte = run_ticks(read('(let [t (+ (prev t 0) 1)\n      xs (if (< t 3) [1 2] [2])]\n  (for-each [r (retain xs :key (fn [x] x) :for 2.0)]\n    r.weight))'), 122)
>>> [show_value(v) for v, effects in werte[120:]]
['[1.0|0.00833395030349493]', '[1.0]']
```
