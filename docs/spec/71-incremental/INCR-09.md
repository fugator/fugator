---
type: rule
id: INCR-09
title: "Was Eingänge sind"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 14"
---
# INCR-09 Was Eingänge sind

> Eingänge sind Argumente, Eingefangenes, Gelesenes und die Literale im Ausdruck.

Der vierte Satz von kern 7 Nr. 14, wörtlich ([[ADR-0085]]). Ein Name, den der Ausdruck liest und der außerhalb von ihm gebunden ist, ist ein Eingang; ändert sich sein Wert, läuft der Ausdruck:

```fuga clean value=[1|2|3],[1|2|3],[2|4|6],[2|4|6]
(let [n (+ (prev n 0) 1)
      k (if (< n 3) 1 2)]
  (for-each [i [1 2 3]] (* i k)))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       k (if (< n 3) 1 2)]
...   (for-each [i [1 2 3]] (* i k)))''')
L S L S  (for-each [i [1 2 3]] (* i k))
L S S S  [1 2 3]
```

Gelesen ist auch, was ein `prev` aus der Zelle eines Namens liest, der außerhalb gebunden ist: der vorige Wert, hier von `k`, das sich in Tick 3 ändert. Der `for-each` legt dafür keine Zelle an ([[FN-02]]):

```fuga clean value=[0|0],[1|2],[1|2],[2|4]
(let [n (+ (prev n 0) 1)
      k (if (< n 3) 1 2)]
  (for-each [i [1 2]] (* i (prev k 0))))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)
...       k (if (< n 3) 1 2)]
...   (for-each [i [1 2]] (* i (prev k 0))))''')
L L S L  (for-each [i [1 2]] (* i (prev k 0)))
L S S S  [1 2]
```

Gelesen ist auch, was `(entered?)` liest: das Bit eines Kontexts, der außerhalb des Ausdrucks entsteht (P12, [[PURE-49]]). Auf oberster Ebene ist es nur im ersten Tick wahr ([[ENTER-03]]); der `count` läuft im zweiten Tick, weil es sich geändert hat, und steht danach:

```fuga clean value=1,2,2,2
(count (if (entered?) [1] [1 2]))
```

```pycon
>>> report('(count (if (entered?) [1] [1 2]))')
L L S S  (count (if (entered?) [1] [1 2]))
L - - -  [1]
- L S S  [1 2]
```

Läuft der Zweig um den `count` in einem Tick nicht, liest dort niemand das Bit; läuft er danach wieder, ist es wahr wie bei der letzten Auswertung ([[ENTER-01]]), und der `count` steht. Erst in Tick 4 ändert es sich:

```fuga clean value=1,0,1,2
(let [n (+ (prev n 0) 1)]
  (if (= n 2) 0 (count (if (entered?) [1] [1 2]))))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)]
...   (if (= n 2) 0 (count (if (entered?) [1] [1 2]))))''')
L - S L  (count (if (entered?) [1] [1 2]))
L - S -  [1]
- - - L  [1 2]
```

Liest ein Operator das Bit, zählt es am Aufruf ([[PURE-52]]), auch über einen zweiten Operator:

```pycon
>>> report('''(defop f [] -> Bool (entered?))
... (defop h [] -> Int (count (if (f) [1] [1 2])))
... (h)''')
L L S S  (count (if (f) [1] [1 2]))  (im Aufruf (h))
L - - -  [1]  (im Aufruf (h))
- L S S  [1 2]  (im Aufruf (h))
L L S S  (h)
```

Gelesen ist ebenso, was ein Port gibt ([[PORT-04]]), und was `control` und `stored` geben, auch im Körper eines Operators, den der Ausdruck aufruft. Die Island `a` sendet zweimal 1, dann 2; `main` liest im ersten Tick den Startwert 0:

```fuga clean value=[0|0],[1|2],[1|2],[2|4]
(defisland a :tick 60 :out [(n Int :init 0)]
  (let [c (+ (prev c 0) 1)]
    (send (if (< c 3) 1 2) -> n)))
(for-each [i [1 2]] (* i (port a n)))
```

