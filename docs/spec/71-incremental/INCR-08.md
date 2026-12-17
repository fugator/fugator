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

## Modell

Ein Eingang ging hin und zurück, wenn er in einem Tick seit der letzten Auswertung, nach der der Ausdruck lief, neu gerechnet wurde und dort ein anderer war als bei ihr. Was ein `port`, ein `control`, ein `stored` oder `(entered?)` liest, rechnet das Programm nicht; es geht nur hin, wo es gelesen wird.

```python
def went_back(report, s):
    """Did an input change and come back since the last evaluation after which the expression ran?"""
    tick, inputs = s.anchor[:2]
    was = report.runs[tick]
    return any(value_of(report, report.runs[u].fresh[cell[:2]], report.runs[u]) != value_of(report, was.fresh[cell[:2]], was)
               for u in range(tick + 1, report.tick) for cell in inputs
               if len(cell) == 3 and not cell[2] and cell[:2] in report.runs[u].fresh and cell[:2] in was.fresh)
```

Bei einem Aufruf eines Operators sind die Argumente Eingänge ([[INCR-18]]); ihr Wert allein zeigt nicht, ob ein Name darin hin und zurück ging, während der Aufruf nicht gebraucht wurde. Ein Name in den Argumenten, den kein `prev` liest, liest die Zelle der innersten Ausprägung um den Aufruf, die in diesem Tick unter dem Namen etwas gerechnet hat: Die Bindung, die der Name meint, umgibt ihn. Ob diese Zelle hin und zurück ging, fragt `went_back` wie bei jedem anderen Ausdruck; ob der Aufruf läuft, entscheiden die Argumente selbst, deshalb zählt die Zelle dafür nur, ob sie da ist:

```python
def named(report, call, run):
    """The cells of the names that the arguments of a call read and that are bound outside it, computed in this tick;
    went_back looks at their values."""
    facts, w, out = facts_of(report.trees), written(call.path), {}
    for u in facts.uses:
        name = u.name.split('.')[0]
        if lies_in(u.path, w) and u.binding is not None and not lies_in(u.binding.place, w) and not u.in_prev:
            around = [call.path[:i] for i in range(len(call.path)) if (call.path[:i], name) in run.fresh]
            if around:
                out[(around[-1], name, False)] = None
    return out
```
