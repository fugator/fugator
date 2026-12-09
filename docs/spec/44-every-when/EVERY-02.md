---
type: rule
id: EVERY-02
title: "Wann der Körper läuft"
status: proposed
source: "kern 7 Nr. 9 (E14)"
---
# EVERY-02 Wann der Körper läuft

> Der Körper läuft bei der ersten Aktivierung und in jedem Tick, in dem `c` wahr ist; dazwischen hält der Wert.

Der Wert der Form ist der Wert des Körpers bei seinem letzten Lauf. Einen Startwert braucht sie nicht, weil der Körper beim ersten Mal immer läuft (E14).

Beim ersten Mal läuft der Körper, auch wenn `c` falsch ist. Danach hält die Form diesen Wert:

```fuga clean value=1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when false t))
```

```fuga clean value=1,2,3
(let [t (+ (prev t 0) 1)]
  (every-when true t))
```

`c` wechselt in jedem Tick; der Körper läuft im ersten Tick und in jedem Tick mit `c` wahr, und dazwischen steht der Wert:

```fuga clean value=1,2,2,4,4
(let [t (+ (prev t 0) 1)
      an (not (prev an true))]
  (every-when an t))
```

```fuga clean value=1,1,3,3,5
(let [t (+ (prev t 0) 1)
      an (not (prev an false))]
  (every-when an t))
```

Kurze Pulse zwischen zwei Läufen sind innen nicht sichtbar (E14). Im Beispiel läuft der Körper in den Ticks 1, 2 und 4, und `puls` ist nur im dritten Tick wahr:

```fuga clean value=false,false,false,false,false
(let [t (+ (prev t 0) 1)
      an (not (prev an true))
      puls (= t 3)]
  (every-when an puls))
```

Fällt der Puls auf einen Lauf, sieht ihn der Körper:

```fuga clean value=false,false,false,true,true
(let [t (+ (prev t 0) 1)
      an (not (prev an true))
      puls (= t 4)]
  (every-when an puls))
```

Die Form braucht ihre Bedingung bei jeder Aktivierung, auch bei der ersten, und den Körper nur, wenn er läuft ([[IF-02]]). Im ersten Beispiel ist die Bedingung nicht bestimmt; im zweiten wäre es der Körper ab dem zweiten Tick, aber dann läuft er nicht mehr:

```fuga clean open=library
(every-when (smooth 3) 1)
```

```fuga clean value=1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when false (if (< t 2) t (+ 2147483647 t))))
```

```fuga clean open=signatures
(every-when 1 2)
```

## Modell

Der gehaltene Wert liegt in einer Zelle am Ort der Form; E16 Regel 1 zählt ihn zu den Zellen. Ist die Zelle leer, ist es die erste Aktivierung ([[EVERY-05]]). Löst ein `reset-when` um die Form in diesem Tick aus, hält das Modell an ([[NR-18]]).

```python
@form('every-when')
def eval_every_when(node, env, run):
    condition, body = every_when_parts(node)
    cell = (node.path, None)
    if any(lies_in(node.path, part) for part in run.anew):
        open_question('NR-18', f'every-when in Zeile {node.line} in einem reset-when, das in diesem Tick auslöst')
    runs = truth(evaluate(condition, env, run), 'every-when')
    if not runs and cell in run.cells:
        return run.cells[cell]
    if len(body) > 1:
        not_modelled('effects', f'every-when in Zeile {node.line} mit {len(body)} Ausdrücken im Körper')
    value = evaluate(body[0], env, run)
    run.fresh[cell] = value
    return value
```
