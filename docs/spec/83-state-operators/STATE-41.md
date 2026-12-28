---
type: rule
id: STATE-41
title: "Über einem Wert, in dem einer der GPU steckt"
status: proposed
diagnostic: E-LIFT-02
decisions:
  - "[[ADR-0150]]"
---
# STATE-41 Über einem Wert, in dem einer der GPU steckt

> Über einem Pool auf der GPU und über einem Wert, in dem ein Raster oder ein solcher Pool steckt, sind `changed?` und `debounce` `E-LIFT-02`.

Satz K6 ([[ADR-0150]]), die Antwort auf [[NR-121]]. Es ist derselbe Fehler wie über einem Bild ([[STATE-07]]), denn beide vergleichen, was auf der CPU liegt; der Ausweg ist derselbe, erst ein `readback`:

```fuga finding=E-LIFT-02@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (changed? ps))
```

```fuga finding=E-LIFT-02@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))
      qs (debounce ps 0.1)]
  1)
```

```fuga clean value=false,false,false
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5) :domain :cpu)]
  (changed? ps))
```

Das Raster steckt in einer Liste, einem Fall, einem Record, einem Paar oder einer Map, auch tiefer:

```fuga finding=E-LIFT-02@2 size=2x1
(let [bild (generate (rel 1.0) (fn [p] 1.0))]
  (changed? [bild bild]))
```

```fuga finding=E-LIFT-02@2 size=2x1
(let [bild (generate (rel 1.0) (fn [p] 1.0))]
  (changed? (pair 1 (pair 2 (Some bild)))))
```

```fuga finding=E-LIFT-02@2 size=2x1
(defrecord Blatt (nr Int) (bild (Texture Float)))
(changed? (Blatt :nr 1 :bild (generate (rel 1.0) (fn [p] 1.0))))
```

```fuga clean value=false,false size=2x1
(defrecord Blatt (nr Int) (bild (Texture Float)))
(let [b (Blatt :nr 1 :bild (generate (rel 1.0) (fn [p] 1.0)))]
  (changed? b.nr))
```

Der Typ zeigt einen Pool, aber nicht, wo er liegt. Steckt er in einem anderen Wert, zählt darum, wo die Pools des Programms liegen; gibt es solche und solche, hält das Modell an (Kasten `pool-domains` in [[64-collections]]):

```fuga finding=E-LIFT-02@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (changed? (Some ps)))
```

```fuga clean value=false,false
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5) :domain :cpu)]
  (changed? (Some ps)))
```

```fuga clean open=pool-domains
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5) :domain :cpu)
      qs (pool Float :capacity 2 :init (fn [i] 0.5))]
  (changed? (Some ps)))
```

Bekommt ein Loch nur seinen Typ von einem Pool auf der GPU, kann in ihm noch einer auf der CPU stehen, und der Prüfer meldet nichts ([[FIND-17]]):

```fuga clean unfinished=2 value=_
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))
      qs _
      eines (if true qs ps)]
  (changed? qs))
```

```fuga clean unfinished=2 value=_
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))
      qs _
      eines (if true qs ps)]
  (changed? (Some qs)))
```

```fuga clean unfinished=2 value=_
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))
      qs _
      eines (if true qs ps)
      f (fn [x] x)]
  (changed? (f qs)))
```

Ein Loch, das hier nicht ankommt, ändert nichts ([[FIND-18]]):

```fuga finding=E-LIFT-02@3 unfinished=2,3
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))
      qs _]
  (debounce (Some ps) _))
```

Wo der Typ nicht feststeht oder sich selbst enthält, gibt es nur den Fehler, der das sagt ([[TYPE-01]], [[TYPE-11]]):

```fuga finding=E-TYP-01@1
(changed? (None))
```

```fuga finding=E-TYP-15@1
(defenum Kette (Ende) (Glied Int Kette))
(changed? (Glied 1 (Ende)))
```

Bringt erst der Aufruf eines Operators das Bild an eine Typvariable, zeigt der Typ dort nichts, und das Modell hält im Lauf an (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(defop neu [(x t)] -> Bool (changed? x))
(neu [(generate (rel 1.0) (fn [p] 1.0))])
```

```fuga clean open=raster-signatures size=2x1
(defop neu [(x t)] -> Bool (changed? [x]))
(neu (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=raster-signatures size=2x1
(defop ruhig [(x t)] -> t (debounce x 0.1))
(count (ruhig [(generate (rel 1.0) (fn [p] 1.0))]))
```

## Modell

```python
@rule('STATE-41')
def state_over_gpu(facts):
    t = typing(facts)
    for node, x in over(facts, 'changed?', 'debounce'):
        whole = seen(t.types.get(x.path, ANY), t)
        if not shape(whole) and (pool_kind(x, facts) == 'gpu-pool' if getattr(whole, 'name', '') == 'Pool' else gpu_inside(whole, x, t)):
            yield Finding('E-LIFT-02', node.line, f'{node.items[0].text} über {show_type(whole)}: darin steckt ein Wert der GPU; erst ein readback')


def gpu_inside(typ, node, t, met=()):
    """Does a raster or a pool on the GPU lie in a value of this type? Where a pool lies its type does not say, so it is
    where the pools of the program lie; where these lie apart, the model stops (box pool-domains)."""
    typ = resolved(typ)
    if not isinstance(typ, Con) or typ in met:
        return False
    if typ.name == 'Pool':
        domains = pool_kinds(t.facts)
        if domains and from_a_hole(node, t.facts):
            return False
        if len(domains) > 1 and 'either-pool' not in domains:
            leave_open(t.facts, 'pool-domains', f'der Pool in dem Wert in Zeile {node.line} kann auf der CPU oder der GPU liegen')
        return domains == {'gpu-pool'}
    parts = [*typ.args, *(part for of in PARTS for part in of(typ, t) or ())]
    return bool(shape(typ)) or any(gpu_inside(part, node, t, (*met, typ)) for part in parts)
```
