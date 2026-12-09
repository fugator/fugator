---
type: rule
id: PREV-05
title: "Ohne Namen"
status: decided
source: "kern 4.1 Nr. 7 (E1, W04)"
diagnostic: W-ZUSTAND-03
---
# PREV-05 Ohne Namen

> Identität aus Kontext und Name; `prev` über einem Ausdruck ohne Namen gibt eine Warnung.

```fuga finding=W-ZUSTAND-03@2 value=0,6,6
(let [a 3]
  (prev (* a 2) 0))
```

```fuga clean value=0,6,6
(let [a 3
      b (* a 2)]
  (prev b 0))
```

Auch ein Literal ist ein Ausdruck ohne Namen:

```fuga finding=W-ZUSTAND-03@1
(prev 1 0)
```

## Modell

```python
@rule('PREV-05')
def prev_without_name(facts):
    for p in facts.notes.get('prevs', []):
        if p.target is None:
            yield Finding('W-ZUSTAND-03', p.line, 'prev über einem Ausdruck ohne Namen')
```
