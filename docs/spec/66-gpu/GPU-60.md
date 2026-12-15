---
type: rule
id: GPU-60
title: "readback einer Textur gibt einen Hinweis auf die Kosten"
status: decided
diagnostic: W-HINWEIS-11
decisions:
  - "[[ADR-0058]]"
---
# GPU-60 readback einer Textur gibt einen Hinweis auf die Kosten

> `readback` einer Textur gibt in `check` den Hinweis `W-HINWEIS-11` auf die Kosten, mit `:scale` als Ausweg.

Folgerung Z7 ([[ADR-0058]]). Der Hinweis nennt `:scale` als Ausweg; was `:scale` rechnet, sagt kein Text ([[NR-81]]), und das Modell hält dort. Den Typ `Image` kennt das Modell nicht ([[GPU-51]]):

```fuga finding=W-HINWEIS-11@2 open=library size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (readback a 0.0))
```

```fuga open=NR-81 size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (readback a 0.0 :scale 0.25))
```

Ein Wert mit null Dimensionen kostet keinen Hinweis:

```fuga clean value=0.0,1.0 size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (readback (mean a :else 0.0) 0.0))
```

## Modell

```python
@rule('GPU-60')
def texture_read_back(facts):
    for node in facts.notes.get('readbacks', []):
        if shown(node.items[1], facts) == 2:
            yield Finding('W-HINWEIS-11', node.line, 'readback einer Textur kostet; :scale liest weniger zurück')
```
