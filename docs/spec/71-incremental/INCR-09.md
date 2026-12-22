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

Ebenso, wo das `prev` auf den Namen der Bindung blickt, deren Wert der Ausdruck ist: Die Bindung liegt außerhalb des `fold`, und ihr voriger Wert ist ein Eingang. Er ändert sich in jedem Tick, also läuft der `fold` in jedem Tick:

```fuga clean value=3,6,9,12
(let [s (fold (prev s 0) [1 2] (fn [a x] (+ a x)))]
  s)
```

```pycon
>>> report('(let [s (fold (prev s 0) [1 2] (fn [a x] (+ a x)))] s)')
L L L L  (fold (prev s 0) [1 2] (fn [a x] (+ a x)))
L S S S  [1 2]
```

Ebenso, wo das `prev` auf einen Namen blickt, den das `let` erst später bindet ([[LET-03]]): Auch dessen voriger Wert ist ein Eingang, und der `fold` läuft in jedem Tick:

```fuga clean value=3,4,5,6
(let [a (fold (prev b 0) [1 2] (fn [x y] (+ x y)))
      b (+ (prev b 0) 1)]
  a)
```

```pycon
>>> report('(let [a (fold (prev b 0) [1 2] (fn [x y] (+ x y))) b (+ (prev b 0) 1)] a)')
L L L L  (fold (prev b 0) [1 2] (fn [x y] (+ x y)))
L S S S  [1 2]
```

So sammelt ein Programm mit `append`, wie [[PREV-08]] es für Striche zeigt: Das `append` läuft in jedem Tick, und die Liste wächst:

```pycon
>>> report('(let [xs (append (prev xs (list Int)) [1])] (count xs))')
L L L L  (append (prev xs (list Int)) [1])
L - - -  (list Int)
L S S S  [1]
L L L L  (count xs)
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

Nach einem Swap findet das Modell einen Ausdruck an seiner Stelle in seinem Körper und in seinem Kontext wieder: in `main` an seiner Stelle unter den Ausdrücken der obersten Ebene, denn Definitionen und Deklarationen gehören nicht zu `main` ([[TICK-03]], [[TICK-05]]), im Körper eines Operators über dessen Namen. Was der Swap dort nicht ändert, steht ([[SWAP-15]], [[SWAP-16]]); was es dort nicht gab, läuft zum ersten Mal, denn bei ihm steht noch nichts ([[INCR-19]]). Kommt vor dem `fold` ein Operator dazu, steht der `fold` weiter, ebenso ein Aufruf und sein Körper, wenn sein Operator dadurch weiter unten steht:

```fuga clean value=6,6,6,6
(fold 0 [1 2 3] (fn [a x] (+ a x)))
;; === swap 2
(defop eins [] -> Int 1)
(fold 0 [1 2 3] (fn [a x] (+ a x)))
```

```pycon
>>> report('''(fold 0 [1 2 3] (fn [a x] (+ a x)))
... ;; === swap 2
... (defop eins [] -> Int 1)
... (fold 0 [1 2 3] (fn [a x] (+ a x)))''')
L S S S  (fold 0 [1 2 3] (fn [a x] (+ a x)))
L S S S  [1 2 3]
>>> report('''(defop summe [(k Int)] -> Int (count (range k)))
... (let [n (+ (prev n 0) 1)] (+ n (summe 3)))
... ;; === swap 2
... (defop eins [] -> Int 1)
... (defop summe [(k Int)] -> Int (count (range k)))
... (let [n (+ (prev n 0) 1)] (+ n (summe 3)))''')
L S S S  (count (range k))  (im Aufruf (summe 3))
L S S S  (range k)  (im Aufruf (summe 3))
L S S S  (summe 3)
```

Ändert der Swap einen Operator, läuft der Aufruf, denn sein Code ändert sich; was im Körper nicht klein ist und sich nicht ändert, steht ([[SWAP-15]]):

```fuga clean value=4,5,6,7
(defop summe [(k Int)] -> Int (+ 0 (count (range k))))
(let [n (+ (prev n 0) 1)] (+ n (summe 3)))
;; === swap 2
(defop summe [(k Int) (j Int)] -> Int (+ j (count (range k))))
(let [n (+ (prev n 0) 1)] (+ n (summe 3 0)))
```

```pycon
>>> report('''(defop summe [(k Int)] -> Int (+ 0 (count (range k))))
... (let [n (+ (prev n 0) 1)] (+ n (summe 3)))
... ;; === swap 2
... (defop summe [(k Int) (j Int)] -> Int (+ j (count (range k))))
... (let [n (+ (prev n 0) 1)] (+ n (summe 3 0)))''')
L S S S  (count (range k))  (im Aufruf (summe 3 0))
L S S S  (range k)  (im Aufruf (summe 3 0))
L S L S  (summe 3 0)
```

Hat die alte Fassung den Text eines Ausdrucks nur an einer anderen Stelle, sagt kein Text, ob der Swap ihn wiederfindet: Die Zuordnung, die [[SWAP-16]] nennt, gibt nur dem eine Stelle, was einen Namen hat oder der ganze Wert einer Bindung ist. Das fragt [[NR-60]]; dort hält das Modell an:

```pycon
>>> report('''(let [n (+ (prev n 0) 1)] (+ n (count [1 2])))
... ;; === swap 2
... (let [n (+ (prev n 0) 1)] (+ 0 n (count [1 2])))''')
Traceback (most recent call last):
Unspecified: NR-60: ob (count [1 2]) in Zeile 3 nach dem Swap derselbe Ausdruck ist
```

Argumente zeigt [[INCR-18]], Eingefangenes [[INCR-12]].

## Modell

Die Eingänge eines Ausdrucks sind sein Text mit den Literalen darin, der Text jedes Operators, den er aufruft oder als Funktion nennt, auch über andere, und der Text jeder Deklaration, die eine Form darin nennt, die liest ([[INCR-12]]); dazu der Wert jedes Namens, den er liest und der außerhalb von ihm gebunden ist, und wo ein `prev` auf den Namen zurückblickt, was dessen Zelle hält, auch wo der Name noch keinen Wert hat, weil der Ausdruck selbst ihn rechnet oder weil er erst später im `let` steht ([[LET-03]]). Gelesen ist außerdem, was beim Rechnen ein `port`, ein `control`, ein `stored`, `(entered?)`, `random`, `random2`, `random3` und `new-id` geben ([[RAND-07]]) und was `now`, `tick-dt` und `tick-rate` sind, je Stelle des Lesens und Kontext (`Report.read` in [[71-incremental]]); was eine Deklaration ändert, ändert, was dort gelesen wird ([[INCR-12]]). Eine Stelle merkt sich der Bericht so, wie ein Swap sie wiederfindet: jede Form der obersten Ebene darin über ihren Kopf und Namen, einen Ausdruck von `main` über seine Nummer unter ihnen (`kept`). Wo die neue Fassung einen Text an einer Stelle hat, den die alte nur an einer anderen hat, hält der Bericht an ([[NR-60]]).

```python
READING = ('port', 'control', 'stored', 'entered?', 'random', 'random2', 'random3', 'new-id')     # what reads what no name of the program holds (RAND-07)
READ_NAMES = ('now', 'tick-dt', 'tick-rate')             # names the island gives, read where they stand


