---
type: rule
id: LIB-35
title: "`=` bei Vektoren"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-35 `=` bei Vektoren

> `=` ist bei zwei Vektoren desselben Typs wahr, wenn jede Komponente gleich ist.

Satz N35 zu P11 ([[ADR-0088]]), je Komponente nach [[NUM-17]]. Ein Vektor hat kein `<`: Die Tabelle der Bibliothek nennt es nicht (W2).

```fuga clean value=true
(= (vec2 0.0 1.0) (vec2 -0.0 1.0))
```

```fuga clean value=false
(= (ivec2 1 2) (ivec2 1 3))
```

```fuga finding=E-TYP-09@1
(< (vec2 1.0 2.0) (vec2 3.0 4.0))
```

## Modell

```python
def library_equality(whole, node, t):
    """The types of the library that have = (LIB-35, LIB-43, LIB-58, 74-time); an Option where its type has it."""
    if whole.name == OPTION:
        inner = seen(whole.args[0], t)
        answer = True if isinstance(inner, Var) else has_equality(inner, node, t)
        return ONLY_LIBRARY if answer is None else answer
    return True if whole.name in EQUAL else None


def library_order(whole, node, t):
    """< at a type of the library: at a vector or a color no table of the library has it (W2)."""
    if whole.name in COMPONENTWISE:
        t.report('E-TYP-09', node.line, f'< an {show_type(whole)}')
        return True
    return whole.name in ORDERED


EQUAL = {'Vec2', 'Vec3', 'IVec2', 'IVec3'}
ORDERED = set()
EQUALITY.append(library_equality)
ORDER.append(library_order)
HAS['Ord'].append(lambda whole, node, t: True if whole.name in ORDERED else None)
```
