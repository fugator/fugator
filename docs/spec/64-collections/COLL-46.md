---
type: rule
id: COLL-46
title: "Aggregate nehmen genau eine Sammlung und keinen Delegate"
status: decided
source: "kern 5.3 Nr. 3 (E2, E9 Regel 16, E11; Name nach N11)"
diagnostic: E-SAMMLUNG-07
decisions:
  - "[[ADR-0052]]"
---
# COLL-46 Aggregate nehmen genau eine Sammlung und keinen Delegate

> Aggregate nehmen genau eine Sammlung und keinen Delegate, mit fester Reihenfolge im Baum.

Der erste Satz von kern 5.3 Nr. 3, wörtlich ([[ADR-0052]], Z15). Aggregate sind `sum`, `count`, `any`, `all`, `mean`, `min-of` und `max-of`. Ein Aggregat mit Delegate ist `E-SAMMLUNG-07` ([[COLL-47]]); was es rechnen sollte, rechnet ein `for-each` davor:

```fuga finding=E-SAMMLUNG-07@1
(mean [1 2] (fn [x] (* x 2)) :else 0)
```

```fuga clean value=3
(mean (for-each [x [1 2]] (* x 2)) :else 0)
```

Ebenso ein Name, an den ein `let` einen `fn` bindet; auch er ist ein Delegate:

```fuga finding=E-SAMMLUNG-07@2
(let [f (fn [x] (mod x 2))]
  (sum [1 2] f))
```

Welche Sammlung es ist, ist gleich, auch das Ergebnis eines `for-each` oder eines `defop`:

```fuga finding=E-SAMMLUNG-07@1
(sum (for-each [x [1]] x) (fn [x] x))
```

```fuga finding=E-SAMMLUNG-07@2
(defop zwei [] -> (List Int) [1 2])
(sum (zwei) (fn [x] x))
```

Ist das Argument nach der Sammlung keine Funktion, ist es kein Delegate; dann passt der Aufruf nicht zu den Parametern des Aggregats, `E-AUFRUF-01` ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@1
(sum [1 2] 3)
```

Welcher Baum es ist, sagen [[COLL-52]] und [[COLL-59]].

Bekommt ein Aggregat eine Zahl statt einer Sammlung, ist das `E-TYP-07` ([[COLL-61]]):

```fuga finding=E-TYP-07@1
(sum 5)
```

## Modell

Ein Delegate ist für den Prüfer ein `fn` nach der Sammlung; ebenso jedes andere Argument nach der Sammlung, dessen Typ eine Funktion ist, etwa ein Name, an den ein `let` einen `fn` bindet ([[54-types]], `delegate_by_type` in [[64-collections]]). Ein Raster ist keine Sammlung (kern 5.1), aber ein Aggregat nimmt es ([[RASTER-54]]). Ob ein Aggregat eine Sammlung oder ein Raster bekommt, zeigt der Text oder der Typ; wo keines es zeigt, hält das Modell an (Kasten `raster-signatures` in [[67-rasters]]).

```python
def with_delegate(node):
    """An aggregate called with a fn after its collection."""
    args = call_parts(node)[0]
    return (node.items[0].text in AGGREGATES and len(args) == 2 and is_call(args[1])
            and args[1].items[0].text == 'fn')


def over_collection(node, facts):
    """Does the aggregate get a collection or a raster? The text or the type shows it; where neither does, the model
    stops."""
    arg = call_parts(node)[0][0]
    typ = resolved(typing(facts).types.get(arg.path, ANY))
    if (collection_kind(arg, facts) is None and not any(takes(arg, facts) for takes in AGGREGATED)
            and not (isinstance(typ, Con) and typ.name in ('List', 'Pool'))):
        not_modelled('raster-signatures', f'ein Aggregat in Zeile {node.line} über etwas, das weder Sammlung noch Raster sein muss')
    return True


@rule('COLL-46')
def aggregate_with_delegate(facts):
    for node in facts.notes.get('operations', []):
        with place(facts):
            if with_delegate(node) and over_collection(node, facts):
                yield Finding('E-SAMMLUNG-07', node.line, f'{node.items[0].text} nimmt genau eine Sammlung und keinen Delegate; for-each davor')
    yield from typed_findings(facts, 'E-SAMMLUNG-07')
```
