---
type: rule
id: MATCH-01
title: "Was ein Muster ist"
status: decided
decisions:
  - "[[ADR-0036]]"
diagnostic: E-MUSTER-01
---
# MATCH-01 Was ein Muster ist

> Ein Muster ist ein Fall mit je einem Muster für jedes Feld seines Payloads, ein Name oder `_`.

Aus F4, Antwort A ([[ADR-0036]]). `_` heißt im Muster "egal" (kern 2 Nr. 13). Alle drei Arten von Mustern in einem `match`; der Wert ist 4.0:

```fuga clean value=4.0
(defenum Form (Kreis (r Float)) (Quadrat (a Float)) (Punkt))
(match (Kreis 2.0)
  ((Kreis r) (* r r))
  ((Quadrat a) a)
  (_ 0.0))
```

Eine Zahl ist kein Muster, und das ist ein Fehler; dafür schreibt man `if`, bei mehreren Zahlen `cond` ([[COND-01]]):

```fuga finding=E-MUSTER-01@3
(let [n 2]
  (match n
    (0 0.0)
    (_ 1.0)))
```

```fuga clean value=1.0
(let [n 2]
  (if (= n 0) 0.0 1.0))
```

Ein Blatt, das mit einer Ziffer beginnt und kein Wert ist, ist an jeder Stelle ein Fehler ([[READ-20]]), und ein Muster ist es auch nicht:

```fuga finding=E-MUSTER-01@3,E-BLATT-01@3
(defenum Form (Kreis (r Float)) (Leer))
(match (Kreis 2.0)
  ((Kreis 2q) 1.0)
  (_ 0.0))
```

Auch in einer Klammer, die kein Muster ist:

```fuga finding=E-MUSTER-01@3,E-BLATT-01@3
(defenum Form (Kreis (r Float)) (Leer))
(match (Kreis 2.0)
  ((Kreis [2q]) 1.0)
  (_ 0.0))
```

## Modell

Den Befund findet der Prüfer an den Literalen, die er unter den Mustern aufschreibt ([[58-match]]).

```python
@rule('MATCH-01')
def literal_pattern(facts):
    """A number, a Bool, a string or a keyword is no pattern (MATCH-01)."""
    for literals in facts.notes.get('pattern-literals', []):
        for node in literals:
            yield Finding('E-MUSTER-01', node.line, f'{text_of(node)} ist kein Muster; dafür schreibt man if oder cond')
```
