---
type: rule
id: COLL-49
title: "Der Wert von :else gilt, wenn die Sammlung leer ist"
status: decided
diagnostic: E-SAMMLUNG-01
decisions:
  - "[[ADR-0052]]"
implementation: "der Befund: `aggregate_without_else` unten; der Wert: `extreme` in [[COLL-59]] und `eval_mean` in [[COLL-53]]"
---
# COLL-49 Der Wert von `:else` gilt, wenn die Sammlung leer ist

> `mean`, `min-of` und `max-of` brauchen `:else` (`E-SAMMLUNG-01`, F62); sein Wert gilt, wenn die Sammlung leer ist.

Der zweite Satz von Z13 ([[ADR-0052]]):

```fuga finding=E-SAMMLUNG-01@1
(min-of [3 1 2])
```

```fuga clean value=1
(min-of [3 1 2] :else 0)
```

Über eine leere Sammlung ist das Ergebnis der Wert von `:else`:

```fuga clean value=-1
(max-of (list Int) :else -1)
```

```fuga clean value=0.5
(mean (list Float) :else 0.5)
```

```fuga clean value=9
(min-of (pool Int :capacity 2 :domain :cpu) :else 9)
```

Ohne `:else` sind `mean` und `max-of` ein Fehler, mit `:else` nicht (die drei Beispiele kamen mit [[ADR-0080]] von [[COLL-48]]):

```fuga finding=E-SAMMLUNG-01@1
(mean [1 2])
```

Von [[COLL-48]], das mit [[ADR-0080]] wegfiel:

```fuga finding=E-SAMMLUNG-01@1
(max-of [1 2])
```

Von [[COLL-48]], das mit [[ADR-0080]] wegfiel:

```fuga clean value=2
(max-of [1 2] :else 0)
```

## Modell

Der Befund kam mit [[ADR-0080]] von [[COLL-48]].

```python
@rule('COLL-49')
def aggregate_without_else(facts):
    for node in facts.notes.get('operations', []):
        with place(facts):
            if (node.items[0].text in ('mean', 'min-of', 'max-of') and ':else' not in call_parts(node)[1]
                    and call_parts(node)[0] and over_collection(node, facts)):
                yield Finding('E-SAMMLUNG-01', node.line, f'{node.items[0].text} braucht :else für eine leere Sammlung')
```
