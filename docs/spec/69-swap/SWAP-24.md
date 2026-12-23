---
type: rule
id: SWAP-24
title: "Wann ein Literal Struktur ist"
status: proposed
source: "korpus/befunde.md W8 Regel 4"
---
# SWAP-24 Wann ein Literal Struktur ist

> Ein Literal ist Struktur, wenn seine Änderung die Menge, die Zuordnung oder die Gestalt von Zellen und Ressourcen ändern kann oder neuen Code verlangt.

Aus W8 Regel 4, Satz 2; Satz 1 sagt, dass der Compiler es ableitet. Es zählt die Wirkung, nicht der Ort: Hier steht die Zahl an `k`, und `k` gibt dem Pool seine Kapazität. Die beiden `let` unterscheidet nur dieses Literal, und der Swap stellt sie um. Weil es Struktur ist, sind sie für ihn verschieden ([[SWAP-27]]), und jedes findet seinen Pool wieder ([[SWAP-19]]), der eine mit 2, der andere mit 3 Teilen:

```fuga clean value=0,0,-1,2,3
(defrecord Teil (x Int))
(- (let [k 2 ps (append (prev ps (pool Teil :capacity k :domain :cpu)) [(Teil :x 1)])] (count ps))
   (let [k 5 ps (append (prev ps (pool Teil :capacity k :domain :cpu)) [(Teil :x 1)])] (count ps)))
;; === swap 3
(defrecord Teil (x Int))
(- (let [k 5 ps (append (prev ps (pool Teil :capacity k :domain :cpu)) [(Teil :x 1)])] (count ps))
   (let [k 2 ps (append (prev ps (pool Teil :capacity k :domain :cpu)) [(Teil :x 1)])] (count ps)))
```

Ein Literal, das nur einen Wert ändert, ist keine Struktur, auch der Startwert einer Zelle und ihr Schritt nicht. Ohne sie sehen beide `let` gleich aus, und es gilt die Reihenfolge ([[SWAP-19]]): Das erste zählt nach dem Swap von 3 in Zehnerschritten weiter, das zweite von 30 in Einerschritten:

```fuga clean value=-9,-18,-27,-18,-9
(- (let [n (+ (prev n 0) 1)] n) (let [n (+ (prev n 0) 10)] n))
;; === swap 3
(- (let [n (+ (prev n 0) 10)] n) (let [n (+ (prev n 0) 1)] n))
```

Das Modell verfolgt, woher ein Wert an einer solchen Stelle kommt, durch die Namen eines `let`, die Parameter eines `defop` ([[SWAP-26]]) und die Operatoren, die rechnen. Führt der Weg weiter, etwa durch ein `if`, den Zustand oder eine Sammlung, weiß es nicht, welche Literale Struktur sind. Dann ordnet es nur zu, wo beide Lesarten dasselbe ergeben, und hält sonst an (Kasten `structure` in [[69-swap]]). Hier ist jeder Schlüssel ein Element dessen, was `take` nimmt, und das Modell verfolgt nicht, was dort die 1 und die 2 ändern:

```fuga clean open=structure ticks=4
(let [xs [1 2 3]]
  (- (sum (for-each [x (take xs 1) :key x] (let [n (+ (prev n 0) 1)] n)))
     (sum (for-each [x (take xs 2) :key x] (let [n (+ (prev n 0) 10)] n)))))
;; === swap 3
(let [xs [1 2 3]]
  (- (sum (for-each [x (take xs 2) :key x] (let [n (+ (prev n 0) 10)] n)))
     (sum (for-each [x (take xs 1) :key x] (let [n (+ (prev n 0) 1)] n)))))
```

Ändert der Swap dort nur eine Zahl und stellt nichts um, ergeben beide Lesarten dasselbe:

```fuga clean value=-19,-38,-57,-376,-695
(let [xs [1 2 3]]
  (- (sum (for-each [x (take xs 1) :key x] (let [n (+ (prev n 0) 1)] n)))
     (sum (for-each [x (take xs 2) :key x] (let [n (+ (prev n 0) 10)] n)))))
;; === swap 3
(let [xs [1 2 3]]
  (- (sum (for-each [x (take xs 1) :key x] (let [n (+ (prev n 0) 1)] n)))
     (sum (for-each [x (take xs 2) :key x] (let [n (+ (prev n 0) 160)] n)))))
```

Ebenso, wenn ein `:key` einen Operator aufruft, denn sein Körper bestimmt den Schlüssel mit:

```fuga clean value=[1|2],[2|4],[3|6],[13|26],[23|46]
(defop doppelt [(x Int)] -> Int (* 2 x))
(for-each [x [1 2] :key (doppelt x)] (let [n (+ (prev n 0) x)] n))
;; === swap 3
(defop doppelt [(x Int)] -> Int (* 2 x))
(for-each [x [1 2] :key (doppelt x)] (let [n (+ (prev n 0) (* 10 x))] n))
```

Eine Bedingung um eine Zelle ist kein solcher Weg: „Ein Bool-Literal als Bedingung eines `if` ist keine Strukturstelle (beide Zweige sind übersetzt)“ (`nd-abschluss.md`, 03.12.2026, aus NF Schritt 3, Punkt 5). Die beiden `if` sehen ohne ihre Literale gleich aus, und es gilt die Reihenfolge:

```fuga clean value=1,2,3,-1,-2
(- (if true (let [n (+ (prev n 0) 1)] n) 0) (if false (let [n (+ (prev n 0) 1)] n) 0))
;; === swap 3
(- (if false (let [n (+ (prev n 0) 1)] n) 0) (if true (let [n (+ (prev n 0) 1)] n) 0))
```

## Modell

```python
def structured(side):
    """This version with the places at which a literal is of structure: where W8 finds structure (SWAP-25), and where
    what stands there gets its value, as far as the model follows it."""
    todo = fixing(side)
    while todo:
        node = todo.pop()
        if node.path not in side.fixed:
            side.fixed.add(node.path)
            given = sources(node, side)
            side.unclear = side.unclear or given is None
            todo += given or ()
    return side


def sources(node, side):
    """What gives an expression its value: the arguments of an operator that computes, what a name is bound to; None
    where the model follows it no further."""
    if is_name(node):
        b = next((u.binding for u in side.facts.uses if u.path == node.path), None)
        value = b and bound_value(side.nodes[b.place], b.name)
        return [value] if value else b and arguments_of(b, side)
    if isinstance(node, Seq):
        return node.items[1:] if built_in(node, side.facts) in OPERATORS else None
    return ()
```
