---
type: rule
id: LAYER-02
title: "Mit :depth true lesen den Record nur seine Felder"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "Der Typ aus `layers_type` in [[77-draw]] passt zu keinem anderen ([[54-types]])."
---
# LAYER-02 Mit `:depth true` lesen den Record nur seine Felder

> Mit `:depth true` lesen den Record aus Rastern nur seine Felder und `:into`; steht er anderswo, wo ein bestimmter Typ erwartet wird, ist es `E-TYP-09`, wo keine andere Regel dort einen Code nennt.

Satz N4 ([[ADR-0150]]), Karte zu [[NR-152]]: Er hat das Feld `depth` mehr als der Record hinter `:fragment` ([[DRAW-48]]) und darum keinen Typ mit einem Namen. Der Weg ist das Feld:

```fuga finding=E-TYP-09@4 size=2x2
(defrecord Lage (a Float) (b Float))
(defop hell [(l (Texture Lage))] -> (Texture Float) l.a)
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (Lage :a 1.0 :b 0.5)))]
  (hell g))
```

```fuga clean value=2x2[1.0;0.375|0.375;0.0] size=2x2
(defrecord Lage (a Float) (b Float))
(defop hell [(a (Texture Float))] -> (Texture Float) a)
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (Lage :a 1.0 :b 0.5)))]
  (hell g.a))
```

Ebenso mit einer `Color` hinter `:fragment`, an `texel` und wo ein Operator geliftet würde:

```fuga finding=E-TYP-09@2 size=2x2
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (texel g (ivec2 0 0)))
```

```fuga finding=E-TYP-09@4 size=2x2
(defrecord Lage (a Float) (b Float))
(defop hell [(l Lage)] -> Float l.a)
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (Lage :a 1.0 :b 0.5)))]
  (hell g))
```

Eine Sammlung ist er nicht ([[COLL-07]]), und eine Instanz hat er auch nicht ([[IFACE-03]]):

```fuga finding=E-TYP-07@2 size=2x2
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (count g))
```

```fuga finding=E-TYP-12@2 size=2x2
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (mix g g 0.5))
```

Weiterreichen lässt er sich, durch ein `let`, ein `if` oder eine Zelle:

```fuga clean value=2x2[8.0;8.0|8.0;1000.0] size=2x2
(let [g (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
      h (if (= 1 1) g (prev h g))]
  h.depth)
```
