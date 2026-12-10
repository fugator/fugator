---
type: rule
id: RESET-02
title: "Neubeginn"
status: proposed
source: "kern 4.3 (E4); die Fälle in `for-each` und nativem Code stehen als Kästen im Kapitel"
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

Ein `prev` im Körper, das auf einen Namen außerhalb zurückblickt, liest eine Zelle außerhalb des Körpers. Ob der Reset es trotzdem erreicht, sagt der Text nicht ([[NR-17]]).

Auch Zustand in einem aufgerufenen Operator beginnt neu, denn sein Körper liegt an der Aufrufstelle ([[DEFOP-03]]), hier im Körper des `reset-when`:

```fuga clean value=1,2,1,2,3
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (zaehler)))
```

Die übrigen Fälle nach "auch", die Instanzen eines `for-each` und native Operatoren, kann das Modell nicht zeigen; für sie stehen im Kapitel zwei Kästen.

## Modell

Im Tick mit `c` wahr sieht der Körper keinen vorigen Wert seiner Zellen, und am Ende des Ticks halten sie nur, was er geschrieben hat (`anew` in [[20-expressions]]).

```python
@form('reset-when')
def eval_reset_when(node, env, run):
    condition, body = node.items[1], node.items[2:]
    if len(body) > 1:
        not_modelled('effects', f'reset-when in Zeile {node.line} mit {len(body)} Ausdrücken im Körper')
    if truth(evaluate(condition, env, run), 'reset-when'):
        run.anew.append(body[0].path)
        run = Run({cell: v for cell, v in run.cells.items() if not lies_in(cell[0], body[0].path)}, run.fresh, run.anew, run.shapes)
    return evaluate(body[0], env, run)


@rule('RESET-02')
def prev_from_outside(facts):
    """Where the model stops: a prev in the body that looks back at a name bound outside it (NR-17)."""
    for node in facts.notes.get('resets', []):
        body = node.items[2:]
        for p in facts.notes.get('prevs', []):
            if not any(lies_in(p.place, part.path) for part in body) or p.target is None or p.target.binding is None:
                continue
            if not any(lies_in(p.target.binding.place, part.path) for part in body):
                open_question('NR-17', f'(prev {p.target.name} …) in Zeile {p.line} blickt aus dem Körper eines reset-when auf einen Namen außerhalb')
    return []
```
