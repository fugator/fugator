---
type: rule
id: EACH-22
title: "Jeder andere Typ hinter :key ist ein Fehler"
status: decided
diagnostic: E-TYP-02
decisions:
  - "[[ADR-0052]]"
---
# EACH-22 Jeder andere Typ hinter `:key` ist ein Fehler

> Jeder andere Typ hinter `:key` ist `E-TYP-02`, auch `Bool`, `Keyword`, `Float` (F15) und Records.

Der zweite Satz von Z3 ([[ADR-0052]]). `E-TYP-02` gibt der Prüfer der Typen ([[54-types]]), in der Zeile des `for-each`:

```fuga finding=E-TYP-02@1
(for-each [x [true false] :key x]
  (prev x false))
```

```fuga finding=E-TYP-02@1
(for-each [x [1.5 2.5] :key x]
  (prev x 0.0))
```

Ebenso ein Keyword und ein Record:

```fuga finding=E-TYP-02@1
(for-each [x [1 2] :key :a]
  (prev x 0))
```

```fuga finding=E-TYP-02@2
(defrecord K (a Int))
(for-each [x [1 2] :key (K :a x)]
  (prev x 0))
```

Mit einem `Int` als Schlüssel ist es gültig; das ergibt `[0|0]`, dann `[1|2]`:

```fuga clean value=[0|0],[1|2],[1|2],[1|2]
(for-each [x [1 2] :key x]
  (prev x 0))
```

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]]); die Regel gibt ihn.

```python
@rule('EACH-22')
def no_key(facts):
    """A type behind :key that is no key."""
    return typed_findings(facts, 'E-TYP-02')
```