```pycon
>>> report('''(defisland a :tick 60 :out [(n Int :init 0)]
...   (let [c (+ (prev c 0) 1)]
...     (send (if (< c 3) 1 2) -> n)))
... (for-each [i [1 2]] (* i (port a n)))''')
L L S L  (for-each [i [1 2]] (* i (port a n)))
L S S S  [1 2]
```

Die Literale sind Eingänge: Ein Swap, der eines ändert, lässt den Ausdruck laufen, sonst steht er (P8):

```fuga clean value=6,6,7,7
(fold 0 [1 2 3] (fn [a x] (+ a x)))
;; === swap 2
(fold 0 [1 2 4] (fn [a x] (+ a x)))
```

```pycon
>>> report('''(fold 0 [1 2 3] (fn [a x] (+ a x)))
... ;; === swap 2
... (fold 0 [1 2 4] (fn [a x] (+ a x)))''')
L S L S  (fold 0 [1 2 4] (fn [a x] (+ a x)))
L S L S  [1 2 4]
```

Nach einem Swap findet das Modell einen Ausdruck an seiner Stelle im Programm und in seinem Kontext wieder; was es dort nicht gab, läuft zum ersten Mal ([[INCR-02]]). Rückt der Swap einen Ausdruck an eine andere Stelle, etwa weil davor ein Operator dazukommt, sagt keine Regel, ob die Runtime ihn dort wiederfindet und stehen lässt; [[SWAP-16]] sagt es für das, was die Zuordnung wiederfindet, und die ordnet Zellen zu. Dort hält das Modell an (Kasten `swap-places` in [[71-incremental]]):

```pycon
>>> report('''(fold 0 [1 2 3] (fn [a x] (+ a x)))
... ;; === swap 2
... (defop eins [] -> Int 1)
... (fold 0 [1 2 3] (fn [a x] (+ a x)))''')
Traceback (most recent call last):
NotModelled: swap-places: ob die Runtime (fold 0 [1 2 3] (fn [a x] (+ a x))) in Zeile 4 nach dem Swap wiederfindet
```

Argumente zeigt [[INCR-18]], Eingefangenes [[INCR-12]].

## Modell

Die Eingänge eines Ausdrucks sind sein Text mit den Literalen darin und der Text jedes Operators, den er aufruft oder als Funktion nennt, auch über andere; dazu der Wert jedes Namens, den er liest und der außerhalb von ihm gebunden ist, und wo ein `prev` auf den Namen zurückblickt, was dessen Zelle hält. Gelesen ist außerdem, was beim Rechnen ein `port`, ein `control`, ein `stored` und `(entered?)` geben, je Stelle des Lesens und Kontext (`Report.read` in [[71-incremental]]); was eine Deklaration ändert, ändert, was dort gelesen wird ([[INCR-12]]).

```python
READING = ('port', 'control', 'stored', 'entered?')      # what reads what no name of the program holds


def inputs(report, node, env, run):
    """The inputs of an expression as they are now, besides what it read while it computed."""
    facts, w = facts_of(report.trees), written(node.path)
    out = {'code': [text_of(node)] + [text_of(d) for u, d in operator_names(facts) if any(lies_in(u.path, p) for p in reach(w, facts))]}
    for u in facts.uses:
        name = u.name.split('.')[0]
        if lies_in(u.path, w) and u.binding is not None and not lies_in(u.binding.place, w) and name in env.values:
            cell = (env.places[name], name)
            out[cell + (u.in_prev,)] = value_of(report, run.cells.get(cell, START) if u.in_prev else env.values[name], run)
    return out


def shifted(before, after):
    """After a swap: the places of the new version whose text the old one has, but only at another place."""
    old = {}
    for tree in before:
        for n in nodes_in(tree):
            old.setdefault(text_of(n), []).append(n.path)
    return [n.path for tree in after for n in nodes_in(tree) if old.get(text_of(n)) and n.path not in old[text_of(n)]]
```
