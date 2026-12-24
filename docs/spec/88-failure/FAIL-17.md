---
type: rule
id: FAIL-17
title: "`Error`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-17 `Error`

> `Error` ist ein eingebauter Record mit den Feldern `text` vom Typ `String` und `unfinished` vom Typ `Bool`; `unfinished` ist wahr, wenn der Wert an einem Loch fehlt, und sonst falsch.

Satz S7a zu P7 ([[ADR-0125]]). Wo im Programm etwas scheiterte, steht in der Meldung an den Menschen und nicht im Wert: Sonst änderte eine Leerzeile weiter oben, was ein Programm rechnet.

```fuga clean value=true unfinished=1
(match (catch (+ 1 _)) ((Ok v) false) ((Err f) f.unfinished))
```

```fuga clean value=false
(match (catch (at! [1 2] 5)) ((Ok v) false) ((Err f) f.unfinished))
```

```fuga clean value=false
(defop tief [(n Int)] -> Int (if (= n 0) 0 (+ 1 (tief (- n 1)))))
(match (catch (tief 1000)) ((Ok v) false) ((Err f) f.unfinished))
```

Er ist ein Record wie jeder andere: Man schreibt ihn mit beiden Feldern, liest sie mit einem Punkt, und `=` hat er erst nach `(derive Eq Error)` ([[IFACE-01]]):

```fuga clean value=true
(derive Eq Error)
(match (catch (+ 1 (raise "x")))
  ((Ok v) false)
  ((Err f) (= f (Error :text "x" :unfinished false))))
```

`Error` ist ein Name der Sprache; ein eigener Typ dieses Namens ist ein Fehler ([[MOD-31]]):

```fuga finding=E-NAME-02@1
(defrecord Error (zeile Int))
1
```

## Modell

```python
of_the_library(None, '(defrecord Error (text String) (unfinished Bool))')
ERROR = Con('Error')


def error_of(lack):
    """The Error that says why a value is missing."""
    return Record('Error', (('text', lack.text), ('unfinished', lack.unfinished)))
```
