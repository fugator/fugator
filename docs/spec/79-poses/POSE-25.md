---
type: rule
id: POSE-25
title: "`Quat`, `Pose` und `Hit` bauen"
status: decided
decisions:
  - "[[ADR-0105]]"
diagnostic: E-TYP-04
implementation: "`build_library_record` in [[POSE-25]] meldet den Befund, wenn der Prüfer den Aufruf typisiert, wie `build_record` in [[56-records]]"
---
# POSE-25 `Quat`, `Pose` und `Hit` bauen

> Ein Aufruf mit dem Namen `Quat`, `Pose` oder `Hit` baut diesen Record nach Feldnamen wie einen eigenen Record ([[REC-01]], [[REC-02]]).

Beim Bau festgelegt ([[ADR-0105]], „Abweichungen vom Dokument“): Das Dokument schreibt `(Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)` in seinen Beispielen, sagt aber in keinem Satz, wie ein Record der Bibliothek gebaut wird; [[REC-01]] sagt es für einen eigenen, und Records der Bibliothek gehören nach Z4 von [[ADR-0036]] zur Bibliothek. Die Paare stehen in beliebiger Reihenfolge, jedes Feld genau einmal, auch wo `pose` eine Vorgabe kennt ([[REC-02]]):

```fuga clean value=1.0
(let [q (Quat :z 1.0 :y 0.0 :x 0.0 :w 0.0)] q.z)
```

```pycon
>>> first_value('(let [e (Pose :pos (vec3 1.0 0.0 0.0) :rot (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0) :scale 2.0)] e)')
'(Pose :pos (1.0 0.0 0.0) :rot (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0) :scale 2.0)'
>>> first_value('(let [h (Hit :pos (vec2 0.5 0.25) :scale 1.0)] h)')
'(Hit :pos (0.5 0.25) :scale 1.0)'
```

```fuga finding=E-TYP-04@1
(let [r (Quat :w 1.0 :x 0.0 :y 0.0)] r)
```

```fuga finding=E-TYP-04@1
(let [r (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0 :z 1.0)] r)
```

```fuga finding=E-TYP-04@1
(let [r (Pose :pos (vec3 1.0 0.0 0.0) :scale 2.0)] r)
```

```fuga finding=E-TYP-04@1
(let [r (Quat 1.0 0.0 0.0 0.0)] r)
```

Der Wert hinter einem unbekannten Feld legt keinen Typ mehr fest; ein `(None)` dort ist kein zweiter Fehler, wie bei `with` in [[56-records]]:

```fuga finding=E-TYP-04@1
(let [r (Hit :pos (vec2 0.0 0.0) :size (None))] r)
```

Am Feld wird sein Typ erwartet ([[TYPE-05]]):

```fuga finding=E-TYP-09@1
(let [r (Hit :pos (vec3 0.5 0.25 0.0) :scale 1.0)] r)
```

Auch sonst stehen sie, wo ein Record steht. `with` kopiert eine Pose mit einem anderen Feld ([[REC-09]]), und ein `Hit` ist mit seinem `pos` ein Eckpunkt ([[DRAW-06]]), so dass `fit-curve` aus den Treffern von `project` eine Kurve macht, die auch deren Größe fittet:

```fuga clean value=2.0
(let [e (with (pose) :scale 2.0)] e.scale)
```

```fuga finding=E-TYP-04@1
(let [e (with (pose) :yaw 2.0)] e)
```

```pycon
>>> first_value('(fit-curve (list (Hit :pos (vec2 0.0 0.0) :scale 1.0) (Hit :pos (vec2 3.0 0.0) :scale 4.0)) :tolerance 0.01)')
'curve[(Hit :pos (0.0 0.0) :scale 1.0)|(Hit :pos (1.0 0.0) :scale 2.0)|(Hit :pos (2.0 0.0) :scale 3.0)|(Hit :pos (3.0 0.0) :scale 4.0)]'
```

An einer Kurve aus `Pose`, deren `pos` ein `Vec3` ist, gibt es darum auch kein `:offset` ([[DRAW-64]]), ein Pool trägt einen `Quat`, der nur aus Zahlen besteht ([[COLL-15]]), und `:fragment` gibt mit ihm ein Raster je Feld ([[DRAW-38]]):

```fuga finding=E-ZEICHNEN-06@2 size=2x2
(let [e (pose)]
  (draw-strokes [(curve [e e e e])] :curve (fn [s] s) :width (fn [s] 1.0) :color (fn [s] (rgb 1.0 1.0 1.0)) :offset (fn [s p u] 0.25)))
```

```fuga clean value=0
(count (pool Quat :capacity 2 :domain :cpu))
```

```fuga clean value=2x2[0.125;0.125|0.375;0.375] size=2x2
(let [r (draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)]) :fragment (fn [f i] (Quat :w 1.0 :x 0.5 :y 0.25 :z 0.0)))]
  r.x)
```

