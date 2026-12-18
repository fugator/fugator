---
type: rule
id: ENUM-04
title: "Ok, Err, Some, None"
status: decided
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0080]]"
implementation: "`Some` und `None` bringt [[LIB-44]]; an `Ok` und `Err` halten `type_from` in [[54-types]] und `pattern_type` in [[58-match]] an `library` an"
---
# ENUM-04 Ok, Err, Some, None

> Auch die Fälle `Ok`, `Err`, `Some` und `None` werden großgeschrieben.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`Ok`, `Err`, `Some`, `None` ebenso (W10).“, mit der Quelle kern 2 Nr. 4 (W10). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Z1.4 ([[ADR-0063]]). Die vier Fälle heißen groß und stehen in Klammern wie jeder Fall. `Some` und `None` sind die Fälle von `Option` ([[LIB-44]]):

```fuga clean value=1
(let [x (Some 1)]
  (or-else x 0))
```

Im Muster eines anderen Typs ist `Some` ein Fall eines anderen Typs ([[MATCH-04]]):

```fuga finding=E-MUSTER-02@5
(defenum Modus (Ruhe) (Wild))
(match (Ruhe)
  ((Ruhe) 0)
  ((Wild) 2)
  ((Some x) 1))
```

`Ok` und `Err` gehören zu `Result` der Bibliothek, das ein späteres Paket bringt; das Modell kennt sie nicht und hält an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(let [x (Ok 1)]
  x)
```
