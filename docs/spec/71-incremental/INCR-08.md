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

## Modell

Ein Eingang ging hin und zurück, wenn er in einem Tick seit der letzten Auswertung, nach der der Ausdruck lief, neu gerechnet wurde und dort ein anderer war als bei ihr.

```python
def went_back(report, s):
    """Did an input change and come back since the last evaluation after which the expression ran?"""
    tick, inputs = s.anchor[:2]
    return any(value_of(report, report.runs[u].fresh[cell[:2]], report.runs[u]) != was for u in range(tick + 1, report.tick)
               for cell, was in inputs.items() if cell != 'code' and not cell[2] and cell[:2] in report.runs[u].fresh)
```
