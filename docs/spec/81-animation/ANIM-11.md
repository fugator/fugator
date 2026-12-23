---
type: rule
id: ANIM-11
title: "Die übrigen Felder"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-11 Die übrigen Felder

> Die übrigen Felder nimmt der Schlüssel vom Anker a, und sein `t` ist x.

Satz N33 ([[ADR-0105]], F6, P12, P20). Ein Feld aus `Int`, `Bool`, `String`, einem Enum oder eine `Quat` springt am Anker; eine Drehung animiert man darum über einen Winkel und `turn` ([[POSE-03]]), wie SZ-17 den Wind. Das `t` des Ergebnisses ist x, nicht das eines Ankers:

```pycon
>>> first_value('''(defrecord Stufe (t Duration) (n Int) (v Float))
... (anim-at (anim (list (Stufe :t (seconds 0) :n 1 :v 0.0) (Stufe :t (seconds 1) :n 2 :v 1.0)
...                      (Stufe :t (seconds 2) :n 3 :v 1.0) (Stufe :t (seconds 3) :n 4 :v 2.0)))
...          (seconds 1.5))''')
'(Some (Stufe :t (Duration 381024000000) :n 1 :v 1.0))'
```

## Modell

```python
def timed_key(key, x):
    """The key with x as its t."""
    return Record(key.name, tuple((name, x if name == 't' else value) for name, value in key.fields))
```
