---
type: rule
id: STEP-10
title: "Im Takt der Zeit"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`wait_on` in [[STEP-09]], `go_together` in [[STEP-26]]"
---
# STEP-10 Im Takt der Zeit

> Endet ein Warteschritt durch seine Zeit, beginnt der nächste an dem Zeitpunkt, an dem sie abläuft, höchstens ein `tick-dt` vor dem Tick; nach einem `together` ist es der späteste Zeitpunkt, an dem ein Teil endet.

S10 des Pakets ([[ADR-0134]], P1). So hält ein Ablauf über viele Warteschritte den Takt: 0.125 Sekunden sind siebeneinhalb Bilder, und er blitzt abwechselnd nach sieben und nach acht, 480-mal je Minute. Zählte jeder Warteschritt ab seinem Bild, blitzte er alle acht Bilder, 450-mal:

```pycon
>>> def ticks_mit(text, ticks=40):
...     return [k for k, (wert, wirkungen) in enumerate(run_ticks(read(text), ticks)) if wirkungen]
>>> ticks_mit('(sequence (repeat (send 1 -> p) (wait 0.125)))')
[0, 7, 15, 22, 30, 37]
>>> ticks_mit('(sequence (repeat (send 1 -> p) (wait 0.2)))')
[0, 12, 24, 36]
```

Auch ein Zeitpunkt, der erst nach dem Tick kommt, zählt: In Tick 7 fehlt noch ein halbes Bild, und das nächste Warten beginnt erst dann.

Nach einem `together` zählt der Teil, dessen Zeit zuletzt abläuft, gleich an welcher Stelle er steht:

```pycon
>>> def ticks_mit(text, ticks=40):
...     return [k for k, (wert, wirkungen) in enumerate(run_ticks(read(text), ticks)) if wirkungen]
>>> ticks_mit('(sequence (repeat (send 1 -> p) (together (wait 0.125) (wait 0.05))))')
[0, 7, 15, 22, 30, 37]
>>> ticks_mit('(sequence (repeat (send 1 -> p) (together (wait 0.12) (wait 0.125))))')
[0, 7, 15, 22, 30, 37]
```

Das gilt auch, wo der Teil, dessen Zeit zuletzt abläuft, in einem früheren Tick geendet hat als der andere. Hier endet der erste in Tick 7, seine Zeit läuft aber erst ein halbes Bild danach ab; der zweite endet in Tick 8, mit einer Zeit, die in Tick 7 ablief. 0.04 Sekunden sind 2,4 Bilder, und 7,5 und 2,4 gibt 9,9, also Tick 10; mit 0.045 Sekunden sind es 10,2, auch Tick 10:

```pycon
>>> def ticks_mit(text, ticks=40):
...     return [k for k, (wert, wirkungen) in enumerate(run_ticks(read(text), ticks)) if wirkungen]
>>> ticks_mit('(sequence (together (wait 0.125) (do (wait 0.11) (wait 0.0))) (send 1 -> p) (wait 0.04) (send 2 -> p))')
[8, 10]
>>> ticks_mit('(sequence (together (wait 0.125) (do (wait 0.11) (wait 0.0))) (send 1 -> p) (wait 0.045) (send 2 -> p))')
[8, 10]
```

Endet ein Warteschritt durch sein `c`, beginnt der nächste mit dem Tick. Hier endet der erste in Tick 2, und 0.026 Sekunden sind gut anderthalb Bilder, also zwei; ein Rest zählt nicht mit:

```fuga clean effects=-,-,-,-,1->p
(let [n (+ (prev n -1) 1)]
  (sequence (stay (nothing) :for 0.05 :until (= n 2)) (wait 0.026) (send 1 -> p)))
```

Mehr als ein `tick-dt` holt er nicht auf. Hier fällt die Zeit in Tick 5 auf 0 ([[STEP-11]]), also ist sie vor fünf Bildern abgelaufen; das nächste Warten von 0.05 Sekunden beginnt ein Bild vor Tick 5 und endet in Tick 7, nicht sofort:

```fuga clean effects=-,-,-,-,-,1->p,-,2->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait (if (< n 5) 1.0 0.0)) (send 1 -> p) (wait 0.05) (send 2 -> p)))
```

Ein Ablauf beginnt mit seinem ersten Tick, und nach einem `c` beginnt der nächste Schritt genau mit dem Tick, ohne Rest:

```pycon
>>> trees, cells = read('(sequence (wait-for true) (stay 1))'), {}
>>> for k in range(3):
...     wert, cells, wirkungen = tick(trees, cells)
...     print([seit for (stelle, name), seit in cells.items() if name == STANDS])
[0]
[0]
[4233600000]
```
