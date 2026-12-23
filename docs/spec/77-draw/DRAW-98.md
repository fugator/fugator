---
type: rule
id: DRAW-98
title: "Vektoren aus Int haben einen Probepunkt"
status: proposed
diagnostic: E-ZEICHNEN-03
decisions:
  - "[[ADR-0129]]"
implementation: "`one_probe` in [[DRAW-42]]; den Befund meldet `one_probe_replaces` in [[DRAW-44]]"
---
# DRAW-98 Vektoren aus `Int` haben einen Probepunkt

> Auch ein Raster oder ein Feld aus `IVec2` oder `IVec3` hat einen einzigen Probepunkt, die Mitte des Texels, und geht nur mit `:replace`; mit einer anderen Art zu mischen ist es `E-ZEICHNEN-03`.

Satz N11 ([[ADR-0129]]), Karte zu [[NR-104]]. [[DRAW-44]] sagt dasselbe von `Int`, `Bool` und Enums. Für `IVec2` und `IVec3` geht der Satz zwei anderen vor, die von jedem Vektor sprechen: Das Texel bekommt nicht den Mittelwert mehrerer Probepunkte ([[DRAW-42]]), und `:over` ist nicht wie `:replace`, sondern ein Fehler ([[DRAW-43]]). Die Zahlen bleiben ganz, etwa die Zelle eines Gitters für einen Treffertest: Das Dreieck deckt nur im Texel oben links die Mitte, und die beiden auf der Diagonale behalten den leeren Wert ([[DRAW-24]]), statt einen gemittelten zu bekommen:

```pycon
>>> picture('(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (ivec2 3 5)))', 2, 2)
'2x2[(3 5);(0 0)|(0 0);(0 0)]'
```

Ohne `:blend` ist es `:over`:

```fuga finding=E-ZEICHNEN-03@1 size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (ivec2 3 5)))
```

Ebenso ein Feld, hier neben einer `Color`:

```pycon
>>> picture('''(defrecord Lage (farbe Color) (zelle IVec3))
... (let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :zelle (ivec3 1 2 3))))]
...   b.zelle)''', 2, 2)
'2x2[(1 2 3);(0 0 0)|(0 0 0);(0 0 0)]'
```

```fuga finding=E-ZEICHNEN-03@2 size=2x2
(defrecord Lage (farbe Color) (zelle IVec3))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :max :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :zelle (ivec3 1 2 3))))
```

Ein Vektor aus `Float` mischt weiter mit jeder Art ([[DRAW-43]]):

```fuga clean size=2x2
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :max :fragment (fn [f i] (vec2 3.0 5.0)))
```

In ein Ziel aus `:into` mischt der Wert nur, wenn es denselben Typ hat ([[DRAW-93]]); `IVec2` ist nicht `Vec2`:

```pycon
>>> picture('''(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
...       z (draw m :blend :replace :fragment (fn [f i] (ivec2 3 5)))]
...   (draw m :into z :blend :replace :fragment (fn [f i] (ivec2 7 9))))''', 2, 2)
'2x2[(7 9);(0 0)|(0 0);(0 0)]'
```

```fuga finding=E-ZEICHNEN-08@3 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :blend :replace :fragment (fn [f i] (vec2 3.0 5.0)))]
  (draw m :into z :blend :replace :fragment (fn [f i] (ivec2 7 9))))
```
