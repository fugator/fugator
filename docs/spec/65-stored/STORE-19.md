---
type: rule
id: STORE-19
title: "Ein neuer Name ohne :was"
status: decided
decisions:
  - "[[ADR-0074]]"
---
# STORE-19 Ein neuer Name ohne :was

> Verschwindet zwischen zwei Fassungen ein `Stored` und kommt eines mit anderem Namen und gleichem Typ ohne `:was` dazu, meldet der Prüfer am neuen `W-SPEICHER-01`.

Aus P4 ([[ADR-0074]], Satz N19), nach E17 Regel 11, Satz 3 ([[STORE-17]]). Zwei Fassungen sieht der Prüfer nur in einem Beispiel mit einer Trennzeile ([[65-stored]]). Dasselbe Programm wie in [[STORE-18]] ohne `:was [besucher]`: `besuche` beginnt mit `:else`, und der Prüfer warnt am neuen `Stored`:

```fuga finding=W-SPEICHER-01@6 value=0,0
(Stored besucher :type Int :else 0)
(let [v (stored besucher)]
  (Save besucher 7)
  v)
;; === restart 1
(Stored besuche :type Int :else 0)
(stored besuche)
```

Mit anderem Typ, oder wenn das alte `Stored` bleibt, warnt er nicht:

```fuga clean value=0,0.0
(Stored besucher :type Int :else 0)
(let [v (stored besucher)]
  (Save besucher 7)
  v)
;; === restart 1
(Stored besuche :type Float :else 0.0)
(stored besuche)
```

```fuga clean value=0,7
(Stored besucher :type Int :else 0)
(let [v (stored besucher)]
  (Save besucher 7)
  v)
;; === restart 1
(Stored besucher :type Int :else 0)
(Stored besuche :type Int :else 0)
(+ (stored besucher) (stored besuche))
```

Kann der Prüfer eine Fassung nicht lesen, meldet er das an ihr ([[90-program]]) und vergleicht nichts:

```fuga finding=E-READ-01@4
(Stored besucher :type Int :else 0)
(stored besucher)
;; === restart 1
(Stored besuche :type Int :else 0
```

## Modell

`BETWEEN` sammelt, was der Prüfer zwischen zwei Fassungen eines Blocks prüft ([[90-program]]).

```python
BETWEEN = []


def renamed(before, after):
    """A Stored that goes, and one with another name and the same type that comes without :was."""
    try:
        old, new = declarations(read(before)), declarations(read(after))
    except (ReadError, Unspecified):
        return []
    gone = [written_type(n) for name, n in old.items() if name not in new]
    return [Finding('W-SPEICHER-01', n.line, f'das Stored {name} kommt, ein Stored desselben Typs geht, und :was fehlt')
            for name, n in new.items() if name not in old and option(read_parts(n, 1)[1], ':was') is None and written_type(n) in gone]


def written_type(node):
    given = option(read_parts(node, 1)[1], ':type')
    return given and text_of(given)


BETWEEN.append(renamed)
```
