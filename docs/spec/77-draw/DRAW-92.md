---
type: rule
id: DRAW-92
title: "Ein Wert, der nicht in einen Record aus :into passt"
status: decided
decisions:
  - "[[ADR-0104]]"
diagnostic: E-ZEICHNEN-08
---
# DRAW-92 Ein Wert, der nicht in einen Record aus `:into` passt

> Ist das Ziel aus `:into` ein Record aus Rastern und fehlt ihm ein Feld, in das [[DRAW-91]] mischt, oder hat es dieses mit einem anderen Typ, oder ist der Wert von `:fragment` weder ein Record noch eine `Color`, ist es `E-ZEICHNEN-08`.

Satz S9 aus F3 ([[ADR-0104]], ohne Karte; beantwortet [[NR-03]]). Ein Fehler bleibt, wo der Wert etwas hat, das das Ziel nicht hat. Das Ziel hat die Felder `depth` und `color`, aber kein `wet`:

```fuga finding=E-ZEICHNEN-08@3 size=2x2
(defrecord Lage (color Color) (wet Float))
(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :into z :fragment (fn [f i] (Lage :color (rgb 1.0 1.0 1.0) :wet 0.5))))
```

Das Feld `h` hat im Ziel den Typ `Float`, im Wert `Vec2`:

```fuga finding=E-ZEICHNEN-08@4 size=2x2
(defrecord Wert (farbe Color) (h Float))
(defrecord Anders (h Vec2))
(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Wert :farbe (rgb 1.0 1.0 1.0) :h 0.5)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :fragment (fn [f i] (Anders :h (vec2 0.5 0.5)))))
```

Eine Zahl in einen Record aus Rastern, und eine `Color` in einen Record ohne Feld `color`:

```fuga finding=E-ZEICHNEN-08@2 size=2x2
(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :into z :fragment (fn [f i] 1.0)))
```

```fuga finding=E-ZEICHNEN-08@3 size=2x2
(defrecord Wert (farbe Color) (h Float))
(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :fragment (fn [f i] (Wert :farbe (rgb 1.0 1.0 1.0) :h 0.5)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 0.0 0.0))))
```

Der Prüfer sieht das Ziel auch durch das `:into` eines `draw` hindurch, das es schon bekam ([[DRAW-91]]):

```fuga finding=E-ZEICHNEN-08@4 size=2x2
(defrecord Lage (color Color) (wet Float))
(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))
      y (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 0.0 0.0)))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0)]) :into y :fragment (fn [f i] (Lage :color (rgb 1.0 1.0 1.0) :wet 0.5))))
```

Passt jedes Feld, ist es gültig, auch mit Feldern, die nur das Ziel hat ([[DRAW-91]]):

```fuga clean value=2x2[(Voll);(Leer)|(Leer);(Leer)] size=2x2
(defenum Art (Leer) (Voll))
(defrecord Teil (farbe Color) (art Art))
(defrecord Nur (art Art))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :blend :replace :fragment (fn [f i] (Teil :farbe (rgb 1.0 1.0 1.0) :art (Leer))))
      y (draw m :into z :blend :replace :fragment (fn [f i] (Nur :art (Voll))))]
  y.art)
```

Kennt der Prüfer den Typ eines Felds im Ziel nicht, meldet er nichts; hier hält das Modell am unbekannten Operator an:

```fuga clean open=library size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :depth true :fragment (fn [f i] (no-such-op f.uv)))]
  (draw m :into z :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

Ebenso bei einem Raster aus Records; eine Zahl hat keinen Namen, und `c` fehlt dem Ziel:

```fuga finding=E-ZEICHNEN-08@4 size=2x2
(defrecord Lage (a Float) (b Float))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (fill (rel 1.0) (Lage :a 0.5 :b 0.5))]
  (draw m :into z :fragment (fn [f i] 1.0)))
```

```fuga finding=E-ZEICHNEN-08@5 size=2x2
(defrecord Lage (a Float) (b Float))
(defrecord Mehr (a Float) (c Float))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (fill (rel 1.0) (Lage :a 0.5 :b 0.5))]
  (draw m :into z :fragment (fn [f i] (Mehr :a 1.0 :c 1.0))))
```

Wo der Prüfer den Typ eines Feldes nicht kennt, sagt er nichts, und das Modell hält an:

```fuga clean open=library size=2x1
(defrecord Z (x Float))
(defrecord R (x Foo))
(let [z (fill (rel 1.0) (Z :x 1.0))]
  (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
    :into z :blend :replace :fragment (fn [p i] (R :x (foo 1)))))
```

## Modell

```python
@rule('DRAW-92')
def into_record(facts):
    t = typing(facts)
    for node, value in drawn_values(facts):
        z = call_parts(node)[1].get(':into')
        target, whole = None if z is None else target_shown(z, facts, t), seen(value, t)
        if isinstance(target, dict) and known_type(whole) and not fits_record(whole, target, value, t):
            yield Finding('E-ZEICHNEN-08', node.line, f'der Wert von :fragment, {show_type(whole)}, passt nicht zu den Feldern des Ziels aus :into')


def fits_record(whole, target, value, t):
    """Has the target for each field the value mixes into a field of that name and type (DRAW-91)?"""
    if whole == COLOR:
        return 'color' in target and same_type(target['color'], COLOR)
    return fields_in(whole, t) is not None and all(name in target and same_type(target[name], typ) for name, typ in fields_drawn(value, t).items())


def same_type(a, b):
    """The same type, as far as the checker knows both."""
    return a == b or not (known_type(a) and known_type(b))
```
