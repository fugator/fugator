---
type: rule
id: GPU-54
title: "readback ist Zustand"
status: decided
source: "kern 6.3 Nr. 4"
decisions:
  - "[[ADR-0058]]"
implementation: "scan_readback in [[66-gpu]] schreibt ein readback als prev über einem Ausdruck ohne Namen auf; so zählen es [[FN-02]], [[PREV-06]], [[DEFOP-19]], [[COLL-58]] und has_state in [[64-collections]] als Zustand. eval_readback in [[GPU-53]] rechnet es in jedem Tick, in dem sein Kontext läuft."
---
# GPU-54 readback ist Zustand

> `readback` ist Zustand und läuft mit seinem Kontext, auch wenn sonst nichts den Wert braucht.

Der Satz aus kern 6.3 Nr. 4, Nachtrag vom 02.12.2026, wörtlich ([[ADR-0058]], Z1.57); [[PURE-03]] sagt dasselbe für die Reinheit. Das Beispiel zu Z1.57: `t` ist 1.0, 2.0, 3.0, 4.0, und `h` lief in den ersten beiden Ticks mit, obwohl niemand es brauchte:

```fuga clean value=0.0,0.0,2.0,3.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      h (readback (mean (generate (rel 1.0) (fn [p] t)) :else 0.0) 0.0)]
  (if (< t 2.5) 0.0 h))
```

Als Zustand darf es nicht im Körper eines `fn` stehen (`E-REIN-01`, [[FN-02]]) und nicht im Startwert eines `prev` (`E-REIN-05`, [[PREV-06]]):

```fuga finding=E-REIN-01@1 size=2x1
(let [f (fn [x] (readback (mean (generate (rel 1.0) (fn [p] x)) :else 0.0) 0.0))]
  (f 1.0))
```

```fuga finding=E-REIN-05@1 size=2x1
(let [a (prev a (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0))]
  a)
```

Ein Operator, in dessen Körper es steht, hat Zustand ([[DEFOP-19]]); ein `fn`, der ihn aufruft, ist `E-REIN-01` am Aufruf ([[FN-13]]):

```fuga finding=E-REIN-01@2 size=2x1
(defop pegel [] -> Float (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0))
(let [f (fn [x] (+ x (pegel)))]
  (f 1.0))
```

Im Körper eines `for-each` über eine Liste hat jedes Element sein eigenes `readback` (Beispiel zu F4). Die Textur, die jedes Element anlegt, kostet eine Warnung ([[GPU-68]]):

```fuga finding=W-KOSTEN-01@2 value=[0.0|0.0],[1.0|2.0] size=2x1
(for-each [x [1.0 2.0]]
  (readback (mean (generate (rel 1.0) (fn [p] x)) :else 0.0) 0.0))
```