def inputs(report, node, env, run):
    """The inputs of an expression as they are now, besides what it read while it computed."""
    facts, w = facts_of(report.trees), written(node.path)
    out = {'code': code_of(report.trees, w)}
    for u in facts.uses:
        name = u.name.split('.')[0]
        if lies_in(u.path, w) and u.binding is not None and not lies_in(u.binding.place, w) and (name in env.values or u.in_prev and name in env.places):
            cell = (env.places[name], name)
            out[(kept(report.trees, cell[0]), name, u.in_prev)] = value_of(
                report, run.cells.get(cell, START) if u.in_prev else env.values[name], run)
    return out


def code_of(trees, path):
    """The code of a part of the program: its text, the text of each defop it reaches, and the text of each declaration
    that a form in them reads (INCR-12)."""
    facts = facts_of(trees)
    declared = {text_of(t.items[1]): t for t in trees if is_declaration(t)}
    parts = [node_at(trees, p) for p in reach(path, facts)]
    return [text_of(n) for n in parts] + [text_of(declared[text_of(n.items[1])]) for part in parts for n in nodes_in(part)
                                         if is_call(n) and n.items[0].text in READING and len(n.items) > 1
                                         and text_of(n.items[1]) in declared]


@functools.lru_cache(maxsize=32)
def tops(trees):
    """How a swap finds each form of the top level again: a definition or declaration by its name, an expression of
    main by its number among them, since only they are main (TICK-03)."""
    main = [id(t) for t in expressions(trees)]
    return tuple(('main', main.index(id(t))) if id(t) in main else text_of(t.items[1]) for t in trees)


def kept(trees, path):
    """A place, with each form of the top level in it as the swap finds it again."""
    return tuple(tops(trees)[k] if i == 0 or path[i - 1] == AT else k for i, k in enumerate(path))


def shifted(before, after):
    """After a swap: the places of the new version whose text the old one has, but only at another place (NR-60)."""
    old = {}
    for tree in before:
        for n in nodes_in(tree):
            old.setdefault(text_of(n), []).append(kept(before, n.path))
    return [n.path for tree in after for n in nodes_in(tree)
            if old.get(text_of(n)) and kept(after, n.path) not in old[text_of(n)]]
```
