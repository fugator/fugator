---
type: rule
id: PURE-03
title: "Lesen mit Zustand zählt als Zustand"
status: decided
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell kennt `:read :interpolated` und `readback` nicht (Kasten `library` in [[20-expressions]]; für `:read :interpolated` hält es in [[61-ports]] dort an)"
---
# PURE-03 Lesen mit Zustand zählt als Zustand

> `:read :interpolated` und `readback` zählen als Zustand.

Der dritte Satz von Z1 ([[ADR-0042]]). `kern.md` 3 Nr. 8 sagt es für `:read :interpolated`, und `nf-abschluss.md` Abschnitt 4 Punkt 2 begründet es: „`:read :interpolated` ist ein Operator der Bibliothek mit Zustand über dem Lesen (E15) und zählt als Zustand.“ Für `readback` sagt `kern.md` 6.3 Nr. 4 (Nachtrag vom 02.12.2026): „`readback` ist Zustand“.

F46 aus der Probe ohne seine Kopfzeilen: Im Delegate von `filter` verlangt der Satz E-REIN-01 in Zeile 6 ([[PURE-11]]). Das Modell hält am Lesen mit `:read :interpolated` an, und `(count ys)` in Zeile 7 ist ein `Int`; ein Raster daraus nimmt kein Ausgang ([[DEVICE-67]]):

```fuga finding=E-TYP-09@7 open=library size=2x1
(defisland welt :tick 30
  :out [(pos Float :init 0.0)]
  (send 0.5 -> pos))

(let [xs (list 1.0 2.0 3.0)
      ys (filter xs (fn [x] (> x (port welt pos :read :interpolated))))]
  (output main (fill (rel 1.0) (count ys))))
```
