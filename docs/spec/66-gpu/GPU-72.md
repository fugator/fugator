---
type: rule
id: GPU-72
title: "readback eines Pools gibt einen Hinweis auf die Kosten"
status: proposed
diagnostic: W-HINWEIS-11
decisions:
  - "[[ADR-0129]]"
---
# GPU-72 readback eines Pools gibt einen Hinweis auf die Kosten

> `readback` eines Pools auf der GPU gibt in `check` den Hinweis `W-HINWEIS-11` auf die Kosten.

Satz N4 ([[ADR-0129]]), Karte zu [[NR-78]]: „mit Hinweis auf die Kosten“. Für eine Textur sagt es [[GPU-60]]; beim Pool ist der Ausweg in der Meldung ein Aggregat, das auf der GPU rechnet:

```fuga finding=W-HINWEIS-11@1 value=[],[0.0|0.0]
(readback (pool Float :capacity 2 :init (fn [i] 0.0)) [])
```

Der Prüfer sieht den Pool auch durch einen Namen und durch `filter` hindurch:

```fuga finding=W-HINWEIS-11@3 value=[],[2|3]
(let [ps (pool Int :capacity 4 :init (fn [i] i))
      alt (filter ps (fn [i] (< 1 i)))]
  (readback alt []))
```

Auch wo ein Aufruf ihn gibt:

```fuga finding=W-HINWEIS-11@3 value=[],[0|1]
(let [ps (pool Int :capacity 2 :init (fn [i] i))
      f (fn [] ps)]
  (readback (f) []))
```

Ein Aggregat über dem Pool ist ein Wert mit null Dimensionen und kostet keinen Hinweis:

```fuga clean value=0,2
(readback (count (pool Int :capacity 2 :init (fn [i] i))) 0)
```

Bringt erst ein Loch den Pool, bleibt der Hinweis: Läge er auf der CPU, wäre `readback` dort ein Fehler:

```fuga finding=W-HINWEIS-11@3 value=[1] unfinished=1
(let [qs _
      y (if true qs (pool Int :capacity 2 :domain :cpu))]
  (readback qs [1]))
```

```fuga finding=W-HINWEIS-11@1 value=[1] unfinished=1
(readback (pool Int :capacity 2 :domain _) [1])
```

## Modell

```python
@rule('GPU-72')
def cost_of_a_pool(facts):
    for node in facts.notes.get('readbacks', []):
        if pool_kind(node.items[1], facts) not in (None, 'pool'):      # one on the CPU is E-TYP-06, also from a hole (FIND-18)
            yield Finding('W-HINWEIS-11', node.line, 'readback eines Pools kostet; ein Aggregat auf der GPU liest nur einen Wert zurück')
```
