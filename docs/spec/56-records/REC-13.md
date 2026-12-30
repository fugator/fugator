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

In einer Signatur steht ein solches Wort für jeden Typ ([[TYPE-08]]). Ob ein Typ ein Interface hat, fragt der Prüfer aber den, den die Definition gibt; `derive` gilt für ihn, und ohne `derive` fehlt es ihm:

```fuga finding=E-NAME-04@1
(defenum groesse (Klein) (Gross))
(derive Ord groesse)
(Control c :default (if (< (Klein) (Gross)) 1 2) :range [0 5])
```

```fuga finding=E-NAME-04@1,E-TYP-12@2
(defrecord punkt (x Float))
(= (punkt :x 1.0) (punkt :x 2.0))
```

```fuga finding=E-NAME-04@2,E-TYP-12@3
(definterface Flaeche [t] (inhalt [(x t)] -> Float))
(defrecord punkt (x Float))
(inhalt (punkt :x 1.0))
```

Steht das Enum in einem Modul, bleibt es ebenso bei der einen Meldung ([[MOD-14]]):

```fuga finding=E-NAME-04@6
(use a)
(Control c :default (if (< (Klein) (Gross)) 1 2) :range [0 5])
;; ---
(module a)
(derive Ord groesse)
(defenum groesse (Klein) (Gross))
```

In der Signatur meint das Wort auch dort nicht den Typ, wo das Programm einen so nennt. Das `=` in `f` verlangt nur, was `:where` sagt, und erst der Aufruf bringt einen Typ ohne `=`:

```fuga finding=E-NAME-04@1,E-TYP-12@3
(defenum t (E (List Unit)))
(defop f [(a t)] -> Bool :where [(Eq t)] (= a a))
(f (E []))
```

```fuga finding=E-TYP-12@2,E-NAME-04@5
(use a)
(f (E []))
;; ---
(module a)
(defenum t (E (List Unit)))
(defop f [(a t)] -> Bool :where [(Eq t)] (= a a))
```

Ebenso im Kopf und in den Methoden eines Interfaces:

```fuga finding=E-NAME-04@1
(defrecord t (a Int))
(definterface Hell [t] (hell [(x t)] -> Int))
(instance Hell Int (hell [x] (+ x 1)))
(hell 1)
```

Dort steht `y` für jeden Typ, und von dem ist kein Feld bekannt:

```fuga finding=E-NAME-04@1,E-TYP-11@3
(defrecord t (a Int))
(definterface Hell [a] (hell [(x a) (y t)] -> Int))
(instance Hell Int (hell [x y] y.a))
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
        if not capital(name.text):
            yield Finding('E-NAME-04', line, f'{written_name(name.text)} beginnt nicht mit einem Großbuchstaben')
```
