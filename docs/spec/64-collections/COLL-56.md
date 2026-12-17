---
type: rule
id: COLL-56
title: "Kein Hinweis, wenn je Element etwas stehen bleibt"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-56 Kein Hinweis, wenn je Element etwas stehen bleibt

> `:key` ohne Zustand im Körper gibt `W-HINWEIS-01`, außer im Körper bleibt etwas je Element stehen.

Der erste Satz von Z4 ([[ADR-0052]]), nach dem Nachtrag vom 03.12.2026 zu kern 9.3: „W05 gilt nicht, wenn im Körper etwas je Element stehen bleibt.“ Stehen bleibt, was nicht klein ist (kern 7 Nr. 14 und 15); auf der CPU ist nichts klein, was über eine Sammlung läuft. Hier läuft im Körper ein `fold` über eine Sammlung; sein Wert bleibt je Element stehen, und der Satz verlangt keinen Hinweis. Der zweite Satz von Z4 sagt, dass das Modell dort anhält, bis es „klein“ kennt:

```fuga clean open=smallness
(for-each [x [1 2] :key x]
  (fold 0 (range x) (fn [a i] (+ a i))))
```

Ohne `:key` gibt es den Hinweis nicht:

```fuga clean value=[0|1]
(for-each [x [1 2]]
  (fold 0 (range x) (fn [a i] (+ a i))))
```

Ohne Zustand im Körper gäbe `check` den Hinweis `W-HINWEIS-01`. Ob etwas stehen bleibt, hängt an „klein“ (kern 9.4); das Modell kennt „klein“ nicht und hält an, wo `:key` ohne Zustand im Körper steht (Kasten `smallness` in [[64-collections]]; dieses und das nächste Beispiel kamen mit [[ADR-0080]] von [[COLL-55]]):

```fuga clean open=smallness
(for-each [x [1 2] :key x] (* x 2))
```

Mit Zustand im Körper gibt es keinen Hinweis:

```fuga clean value=[0|0],[1|2]
(for-each [x [1 2] :key x] (prev x 0))
```

## Modell

Ob etwas stehen bleibt, hängt an „klein“, und das Modell hält dort an (Kasten `smallness` in [[64-collections]]). Der Code kam mit [[ADR-0080]] von [[COLL-55]].

```python
@rule('COLL-56')
def key_without_state(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' in each_parts(node)[1] and not has_state(node, facts):
            not_modelled('smallness', f'ob im Körper des for-each in Zeile {node.line} etwas je Element stehen bleibt')
    return []
```