Dasselbe gilt für ein Ziel aus `:into`, das aus einem `Quat` entstand ([[DRAW-91]], [[DRAW-92]]), und mit `:depth true`: Er ist ein Record, also hat jeder seiner Werte einen Namen ([[DRAW-88]]):

```fuga clean value=2x2[0.21875;0.21875|0.46875;0.46875] size=2x2
(let [q (Quat :w 1.0 :x 0.5 :y 0.25 :z 0.0)
      m (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)])
      z (draw m :fragment (fn [f i] q))
      y (draw m :into z :fragment (fn [f i] q))]
  y.x)
```

```fuga finding=E-ZEICHNEN-08@4 size=2x2
(let [q (Quat :w 1.0 :x 0.5 :y 0.25 :z 0.0)
      m (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)])
      z (draw m :fragment (fn [f i] q))]
  (draw m :into z :fragment (fn [f i] 1.0)))
```

```fuga clean value=2x2[8.0;8.0|8.0;8.0] size=2x2
(let [q (Quat :w 1.0 :x 0.5 :y 0.25 :z 0.0)
      r (draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)]) :depth true :fragment (fn [f i] q))]
  r.depth)
```

Das Feld `rot` einer `Pose` trägt kein Raster ([[DRAW-86]]):

```fuga finding=E-ZEICHNEN-08@1 size=2x2
(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)]) :fragment (fn [f i] (pose)))
```

Eine eigene Instanz von `Lerp` für `Quat` übergeht `sample` wie die für einen eigenen Record ([[RASTER-75]]):

```fuga finding=W-HINWEIS-17@2 open=library size=2x1
(instance Lerp Quat (lerp [a b w] (if (< w 0.5) a b)))
(sample (generate (rel 1.0) (fn [p] (Quat :w 1.0 :x 0.5 :y 0.25 :z 0.0))) (vec2 0.5 0.5))
```

Ein `Quat` hat kein `pos` und ist darum kein Eckpunkt ([[DRAW-07]]):

```fuga finding=E-ZEICHNEN-01@1
(let [k (curve (list Quat))] 1)
```

Auf oberster Ebene ist er eine Deklaration wie ein eigener, und dort hält das Modell an ([[REC-15]]):

```fuga clean open=library
(let [q (Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0)] q.w)
(Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0)
```

Ob zwei Posen mit `=` zu vergleichen sind, sagt die Bibliothek, nicht der Prüfer (Z4 in [[ADR-0036]]):

```fuga clean open=library
(= (pose) (pose))
```

Ein Raster als Wert eines Felds hält das Modell wie bei einem eigenen an, am Kasten `raster-signatures` in [[67-rasters]]:

```fuga clean open=raster-signatures size=2x2
(let [q (Quat :w (generate (rel 1.0) (fn [p] 1.0)) :x 0.0 :y 0.0 :z 0.0)] q)
```

Ein eigener Record desselben Namens verdeckt den der Bibliothek ([[MOD-30]]), wie in der klassischen Fassung der Marionette:

```fuga clean value=0.5
(defrecord Quat (a Float) (b Float))
(let [q (Quat :a 0.5 :b 1.0)] q.a)
```

Verdeckt ist nur der Name: Was `pose` gibt, ist weiter die Pose der Bibliothek, auch neben einem eigenen Record, der `Pose` heißt:

```fuga clean value=1.5
(defrecord Pose (a Float))
(let [e (pose)
      f (Pose :a 0.5)]
  (+ e.scale f.a))
```

Ebenso ein eigenes Enum; seine Werte haben keine Felder ([[REC-04]]):

```fuga finding=E-TYP-11@2
(defenum Quat (Nichts) (Ganz))
(let [q (Ganz)] q.w)
```

## Modell

```python
def build_library_record(name, node, t):
    """As build_record in 56-records: by field names, every field once (E-TYP-04), each value with its field's type."""
    fields, args = LIBRARY_RECORDS[name], node.items[1:]
    given = pairs_of(args, [':' + f for f in fields])
    for k, a in enumerate(args):
        if not is_keyword(a):
            got = type_of(a, t)
            if given is not None:
                word = args[k - 1].text[1:]
                t.expect(fields[word], got, a.line, f'das Feld {word} von {name}')
            else:
                t.give_up(got)
    if given is None or len(given) != len(fields):
        t.report('E-TYP-04', node.line, f'{name} wird nach Feldnamen gebaut, jedes Feld genau einmal: {", ".join(fields)}')
    return Con(name)


def eval_library_record(node, env, run):
    name, args = node.items[0].text, [a if is_keyword(a) else evaluate(a, env, run) for a in node.items[1:]]
    return Builder(name, tuple(LIBRARY_RECORDS[name]))(args, run, node)


for name in LIBRARY_RECORDS:
    library_calls(name)
    TYPERS[name] = lambda node, t, name=name: build_library_record(name, node, t)
    FORMS[name] = eval_library_record
```
