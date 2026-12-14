---
type: rule
id: COLL-19
title: ":key über einem Pool auf der CPU ist ein Fehler"
status: decided
diagnostic: E-SAMMLUNG-03
decisions:
  - "[[ADR-0052]]"
---
# COLL-19 `:key` über einem Pool auf der CPU ist ein Fehler

> `:key` an einem `for-each` über einen Pool mit `:domain :cpu` ist `E-SAMMLUNG-03`.

N14 ([[ADR-0052]], Karte zu P3). Über einem Pool gelten Platz und Generation ([[EACH-14]]). Das Dokument schrieb `(for-each [p ps :key p.id] p)`; ohne Records heißt es hier:

```fuga finding=E-SAMMLUNG-03@2
(let [ps (pool Int :capacity 4 :domain :cpu)]
  (for-each [p ps :key p] (prev p 0)))
```

Ohne `:key` hält jeder belegte Platz seinen Zustand:

```fuga clean value=<0|0|_|_>,<7|8|_|_>
(let [ps (append (pool Int :capacity 4 :domain :cpu) [7 8])]
  (for-each [p ps] (prev p 0)))
```

Der Satz nennt Pools mit `:domain :cpu`. Was `:key` über einem Pool auf der GPU ist, gehört zum Paket Raster und GPU (Kasten `gpu-pools` in [[64-collections]]):

```fuga clean open=gpu-pools
(let [ps (pool Int :capacity 4)]
  (for-each [p ps :key p] (prev p 0)))
```

Steht der Pool nicht als erste Sammlung, ist offen, ob der Satz gilt ([[NR-62]]); einen Fehler hat der `for-each` dann ohnehin ([[COLL-20]], [[COLL-21]]).

## Modell

```python
@rule('COLL-19')
def key_at_pool(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' not in each_parts(node)[1]:
            continue
        kinds = known(node, kinds_in(node, facts), facts)
        if kinds[0] == 'pool':
            yield Finding('E-SAMMLUNG-03', node.line, ':key an einem for-each über einen Pool mit :domain :cpu; dort gelten Platz und Generation')
        elif 'pool' in kinds:
            open_question('NR-62', f'ein Pool steht nicht als erste Sammlung im for-each mit :key in Zeile {node.line}')
```
