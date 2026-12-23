---
type: rule
id: GPU-33
title: "Feld vom Typ Id im Element eines GPU-Pools"
status: decided
diagnostic: E-GPU-08
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "`id_on_the_gpu` in GPU-33 liest den Typ des Pools ([[54-types]]); an `Id` selbst im Pool auf der GPU und an `Unit`, auch in einem Feld, hält es an (Kasten `texel-types` in [[64-collections]])."
---
# GPU-33 Feld vom Typ Id im Element eines GPU-Pools

> Ein Feld vom Typ `Id` im Element eines GPU-Pools ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Feld vom Typ `Id` im Element eines GPU-Pools“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 8 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-08`; der Ausweg ist `:domain :cpu` (F57). `(pool Teilchen :capacity 1000)` mit `(defrecord Teilchen (id Id) (pos Vec2))`. Das Modell meldet den Fehler an der Stelle, die den Pool anlegt; ein Element mit einem Feld vom Typ `Vec2` ([[LIB-30]]) kennt es in einem Pool auf der GPU nicht und hält daneben an `texel-types` an ([[64-collections]]):

```pycon
>>> facts = gather(read('(defrecord Teilchen (id Id) (pos Vec2))\n(pool Teilchen :capacity 1000)'))
>>> [(f.code, f.line) for f in RULES['GPU-33'](facts)], facts.undetermined
([('E-GPU-08', 2)], ['texel-types: ein Pool aus Teilchen in Zeile 2: Vec2'])
```

Ebenso mit einem `Float` statt `Vec2`:

```fuga finding=E-GPU-08@2
(defrecord Teilchen (id Id) (x Float))
(count (pool Teilchen :capacity 4))
```

Mit `:domain :cpu` ist es erlaubt ([[COLL-15]]):

```fuga clean value=0
(defrecord Teilchen (id Id) (x Float))
(count (pool Teilchen :capacity 4 :domain :cpu))
```

Ebenso, wo das Feld in einem Record steht, der selbst Feld des Elements ist:

```fuga finding=E-GPU-08@3
(defrecord Kennung (id Id))
(defrecord Teilchen (k Kennung) (x Float))
(count (pool Teilchen :capacity 4))
```

Ein Pool auf der GPU, dessen Element selbst ein `Id` ist, trägt keinen Texel-Typ ([[COLL-15]]); welchen Code das hat, sagt kein Text, und das Modell hält an (Kasten `texel-types` in [[64-collections]]):

```fuga clean open=texel-types
(count (pool Id :capacity 4))
```

Ebenso `Unit`, das im Pool auf der CPU stehen darf wie in jedem Typ ([[EFFECT-04]]): Nach [[RASTER-31]] ist es kein Texel-Typ, denn es ist weder eine Zahl noch ein Enum; welchen Code das im Pool auf der GPU hat, sagt kein Text:

```fuga clean open=texel-types
(count (pool Unit :capacity 2))
```

```fuga clean open=texel-types
(defrecord Teilchen (u Unit) (x Float))
(count (pool Teilchen :capacity 2))
```

```fuga clean value=0
(defrecord Teilchen (u Unit) (x Float))
(count (pool Teilchen :capacity 2 :domain :cpu))
```

```fuga clean value=gpu[0]
(count (pool Bool :capacity 2))
```

Steht der Pool in einer Form, die nicht so geschrieben ist, hat sie ihren Befund ([[PREV-01]]), und der Pool ohne Typ und ohne `:capacity` hat seinen ([[FIND-09]]):

```fuga finding=E-AUFRUF-01@1,E-ZUSTAND-02@1,W-ZUSTAND-03@1
(prev (pool ))
```

## Modell

```python
@rule('GPU-33')
def id_on_the_gpu(facts):
    """A field of type Id in the element of a pool on the GPU, also in a record that is a field of it. An Id itself and
    a Unit, also in a field, are no texel types the model knows (box texel-types)."""
    t = typing(facts)
    for node in facts.notes.get('operations', []):
        if node.items[0].text == 'pool' and kinds_of(node, facts) == {'gpu-pool'}:
            whole = resolved(t.types.get(node.path, ANY))                           # in a form not written so it has no type
            element = resolved(whole.args[0]) if whole.name == 'Pool' else None     # type_pool gives a Pool or ANY
            if element in (ID, UNIT_TYPE) or field_typed(element, UNIT_TYPE, t, ()):
                leave_open(facts, 'texel-types', f'ein Pool aus {show_type(element)} auf der GPU in Zeile {node.line}')
            if field_typed(element, ID, t, ()):
                yield Finding('E-GPU-08', node.line, 'ein Feld vom Typ Id im Element eines GPU-Pools; :domain :cpu')


def field_typed(typ, wanted, t, met):
    """Has the record a field of this type, also in a record in a field? A pool carries a record by its parts (POOLED)."""
    if not isinstance(typ, Con) or typ.name in met or not any(carried(typ, t) for carried in POOLED):
        return False
    fields = [resolved(f) for parts in PARTS for f in parts(typ, t) or ()]
    return wanted in fields or any(field_typed(f, wanted, t, (*met, typ.name)) for f in fields)
```
