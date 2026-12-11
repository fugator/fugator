---
type: rule
id: EACH-20
title: "Welche Werte Schlüssel sind"
status: decided
source: "kern 4.5 Nr. 3 (E3)"
decisions:
  - "[[ADR-0052]]"
---
# EACH-20 Welche Werte Schlüssel sind

> Schlüssel sind Ganzzahl, String, `Id` oder Enum.

Der erste Satz von kern 4.5 Nr. 3, wörtlich ([[ADR-0052]], Z15). Mit einer Ganzzahl als Schlüssel hat jeder Wert hinter `:key` seinen eigenen Zustand:

```fuga clean value=[5|6],[10|12],[15|18]
(for-each [x [5 6] :key x]
  (let [n (+ (prev n 0) x)] n))
```

Strings kennt das Modell nicht (Kasten `values` in [[20-expressions]]):

```fuga clean open=values
(for-each [x [5 6] :key "a"]
  (let [n (+ (prev n 0) x)] n))
```

Eine `Id` kommt aus der Bibliothek, etwa aus `new-id`, und ein Enum aus `defenum`; an beiden hält das Modell an (Kasten `library` in [[20-expressions]], Kasten `enums` in [[56-records]]):

```fuga clean open=library
(for-each [x [5 6] :key (new-id x)]
  (let [n (+ (prev n 0) x)] n))
```

Dass nur diese Typen Schlüssel sind, sagen [[EACH-21]] und [[EACH-22]], wann ein Enum einer ist, [[EACH-24]].

## Modell

Das Modell kennt von den Schlüsseln nur `Int`. Einen anderen Wert hinter `:key` verbietet der Typ ([[EACH-22]]) oder das Modell kennt ihn nicht; es hält dort an.

```python
def a_key(value, node):
    """A key the model knows: an Int. Strings, Ids and enums it does not know, other values the types forbid."""
    if not is_int(value):
        not_modelled('signatures', f'der Schlüssel {show_value(value)} im for-each in Zeile {node.line}')
    return value
```
