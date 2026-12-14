---
type: rule
id: REC-15
title: "Ein Record auf oberster Ebene ist eine Deklaration"
status: decided
decisions:
  - "[[ADR-0063]]"
---
# REC-15 Ein Record auf oberster Ebene ist eine Deklaration

> Ein Ausdruck auf oberster Ebene, dessen Kopf ein eigener Record oder ein Fall ist, ist eine Deklaration und gehört nicht zu `main`.

Z6 ([[ADR-0063]]), nach `kern.md` 1.4 („der Kopf ist der Record-Typ“) und [[TICK-05]]. Was eine solche Deklaration bedeutet, gehört zu NK; dort hält das Modell an, wie [[TICK-05]] es für jede Deklaration sagt (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(defrecord Dot (id Int) (x Float))
(Dot :id 1 :x 0.5)
```

Ebenso, wenn der Kopf ein Fall ist:

```fuga clean open=library
(defenum Form (Kreis (r Float)) (Leer))
(Kreis 1.0)
```

In einem `let` ist es ein Ausdruck von `main`, und der Wert ist 0.5:

```fuga clean value=0.5
(defrecord Dot (id Int) (x Float))
(let [d (Dot :id 1 :x 0.5)]
  d.x)
```

## Modell

```python
def declared(facts):
    """At a declaration whose head is a record or a case of the program, the model stops (NK)."""
    found = defined_in(facts)
    for tree in facts.top:
        if is_declaration(tree) and (tree.items[0].text in found.records or tree.items[0].text in found.cases):
            leave_open(facts, 'library', f'die Deklaration {tree.items[0].text} in Zeile {tree.line}')


AFTER.append(declared)
```
