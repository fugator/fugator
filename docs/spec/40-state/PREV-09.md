---
type: rule
id: PREV-09
title: "Kein Operator mit Zustand im Startwert"
status: proposed
diagnostic: E-REIN-05
decisions:
  - "[[ADR-0042]]"
---
# PREV-09 Kein Operator mit Zustand im Startwert

> Ein Startwert, der einen Operator mit Zustand aufruft, ist E-REIN-05: `(let [a (+ (prev a (zaehler)) 1)] a)`.

Der erste Satz von Z8 ([[ADR-0042]]); der zweite sagt, dass die Regel neben [[PREV-06]] steht. `kern.md` 4.2 Nr. 1 sagt: „Quellen sind erlaubt, Operatoren mit Zustand nicht (E6).“ Der Code ist der von [[PREV-06]], denn ein Code gilt je Stelle ([[PREV-10]]), und der Befund steht am Aufruf ([[PURE-10]]).

Mit `(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))` verlangt der Satz hier E-REIN-05 am Aufruf `(zaehler)` in Zeile 2:

```fuga finding=E-REIN-05@2
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [a (+ (prev a (zaehler)) 1)]
  a)
```

Einen Operator ohne Zustand darf ein Startwert aufrufen, und das Modell rechnet ihn:

```fuga clean value=2,3,4,5
(defop d [(c Bool)] -> Int (if c 1 2))
(let [a (+ (prev a (d true)) 1)]
  a)
```

Auch durch einen anderen Operator hindurch, hier am Aufruf `(stufe)` in Zeile 3, und in einem Zweig des Startwerts, der nie läuft ([[PURE-07]]):

```fuga finding=E-REIN-05@3
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop stufe [] -> Int (* 2 (zaehler)))
(let [a (prev a (if false (stufe) 0))]
  a)
```

Liest der Operator `(entered?)` im Körper eines `for-each`, ist offen, ob das Bit des Elements Zustand ist ([[NR-57]]), und das Modell hält an:

```fuga clean open=NR-57
(defop neu [] -> (List Bool) (for-each [x [1 2]] (entered?)))
(let [a (prev a (neu))]
  a)
```

## Modell

Ob ein Operator Zustand hat, leitet der Prüfer in [[52-defop]] ab ([[DEFOP-19]]) und gibt es mit dem Weg zur Zelle an jedem Aufruf weiter (`DERIVED` in [[20-expressions]]). Der Befund steht am Aufruf und nennt den Weg ([[PURE-10]]). Hätte der Operator Zustand nur über ein `(entered?)`, das das Bit eines Elements liest, ist offen, ob er Zustand hat ([[NR-57]]), und der Prüfer hält am Aufruf an.

```python
@rule('PREV-09')
def stateful_call_in_start(facts):
    prevs = facts.notes.get('prevs', [])
    for call, cell, read, element in derived(facts):
        starts = [p for p in prevs if in_start_of(call.path, p)]
        if cell is not None:
            yield from per_place(facts, starts, call.line, 'E-REIN-05', f'der Startwert ruft einen Operator mit Zustand auf: {cell}')
        elif element is not None and starts:
            leave_open(facts, 'NR-57', f'ob der Operator, den der Startwert in Zeile {call.line} aufruft, Zustand hat: {element}')
    for node, what in library_cells(facts):
        yield from per_place(facts, [p for p in prevs if in_start_of(node.path, p)], node.line, 'E-REIN-05',
                             f'der Startwert hat eigenen Zustand: {what}')
```
