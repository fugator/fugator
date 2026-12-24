---
type: rule
id: REC-13
title: "Typen heißen groß"
status: decided
diagnostic: E-NAME-04
decisions:
  - "[[ADR-0063]]"
---
# REC-13 Typen heißen groß

> Der Name eines Records, eines Enums, eines Falls und eines Interfaces beginnt mit einem Großbuchstaben; sonst ist es `E-NAME-04`.

N16 zu P11 ([[ADR-0063]]). `kern.md` 2 Nr. 4 sagt „Fälle großgeschrieben“, und [[TYPE-08]] macht einen kleingeschriebenen Namen an der Stelle eines Typs zur Typvariable. Ein Record, der klein heißt:

```fuga finding=E-NAME-04@1
(defrecord punkt (x Float))
```

Auch ohne Felder:

```fuga finding=E-NAME-04@1
(defrecord leer)
```

Ein Enum, das klein heißt, und einer seiner Fälle:

```fuga finding=E-NAME-04@1,E-NAME-04@1
(defenum modus (Ruhe) (wild))
```

Jeder Gebrauch eines solchen Namens ist wie ein Loch ([[FIND-12]]); was er bedeutet, zeigt erst die Reparatur:

```fuga finding=E-NAME-04@1
(defrecord punkt (x Float))
(let [p (punkt :y 1.0)] p.z)
```

```fuga finding=E-NAME-04@1
(defenum groesse (Klein) (Gross))
(derive Ord groesse)
(Control c :default (if (< (Klein) (Gross)) 1 2) :range [0 5])
```

Groß geschrieben ist beides gültig; der Wert ist 1.0:

```fuga clean value=1.0
(defrecord Punkt (x Float))
(defenum Modus (Ruhe) (Wild))
(let [p (Punkt :x 1.0)] p.x)
```

Ein Interface, das klein heißt ([[59-interfaces]]):

```fuga finding=E-NAME-04@1
(definterface mischen [t] (mix [(a t) (b t)] -> t))
1
```

## Modell

```python
@rule('REC-13')
def type_named_capital(facts):
    """Records, enums, cases and interfaces are named with a capital letter first (N16)."""
    for name, kind, enum, line in type_names_of(facts):
        if not name.text[:1].isupper():
            yield Finding('E-NAME-04', line, f'{name.text} beginnt nicht mit einem Großbuchstaben')
```
