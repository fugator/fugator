---
type: rule
id: SWAP-24
title: "Wann ein Literal Struktur ist"
status: proposed
source: "korpus/befunde.md W8 Regel 4"
---
# SWAP-24 Wann ein Literal Struktur ist

> Ein Literal ist Struktur, wenn seine Änderung die Menge, die Zuordnung oder die Gestalt von Zellen und Ressourcen ändern kann oder neuen Code verlangt.

Aus W8 Regel 4, Satz 2; Satz 1 sagt, dass der Compiler es ableitet. Hier steht die Zahl an `k`, und `k` gibt dem Pool seine Kapazität. Die beiden `let` unterscheidet nur dieses Literal, und der Swap stellt sie um. Weil es Struktur ist, sind sie für ihn verschieden ([[SWAP-27]]), und jedes findet seinen Pool wieder ([[SWAP-19]]), der eine mit 2, der andere mit 3 Teilen:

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

Das Modell verfolgt, woher ein Wert an einem solchen Ort kommt: durch die Namen eines `let` und eines `for-each`, die Elemente einer Liste, die Parameter eines `defop` ([[SWAP-26]]) und die Operatoren, die rechnen. Hier bestimmen die Elemente der Listen die Schlüssel, und jedes `for-each` findet das mit seinen Elementen:

```fuga clean value=-18,-36,-54,72,90,108
(- (sum (for-each [x [1 2] :key x] (let [n (+ (prev n 0) 1)] n)))
   (sum (for-each [x [3 4] :key x] (let [n (+ (prev n 0) 10)] n))))
;; === swap 3
(- (sum (for-each [x [3 4] :key x] (let [n (+ (prev n 0) 10)] n)))
   (sum (for-each [x [1 2] :key x] (let [n (+ (prev n 0) 1)] n))))
```

Führt der Weg weiter, etwa durch ein Feld, ein `if`, den Zustand oder eine Funktion der Bibliothek, weiß das Modell nicht, welche der Literale, von denen der Wert abhängt, Struktur sind. Es ordnet dann nur zu, wo es darauf nicht ankommt, und hält sonst an (Kasten `structure` in [[69-swap]]). Hier kommt die Kapazität aus einem Feld:

```fuga clean open=structure ticks=4
(defrecord Teil (x Int))
(defrecord Mass (kap Int))
(- (let [m (Mass :kap 2) ps (append (prev ps (pool Teil :capacity m.kap :domain :cpu)) [(Teil :x 1)])] (count ps))
   (let [m (Mass :kap 5) ps (append (prev ps (pool Teil :capacity m.kap :domain :cpu)) [(Teil :x 1)])] (count ps)))
;; === swap 3
(defrecord Teil (x Int))
(defrecord Mass (kap Int))
(- (let [m (Mass :kap 5) ps (append (prev ps (pool Teil :capacity m.kap :domain :cpu)) [(Teil :x 1)])] (count ps))
   (let [m (Mass :kap 2) ps (append (prev ps (pool Teil :capacity m.kap :domain :cpu)) [(Teil :x 1)])] (count ps)))
```

In `(max n 1)` können beide Zahlen die Kapazität ändern, die am Aufruf und die im Körper. Zählt die am Aufruf, findet jeder den mit seiner Kapazität; zählt sie nicht, gilt die Reihenfolge. Das zweite Argument ist ein Wert und zählt in keiner Lesart, auch wenn der Swap es überall ändert:

```fuga clean open=structure ticks=4
(defrecord Teil (x Int))
(defop teile [(n Int) (d Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity (max n 1) :domain :cpu)) [(Teil :x 1)])] (* d (count ps))))
(- (teile 2 1) (teile 5 1))
;; === swap 3
(defrecord Teil (x Int))
(defop teile [(n Int) (d Int)] -> Int
  (let [ps (append (prev ps (pool Teil :capacity (max n 1) :domain :cpu)) [(Teil :x 1)])] (* d (count ps))))
(- (teile 5 2) (teile 2 2))
```

Hier ist jeder Schlüssel ein Element dessen, was `take` nimmt, und das Modell verfolgt nicht, was dort die 1 und die 2 ändern:

```fuga clean open=structure ticks=4
(let [xs [1 2 3]]
  (- (sum (for-each [x (take xs 1) :key x] (let [n (+ (prev n 0) 1)] n)))
     (sum (for-each [x (take xs 2) :key x] (let [n (+ (prev n 0) 10)] n)))))
;; === swap 3
(let [xs [1 2 3]]
  (- (sum (for-each [x (take xs 2) :key x] (let [n (+ (prev n 0) 10)] n)))
     (sum (for-each [x (take xs 1) :key x] (let [n (+ (prev n 0) 1)] n)))))
```

Ändert der Swap dort nur eine Zahl und stellt nichts um, kommt es darauf nicht an:

```fuga clean value=-19,-38,-57,-376,-695
(let [xs [1 2 3]]
  (- (sum (for-each [x (take xs 1) :key x] (let [n (+ (prev n 0) 1)] n)))
     (sum (for-each [x (take xs 2) :key x] (let [n (+ (prev n 0) 10)] n)))))
;; === swap 3
(let [xs [1 2 3]]
  (- (sum (for-each [x (take xs 1) :key x] (let [n (+ (prev n 0) 1)] n)))
     (sum (for-each [x (take xs 2) :key x] (let [n (+ (prev n 0) 160)] n)))))
```

