---
type: rule
id: COLL-48
title: ":else ist Pflicht bei mean, min-of und max-of"
status: dropped
source: "kern 5.3 Nr. 3 (E2, E9 Regel 16, E11; Name nach N11)"
diagnostic: E-SAMMLUNG-01
decisions:
  - "[[ADR-0052]]"
---
# COLL-48 `:else` ist Pflicht bei `mean`, `min-of` und `max-of`

> `:else` ist Pflicht bei `mean`, `min-of`, `max-of`.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[COLL-49]] sagt dasselbe genauer. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der zweite Satz von kern 5.3 Nr. 3, wörtlich ([[ADR-0052]], Z15). Den Code nennt Z13: `E-SAMMLUNG-01` ([[COLL-49]]):

```fuga finding=E-SAMMLUNG-01@1
(mean [1 2])
```

```fuga finding=E-SAMMLUNG-01@1
(max-of [1 2])
```

```fuga clean value=2
(max-of [1 2] :else 0)
```

## Modell

```python
@rule('COLL-48')
def aggregate_without_else(facts):
    for node in facts.notes.get('operations', []):
        if (node.items[0].text in ('mean', 'min-of', 'max-of') and ':else' not in call_parts(node)[1]
                and call_parts(node)[0] and over_collection(node, facts)):
            yield Finding('E-SAMMLUNG-01', node.line, f'{node.items[0].text} braucht :else für eine leere Sammlung')
```
