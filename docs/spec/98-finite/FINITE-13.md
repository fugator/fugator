---
type: rule
id: FINITE-13
title: "Ein Teil, der noch nie endlich war"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-13 Ein Teil, der noch nie endlich war

> Ist an einem Wert aus mehreren Teilen einer nicht endlich und hat die Zelle für ihn keinen alten Wert, nimmt sie die anderen Teile an, und ein `prev` liest diesen aus seinem Startwert, von derselben Stelle.

Satz N4 zu W2 ([[ADR-0162]]). Die 6.0 kommt aus dem Startwert:

```fuga clean value=[5.0|6.0],[2.0|6.0],[2.0|6.0]
(let [xs [2.0 (/ 0.0 0.0)]]
  (prev xs [5.0 6.0]))
```

Eine Liste mit einem Platz nimmt die Zelle an; dessen Zahl kommt aus dem Startwert:

```fuga clean value=[5.0|6.0],[5.0],[5.0]
(let [xs [(/ 0.0 0.0)]]
  (prev xs [5.0 6.0]))
```

Der Startwert wird dafür auch gerechnet, wo die Zelle schon etwas hält, anders als sonst ([[PREV-06]]), und fehlt er, fehlt dem `prev` sein Wert ([[FAIL-02]]):

```fuga clean value=[5.0|6.0],_,[1.0|2.0]
(let [t (+ (prev t 0) 1)
      xs (if (= t 1) [2.0 (/ 0.0 0.0)] [1.0 2.0])]
  (prev xs [5.0 (if (= t 1) 6.0 (raise "x"))]))
```

Liest ein `prev` ein Feld, ist es ebenso; steht die Stelle in einem Vektor, der noch nie endlich war, auch:

```fuga finding=W-HINWEIS-02@3 value=[3.0|4.0],[3.0|4.0]
(defrecord Teil (pos Vec2) (alter Float))
(let [p (Teil :pos (vec2 1.0 (/ 0.0 0.0)) :alter (/ 1.0 0.0))]
  [(prev p.pos.x 3.0) (prev p.alter 4.0)])
```

Der Startwert eines Bildes, dessen linker Texel noch nie endlich war:

```fuga clean value=2x1[7.0;7.0],2x1[7.0;5.0] size=2x1
(let [r (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) (/ 0.0 0.0) 5.0)))]
  (prev r (generate (rel 1.0) (fn [p] 7.0))))
```

## Modell

```python
def filled_from(held, other):
    """What a cell holds, with what other has at the same place for each part that was never finite there."""
    return part_by_part(held, other, lambda part, there: there if isinstance(part, Unheld) and there is not None else part)


def refilled_guarded(held, start, run):
    if held is None:
        held = Unheld(None)
    if not any(isinstance(part, Unheld) for part in singles(held)):
        return held                                      # the start value is not needed (PREV-06)
    return filled_from(held, into_guarded(start(), None, run))


GUARD['refilled'] = refilled_guarded
FIELDS.append(lambda value, name, run: Unheld(field_of(value.neutral, name, run)) if isinstance(value, Unheld) else None)
```
