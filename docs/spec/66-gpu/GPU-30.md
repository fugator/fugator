---
type: rule
id: GPU-30
title: "if oder match über ein Raster"
status: decided
diagnostic: E-LIFT-01
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-30 if oder match über ein Raster

> Ein `if`, dessen Bedingung ein Raster ist, und ein `match` über ein Raster sind ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`if` oder `match` über ein Raster“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 5 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-LIFT-01`; der Ausweg ist `select` oder `generate` (F09, F78):

```fuga finding=E-LIFT-01@4 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      b 1.0
      c 2.0]
  (if (< 0.5 a) b c))
```

```fuga clean value=2x2[1.0;1.0|1.0;1.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      b 1.0
      c 2.0]
  (select (< 0.5 a) b c))
```

Ebenso über ein Volumen; die Zweige dagegen dürfen Raster sein, wenn die Bedingung keines ist:

```fuga finding=E-LIFT-01@1 size=2x1
(if (generate (vox 2 1 1) (fn [p] true)) 1.0 2.0)
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [c true]
  (if c (generate (rel 1.0) (fn [p] 1.0)) (generate (rel 1.0) (fn [p] 2.0))))
```

Was `sample` liest, ist ein Wert auf der GPU; als Bedingung auf oberster Ebene ist auch er `E-LIFT-01` ([[RASTER-39]]):

```fuga finding=E-LIFT-01@1 size=2x1
(if (< 0.5 (sample (generate (rel 1.0) (fn [p] 1.0)) (vec2 0.5 0.5))) 1.0 2.0)
```

Ein Wert auf der GPU als Bedingung ist es auf oberster Ebene ([[RASTER-39]]); im Körper eines `defop`, den ein Raster erreicht, ist dieselbe Bedingung ein Texel ([[RASTER-38]]):

```fuga clean value=2x2[1.0;1.0|2.0;2.0] size=2x2
(defop stufe [(x Float)] -> Float (if (< x 2.5) 1.0 2.0))
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (stufe a))
```

Der Körper einer Methode läuft, wo ihr Aufruf steht, wie der eines `defop`; ruft sie niemand, gibt es nichts zu melden:

```fuga finding=E-LIFT-01@2 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell (Texture Float) (hell [x] (if (< (mean x :else 0.0) 0.5) 1.0 2.0)))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (hell a))
```

```fuga clean value=1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell (Texture Float) (hell [x] (if (< (mean x :else 0.0) 0.5) 1.0 2.0)))
1
```

Welche Instanz gilt, sagt der Aufruf auch über zwei Operatoren hinweg. Die mit der Bedingung läuft hier nur im GPU-Körper, wo ihr Wert je Bildpunkt da ist, und auf oberster Ebene die andere; das Modell hält bei einer anderen Frage an (Kasten `signatures`):

```fuga clean open=signatures size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell (Texture Float) (hell [x] (if (< 0.5 (texel x (ivec2 0 0))) 1.0 0.0)))
(instance Hell Int (hell [x] 1.0))
(defop innen [(x t)] -> Float :where [(Hell t)] (hell x))
(defop aussen [(x t)] -> Float :where [(Hell t)] (innen x))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (+ (aussen 1) (mean (generate (rel 1.0) (fn [p] (aussen a))) :else 0.0)))
```

Bei `match` ist es der Wert, über den es geht, ob ein Muster ihn nur an einen Namen bindet oder Fälle unterscheidet ([[58-match]]):

```fuga finding=E-LIFT-01@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (match a (x 2.0)))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defenum Stufe (Hell) (Dunkel))
(match (if true (Hell) (Dunkel)) ((Hell) (generate (rel 1.0) (fn [p] 1.0))) ((Dunkel) (generate (rel 1.0) (fn [p] 2.0))))
```

Was als Bedingung gilt, sagt [[RASTER-41]] auch für `when`, `every-when` und `reset-when`.

## Modell

```python
CONDITIONS = ('if', 'when', 'every-when', 'reset-when', 'match', 'is')


@rule('GPU-30')
def lifted_condition(facts):
    """A raster as the condition of if, when, every-when or reset-when, or as what a match goes over; a value on the GPU
    only on the top level."""
    for node in calls_of(facts, lambda head: head in CONDITIONS):
        for condition in node.items[1:2]:
            if shows_raster(condition, facts) or shown(condition, facts) == 0 and on_top(node, facts):
                yield Finding('E-LIFT-01', node.line, 'eine Bedingung liegt auf der Ebene ihrer Form; pro Texel wählt select')
```
