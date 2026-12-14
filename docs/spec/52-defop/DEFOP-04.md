---
type: rule
id: DEFOP-04
title: "Im Zweig aufgerufen"
status: proposed
source: "kern 4.1 Nr. 6 (E1, E5)"
---
# DEFOP-04 Im Zweig aufgerufen

> Das gilt für alles, was in einem Zweig definiert ist, auch für dort aufgerufene Operatoren mit Zustand.

"Das" ist der Satz davor, [[PREV-03]]: Zustand läuft nur, wenn sein Kontext aktiv ist, sonst friert er ein. Ein Operator mit Zustand, der in einem Zweig aufgerufen wird, zählt nur in den Ticks, in denen der Zweig läuft; dazwischen steht sein Zähler:

```fuga clean value=1,0,2,0,3
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [an (not (prev an false))]
  (if an (zaehler) 0))
```

Liefe sein Zustand weiter, während der Zweig ruht, gäbe der dritte Tick 3 statt 2.

"Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt" (kern 4.5 Nr. 5; im Fehlerkorpus `W-ZUSTAND-01`). Die Warnung gibt das Modell nicht; es hält an (Kasten `instances` in [[52-defop]]):

```fuga clean open=instances
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [an (not (prev an false))]
  (if an (zaehler) (zaehler)))
```

Ohne Zustand gibt es nichts zu warnen, und das Modell rechnet:

```fuga clean value=2,4,2
(defop doppelt [(x Int)] -> Int (* x 2))
(let [an (not (prev an false))]
  (if an (doppelt 1) (doppelt 2)))
```

Ebenso, wenn der Operator `(entered?)` nur liest ([[DEFOP-17]]): Jeder Aufruf liest das Bit seines Zweigs, und jeder Zweig tritt bei jedem Lauf neu ein:

```fuga clean value=true,true,true
(defop frisch [] -> Bool (entered?))
(let [an (not (prev an false))]
  (if an (frisch) (frisch)))
```

Liest der Operator `(entered?)` im Körper eines `for-each`, ist offen, ob das Bit des Elements Zustand ist ([[NR-57]]), also auch, ob `check` hier warnt. Das Modell hält an:

```fuga clean open=NR-57
(defop neu [] -> (List Bool) (for-each [x [1 2]] (entered?)))
(let [an (not (prev an false))]
  (if an (neu) (neu)))
```

## Modell

Dass der Zustand einfriert, folgt aus [[DEFOP-03]] und [[IF-02]]: Die Instanz liegt an der Aufrufstelle im Zweig, und ein Zweig, der nicht läuft, schreibt nichts. Eigener Code ist nur die Stelle, an der das Modell anhält: wo ein Operator Zustand hat ([[DEFOP-19]]), an mehr als einer Stelle aufgerufen wird und eine davon in einem Zweig steht. Hätte er Zustand nur über das Bit eines Elements, hält es an [[NR-57]] an.

```python
@rule('DEFOP-04')
def several_branches(facts):
    """Where the model stops: a defop that has state, called at several places, one of them in a branch."""
    calls = operator_calls(facts)
    for call, defop in calls:
        sites = [c for c, d in calls if d is defop]
        if len(sites) > 1 and any(branch_between(facts.top[c.path[0]], c, facts) for c in sites):
            if way_to_cell(defop, facts) is not None:
                not_modelled('instances', f'{defop.items[1].text} hat Zustand und wird an {len(sites)} Stellen aufgerufen, eine davon in einem Zweig')
            element = way_to_element_bit(defop, facts)
            if element is not None:
                open_question('NR-57', f'ob {defop.items[1].text} Zustand hat, der an {len(sites)} Stellen aufgerufen wird: {element}')
    return []
```
