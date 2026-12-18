---
type: rule
id: EACH-25
title: "Ohne :key gilt der Index"
status: dropped
source: "kern 4.5 Nr. 3 (E3)"
decisions:
  - "[[ADR-0052]]"
---
# EACH-25 Ohne `:key` gilt der Index

> Ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[EACH-26]] sagt, dass ohne `:key` der Index gilt, und [[COLL-57]], wann `check` bei wechselnder Länge warnt. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der dritte Satz von kern 4.5 Nr. 3, wörtlich ([[ADR-0052]], Z15). Ohne `:key` gehört der Zustand zur Stelle in der Sammlung. Hier tauschen die beiden Werte in Tick 2 die Plätze; jeder Zähler bleibt an seinem Index:

```fuga clean value=[5|7],[12|12],[19|17]
(let [t (+ (prev t -1) 1)]
  (for-each [x [(if (< t 1) 5 7) (if (< t 1) 7 5)]]
    (let [n (+ (prev n 0) x)] n)))
```

Mit `:key x` folgt der Zustand dem Wert:

```fuga clean value=[5|7],[14|10],[21|15]
(let [t (+ (prev t -1) 1)]
  (for-each [x [(if (< t 1) 5 7) (if (< t 1) 7 5)] :key x]
    (let [n (+ (prev n 0) x)] n)))
```

Die Warnung bei wechselnder Länge gibt `check` als `W-ZUSTAND-02`, wenn die Länge beim Übersetzen nicht feststeht ([[COLL-57]]). Wann sie feststeht, ist offen ([[NR-54]]); das Modell hält an, wo der Text die Länge nicht hinschreibt:

```fuga clean open=NR-54
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) [5] [5 7])]
    (let [n (+ (prev n 0) x)] n)))
```

## Modell

Über einen Pool ist der Schlüssel der Platz mit seiner Generation ([[COLL-16]], [[EACH-14]]), ohne `:key` der Index, sonst der Wert hinter `:key`. Den rechnet der Prüfer mit den Namen des Elements, aber ohne dessen Ort: Zustand hat dieser Ausdruck nicht ([[COLL-58]]).

```python
def key_of(node, row, first, options, env, run):
    """The key of an element: over a pool its place and generation, else the value of :key, without :key the index."""
    position = row[0][0]
    if isinstance(first, Pool):
        return (position, first.fills.count(position))
    if ':key' not in options:
        return position
    return evaluate(options[':key'], bound(node, row, env, None, run), run)
```
