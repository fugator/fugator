---
type: rule
id: INCR-08
title: "Hin und zurück darf neu rechnen"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 14"
---
# INCR-08 Hin und zurück darf neu rechnen

> Ging ein Eingang hin und zurück, darf die Runtime neu rechnen.

Der dritte Satz von kern 7 Nr. 14, wörtlich ([[ADR-0085]]). In Tick 2 braucht niemand `xs`, aber `main` braucht `k`, und `k` wird 2; in Tick 3 ist `k` wieder 1, wie bei der letzten Auswertung des `for-each`:

```fuga clean value=6,2,6,6
(let [n  (+ (prev n 0) 1)
      k  (if (= n 2) 2 1)
      xs (for-each [i [1 2 3]] (* i k))]
  (if (= n 2) k (fold 0 xs (fn [a x] (+ a x)))))
```

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       k  (if (= n 2) 2 1)
...       xs (for-each [i [1 2 3]] (* i k))]
...   (if (= n 2) k (fold 0 xs (fn [a x] (+ a x)))))''')
L - D D  (for-each [i [1 2 3]] (* i k))
L - S S  [1 2 3]
L - S S  (fold 0 xs (fn [a x] (+ a x)))
```

In Tick 4 bleibt der `for-each` bei D: Stand er in Tick 3, ist seine letzte Auswertung die aus Tick 1, und seitdem ging `k` hin und zurück. Der `fold` steht in Tick 3 so oder so: Läuft der `for-each`, ist sein Ergebnis bitweise dasselbe wie in Tick 1. Bräuchte `main` in Tick 2 `k` nicht, würde `k` dort nicht gerechnet, hätte sich nie geändert, und der `for-each` stünde in Tick 3:

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       k  (if (= n 2) 2 1)
...       xs (for-each [i [1 2 3]] (* i k))]
...   (if (= n 2) 0 (fold 0 xs (fn [a x] (+ a x)))))''')
L - S S  (for-each [i [1 2 3]] (* i k))
L - S S  [1 2 3]
L - S S  (fold 0 xs (fn [a x] (+ a x)))
```

Ebenso bei einem Aufruf eines Operators, dessen Argument `k` liest: In Tick 3 ist das Argument dasselbe wie in Tick 1, aber `k` ging hin und zurück:

```fuga clean value=3,5,3,3
(defop summe [(k Int)] -> Int (count (range k)))
(let [n (+ (prev n 0) 1)
      k (if (= n 2) 5 3)]
  (if (= n 2) k (summe k)))
```

```pycon
>>> report('''(defop summe [(k Int)] -> Int (count (range k)))
... (let [n (+ (prev n 0) 1)
...       k (if (= n 2) 5 3)]
...   (if (= n 2) k (summe k)))''')
L - S S  (count (range k))  (im Aufruf (summe k))
L - S S  (range k)  (im Aufruf (summe k))
L - D D  (summe k)
```

Läuft der Aufruf in Tick 3, sind die Eingänge in seinem Körper, seine Parameter, dieselben wie in Tick 1; dort steht, was nicht klein ist.

Hin und zurück muss der Eingang gehen: `n` ändert sich in jedem Tick und kommt nicht zurück, und das Argument `(* 0 n)` bleibt 0. Der Aufruf steht in Tick 3:

```fuga clean value=0,0,0,0
(defop summe [(k Int)] -> Int (count (range k)))
(let [n (+ (prev n 0) 1)]
  (if (= n 2) 0 (summe (* 0 n))))
```

```pycon
>>> report('''(defop summe [(k Int)] -> Int (count (range k)))
... (let [n (+ (prev n 0) 1)]
...   (if (= n 2) 0 (summe (* 0 n))))''')
L - S S  (count (range k))  (im Aufruf (summe (* 0 n)))
L - S S  (range k)  (im Aufruf (summe (* 0 n)))
L - S S  (summe (* 0 n))
```

Welcher Eingang hin und zurück ging, sagt die Bindung, die der Name meint. `(summe k)` liest das äußere `k`, denn das innere kommt im selben `let` erst später ([[LET-06]]); das äußere bleibt 3, auch wenn das innere in Tick 2 auf 5 geht:

```fuga clean value=6,5,6,6
(defop summe [(k Int)] -> Int (count (range k)))
(let [n (+ (prev n 0) 1)
      k 3]
  (let [j (summe k)
        k (if (= n 2) 5 3)]
    (if (= n 2) k (+ k j))))
```

```pycon
>>> report('''(defop summe [(k Int)] -> Int (count (range k)))
... (let [n (+ (prev n 0) 1)
...       k 3]
...   (let [j (summe k)
...         k (if (= n 2) 5 3)]
...     (if (= n 2) k (+ k j))))''')
L - S S  (count (range k))  (im Aufruf (summe k))
L - S S  (range k)  (im Aufruf (summe k))
L - S S  (summe k)
```

## Modell

Ein Eingang ging hin und zurück, wenn ein Name, den der Ausdruck liest und der außerhalb von ihm gebunden ist, in einem Tick seit der letzten Auswertung, nach der der Ausdruck lief, einen anderen Wert hatte als bei ihr und jetzt wieder denselben hat. Es zählen nur die Ticks, in denen niemand den Ausdruck brauchte: Wo er gebraucht wurde und nicht lief, waren seine Eingänge dieselben. Bei einem Aufruf eines Operators sind die Argumente die Eingänge ([[INCR-18]]); wo niemand den Aufruf brauchte, rechnete niemand sie, und es zählen die Namen, die sie lesen. Welche Zelle ein Name liest, sagt die Bindung, die er meint: die Form, die ihn bindet, so wie sie um den Ausdruck rechnet; nach einem Swap zählt, was die Zelle der alten Fassung hielt, die der Swap ihr zuordnet (`given` in [[71-incremental]]). Was ein `port`, ein `control`, ein `stored` oder `(entered?)` liest, rechnet das Programm nicht; es geht nur hin, wo es gelesen wird.

```python
def went_back(report, s):
    """Did a name that the expression reads change and come back since the last evaluation after which it ran, in a
    tick in which no one needed it?"""
    tick, now = s.anchor[0], held_in(report, report.run)
    was = report.given.get(tick, now)
    return any(c in was and now.get(c) == was[c] and report.given[u].get(c, was[c]) != was[c]
               for u in range(tick + 1, report.tick) if u not in s.letters for c in read_cells(report.trees, s.node.path))


def read_cells(trees, path):
    """The cells of the names that the expression at this place reads, not through prev, and that are bound outside
    it: the place of the form that binds the name around the expression, and the name."""
    facts, w, out = facts_of(trees), written(path), []
    for u in facts.uses:
        if lies_in(u.path, w) and u.binding is not None and not lies_in(u.binding.place, w) and not u.in_prev:
            around = [path[:i] for i in range(len(path)) if written(path[:i]) == u.binding.place]
            out += [(around[-1], u.name.split('.')[0])] if around else []
    return out


def held_in(report, run):
    """What the cells of names hold in this tick, as far as it computed them."""
    return {c: value_of(report, v, run) for c, v in run.fresh.items() if isinstance(c[1], str)}
```
