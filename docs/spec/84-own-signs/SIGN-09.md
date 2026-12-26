---
type: rule
id: SIGN-09
title: "Ein eigenes Rechenzeichen, das ein Loch offen lässt"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`unchosen_sign` in [[84-own-signs]]"
---
# SIGN-09 Ein eigenes Rechenzeichen, das ein Loch offen lässt

> Lässt ein Loch offen, welches eigene Rechenzeichen ein Aufruf meint, hat der Aufruf keinen Wert.

Satz K24 ([[ADR-0150]]). Bei den Methoden steht es schon so ([[HOLE-01]]): Welche gilt, sagt der Typ, und solange ein Loch ihn offen lässt, gilt noch keine. Hier kann `k` im Loch noch ein `Float` werden, und dann meint `*` das zweite:

```fuga clean value=_ unfinished=6
(defrecord B (n Int))
(defop * [(k Int) (b B)] -> B b)
(defop * [(k Float) (b B)] -> B (B :n 0))
(let [k 2
      b (* k (B :n 5))
      a (+ k _)]
  b.n)
```

Mit einem Ausdruck im Loch steht es fest:

```fuga clean value=0
(defrecord B (n Int))
(defop * [(k Int) (b B)] -> B b)
(defop * [(k Float) (b B)] -> B (B :n 0))
(let [k 2
      b (* k (B :n 5))
      a (+ k 0.5)]
  b.n)
```

Passt nur eines, was auch im Loch steht, gilt es schon jetzt:

```fuga clean value=5 unfinished=5
(defrecord B (n Int))
(defop * [(k Int) (b B)] -> B b)
(let [k 2
      b (* k (B :n 5))
      a (+ k _)]
  b.n)
```

## Modell

```python
def unchosen_sign(head, a, b):
    """A value of a type of the program is still here at a sign of the language: a hole leaves open which own sign it meets."""
    if isinstance(a, (Record, Case)) or isinstance(b, (Record, Case)):
        raise Missing(HOLE)


PAIRS.append(unchosen_sign)
```
