---
type: rule
id: STATE-45
title: "Der alte Wert eines Elements mit Schlüssel"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`held_elements` in [[STATE-11]] und `eval_retain` in [[FADE-43]]"
---
# STATE-45 Der alte Wert eines Elements mit Schlüssel

> Bei `retain`, `added` und `removed` ist der alte Wert eines Elements der unter seinem Schlüssel.

Satz N36 zu P5 ([[ADR-0162]]). Der Gast 7 steht in Tick 1 bei 1.0, in Tick 2 ist sein Platz NaN, in Tick 3 ist er weg. Sein letzter guter Wert ist 1.0, auch wo er in der Liste den Platz gewechselt hat:

```fuga clean value=[],[],[1.0]
(defrecord Gast (nr Int) (x Float))
(let [t (+ (prev t 0) 1)
      gaeste (if (= t 1) [(Gast :nr 7 :x 1.0) (Gast :nr 8 :x 5.0)]
                 (if (= t 2) [(Gast :nr 8 :x 6.0) (Gast :nr 7 :x (/ 0.0 0.0))] [(Gast :nr 8 :x 6.0)]))]
  (for-each [g (removed gaeste :key (fn [g] g.nr))] g.x))
```

```fuga clean value=[1.0|5.0],[6.0|NaN],[6.0|1.0]
(defrecord Gast (nr Int) (x Float))
(let [t (+ (prev t 0) 1)
      gaeste (if (= t 1) [(Gast :nr 7 :x 1.0) (Gast :nr 8 :x 5.0)]
                 (if (= t 2) [(Gast :nr 8 :x 6.0) (Gast :nr 7 :x (/ 0.0 0.0))] [(Gast :nr 8 :x 6.0)]))]
  (for-each [r (retain gaeste :key (fn [g] g.nr) :for 1.0)] r.value.x))
```

War er nie endlich, ist er 0.0 ([[FINITE-14]]):

```fuga clean value=[],[],[0.0]
(defrecord Gast (nr Int) (x Float))
(let [t (+ (prev t 0) 1)
      gaeste (if (< t 3) [(Gast :nr 7 :x (/ 1.0 0.0))] (list Gast))]
  (for-each [g (removed gaeste :key (fn [g] g.nr))] g.x))
```
