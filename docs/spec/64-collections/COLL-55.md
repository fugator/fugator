---
type: rule
id: COLL-55
title: "Hinweis bei :key ohne Zustand im Körper"
status: dropped
source: "kern 4.5 Nr. 3 (W05)"
decisions:
  - "[[ADR-0052]]"
---
# COLL-55 Hinweis bei `:key` ohne Zustand im Körper

> `:key` ohne Zustand im Körper gibt einen Hinweis.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[COLL-56]] sagt dasselbe und nennt dazu die Ausnahme. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der vierte Satz von kern 4.5 Nr. 3, wörtlich ([[ADR-0052]], Z15). Den Code und die Ausnahme sagt [[COLL-56]]: `W-HINWEIS-01`, außer im Körper bleibt etwas je Element stehen. Ob etwas stehen bleibt, hängt an „klein“ (kern 9.4); das Modell kennt „klein“ nicht und hält an, wo `:key` ohne Zustand im Körper steht (Kasten `smallness` in [[64-collections]]):

```fuga clean open=smallness
(for-each [x [1 2] :key x] (* x 2))
```

Mit Zustand im Körper gibt es keinen Hinweis:

```fuga clean value=[0|0],[1|2]
(for-each [x [1 2] :key x] (prev x 0))
```

Was im Körper Zustand ist, sagt [[ADR-0042]] Z1; das Modell rechnet es mit `has_state` in [[64-collections]].

## Modell

```python
@rule('COLL-55')
def key_without_state(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' in each_parts(node)[1] and not has_state(node, facts):
            leave_open(facts, 'smallness', f'ob im Körper des for-each in Zeile {node.line} etwas je Element stehen bleibt')
    return []
```
