---
type: rule
id: DRAW-97
title: "Eine Kurve oder ein Mesh über einer Typvariable"
status: proposed
diagnostic: E-ZEICHNEN-01
decisions:
  - "[[ADR-0128]]"
implementation: "Den Befund gibt der Prüfer der Typen; [[DRAW-02]] meldet jeden `E-ZEICHNEN-01`."
---
# DRAW-97 Eine Kurve oder ein Mesh über einer Typvariable

> Baut ein `defop` eine Kurve oder ein Mesh über einer Typvariable `v`, ist das `E-ZEICHNEN-01` in der Zeile des Aufrufs, der baut, außer der `defop` hat einen Parameter `(Curve v)` oder `(Mesh v)` ohne `:default`.

Der Satz aus [[ADR-0128]]; er beantwortet [[NR-133]]. Eine Typvariable steht für jeden Typ ([[TYPE-16]]), auch für einen, der kein Eckpunkt ist ([[DRAW-06]], [[DRAW-17]]). Der Fehler steht an der Definition, wo die Kurve entsteht, nicht an dem Aufruf, der die Zahlen bringt:

```fuga finding=E-ZEICHNEN-01@2
(defop baue [(xs (List v))] -> (Curve v)
  (curve xs))
(baue [1.0 2.0])
```

Ebenso, wenn jeder Aufruf einen Eckpunkt bringt oder niemand den `defop` aufruft:

```fuga finding=E-ZEICHNEN-01@2
(defop baue [(xs (List v))] -> (Curve v)
  (curve xs))
(let [k (baue [(vec2 0.0 0.0)])] 1)
```

```fuga finding=E-ZEICHNEN-01@2
(defop netz [(xs (List v))] -> (Mesh v)
  (mesh xs))
1
```

Der Befund steht in der Zeile des Aufrufs von `curve`, auch in einem `fn`:

```fuga finding=E-ZEICHNEN-01@3
(defop zaehle [(xs (List v))] -> Int
  (let [n 1
        k (curve
            xs)]
    n))
1
```

```fuga finding=E-ZEICHNEN-01@2
(defop zaehle [(xs (List v))] -> Int
  (let [f (fn [ys] (curve ys))
        k (f xs)]
    1))
1
```

Auch `fit-curve` ([[DRAW-73]]) baut eine Kurve:

```fuga finding=E-ZEICHNEN-01@2
(defop glatt [(xs (List v))] -> (Curve v)
  (fit-curve xs :tolerance 0.1))
1
```

Hat der `defop` eine Kurve oder ein Mesh aus demselben `v` als Parameter, ist `v` an jedem Aufruf ein Eckpunkt, denn dessen Eckpunkt hat der Prüfer schon dort geprüft, wo die Kurve entstand:

```fuga clean value=1
(defop zweite [(k (Curve v)) (xs (List v))] -> Int
  (let [n (curve xs)] 1))
(zweite (curve [(vec2 0.0 0.0)]) [(vec2 1.0 1.0)])
```

```fuga clean value=1
(defop rand [(g (Mesh v)) (xs (List v))] -> Int
  (let [n (curve xs)] 1))
(rand (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)]) [(vec2 1.0 1.0)])
```

Eine Kurve über einer anderen Typvariable hilft nicht:

```fuga finding=E-ZEICHNEN-01@2
(defop zweite [(k (Curve w)) (xs (List v))] -> Int
  (let [n (curve xs)] 1))
1
```

Wo im Typ eines Parameters ein Loch steht, kann noch eine Kurve über `v` hinkommen, und gemeldet wird nur das Loch ([[TYPE-35]]):

```fuga finding=E-TYP-03@1
(defop zweite [(k _) (xs (List v))] -> Int
  (let [n (curve xs)] 1))
(zweite (curve [(vec2 0.0 0.0)]) [(vec2 1.0 1.0)])
```

```fuga finding=E-TYP-03@1
(defop zweite [(k (Curve _)) (xs (List v))] -> Int
  (let [n (curve xs)] 1))
(zweite (curve [(vec2 0.0 0.0)]) [(vec2 1.0 1.0)])
```

```fuga finding=E-TYP-03@1
(defop zweite [(k (_ v)) (xs (List v))] -> Int
  (let [n (curve xs)] 1))
(zweite (curve [(vec2 0.0 0.0)]) [(vec2 1.0 1.0)])
```

