---
type: rule
id: STORE-18
title: ":was"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "`content` ([[STORE-03]]) sucht nach dem Namen die früheren Namen aus `sources` in ihrer Folge ab; `scan_stored_declaration` ([[65-stored]]) nimmt nur einen Vektor aus Namen"
---
# STORE-18 :was

> `:was` nennt in einem Vektor frühere Namen; ist unter dem Namen nichts vorhanden, gilt der Inhalt unter dem ersten früheren Namen, unter dem etwas vorhanden ist.

Aus P3 ([[ADR-0074]], Satz N18), geschrieben wie `:was` am Feld (kern 2 Nr. 3). Es wirkt bei jedem Start, solange es steht: Für gespeicherte Daten bleibt `:was` nach B2 Regel 6 „ein dauerhafter Alias“. Das Beispiel aus dem Dokument gibt 0 im ersten Lauf und 7 im zweiten:

```fuga clean value=0,7
(Stored besucher :type Int :else 0)
(let [v (stored besucher)]
  (Save besucher 7)
  v)
;; === restart 1
(Stored besuche :type Int :else 0 :was [besucher])
(stored besuche)
```

Ist unter dem Namen selbst etwas vorhanden, gilt das; sonst der erste frühere Name in der Folge des Vektors, unter dem etwas ist. Im dritten Lauf hält `c` 8 und `a` 7:

```fuga clean value=0,7,8
(Stored a :type Int :else 0)
(let [v (stored a)]
  (Save a 7)
  v)
;; === restart 1
(Stored c :type Int :else 0 :was [b a])
(let [v (stored c)]
  (Save c (+ v 1))
  v)
;; === restart 2
(Stored c :type Int :else 0 :was [a])
(stored c)
```

Auch im Swap, der es einführt, liest `:was`, was unter dem früheren Namen ist, mit jedem `Save` dieses Laufs ([[STORE-03]]):

```fuga clean value=0,1,2,3,3,3
(Stored a :type Int :else 0)
(let [v (stored a)]
  (Save a (+ v 1))
  v)
;; === swap 3
(Stored b :type Int :else 0 :was [a])
(stored b)
```

`:was` mit einem Wert, der kein Vektor aus Namen ist, kennt das Modell nicht (Kasten `library`, [[65-stored]]):

```fuga clean open=library
(Stored n :type Int :else 0 :was besucher)
(stored n)
```

## Modell

```python
def sources(trees, name):
    """The names under which a Stored finds what is there: its own, then those of its :was in their order."""
    was = option(read_parts(declarations(trees)[name], 1)[1], ':was')
    return [name] + ([w.text for w in was.items] if was is not None else [])
```
