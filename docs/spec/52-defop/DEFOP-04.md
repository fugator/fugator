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

## Modell

Dass der Zustand einfriert, folgt aus [[DEFOP-03]] und [[IF-02]]: Die Instanz liegt an der Aufrufstelle im Zweig, und ein Zweig, der nicht läuft, schreibt nichts. Eigener Code ist nur die Stelle, an der das Modell anhält. Ob ein Operator Zustand hat, leitet es nicht ab ([[DEFOP-03]]); es hält an, wo `prev`, `every-when` oder `(entered?)` in seinem Körper steht, er an mehr als einer Stelle aufgerufen wird und eine davon in einem Zweig steht.

```python
@rule('DEFOP-04')
def several_branches(facts):
    """Where the model stops: a defop that can have state, called at several places, one of them in a branch."""
    calls = operator_calls(facts)
    for call, defop in calls:
        sites = [c for c, d in calls if d is defop]
        if len(sites) > 1 and in_body(defop, state_places(facts), facts) and any(branch_between(facts.top[c.path[0]], c, facts) for c in sites):
            not_modelled('instances', f'{defop.items[1].text} kann Zustand haben und wird an {len(sites)} Stellen aufgerufen, eine davon in einem Zweig')
    return []
```
