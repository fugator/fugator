---
type: rule
id: GPU-33
title: "Feld vom Typ Id im Element eines GPU-Pools"
status: decided
source: "kern 9.2"
diagnostic: E-GPU-08
decisions:
  - "[[ADR-0058]]"
implementation: "`id_on_the_gpu` in GPU-33 liest den Typ des Pools ([[54-types]]); an `Id` selbst im Pool auf der GPU hält es an (Kasten `texel-types` in [[64-collections]])."
---
# GPU-33 Feld vom Typ Id im Element eines GPU-Pools

> Feld vom Typ `Id` im Element eines GPU-Pools

Zeile 8 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-08`; der Ausweg ist `:domain :cpu` (F57). `(pool Teilchen :capacity 1000)` mit `(defrecord Teilchen (id Id) (pos Vec2))`. Das Modell meldet den Fehler an der Stelle, die den Pool anlegt; den Typ `Vec2` kennt es nicht und hält daneben an `library` an ([[20-expressions]]):

```pycon
>>> facts = gather(read('(defrecord Teilchen (id Id) (pos Vec2))\n(pool Teilchen :capacity 1000)'))
>>> [(f.code, f.line) for f in RULES['GPU-33'](facts)], facts.undetermined
([('E-GPU-08', 2)], ['library: Typ Vec2 in Zeile 1'])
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

## Modell

```python
@rule('GPU-33')
def id_on_the_gpu(facts):
    """A field of type Id in the element of a pool on the GPU, also in a record that is a field of it."""
    t = typing(facts)
    for node in facts.notes.get('operations', []):
        if node.items[0].text == 'pool' and kinds_of(node, facts) == {'gpu-pool'}:
            whole = resolved(t.types[node.path])
            element = resolved(whole.args[0]) if isinstance(whole, Con) and whole.name == 'Pool' else None
            if element == ID:
                leave_open(facts, 'texel-types', f'ein Pool aus Id auf der GPU in Zeile {node.line}')
            elif id_field(element, t, ()):
                yield Finding('E-GPU-08', node.line, 'ein Feld vom Typ Id im Element eines GPU-Pools; :domain :cpu')


def id_field(typ, t, met):
    """Has the record a field of type Id, also in a record in a field? A pool carries a record by its parts (POOLED)."""
    if not isinstance(typ, Con) or typ.name in met or not any(carried(typ, t) for carried in POOLED):
        return False
    fields = [resolved(f) for parts in PARTS for f in parts(typ, t) or ()]
    return ID in fields or any(id_field(f, t, (*met, typ.name)) for f in fields)
```
