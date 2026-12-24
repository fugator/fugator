---
type: rule
id: LIB-34
title: "Eine Zahl neben einem Vektor"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-34 Eine Zahl neben einem Vektor

> Neben einem Vektor wird eine Zahl vom Typ seiner Komponenten erwartet.

Satz N34 zu W2 ([[ADR-0088]]). Ein Literal ohne Punkt wird neben einem `Vec2` zur `Float` ([[NUM-08]]); neben einem `IVec2` ist eine `Float` `E-TYP-09` ([[NUM-06]]).

```fuga clean value=4.0
(let [v (* (vec2 1.0 2.0) 2)] v.y)
```

```fuga clean value=6
(let [v (* (ivec2 1 2) 3)] v.y)
```

```fuga finding=E-TYP-09@1
(* (ivec2 1 2) 0.5)
```

Neben einer Zahl kann darum auch ein Vektor stehen, und `(* x 2.0)` legt den Typ von `x` nicht fest; das tut erst sein Gebrauch ([[TYPE-02]]):

```fuga clean value=4.0
(let [f (fn [x] (* x 2.0))
      v (f (vec2 1.0 2.0))]
  v.y)
```

Ebenso `min`, `max` und `clamp` ([[LIB-33]]). Im Körper eines `generate` steht der Typ von `p.uvw` erst später fest, und auch dort geht eine Zahl daneben:

```fuga clean value=2.0
(let [f (fn [x] (max x 2.0))
      v (f (vec2 1.0 3.0))]
  v.x)
```

```fuga clean value=1x1x1[0.125]
(generate (vox 1 1 1) (fn [p] (let [q (min 0.125 (abs (- p.uvw 0.25)))] q.x)))
```

```fuga clean value=1.0
(let [f (fn [x] (clamp x 0 1))
      v (f (vec2 0.5 3.0))]
  v.y)
```

Hier gibt `f` seinem Parameter durch den Gebrauch in `g` eine `Float`:

```fuga clean value=2.0
(let [f (fn [x] (* x 2.0))
      g (fn [h] (h 1.0))]
  (g f))
```

Legt nichts ihn fest, ist es `E-TYP-01` ([[TYPE-13]]); Funktionen zu vergleichen ist außerdem `E-FUNKTION-04` ([[FN-27]]):

```fuga finding=E-TYP-01@1,E-FUNKTION-04@2
(let [f (fn [x] (* x 2.0))]
  (= f f))
```

## Modell

```python
# what LIB-34 says, the checker does in vector_pair (LIB-33)
```
