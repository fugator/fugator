---
type: rule
id: RESET-02
title: "Neubeginn"
status: decided
source: "kern 4.3 (E4); der Fall in nativem Code steht als Kasten im Kapitel"
---
# RESET-02 Neubeginn

> In einem Tick mit `c` wahr beginnt aller Zustand im Körper neu, auch in aufgerufenen Operatoren, in den Instanzen eines `for-each` und in nativen Operatoren.

Neu beginnen heißt: Ein `prev`, das in diesem Tick eine Zelle im Körper liest, findet keinen vorigen Wert und gibt seinen Startwert ([[PREV-01]]: "beim ersten Mal und nach einem Reset ist es `start`"). Danach läuft der Zustand von dem aus weiter, was dieser Tick geschrieben hat. Im Körper liegt eine Zelle, wenn der Ort, dem sie gehört ([[PREV-02]]), im Körper liegt.

Ein Zähler, der im dritten Tick neu beginnt:

```fuga clean value=1,2,1,2,3
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (let [n (+ (prev n 0) 1)]
      n)))
```

Ist `c` in jedem Tick wahr, beginnt der Zustand in jedem Tick neu:

```fuga clean value=1,1,1
(reset-when true
  (let [n (+ (prev n 0) 1)]
    n))
```

Auch eine Zelle ohne Namen beginnt neu, wenn ihr `prev` im Körper steht:

```fuga finding=W-ZUSTAND-03@3 value=0,10,0,30
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (prev (* t 10) 0)))
```

"Aller Zustand" ist auch der, der gerade eingefroren ist ([[PREV-03]]). Im nächsten Beispiel läuft der Zweig mit `n` im vierten Tick nicht; trotzdem beginnt `n` neu und zählt im fünften Tick wieder von vorn. Wer nur den Zustand zurücksetzte, der in diesem Tick läuft, bekäme im fünften Tick 3:

```fuga clean value=1,0,2,0,1,0
(let [t (+ (prev t 0) 1)
      an (not (prev an false))]
  (reset-when (= t 4)
    (if an
        (let [n (+ (prev n 0) 1)] n)
        0)))
```

Zustand außerhalb des Körpers läuft weiter, auch der in der Bedingung:

```fuga clean value=1,2,3
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2) t))
```

```fuga clean value=1,1,2,3
(reset-when (let [k (+ (prev k 0) 1)] (= k 2))
  (let [n (+ (prev n 0) 1)]
    n))
```

Ein `prev` im Körper, das auf einen Namen außerhalb zurückblickt, liest eine Zelle außerhalb des Körpers; die erreicht der Neubeginn nicht ([[RESET-04]]).

Auch Zustand in einem aufgerufenen Operator beginnt neu, denn sein Körper liegt an der Aufrufstelle ([[DEFOP-03]]), hier im Körper des `reset-when`:

```fuga clean value=1,2,1,2,3
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (zaehler)))
```

Auch Zustand in den Instanzen eines `for-each` beginnt neu, denn jedes Element hat seinen Ort im `for-each` ([[EACH-12]]), hier im Körper des `reset-when`:

```fuga clean value=[1|2],[2|4],[1|2],[2|4]
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (for-each [p [1 2]]
      (let [n (+ (prev n 0) p)] n))))
```

Den letzten Fall nach "auch", native Operatoren, kann das Modell nicht zeigen; für ihn steht im Kapitel ein Kasten.

## Modell

Im Tick mit `c` wahr sieht der Körper keinen vorigen Wert seiner Zellen, und am Ende des Ticks halten sie nur, was er geschrieben hat (`anew` in [[20-expressions]]). Eine Zelle aus `KEPT` sieht er weiter; das ist nur, ob ein `bypass` überbrückt hat ([[BYPASS-09]]).

```python
KEPT = []                 # functions(cell, run) -> True for a cell in the body that a reset leaves (57-bypass)


@form('reset-when')
def eval_reset_when(node, env, run):
    condition, body = node.items[1], node.items[2:]
    if truth(evaluate(condition, env, run), f'reset-when in Zeile {node.line}'):
        run.anew.extend(e.path for e in body)
        run = Run({cell: v for cell, v in run.cells.items()
                   if not any(lies_in(cell[0], e.path) for e in body) or any(kept(cell, run) for kept in KEPT)},
                  run.fresh, run.anew, run.types, run.effects, run.island, run.slower, run.size)
    return evaluate_body(body, env, run)
```

Der Körper kann mehrere Ausdrücke haben ([[LET-05]]); neu beginnt der Zustand in allen. Hier sendet der erste Ausdruck den Zähler, der zweite gibt den Wert. Die Sitzung rechnet ohne den Prüfer, und im dritten Tick beginnt der Zähler wieder bei 1:

```pycon
>>> run_ticks(read('(let [t (+ (prev t 0) 1)]\n  (reset-when (= t 3)\n    (let [n (+ (prev n 0) 1)] (send n -> p))\n    t))'), 4)
[(1, [('p', 1, 3)]), (2, [('p', 2, 3)]), (3, [('p', 1, 3)]), (4, [('p', 2, 3)])]
```