Steht die Kurve in einer Liste, kann ein Aufruf ohne eine Kurve auskommen:

```fuga finding=E-ZEICHNEN-01@2
(defop erste [(ks (List (Curve v))) (xs (List v))] -> (Curve v)
  (curve xs))
(erste [] [1.0 2.0])
```

Ebenso, wenn der Parameter einen `:default` hat. Baut der `:default` die Kurve selbst, ist auch das eine Kurve über `v`, hier in Zeile 1:

```fuga finding=E-ZEICHNEN-01@1,E-ZEICHNEN-01@2
(defop weiter [(xs (List v)) :k (k (Curve v) :default (curve []))] -> Int
  (let [n (curve xs)] 1))
1
```

Bringt ein anderer Parameter das `v`, ist beides kein Fehler:

```fuga clean value=1
(defop weiter [(xs (List v)) (g (Mesh v)) :k (k (Curve v) :default (curve []))] -> Int
  (let [n (curve xs)] 1))
(weiter [(vec2 0.0 0.0)] (mesh [(vec2 0.0 0.0)]))
```

Für einen festen Typ baut ein `defop` die Kurve wie überall, und ein Typ, der nur dasteht, baut nichts:

```fuga clean value=1
(defop baue [(xs (List Vec2))] -> (Curve Vec2)
  (curve xs))
(let [k (baue [(vec2 0.0 0.0)])] 1)
```

```fuga clean value=1
(defop gleich [(k (Curve v))] -> (Curve v) k)
(let [k (gleich (curve [(vec2 0.0 0.0)]))] 1)
```

Heißt ein Record gegen [[REC-13]] klein, steht sein Name in einer Signatur trotzdem für jeden Typ, auch wenn der Record das Feld `pos` hat und ein Eckpunkt wäre ([[DRAW-06]]):

```fuga finding=E-NAME-04@1,E-ZEICHNEN-01@3
(defrecord punkt (pos Vec2))
(defop baue [(p punkt)] -> (Curve punkt)
  (curve [p]))
(let [k (baue (punkt :pos (vec2 1.0 1.0)))] 1)
```

Bringt eine Methode die Kurve, prüft der Prüfer sie an der Instanz. Für eine Typvariable, die dort keinen Typ bekommt, gilt derselbe Satz ([[LAYER-05]]):

```fuga clean value=1
(definterface Bau [t] (bau [(x t)] -> (Curve t)))
(instance Bau Vec2 (bau [x] (curve [x])))
(defop f [(x t)] -> (Curve t) :where [(Bau t)] (bau x))
(let [k (f (vec2 1.0 0.0))] 1)
```

## Modell

```python
def vertex_built(vertex, node, t):
    """The vertex of a curve or a mesh that this call builds: a type variable is one only if each call of the defop, or
    of the method (LAYER-05), brings a curve or a mesh of it."""
    vertex_of(vertex, node, t)

    def check():
        name = seen(vertex, t)
        if stands_for_any(name, t) and not brought(name.name, signed_params(node, t.facts)):
            t.report('E-ZEICHNEN-01', node.line, f'die Typvariable {name.name} steht für jeden Typ, auch für einen, der kein Eckpunkt ist')
    t.known(vertex, check)


def signed_params(node, facts):
    """The parameters of the defop this node stands in, or of the method, as its interface writes them."""
    form = facts.top[node.path[0]]
    if form.items[0].text == 'defop':
        return defop_parts(form)[1]
    iface, _, methods = instance_parts(form)
    method = next(m.items[0].text for m, _, _ in methods if lies_in(node.path, m.path))
    written = [interface_parts(i) for i in facts.notes['interfaces']]
    return next(params for name, _, all_of_it in written if name.text == iface.text for m, params, _ in all_of_it if m.items[0].text == method)


def brought(name, params):
    """Is one of them (k (Curve name)) or (k (Mesh name))? Every call gives it a curve or a mesh, and whoever
    built that one looked at its vertex; a list, an Option or a default may hold none. Where a hole stands, it may."""
    def may_be(typ):
        head, arg = typ.items if isinstance(typ, Seq) and len(typ.items) == 2 else (typ, typ)
        return text_of(head) in (CURVE, MESH, '_') and text_of(arg) in (name, '_')
    return any(may_be(p.items[1]) for p in params if isinstance(p, Seq) and len(p.items) == 2)
```
