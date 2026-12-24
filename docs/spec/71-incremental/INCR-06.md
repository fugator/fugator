---
type: rule
id: INCR-06
title: "Ein reiner Ausdruck bleibt stehen"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 14"
---
# INCR-06 Ein reiner Ausdruck bleibt stehen

> Ein reiner Ausdruck wird nicht neu gerechnet, solange sich seit seiner letzten Auswertung keiner seiner Eingänge geändert hat; sein Wert bleibt stehen.

Der erste Satz von kern 7 Nr. 14, wörtlich ([[ADR-0085]]). Was an Literalen hängt, läuft einmal und steht danach; eine Liste als Literal ist ein Ausdruck, mit den Listen, die als Literal in ihr stehen; was sonst in ihr steht und nicht klein ist, ist ein Ausdruck für sich (P8):

```fuga clean value=12,12,12,12
(let [xs (for-each [i [1 2 3]] (* i 2))]
  (fold 0 xs (fn [a x] (+ a x))))
```

```pycon
>>> report('''(let [xs (for-each [i [1 2 3]] (* i 2))]
...   (fold 0 xs (fn [a x] (+ a x))))''')
L S S S  (for-each [i [1 2 3]] (* i 2))
L S S S  [1 2 3]
L S S S  (fold 0 xs (fn [a x] (+ a x)))
>>> report('(count [[1 2] [3]])')
L S S S  (count [[1 2] [3]])
L S S S  [[1 2] [3]]
>>> report('(count [[1] (count [2]) [3]])')
L S S S  (count [[1] (count [2]) [3]])
L S S S  [[1] (count [2]) [3]]
L S S S  (count [2])
L S S S  [2]
```

Ändert sich ein Eingang in jedem Tick, läuft er in jedem Tick:

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       xs (for-each [i [1 2 3]] (* i n))]
...   (fold 0 xs (fn [a x] (+ a x))))''')
L L L L  (for-each [i [1 2 3]] (* i n))
L S S S  [1 2 3]
L L L L  (fold 0 xs (fn [a x] (+ a x)))
```

Im Körper eines `every-when` gilt der Satz wie überall: Der Körper läuft nur in den Ticks, in denen er läuft ([[EVERY-02]]), und läuft er, steht, was sich seit seiner letzten Auswertung nicht geändert hat (P10). Der Körper läuft in Tick 1 und in Tick 3:

```fuga clean value=6,6,6,6
(let [n (+ (prev n 0) 1)]
  (every-when (= n 3) (fold 0 [1 2 3] (fn [a x] (+ a x)))))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)]
...   (every-when (= n 3) (fold 0 [1 2 3] (fn [a x] (+ a x)))))''')
L - S -  (fold 0 [1 2 3] (fn [a x] (+ a x)))
L - S -  [1 2 3]
```

Rein ist ein Ausdruck ohne Zustand ([[PURE-01]]). Entsteht in ihm eine Zelle, auch ein Kontext mit seinem Bit, oder steht in ihm eine Wirkung, läuft er mit seinem Kontext in jedem Tick ([[INCR-23]], [[EFFECT-09]]), hier der `for-each`, dessen Elemente das Bit lesen:

```pycon
>>> report('(count (for-each [x [1 2]] (entered?)))')
L L L L  (count (for-each [x [1 2]] (entered?)))
L L L L  (for-each [x [1 2]] (entered?))
L S S S  [1 2]
```

Ebenso ein Zweig, der im Körper eines Operators entsteht, den der Ausdruck aufruft; das Bit eines Kontexts außerhalb ist dagegen ein Eingang ([[INCR-09]]):

```pycon
>>> report('(defop g [] -> Int (if true (if (entered?) 1 2) 3))\n(count [(g)])')
L L L L  (count [(g)])
L L L L  [(g)]
```

Hinter `:key` rechnet ein Ausdruck in einem Tick für jedes Element ([[EACH-12]]). Im ersten Tick läuft die Liste hier für das erste Element und steht für das zweite; im Bericht gilt das stärkere Zeichen:

```pycon
>>> report('(for-each [x [5 6] :key (+ x (count [1 2]))] x)')
L S S S  (for-each [x [5 6] :key (+ x (count [1 2]))] x)
L S S S  [5 6]
L S S S  (count [1 2])
L S S S  [1 2]
```

## Modell

Der Bericht gibt einem Ausdruck in jedem Tick, in dem er gebraucht wird, ein Zeichen. Rechnet er in einem Tick mehrmals, wie hinter `:key` für jedes Element ([[EACH-12]]), gilt das stärkste: `L` vor `D` vor `S` (`occurrence` in [[71-incremental]]). Er läuft, wenn er zum ersten Mal gebraucht wird ([[INCR-02]]), wenn sich ein Eingang seit der Auswertung geändert hat, nach der er zuletzt lief, oder wenn er nicht rein ist; sonst steht er, oder er darf laufen ([[INCR-08]], [[INCR-22]]).

```python
def letter(report, s, node, run, inputs):
    """The letter of an expression in this tick: L, S or D."""
    if rooted(written(node.path), facts_of(report.trees), report.trees) or s.anchor is None or inputs != s.anchor[1]:
        s.letters[report.tick], s.anchor = 'L', (report.tick, inputs, False)
        return
    s.anchor = s.anchor[:2] + (s.anchor[2] or went_back(report, s),)
    s.letters[report.tick] = 'D' if s.anchor[2] or freed(report, node, run) else 'S'
```
