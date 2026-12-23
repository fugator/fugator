---
type: rule
id: STORE-15
title: "Save hat den Typ Unit"
status: decided
decisions:
  - "[[ADR-0074]]"
---
# STORE-15 Save hat den Typ Unit

> `Save` hat den Typ `Unit`.

Aus Z1 ([[ADR-0074]], Satz N15), ausgelegt wie [[EFFECT-19]] für `send` und `emit`. Vor dem letzten Ausdruck eines `let` steht `Save` deshalb ohne Befund ([[LET-12]]):

```fuga clean value=2,2
(Stored n :type Int :else 0)
(let [a 2]
  (Save n a)
  a)
```

Als letzter Ausdruck gibt es `Unit`, und `+` nimmt es nicht:

```fuga finding=E-TYP-09@2
(Stored n :type Int :else 0)
(+ 1 (let [a 2] (Save n a)))
```

## Modell

```python
@typer('Save')
def type_save(node, t):
    """Save has the type Unit; its value has the type of the Stored (STORE-14)."""
    if len(node.items) != 3:
        return UNIT_TYPE
    want, got = t.facts.notes.get('stored-types', {}).get(text_of(node.items[1]), ANY), type_of(node.items[2], t)
    t.expect(want, got, node.line, 'der Wert für das Stored')
    t.unknown_beside([node.items[2]] + t.facts.notes.get('stored-elses', {}).get(text_of(node.items[1]), []), node.line, 'der Wert für das Stored')
    return UNIT_TYPE
```
