---
type: rule
id: DEFOP-18
title: "Das Bit über einen Aufruf in einem eigenen Zweig"
status: proposed
diagnostic: E-REIN-05
decisions:
  - "[[ADR-0042]]"
---
# DEFOP-18 Das Bit über einen Aufruf in einem eigenen Zweig

> Ruft ein Startwert oder ein `defop` einen solchen Operator selbst in einem eigenen Zweig oder Element-Körper auf, ohne `fn` dazwischen, wird das Bit sein Zustand: im Startwert E-REIN-05, im `defop` hat der Operator dann Zustand.

Der erste Satz von Z5 ([[ADR-0042]]). „Ein solcher Operator“ ist einer, der `(entered?)` nur liest, wie `frisch` aus [[DEFOP-17]]; er liest an seiner Aufrufstelle, und in einem eigenen Zweig ist das Bit Zustand des Zweigs (kern 4.4 Nr. 1 und Nr. 5). Für `(entered?)` direkt in einem eigenen Zweig eines Startwerts gilt dasselbe schon ([[ENTER-09]]). Steht ein `fn` dazwischen, gilt [[FN-12]].

Im Startwert verlangt der Satz E-REIN-05 am Aufruf `(frisch)` in Zeile 2:

```fuga finding=E-REIN-05@2
(defop frisch [] -> Bool (entered?))
(let [a (prev a (if true (frisch) false))]
  a)
```

Mit `(entered?)` statt `frisch` ebenso:

```fuga finding=E-REIN-05@1
(let [a (prev a (if true (entered?) false))]
  a)
```

Außerhalb eines eigenen Zweigs darf ein Startwert `frisch` aufrufen. Der Startwert rechnet im ersten Tick auf oberster Ebene, und `frisch` liest dort true:

```fuga clean value=true,true,true
(defop frisch [] -> Bool (entered?))
(let [a (prev a (frisch))]
  a)
```

Im `defop` hat `d` dann Zustand, und ein `fn`, der `d` aufruft, ist E-REIN-01 am Aufruf `(d c)` in Zeile 3 ([[FN-13]]):

```fuga finding=E-REIN-01@3
(defop frisch [] -> Bool (entered?))
(defop d [(c Bool)] -> Bool (if c (frisch) false))
(let [f (fn [c] (d c))]
  (f true))
```

Ebenso, wenn `d` `frisch` im Körper eines `for-each` aufruft, hier am Aufruf `(d)` in Zeile 3:

```fuga finding=E-REIN-01@3
(defop frisch [] -> Bool (entered?))
(defop d [] -> (List Bool) (for-each [x [1 2]] (frisch)))
(let [f (fn [] (d))]
  (f))
```

Darum hat ein rekursiver Operator, der `(entered?)` liest, Zustand, sobald sein rekursiver Aufruf in einem Zweig steht, wie Z5 weiter sagt: Hier ist der Aufruf `(g (- n 1))` in Zeile 1 eine Zelle von `g`, und [[PURE-27]] verlangt E-REKURSION-01 an ihm. Weil `g` damit Zustand hat und an zwei Stellen aufgerufen wird, eine davon in einem Zweig, hält das Modell außerdem an (Kasten `instances`, [[DEFOP-04]]); das Beispiel steht deshalb als Python-Sitzung:

```pycon
>>> facts = gather(read('(defop g [(n Int)] -> Int (+ (if (entered?) 1 0) (if (< n 1) 0 (g (- n 1)))))\n(g 2)'))
>>> own_cells(facts.top[0], facts)
[(1, 'g liest (entered?) in einem eigenen Zweig')]
```

Ebenso in einem Element-Körper: Ruft der Startwert `frisch` im Körper eines `for-each` auf, verlangt der Satz E-REIN-05 am Aufruf `(frisch)` in Zeile 2:

```fuga finding=E-REIN-05@2
(defop frisch [] -> Bool (entered?))
(let [a (prev a (for-each [x [1 2]] (frisch)))]
  a)
```

Ein Operator, der nichts liest, gibt kein Bit, auch in einem eigenen Zweig eines Startwerts. Hier ruft der Startwert `doppelt` im ersten Zweig auf und ergibt 2:

```fuga clean value=2,2,2,2
(defop doppelt [(x Int)] -> Int (* x 2))
(let [a (prev a (if true (doppelt 1) 0))]
  a)
```

## Modell

Ein Aufruf in einem eigenen Zweig oder Element-Körper des `defop` von einem Operator, der an seiner Aufrufstelle liest ([[DEFOP-17]]), ist eine Zelle des `defop` ([[DEFOP-19]]); ein eigener Zweig oder Element-Körper ist einer, in den der Weg vom `defop` zum Aufruf führt ([[FN-12]]), auch der eines `fn` im Körper. Im Startwert meldet der Prüfer E-REIN-05 am Aufruf, in einem eigenen Zweig wie [[ENTER-09]] am `(entered?)` selbst; ob `(entered?)` selbst im Element-Körper eines Startwerts Zustand ist, ist offen ([[NR-57]], [[EACH-14]]), den Aufruf aber nennt der Satz. Hat der aufgerufene Operator Zustand, meldet [[PREV-09]] den Aufruf schon, mit demselben Code.

```python
def bit_of_call(defop, call, callee, facts):
    """Is the call the bit of an own branch or element body of the defop: a call there of an operator that reads (entered?) at its call?"""
    return lies_in(call.path, defop.path) and (branch_between(defop, call, facts) or element_between(defop, call)) and reads_at_call(callee, facts) is not None


def bits_of_calls(defop, facts):
    """Calls in an own branch or element body of the defop of an operator that reads (entered?) at its call: (line, what)."""
    return [(call.line, f"{callee.items[1].text} liest (entered?) in einem {'eigenen Zweig' if branch_between(defop, call, facts) else 'Element-Körper'}")
            for call, callee in operator_calls(facts) if bit_of_call(defop, call, callee, facts)]


@rule('DEFOP-18')
def reading_call_in_branch_of_start(facts):
    prevs = facts.notes.get('prevs', [])
    for call, cell, read, element in derived(facts):
        if read is not None and cell is None:
            yield from once(facts, [p for p in prevs if in_start_of(call.path, p) and (branch_between(p.start, call, facts) or element_between(p.start, call))],
                            call.line, 'E-REIN-05', f'der Startwert hat eigenen Zustand: das Bit eines eigenen Zweigs oder Element-Körpers, über {read}')
```
