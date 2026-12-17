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

Wie das Modell einen Ausdruck nach einem Swap wiederfindet: an seiner Stelle im Programm und in seinem Kontext. Was der Swap an eine andere Stelle rückt, läuft dort zum ersten Mal. Argumente zeigt [[INCR-18]], Eingefangenes [[INCR-12]].

## Modell

Die Eingänge eines Ausdrucks sind sein Text mit den Literalen darin und der Text jedes Operators, den er aufruft oder als Funktion nennt, auch über andere; dazu der Wert jedes Namens, den er liest und der außerhalb von ihm gebunden ist, und wo ein `prev` auf den Namen zurückblickt, was dessen Zelle hält; und wo darin `(entered?)` steht, woraus es an seinem Ort sein Bit liest, ohne etwas zu schreiben: die Zelle des Kontexts, im Körper eines `every-when` dazu, wie oft der Kontext eingetreten ist ([[ENTER-01]], [[ENTER-08]]). Ändert sich das nicht, ändert sich das Bit nicht.

```python
def inputs(report, node, env, run):
    """The inputs of an expression as they are now."""
    facts, w = facts_of(report.trees), written(node.path)
    out = {'code': [text_of(node)] + [text_of(d) for u, d in operator_names(facts) if any(lies_in(u.path, p) for p in reach(w, facts))]}
    for u in facts.uses:
        name = u.name.split('.')[0]
        if lies_in(u.path, w) and u.binding is not None and not lies_in(u.binding.place, w) and name in env.values:
            cell = (env.places[name], name)
            out[cell + (u.in_prev,)] = value_of(report, run.cells.get(cell, START) if u.in_prev else env.values[name], run)
    if reads_bit(w, facts):
        out['bit'] = bit_at(node, run)
    return out


def reads_bit(path, facts):
    """Does an (entered?) stand where this part computes?"""
    return any(lies_in(n.path, p) for n in facts.notes.get('entered', []) for p in reach(path, facts))


def bit_at(node, run):
    """What (entered?) reads at the place of the node, without writing anything: the cells its bit comes from (ENTER-01,
    ENTER-08)."""
    context = context_of(node, run)
    body = slower(node, context, run)
    return (run.cells.get((context, (ENTRY, body))), entries(context, run)) if body is not None else run.cells.get((context, ENTRY))
```
