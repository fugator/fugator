---
type: rule
id: EACH-40
title: "Zwei Binder mit demselben Namen"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0071]]"
---
# EACH-40 Zwei Binder mit demselben Namen

> Tragen zwei Binder eines `for-each` denselben Namen, meldet der Prüfer `E-NAME-02` am zweiten.

Der Satz N7 aus [[ADR-0071]]; er beantwortet [[NR-56]] ohne Karte. Für die anderen Formen, die mehrere Namen auf einmal binden, ist es so entschieden: im `let` ([[LET-02]]), im `fn` ([[FN-07]]) und im `defop` ([[DEFOP-10]]). Binder sind die Namen vor den Sammlungen und der Name hinter `:index`:

```fuga finding=E-NAME-02@1
(for-each [x [1 2] x [3 4]] x)
```

```fuga finding=E-NAME-02@1
(for-each [x [5 6] :index x] x)
```

Der Befund steht am zweiten Binder, hier in Zeile 2:

```fuga finding=E-NAME-02@2
(for-each [x [1 2]
          x [3 4]]
  x)
```

`_` ist kein Name ([[READ-08]]) und bindet nichts ([[LET-15]]); zweimal `_` ist erlaubt:

```fuga clean value=[0|0]
(for-each [_ [1 2] _ [3 4]] 0)
```

Mit verschiedenen Namen ist der `for-each` bestimmt:

```fuga clean value=[0|1]
(for-each [x [5 6] :index i] i)
```

Die beiden Namen in einem Vektor, der ein Paar zerlegt, sind Binder wie jeder andere ([[DATA-06]]):

```fuga finding=E-NAME-02@1
(for-each [[k v] [(pair 1 2)] :index k] v)
```

```fuga finding=E-NAME-02@2
(defrecord Vec2 (x Int))
(for-each [[Vec2 v] [(pair 1 2)] :index Vec2] v)
```

## Modell

```python
@rule('EACH-40')
def binders_twice(facts):
    """No name stands twice among the binders of one for-each: the names before its collections and the one after :index."""
    for node in facts.notes.get('for-eachs', []):
        for name, line in names_twice(binders(*each_parts(node)[:2])):
            yield Finding('E-NAME-02', line, f"Binder '{name}' steht im selben for-each zweimal")
```
