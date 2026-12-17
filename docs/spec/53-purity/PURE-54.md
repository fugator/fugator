---
type: rule
id: PURE-54
title: ":read :interpolated zählt als Zustand"
status: dropped
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
implementation: "noch keine: Ports und wie sie gelesen werden, kennt das Modell nicht (Kasten `ports` in [[60-islands]])"
---
# PURE-54 `:read :interpolated` zählt als Zustand

> `:read :interpolated` zählt als Zustand.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[PURE-03]] sagt dasselbe, mit `readback`. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Aus `kern.md` 3 Nr. 8. `:read :interpolated` liest einen Wert-Port mit `:all` und hält bei fehlendem Wert den letzten (`nf-abschluss.md`, E15). Wer so liest, hat damit Zustand ([[DEFOP-19]]), und wo kein Zustand sein darf, ist es ein Fehler.

F46 aus der Probe ohne seine Kopfzeilen: Der Delegate von `filter` liest `pos` mit `:read :interpolated`, und ein `fn` hat keinen eigenen Zustand ([[FN-02]]). Der Satz verlangt E-REIN-01 in Zeile 6, wie F46 es erwartet. Das Modell kennt Islands, Ports und `filter` nicht:

```fuga open=library
(defisland welt :tick 30
  :out [(pos Float :init 0.0)]
  (send 0.5 -> pos))

(let [xs (list 1.0 2.0 3.0)
      ys (filter xs (fn [x] (> x (port welt pos :read :interpolated))))]
  (output main (fill (rel 1.0) (count ys))))
```
