---
type: rule
id: GPU-49
title: "readback nur auf oberster Ebene, für die Kausalität wie prev"
status: decided
diagnostic: E-GPU-13
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
  - "[[ADR-0161]]"
---
# GPU-49 readback nur auf oberster Ebene, für die Kausalität wie prev

> Ein `(readback g start)` steht nur auf oberster Ebene und zählt für die Kausalität wie `prev`.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`(readback g start)`: nur auf oberster Ebene, zählt für die Kausalität wie `prev`.“, mit der Quelle E10, Readback. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.48). „Oberste Ebene“ heißt außerhalb jedes GPU-Körpers (Karte 4 „A: Alles außerhalb eines GPU-Körpers“, [[GPU-07]]). Ein `readback` in einem `let` liest den Mittelwert eines Rasters zurück; der Wert kommt einen Tick später ([[GPU-57]]):

```fuga clean value=0.0,1.0 size=2x1
(let [h (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0)]
  h)
```

Im Delegate von `generate` ist es `E-GPU-13`. Weil `readback` Zustand ist ([[GPU-54]]), ist es dort auch Zustand in einem `fn` (`E-REIN-01`, [[FN-02]]) und im Delegate (`E-LIFT-02`, [[RASTER-14]]):

```fuga finding=E-GPU-13@1,E-LIFT-02@1,E-REIN-01@1 size=2x1
(generate (rel 1.0) (fn [p] (readback p.uv.x 0.0)))
```

Erreicht ein GPU-Körper es über einen Aufruf, steht der Fehler am Aufruf ([[GPU-23]]); dass der Delegate einen Operator mit Zustand aufruft, ist dort auch `E-REIN-01` und `E-LIFT-02` ([[FN-13]], [[RASTER-14]]), und dass der Operator ein Raster anlegt, `E-GPU-04` ([[GPU-83]]):

```fuga finding=E-GPU-04@2,E-GPU-13@2,E-LIFT-02@2,E-REIN-01@2 size=2x1
(defop pegel [] -> Float (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0))
(generate (rel 1.0) (fn [p] (+ p.uv.x (pegel))))
```

Ohne Startwert ist es ebenfalls `E-GPU-13` (Probe F61):

```fuga finding=E-GPU-13@1 size=2x1
(let [h (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0))]
  h)
```

Für die Kausalität zählt es wie `prev`: Ein Kreis darf durch ein `readback` laufen, und auf einen späteren Namen darf es als bloßer Name zeigen (Karte 8 „A: Ja, Vorwärtsverweis in readback“, [[LET-03]]). Das Beispiel zu P5, bei 2 × 1: `hell` ist der Mittelwert des Bilds aus dem Tick davor, im ersten Tick 0.5:

```fuga clean value=2x1[0.125;0.375],2x1[0.0625;0.1875],2x1[0.03125;0.09375] size=2x1
(let [hell (readback m 0.5)
      bild (generate (rel 1.0) (fn [p] (* hell p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

Der Kreis darf auch durch ein `fill` laufen, dessen Wert ein `readback` aus dem Bild davor ist. Die Summe über das Bild aus dem Tick davor ist in den Ticks 1 bis 3 gleich 2.0, 0.0 und 4.0, und jede kommt einen Tick später an:

```fuga clean value=2x1[0.0;0.0],2x1[2.0;2.0],2x1[0.0;0.0],2x1[4.0;4.0] size=2x1
(let [x (fill (pixels 2 1) (readback (sum (prev x (fill (pixels 2 1) 1.0))) 0.0))]
  x)
```

Ohne das `readback` ist derselbe Kreis `E-KAUSAL-01` ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@1
(let [hell (* m 0.5)
      m    (+ hell 1.0)]
  m)
```

## Modell

Wie `readback` auf `g` zurückblickt, schreibt der Scanner in [[66-gpu]] auf; diese Regel prüft Startwert und Ort.

```python
@rule('GPU-49')
def readback_on_top(facts):
    bodies = gpu_bodies(facts)
    for node in facts.notes.get('readbacks', []):
        lines = reported(node, bodies) + ([node.line] if readback_parts(node)[1] is None else [])
        for line in sorted(set(lines)):
            yield Finding('E-GPU-13', line, 'readback braucht einen Startwert und steht nur außerhalb jedes GPU-Körpers')
```
