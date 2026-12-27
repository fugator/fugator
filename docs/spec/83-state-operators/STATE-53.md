---
type: rule
id: STATE-53
title: "Hinweis: eine Welle aus den Sekunden der Show"
status: proposed
decisions:
  - "[[ADR-0180]]"
diagnostic: W-HINWEIS-37
---
# STATE-53 Hinweis: eine Welle aus den Sekunden der Show

> Geht die Zahl aus `(seconds t)` einer `ShowTime` in `sin`, `cos`, `tan` oder `fract`, gibt der Prüfer dort den Hinweis `W-HINWEIS-37`, der `cycle` nennt.

Satz N6, die Antwort A auf Karte 2 ([[ADR-0180]]). `(seconds now)` ist eine `Float` mit rund sieben Stellen: Nach einem Tag hat sie Schritte von 8 Millisekunden, nach gut drei Tagen von 31, nach gut sechs von 62, und das Bild ruckelt. `cycle` rechnet auf der ganzen Zahl der Zeit und bleibt genau ([[TIME-12]]):

```fuga finding=W-HINWEIS-37@1
(sin (seconds now))
```

```fuga clean value=0.0,0.10452847182750702
(sin (* tau (cycle now (seconds 1.0))))
```

```fuga finding=W-HINWEIS-37@1
(cos (* 0.2 (seconds now)))
```

```fuga finding=W-HINWEIS-37@1
(tan (seconds now))
```

```fuga finding=W-HINWEIS-37@1
(fract (/ (seconds now) 8.0))
```

Je Stelle einmal, auch in einem GPU-Körper:

```fuga finding=W-HINWEIS-37@3,W-HINWEIS-37@4 size=2x1
(let [t (seconds now)]
  (generate (rel 1.0) (fn [p]
    (+ (sin (+ p.uv.x t t))
       (cos t)))))
```

Eine Zeit mit eigenem Tempo ist auch ein Zeitpunkt der Show ([[STATE-48]]):

```fuga finding=W-HINWEIS-37@1
(sin (seconds (time-scaled 2.0)))
```

```fuga finding=W-HINWEIS-37@1
(sin (seconds (+ now (seconds 1.0))))
```

Eine Spanne ist keiner; sie ist meist kurz:

```fuga clean
(sin (seconds (since-enter)))
```

```fuga clean
(let [an (every-when (pulse-every 60) now)]
  (sin (seconds (- now an))))
```

Wo sich nichts wiederholt, sagt der Prüfer nichts. `mod` nimmt nur ganze Zahlen ([[NUM-14]]); dort kommt die Zeit gerundet an und ruckelt nicht:

```fuga clean
(+ 0.1 (seconds now))
```

```fuga clean value=0,0
(mod (floor-int (seconds now)) 4)
```

Ein eigener Operator desselben Namens ist nicht der der Bibliothek ([[DEFOP-08]]):

```fuga clean
(defop fract [(x Float)] -> Float (* 2.0 x))
(fract (seconds now))
```

## Modell

```python
WAVES = ('sin', 'cos', 'tan', 'fract')      # what repeats and takes a Float


@rule('STATE-53')
def coarse_waves(facts):
    for node in dict.fromkeys(node for node, k in show_seconds(facts) if built_in(node, facts) in WAVES):
        yield Finding('W-HINWEIS-37', node.line, f'{node.items[0].text} aus den Sekunden der Show: Die Zahl wird nach Tagen grob, und es ruckelt; '
                                                 '(cycle now (seconds d)) bleibt genau')
```
