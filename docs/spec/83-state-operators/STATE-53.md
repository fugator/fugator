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

> Geht die Zahl aus `(seconds t)` einer `ShowTime` in `sin`, `cos`, `tan`, `fract` oder `mod`, gibt der Prüfer dort den Hinweis `W-HINWEIS-37`, der `cycle` nennt.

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

Bei `mod` kommt die Zahl gerundet an ([[STATE-52]]). Auch dort wird sie grob: Nach einer Woche liegen zwei Schläge, die 29 Ticks auseinander sein sollen, 26 bis 30 auseinander. Aus dem Viererkreis gezählt bleiben sie genau:

```fuga finding=W-HINWEIS-37@1
(mod (floor-int (* 2.0 (seconds now))) 4)
```

```fuga clean value=0,2,0
(floor-int (* 4.0 (cycle (time-scaled 120.0) (seconds 4.0))))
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

Der Hinweis nennt die Zeit, die dasteht, damit das Tempo erhalten bleibt:

```pycon
>>> [f.text.split('; ')[1] for f in coarse_waves(gather(read('(sin (seconds (time-scaled 2.0)))\n(sin (seconds now))')))]
['(cycle (time-scaled 2.0) (seconds d)) bleibt genau', '(cycle now (seconds d)) bleibt genau']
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

Wo sich nichts wiederholt, sagt der Prüfer nichts:

```fuga clean
(+ 0.1 (seconds now))
```

Ein eigener Operator desselben Namens ist nicht der der Bibliothek ([[DEFOP-08]]):

```fuga clean
(defop fract [(x Float)] -> Float (* 2.0 x))
(fract (seconds now))
```

## Modell

```python
WAVES = ('sin', 'cos', 'tan', 'fract', 'mod')      # what repeats


@rule('STATE-53')
def coarse_waves(facts):
    for node, time in {node: text_of(time) for node, k, calls, time in show_seconds(facts) if built_in(node, facts) in WAVES}.items():
        yield Finding('W-HINWEIS-37', node.line, f'{node.items[0].text} aus den Sekunden der Show: Die Zahl wird nach Tagen grob, und es ruckelt; '
                                                 f'(cycle {time} (seconds d)) bleibt genau')
```
