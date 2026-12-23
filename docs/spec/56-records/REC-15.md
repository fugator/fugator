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
    """At a declaration whose head is a record, of the program or of the library, or a case, the model stops (NK)."""
    found = defined_in(facts)
    for tree in facts.top:
        head = tree.items[0].text if is_declaration(tree) else None
        if head in found.records or head in found.cases or head in LIBRARY_RECORDS:
            leave_open(facts, 'library', f'die Deklaration {head} in Zeile {tree.line}')


AFTER.append(declared)
```
