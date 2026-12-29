---
type: rule
id: LAG-26
title: "Der Bildtakt ändert sich"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-26 Der Bildtakt ändert sich

> Ändert sich der Bildtakt im Lauf, liegt der nächste Tick eine Periode des neuen Takts nach dem vorigen.

Satz B6 ([[ADR-0181]]). Wer ein Fenster von einem Schirm auf den anderen zieht, verliert keinen Tick; gezählt wird von dort an weiter. `tick-dt` ist auch hier die Zeit seit dem vorigen Tick ([[ISLAND-27]]). Gezeigt sind Hundertzwanzigstel. Die Änderung kommt in Tick 4 von `show`, zusammen mit einem Tick von `main`, der noch zum alten Takt gehört:

```fuga finding=W-KOSTEN-02@4 value=[0|2|1],[2|2|2],[4|2|3],[8|4|4],[12|4|5]
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(let [n (+ (prev n 0) 1)]
  [(round-int (* 120.0 (seconds now))) (round-int (* 120.0 (seconds tick-dt))) n])
;; @ 0 wand :shows 60
;; @ 4 wand :shows 30
```

Kommt sie zwischen zwei Ticks, zählt der neue Takt trotzdem ab dem vorigen Tick. Liegt eine neue Periode danach schon in der Vergangenheit, beginnt der Tick sofort:

```fuga clean value=0,4,6,8
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
;; @ 0 wand :shows 30
;; @ 5 wand :shows 60
```

Dass er sofort beginnt, sieht man an der Sendezeit, die im Bildtakt der Beginn ist ([[ISLAND-24]]). Der dritte Tick von `bild` läge hier bei 6 von 120, die Änderung kommt bei 7; `welt` liest darum in ihrem Tick 7 noch die 2 und erst in Tick 8 die 3:

```pycon
>>> island_values("""(Venue Foyer (Output wand :display 1))
... (defisland bild :tick :display :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) 1)] (send n -> n)))
... (defisland welt :tick 120 :out [(m Int :init 0)] (let [m (port bild n)] (send m -> m) m))
... (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
... ;; @ 0 wand :shows 30
... ;; @ 7 wand :shows 60""", 'welt', 11)
[0, 1, 1, 1, 1, 2, 2, 2, 3, 4, 4]
```

Bevor die Änderung kommt, weiß niemand von ihr. Im ersten Tick gilt darum die Periode, die der Schirm dann hat ([[ISLAND-29]]):

```fuga clean value=30,60,60
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int tick-rate)
;; @ 0 wand :shows 30
;; @ 2 wand :shows 60
```

Das gilt auch nach einem Stillstand ([[LAG-27]]). Hier endet einer bei 9,5 Hundertzwanzigsteln. Fällig sind da die Ticks bei 4 und bei 8, und `main` rechnet den bei 8 ([[LAG-08]]). Erst bei 10 kommt die Änderung; dann sind die Ticks bei 9 und bei 10 zugleich fällig, und sie rechnet den bei 10:

```fuga clean value=0,8,10,11
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
;; @ 0 wand :shows 30
;; @ 2 :stands 0.0625
;; @ 10 wand :shows 120
```

Auch ein Swap kann `:rate` ändern. Die alte Fassung rechnet vor ihm, die neue ab ihm ([[LAG-12]]):

```fuga clean value=0,2,4,8,12
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
;; === swap 3
(Venue Foyer (Output wand :display 1 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
```

Nach dem Swap in einen schnelleren Takt liegen die ersten neuen Bilder noch vor ihm; die rechnet niemand. Der Swap käme hier bei 12 Hundertzwanzigsteln, und das vorige Bild lag bei 8:

```fuga clean value=0,4,8,12,14
(Venue Foyer (Output wand :display 1 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
;; === swap 3
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
```

Ein Swap ändert nichts an einem Takt, der schon gilt. Der Schirm zeigt ab Tick 4 von `show` 30 Bilder, und der Swap kommt danach:

```fuga clean value=0,2,4,8,12,16
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 120.0 (seconds now)))
;; @ 4 wand :shows 30
;; === swap 4
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 1.0 1.0 1.0))))
(round-int (* 120.0 (seconds now)))
```

## Modell

Die Uhr für den Bildtakt entsteht, wenn eine Fassung beginnt, und mit jeder Zeile des Drehbuchs, die von einem Schirm spricht ([[LAG-28]]). Was sich vor der Fassung änderte, bleibt an ihr stehen, denn die Ticks davor lagen, wo sie lagen.

```python
def turned(clock, rate, at, last):
    """The display clock with this rate from the show time `at` on: its next tick lies a new period after the last one that
    lies at `last` or before."""
    if rate == (clock.part(math.inf)[2:4]):
        return clock
    if at == 0:
        return replace(clock, rate=rate[0], step=rate[1])
    k = clock.after(last) - 1
    return replace(clock, turns=clock.turns + ((k, clock.time(k), *rate, at),))


def display_clock(islands, text=None):
    """The display clock from the time on at which this version begins, as far as the screens are known."""
    name, now = first_output(facts_of(tuple(islands.trees))), islands.now
    written = rate_written(name, islands.trees)
    rate = number_of(written).as_integer_ratio() if written is not None else None
    clock = replace(islands.display, turns=tuple(turn for turn in islands.display.turns if turn[4] < now))
    shown = [(0, None)] + [(at, pictures) for at, output, pictures in islands.host.screens if output == name]
    for at in [now] + sorted({at for at, pictures in shown if at > now}):
        screen = [pictures for since, pictures in shown if since <= at][-1]
        clock = turned(clock, picture_rate(rate, screen), at, at - (at == now))     # the tick at a swap is one of the new version (LAG-12)
    islands.display = clock


BEGUN.append(display_clock)
```

Steht die Rate von Anfang an fest, beginnt der Bildtakt mit ihr und wechselt nicht erst zu ihr:

```pycon
>>> islands_of(read('(Venue Foyer (Output wand :display 1 :rate 30)) (output wand (pixels 1 1))')).clock('main')
Clock(rate=30, step=1, block=1, turns=(), stands=(), catchup=0, screen=True)
```

Ein Schirm, der seine Rate behält, ändert nichts:

```pycon
>>> turned(Clock(144), (144, 1), SECOND, SECOND - 1) == Clock(144)
True
```
