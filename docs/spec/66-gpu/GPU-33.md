---
type: rule
id: GPU-33
title: "Feld vom Typ Id im Element eines GPU-Pools"
status: decided
diagnostic: E-GPU-08
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
implementation: "`id_on_the_gpu` in GPU-33 liest den Typ des Pools ([[54-types]]); ein `Id` selbst und `Unit` meldet dort [[GPU-84]]."
---
# GPU-33 Feld vom Typ Id im Element eines GPU-Pools

> Ein Feld vom Typ `Id` im Element eines GPU-Pools ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Feld vom Typ `Id` im Element eines GPU-Pools“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 8 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-08`; der Ausweg ist `:domain :cpu` (F57). `(pool Teilchen :capacity 1000)` mit `(defrecord Teilchen (id Id) (pos Vec2))`. Das Modell meldet den Fehler an der Stelle, die den Pool anlegt:

```fuga finding=E-GPU-08@2
(defrecord Teilchen (id Id) (pos Vec2))
(pool Teilchen :capacity 1000)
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

Auch in einem Clip, den ein anderer trägt ([[SCORE-02]]); eine `Duration` ist zudem kein Texel-Typ:

```fuga finding=E-GPU-08@1,E-TYP-09@1
(count (pool (Clip (Clip Id)) :capacity 2))
```

Ein Pool auf der GPU, dessen Element selbst ein `Id` ist, trägt keinen Texel-Typ ([[COLL-15]], [[RASTER-90]]); das ist `E-TYP-09` ([[GPU-84]]):

```fuga finding=E-TYP-09@1
(count (pool Id :capacity 4))
```

Ebenso `Unit`, das im Pool auf der CPU stehen darf ([[EFFECT-04]], [[COLL-73]]):

```fuga finding=E-TYP-09@1
(count (pool Unit :capacity 2))
```

```fuga finding=E-TYP-09@2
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
    """A field of type Id in the element of a pool on the GPU, also in a record that is a field of it. An Id itself is no
    texel type (GPU-84)."""
    t = typing(facts)
    for node in facts.notes.get('operations', []):
        if node.items[0].text == 'pool' and collection_kind(node, facts) == 'gpu-pool':
            whole = final_type(node, t)                                             # in a form not written so it has no type
            if whole.name == 'Pool' and field_typed(resolved(whole.args[0]), ID, t, ()):    # type_pool gives a Pool or ANY
                yield Finding('E-GPU-08', node.line, 'ein Feld vom Typ Id im Element eines GPU-Pools; :domain :cpu')


def field_typed(typ, wanted, t, met):
    """Has the record a field of this type, also in a record in a field?"""
    if not isinstance(typ, Con) or typ in met or not any(record(typ, t) for record in RECORDS):
        return False
    fields = [resolved(f) for parts in PARTS for f in parts(typ, t) or ()]
    return wanted in fields or any(field_typed(f, wanted, t, (*met, typ)) for f in fields)
```