Ebenso wenig, wenn es andere Formen sind, die der Swap umstellt; das `take` daneben hält nichts auf, und die beiden `let` ordnet die Reihenfolge:

```fuga clean value=-6,-12,-18,-6,6
(+ (sum (for-each [x (take [1 2 3] 2) :key x] (let [m (+ (prev m 0) x)] m)))
   (- (let [n (+ (prev n 0) 1)] n) (let [n (+ (prev n 0) 10)] n)))
;; === swap 3
(+ (sum (for-each [x (take [1 2 3] 2) :key x] (let [m (+ (prev m 0) x)] m)))
   (- (let [n (+ (prev n 0) 10)] n) (let [n (+ (prev n 0) 1)] n)))
```

Kommt die Zahl aus einem Operator, hängt sie von den Literalen in seinem Körper ab. Mehr nicht: Die beiden `let` daneben ordnet die Reihenfolge.

```fuga clean value=-7,-16,-25,-16,-7
(defop zwei [] -> Int (+ 1 1))
(+ (count (take [1 2 3] (zwei)))
   (- (let [n (+ (prev n 0) 1)] n) (let [n (+ (prev n 0) 10)] n)))
;; === swap 3
(defop zwei [] -> Int (+ 1 1))
(+ (count (take [1 2 3] (zwei)))
   (- (let [n (+ (prev n 0) 10)] n) (let [n (+ (prev n 0) 1)] n)))
```

Stehen sie dagegen in seinem Körper, ändern die 1 und die 10, wie viele Elemente `take` gibt:

```fuga clean open=structure ticks=4
(defop zahl [] -> Int
  (- (let [n (+ (prev n 0) 10)] n) (let [n (+ (prev n 0) 1)] n)))
(count (take [1 2 3] (zahl)))
;; === swap 3
(defop zahl [] -> Int
  (- (let [n (+ (prev n 0) 1)] n) (let [n (+ (prev n 0) 10)] n)))
(count (take [1 2 3] (zahl)))
```

Dasselbe Literal kann auch in der einen Fassung an einem solchen Ort stehen und in der anderen nicht. Hier wandert die Zahl von `take` vom ersten Aufruf zum zweiten. Ist die 1 in der alten Fassung Struktur, ist sie es in der neuen nicht mehr, und ob `(stand 1)` dann derselbe unveränderte Aufruf ist, weiß das Modell nicht:

```fuga clean open=structure ticks=4
(defop stand [(n Int)] -> Int (let [z (+ (prev z 0) n)] z))
(+ (count (take [1 2 3] (stand 1))) (stand 10))
;; === swap 3
(defop stand [(n Int)] -> Int (let [z (+ (prev z 0) n)] z))
(+ (stand 1) (count (take [1 2 3] (stand 10))))
```

Ruft ein `:key` einen Operator auf, bestimmt sein Körper den Schlüssel mit:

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
    """This version with the places at which a literal is of structure: where W8 finds structure (SWAP-25), and where what
    stands there gets its value, as far as the model follows it; and with those from which it may, where it does not."""
    todo, loose = fixing(side), doubtful(side)
    while todo:
        node = todo.pop()
        if node.path not in side.fixed:
            side.fixed.add(node.path)
            given = followed(node, side)
            if given is None:
                loose.append(node)
            else:
                todo += given
    for node in loose:
        side.unclear |= depended(node, side).keys()
    return side


def is_literal(node):
    return is_number(node) or is_string(node) or is_bool(node)


def binding_at(node, side):
    """What the name written here refers to, that of a field path before its first point (LET-07); None for no name."""
    return next((u.binding for u in side.facts.uses if u.path == node.path), None)


def given_by(b, side):
    """What gives a name its value: what a let binds it to, what a for-each takes it from; None for any other binding."""
    form = side.nodes[b.place]
    pairs = each_parts(form)[0] if head_of(form) == 'for-each' else ()
    return bound_value(form, b.name) or next((xs for x, xs in pairs if text_of(x) == b.name), None)


def followed(node, side):
    """What gives an expression its value: what stands in a list or in the call of an operator that computes, what gives a
    name its value; None where the model follows it no further."""
    if is_name(node):
        b = binding_at(node, side)
        value = b and given_by(b, side)
        return [value] if value else b and arguments_of(b, side)
    if isinstance(node, Seq):
        return node.items if node.open == '[' or built_in(node, side.facts) in OPERATORS else None
    return () if is_literal(node) else None


def depended(root, side):
    """Everything the value of an expression may come from, by its place, in the order of a walk: what stands in it, and
    what gives its names their values; the whole program where that does not show, also behind a port and a stored."""
    seen, todo = {}, [root]
    while todo:
        node = todo.pop()
        if node.path in seen:
            continue
        seen[node.path] = node
        b = binding_at(node, side)
        form = b and side.nodes[b.place]
        around = b and side.nodes.get(b.place[:-1])
        if isinstance(node, Seq):
            todo += node.items if built_in(node, side.facts) not in ('port', 'stored') else side.nodes.values()
        elif form and given_by(b, side):
            todo.append(given_by(b, side))
        elif form and head_of(around) in ('match', 'xfade'):                # a name of a pattern
            todo.append(around.items[1])
        elif form and head_of(form) in ('defop', 'defrecord', 'defenum') and b.index is None:
            todo.append(form)
        elif form and form.path not in seen:             # a parameter: of a form seen before, what it gets is seen too
            given = arguments_of(b, side)
            todo += side.nodes.values() if given is None else given
    return seen
```
