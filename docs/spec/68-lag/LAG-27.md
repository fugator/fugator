---
type: rule
id: LAG-27
title: "Im Drehbuch: der Rechner steht"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-27 Im Drehbuch: der Rechner steht

> Im Drehbuch heißt `;; @ k :stands s`: Ab dem Tick k von `show` rechnet s Sekunden lang nichts; `;; @ k i :stands s` heißt dasselbe nur für die Island i.

Satz D1 ([[ADR-0181]]). Ticks zu genau dieser Zeit sind schon betroffen; die am Ende der Zeit nicht mehr. Außerhalb davon rechnet im Modell weiter jeder Tick ohne Dauer, wenn das Drehbuch nichts anderes sagt ([[LAG-34]]). Die Zeile hier sagt es für die Ticks 2, 3 und 4 von `main`; bei ihrem Tick 5 rechnet der Rechner wieder:

```fuga clean value=0,1,5,6
(round-int (* 60.0 (seconds now)))
;; @ 4 :stands 0.05
```

Der Name darf der jeder Island sein, auch `main` und `show`. Zwei Zeilen, die sich überschneiden, stehen zusammen so lange wie beide:

```fuga clean value=0,7,8
(round-int (* 60.0 (seconds now)))
;; @ 1 main :stands 0.0584
;; @ 6 :stands 0.0667
```

Auch von Anfang an darf etwas stehen. `welt` rechnet hier schon, während `main` noch steht:

```fuga clean value=6,8,10,12
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 0 main :stands 0.05
```

`s` ist eine Zahl über 0. Ein Name, der keine Island ist, macht die Zeile falsch, wie bei den anderen Zeilen ([[72-sources]]):

```pycon
>>> def zeile(name, rest):
...     try:
...         return standing(name, rest, read('(defisland welt :tick 120 :out [(n Int :init 0)] (send 1 -> n))'))
...     except ValueError as why:
...         return str(why)
>>> [zeile(name, '0.5') for name in (None, 'welt', 'main', 'show', 'wetl')]
[(5, 10), (5, 10), (5, 10), (5, 10), 'wetl ist keine Island des Programms']
>>> [zeile(None, s) for s in ('0', '-1.0', '0.5 0.5', 'lange', '(', '')]
['0 ist keine Zahl über 0', '-1.0 ist keine Zahl über 0', '0.5 0.5 ist keine Zahl über 0', 'lange ist keine Zahl über 0', '( ist keine Zahl über 0', 'nichts ist keine Zahl über 0']
```

Vor ihrem Tick ändert die Zeile nichts. Dieses Programm gibt dasselbe wie ohne sie, auch wo der Schirm wechselt und ein Swap kommt; sie gilt erst in der zweiten Sekunde:

```fuga clean value=0,33,67,100,133,167
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 1000.0 (seconds now)))
;; @ 0 wand :shows 30
;; @ 7 wand :shows 120
;; @ 120 main :stands 0.01
;; === swap 3
(Venue Foyer (Output wand :display 1 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 1000.0 (seconds now)))
```

Ein Swap ändert daran nichts: Die Zeile gilt über alle Fassungen ([[LAG-12]]). Ein Neustart, der in einen Stillstand fiele, wäre dessen Ende; so ist das Beispiel falsch geschrieben. An seinem Rand darf er liegen:

```pycon
>>> run_session('1\n;; @ 1 :stands 0.5\n;; === restart 1', 3)
Traceback (most recent call last):
ValueError: ein Neustart liegt nicht in einem Stillstand des Drehbuchs
>>> [value for value, effects in run_session('(let [n (+ (prev n 0) 1)] n)\n;; @ 4 :stands 0.5\n;; === restart 2', 4)]
[1, 2, 1, 2]
>>> [value for value, effects in run_session('(let [n (+ (prev n 0) 1)] n)\n;; @ 2 :stands 0.05\n;; === restart 4', 4)]
[1, 1, 2, 3]
```

## Modell

```python
def standing(name, text, trees):
    if name not in (None, 'main', 'show', *written_islands(trees)):
        raise ValueError(f'{name} ist keine Island des Programms')
    return positive(text)


def stands_still(islands, line):
    begins, (num, den) = SHOW.time(line.k), line.value
    islands.host.stands.append((line.word, begins, begins + num * SECOND // den))


HOST_LINES[':stands'] = standing, stands_still
```
