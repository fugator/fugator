---
type: rule
id: LET-02
title: "Einmal gebunden"
status: decided
source: "kern 2 Nr. 1 (W10)"
diagnostic: E-NAME-02
---
# LET-02 Einmal gebunden

> Jeder Name wird in einem `let` genau einmal gebunden.

```fuga finding=E-NAME-02@2
(let [a 1
      a 2]
  a)
```

```fuga clean value=2
(let [a 1]
  (let [a 2] a))
```

## Modell

```python
@rule('LET-02')
def bound_twice(facts):
    for frame in facts.notes.get('lets', []):
        for b in frame.bindings:
            if any(earlier.name == b.name and earlier.index < b.index for earlier in frame.bindings):
                yield Finding('E-NAME-02', b.line, f"Name '{b.name.lstrip(';')}' wird im selben let zweimal gebunden")
```
