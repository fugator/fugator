---
type: rule
id: TYPE-09
title: "Unbekannte Typen"
status: proposed
diagnostic: E-TYP-03
decisions:
  - "[[ADR-0036]]"
---
# TYPE-09 Unbekannte Typen

> Ein unbekannter Typ ist ein Fehler, ebenso ein kleingeschriebener in `defrecord` und `defenum` (P3).

Bestätigt als Z10 ([[ADR-0036]]). Den zweiten Satz von P3 trägt diese Regel mit: "Ebenso ein kleingeschriebener Typ in einem Feld, etwa `(defrecord Box (v t))`: Dort gibt es keine Typvariable `t` (Z10)." Ein Tippfehler im Typ ist ein Fehler:

```fuga clean open=library
(defop halb [(x Flaot)] -> Float
  (/ x 2.0))
(halb 1.0)
```

In `defrecord` und `defenum` gibt es keine Typvariable ([[TYPE-10]]); ein kleingeschriebener Typ ist dort ein Fehler:

```fuga finding=E-TYP-03@1
(defrecord Box (v t))
```

```fuga finding=E-TYP-03@1
(defenum Kiste (Voll (v t)) (Leer))
```

Mit einem Typ, den es gibt, ist dasselbe gültig:

```fuga clean
(defrecord Box (v Float))
```

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]]); die Regel gibt ihn.

```python
@rule('TYPE-09')
def unknown_type(facts):
    """A type that is none: lowercase in defrecord and defenum, Op, Seq, a list type with a size."""
    return typed_findings(facts, 'E-TYP-03')
```
