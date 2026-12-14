---
type: rule
id: ENUM-04
title: "Ok, Err, Some, None"
status: decided
source: "kern 2 Nr. 4 (W10)"
decisions:
  - "[[ADR-0063]]"
implementation: "`type_from` in [[54-types]] und `pattern_type` in [[58-match]] halten an `library` an"
---
# ENUM-04 Ok, Err, Some, None

> `Ok`, `Err`, `Some`, `None` ebenso (W10).

Z1.4 ([[ADR-0063]]). Die vier Fälle heißen groß und stehen in Klammern wie jeder Fall. Sie gehören zu `Option` und `Result` der Bibliothek (NM); das Modell kennt sie nicht und hält an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(let [x (Some 1)]
  x)
```

Ebenso im Muster ([[58-match]]):

```fuga clean open=library
(defenum Modus (Ruhe) (Wild))
(match (Ruhe)
  ((Ruhe) 0)
  ((Some x) 1))
```
