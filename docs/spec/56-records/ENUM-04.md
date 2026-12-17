---
type: rule
id: ENUM-04
title: "Ok, Err, Some, None"
status: decided
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0080]]"
implementation: "`type_from` in [[54-types]] und `pattern_type` in [[58-match]] halten an `library` an"
---
# ENUM-04 Ok, Err, Some, None

> Auch die Fälle `Ok`, `Err`, `Some` und `None` werden großgeschrieben.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`Ok`, `Err`, `Some`, `None` ebenso (W10).“, mit der Quelle kern 2 Nr. 4 (W10). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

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
