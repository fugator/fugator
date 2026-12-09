---
type: rule
id: LET-04
title: "Verdecken"
status: decided
source: "kern 2 Nr. 1 (W10, E5)"
diagnostic: E-NAME-03
---
# LET-04 Verdecken

> Verdecken über Ebenen ist erlaubt, außer ein Vorwärtsverweis in `prev` würde dadurch mehrdeutig.

```fuga finding=E-NAME-03@2
(let [x 1]
  (let [y (prev x 0)
        x 2]
    y))
```

Liegt der innere Name schon vor dem `prev`, ist nichts mehrdeutig:

```fuga clean value=0,2
(let [x 1]
  (let [x 2
        y (prev x 0)]
    y))
```

```fuga clean value=3,3
(let [x 1]
  (let [x (+ x 2)]
    x))
```

Mehrdeutig ist der Verweis auch dann, wenn der äußere Name dort selbst noch nicht gebunden ist:

```fuga finding=E-NAME-03@1
(let [x (let [x (prev x 1)] 1)] 1)
```

## Modell

```python
@rule('LET-04')
def forward_ambiguous(facts):
    for use in facts.uses:
        if use.how == 'ambiguous':
            yield Finding('E-NAME-03', use.line, f"(prev {use.name} …) kann den späteren Namen im selben let meinen oder den äußeren")
```
