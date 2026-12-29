---
type: rule
id: LAG-34
title: "Im Drehbuch: ein Tick rechnet eine Weile"
status: decided
decisions:
  - "[[ADR-0192]]"
---
# LAG-34 Im Drehbuch: ein Tick rechnet eine Weile

> Im Drehbuch heißt `;; @ k i :takes s`: Der Tick der Island i, der ab dem Tick k von `show` als nächster beginnt, rechnet s Sekunden lang.

Zu #1157 ([[ADR-0192]]). Alles andere folgt aus Sätzen, die schon gelten: Was der Tick sendet, geht an seinem Ende ab ([[ISLAND-07]]), für die Zustellung zählt er ab seinem Beginn als gerechnet ([[ISLAND-05]]), und die anderen Islands rechnen weiter ([[LAG-10]]). Ihre fälligen Ticks rechnet eine Island der Reihe nach ([[LAG-01]]); der nächste beginnt also frühestens, wenn dieser fertig ist.

`schwer` hat 60 Hz, und jeder ihrer Ticks rechnet 24 Millisekunden. Tick 0 beginnt bei 0 und ist bei 24 fertig, Tick 1 rechnet von 24 bis 48, Tick 2 von 48 bis 72, Tick 3 bis 96. `main` hält ihren Takt und liest bei 33 Millisekunden, was Tick 0 gesendet hat, bei 50 die Zeit von Tick 1 und bei 83 die von Tick 2:

```fuga clean value=-1,-1,0,17,17,33
(defisland schwer :tick 60 :out [(w Int :init -1)]
  (send (round-int (* 1000.0 (seconds now))) -> w))
(port schwer w)
;; @ 0 schwer :takes 0.024
;; @ 2 schwer :takes 0.024
;; @ 4 schwer :takes 0.024
;; @ 6 schwer :takes 0.024
```

Rechnet `main` selbst lange, bleibt das Bild stehen, und danach kommt der letzte fällige Tick ([[LAG-08]]). Tick 0 ist hier bei 50 Millisekunden fertig, und dort liegt Tick 3:

```fuga clean value=0,3,4,5
(round-int (* 60.0 (seconds now)))
;; @ 0 main :takes 0.05
```

Der Tick, den die Zeile meint, muss nicht bei k liegen. Hier ist es bei 25 Millisekunden kein Tick von `main`, und der nächste liegt bei 33:

```fuga clean value=0,1,2,5,6
(round-int (* 60.0 (seconds now)))
;; @ 3 main :takes 0.05
```

Zwei Islands, die einander lesen, können beide lange rechnen. Tick 0 von `a` dauert 24 Millisekunden und der von `b` 30. Als Tick 1 von `a` bei 24 beginnt, ist `b` noch nicht fertig, und `a` liest nichts Neues; `b` beginnt Tick 1 bei 30 und liest den Tick 0 von `a`. Tick 1 von `a` rechnet bis 48, also liest `b` in Tick 2 bei 33 noch immer Tick 0, und `a` in Tick 2 bei 48 den Tick 1 von `b`:

```pycon
>>> text = """(defisland a :tick 60 :out [(n Int :init -1)]
...   (let [k (+ (prev k -1) 1)] (send k -> n) (port b n)))
... (defisland b :tick 60 :out [(n Int :init -1)]
...   (let [k (+ (prev k -1) 1)] (send k -> n) (port a n)))
... ;; @ 0 a :takes 0.024
... ;; @ 0 b :takes 0.030
... ;; @ 2 a :takes 0.024"""
>>> island_values(text, 'a', 3), island_values(text, 'b', 3)
([-1, -1, 1], [-1, 0, 0])
```

Beginnt ein Tick genau dann, wenn ein anderer fertig ist, liest er ihn, wenn er später fällig war als dieser ([[LAG-11]]). Tick 0 von `welt` ist hier bei 25 Millisekunden fertig, und dort beginnt Tick 3 von `leser`:

```pycon
>>> text = """(defisland welt :tick 10 :out [(n Int :init 0)] (send 1 -> n))
... (defisland leser :tick 120 :out [(m Int :init 0)] (send 1 -> m) (port welt n))
... ;; @ 0 welt :takes 0.025"""
>>> island_values(text, 'leser', 5)
[0, 0, 0, 1, 1]
```

Jede Zeile für eine Island meint einen eigenen Tick. Hier rechnen die ersten beiden Ticks von `welt` je 10 Millisekunden, obwohl beide Zeilen bei Tick 0 stehen: Tick 0 von 0 bis 10, Tick 1 bis 20; Tick 2 läge bei 16,7 und beginnt bei 20. `main` liest bei 17 den ersten und bei 33 den letzten, der bis dahin fertig ist, Tick 3 von 25 Millisekunden:

```fuga clean value=-1,0,3,5
(defisland welt :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port welt n)
;; @ 0 welt :takes 0.010
;; @ 0 welt :takes 0.010
```

Im Sample-Takt beginnen die Ticks eines Blocks zusammen ([[ISLAND-22]]), und die Zeile meint den ganzen Block. Mit ihr sind sie auch zusammen fertig, und was sie senden, geht an seinem Ende ab; ihren eigenen Ausgang liest die Island weiter Sample für Sample ([[ISLAND-36]]). Ein Block dauert hier 16,7 Millisekunden und der erste rechnet 20. `main` liest ihn also erst bei 33, und dazu die acht Samples des zweiten, der bei 20 beginnt:

```fuga clean value=0,0,16,24
(defisland klang :tick 480 :block 8 :out [(n Int :init 0)]
  (send (+ (port klang n) 1) -> n))
(port klang n)
;; @ 0 klang :takes 0.020
```

Auch ein `Save` liest eine andere Island erst, wenn der Tick fertig ist; dass ein Ausgang erst dann zeigt, was er rechnet, steht in [[86-devices]]. Tick 0 von `welt` ist hier bei 20 Millisekunden fertig:

```fuga clean value=0,0,7,7
(Stored zuletzt :type Int :else 0)
(defisland welt :tick 10 :out [(n Int :init 0)] (Save zuletzt 7) (send 1 -> n))
(stored zuletzt)
;; @ 0 welt :takes 0.020
```

Ein Swap bricht keinen Tick ab: Er rechnet in der alten Fassung zu Ende, und die neue beginnt danach ([[LAG-12]]). Tick 0 von `welt` rechnet hier bis 40 Millisekunden, der Swap kommt bei 17. Bei 40 rechnet die neue Fassung ihren letzten fälligen Tick und zählt von der 1 weiter:

```fuga clean value=0,0,0,11,21
(defisland welt :tick 60 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 0 welt :takes 0.040
;; === swap 1
(defisland welt :tick 60 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 10)] (send n -> n)))
(port welt n)
```

Fällt der Swap in eine Lücke, kann auch der letzte Tick der alten Fassung lange rechnen, den die Island danach noch rechnet ([[LAG-12]]). `uhr` steht hier bis 46 Millisekunden und rechnet dann ihren Tick bei 25 bis 76; dort beginnt der neue, der bei 50 läge:

```fuga clean value=0,0,0,0,0,50
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (send (round-int (* 1000.0 (seconds now))) -> n))
(port uhr n)
;; @ 1 uhr :stands 0.0375
;; @ 1 uhr :takes 0.030
;; === swap 2
(defisland uhr :tick 20 :max-catchup 0.0 :out [(n Int :init 0)]
  (send (round-int (* 1000.0 (seconds now))) -> n))
(port uhr n)
```

Welchen Tick eine Zeile meint, sagt der Takt, den die Island dann hat. Nach dem Swap bei 17 Millisekunden rechnet `welt` hier alle 10, und der erste Tick ab 25 liegt bei 30 statt bei 33. Er ist bei 60 fertig, und bei 33 und 50 liest `main` den Tick davor:

```fuga clean value=0,0,20,20,60
(defisland welt :tick 60 :out [(ms Int :init 0)]
  (send (round-int (* 1000.0 (seconds now))) -> ms))
(port welt ms)
;; @ 3 welt :takes 0.030
;; === swap 1
(defisland welt :tick 100 :out [(ms Int :init 0)]
  (send (round-int (* 1000.0 (seconds now))) -> ms))
(port welt ms)
```

Ebenso, wenn ein Bildschirm seine Rate ändert ([[LAG-28]]). Ab 25 Millisekunden zeigt er hier 100 Bilder in der Sekunde, und der nächste Tick von `main` liegt bei 27 ([[LAG-26]]):

```fuga clean value=0,17,27,77,87
(Venue Foyer (Output wand :display 1))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 1000.0 (seconds now)))
;; @ 3 main :takes 0.05
;; @ 3 wand :shows 100
```

`s` ist eine Zahl über 0 und zählt vom Beginn des Ticks bis zu seinem Ende, auch wenn dazwischen etwas steht ([[LAG-27]]). `i` ist `main` oder eine Island des Programms; `show` rechnet nichts, was lange dauert. Ohne Island ist die Zeile falsch:

```pycon
>>> def zeile(name, rest):
...     try:
...         return lasting(name, rest, read('(defisland welt :tick 120 :out [(n Int :init 0)] (send 1 -> n))'))
...     except ValueError as why:
...         return str(why)
>>> [zeile(name, '0.5') for name in ('welt', 'main', 'show', 'wetl', None)]
[(5, 10), (5, 10), 'show ist keine Island, deren Ticks lange rechnen', 'wetl ist keine Island, deren Ticks lange rechnen', 'nichts ist keine Island, deren Ticks lange rechnen']
>>> zeile('welt', '0')
'0 ist keine Zahl über 0'
```

Steht der Rechner und wartet deshalb ein Tick, den eine Zeile meint, zählt sein Beginn nach dem Stillstand, gleich in welcher Folge die Zeilen stehen:

```fuga clean value=0,2,5,6
(round-int (* 60.0 (seconds now)))
;; @ 2 main :takes 0.05
;; @ 2 :stands 0.017
```

Holt eine Island nach einem gemeinsamen Stillstand mehrere Ticks nach, und einer davon rechnet lange, dann warten die anderen Islands nach [[LAG-11]] auf die übrigen, `main` höchstens eine Periode. Das rechnet das Modell nicht: Es hält an, sobald eine andere weiterrechnen könnte (Kasten `lag-order` in [[68-lag]]). Was davor kommt, steht fest:

```fuga open=lag-order ticks=3
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 4 :stands 0.05
;; @ 4 welt :takes 0.02
```

```fuga clean value=0,2
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 4 :stands 0.05
;; @ 4 welt :takes 0.02
```

Ebenso, wenn beide nicht im selben Augenblick weiterrechnen oder der lange Tick schon vor dem Stillstand begann. Hier steht `main` 5 Millisekunden länger als `welt`, und im zweiten Programm rechnet Tick 1 von `welt` von 8 bis 78 Millisekunden, über den Stillstand hinweg:

```fuga open=lag-order ticks=2
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 2 welt :stands 0.05
;; @ 2 main :stands 0.055
;; @ 2 welt :takes 0.02
```

```fuga open=lag-order ticks=3
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 1 welt :takes 0.07
;; @ 2 :stands 0.05
```

Holt sie nichts mehr nach, was früher fällig war, wartet niemand. Mit `:max-catchup 0.0` ist es hier Tick 8, der bei 67 Millisekunden beginnt und bei 87 fertig ist; dort beginnt Tick 10, bei 92 Tick 11, und `main` liest sie bei 100. Mit `0.01` holt sie auch Tick 7 nach, und er ist der lange, 9 Millisekunden bis 76. Tick 8 liegt genau da, wo der Stillstand endet, wie Tick 4 von `main`, und keiner der beiden käme zuerst; bei 76 folgen Tick 8 und 9. Rechnet er 20, sind sie bei 87 zu lange her, und es folgt nur Tick 10:

```fuga clean value=0,2,2,5
(defisland welt :tick 120 :max-catchup 0.0 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 2 :stands 0.05
;; @ 2 welt :takes 0.02
```

```fuga clean value=0,2,5,7
(defisland welt :tick 120 :max-catchup 0.01 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 2 :stands 0.05
;; @ 2 welt :takes 0.009
```

```fuga clean value=0,2,2,5,7
(defisland welt :tick 120 :max-catchup 0.01 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 2 :stands 0.05
;; @ 2 welt :takes 0.02
```

Auch auf `main` allein wartet niemand. Ihr Tick 1 rechnet hier bis 87 Millisekunden, über einen Stillstand bis 85 hinweg, und dann kommt der letzte fällige bei 83:

```fuga clean value=0,1,5,6
(round-int (* 60.0 (seconds now)))
;; @ 2 main :takes 0.07
;; @ 3 :stands 0.06
```

Standen die beiden nicht zugleich, geht es nach [[LAG-10]]. `welt` rechnet hier ihren Tick bei 100 Millisekunden bis 150; `main` steht dabei von 117 bis 137 und wartet danach auf niemanden, auch wenn beide viel früher einmal zusammen standen. Bei 137 rechnet sie Tick 8, und in Tick 9 bei 150 liest sie alles, was `welt` in diesem Augenblick nachholt, denn es war früher fällig:

```fuga clean value=0,2,4,6,8,10,12,12,18,20
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 5 :stands 0.01
;; @ 12 welt :takes 0.05
;; @ 14 main :stands 0.02
```

Und solange `welt` noch steht, rechnet ihr langer Tick noch nicht. `main` steht hier mit ihr, aber nur bis 50 Millisekunden, und wartet da auch ohne langen Tick nicht auf sie; `welt` steht bis 67 und rechnet dann bis 87:

```fuga clean value=0,2,2,2,2,12
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 2 welt :stands 0.05
;; @ 2 main :stands 0.033
;; @ 2 welt :takes 0.02
```

Nimmt ein Swap die Island vorher heraus, steht auch alles fest:

```fuga clean value=0,1,1,1
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 4 :stands 0.05
;; @ 4 welt :takes 0.02
;; === swap 1 confirm
1
```

Hing nur sie, geht es nach [[LAG-10]], und niemand wartet auf sie. `welt` steht hier von 17 bis 67 Millisekunden und holt danach Tick 2 bis 8 nach. Tick 2 rechnet bis 87; die übrigen folgen dort, und bei 100 liest `main` Tick 11:

```fuga clean value=0,2,2,2,2,2,12
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 2 welt :stands 0.05
;; @ 2 welt :takes 0.02
```

Ein Neustart, während ein Tick rechnet, bräche ihn ab. Das sagt die Zeile nicht, und das Beispiel ist falsch geschrieben:

```pycon
>>> run_session('1\n;; @ 1 main :takes 0.5\n;; === restart 1', 3)
[(1, []), (1, []), (1, [])]
>>> run_session('1\n;; @ 0 main :takes 0.5\n;; === restart 1', 3)
Traceback (most recent call last):
ValueError: ein Neustart liegt nicht in einem Tick, der nach dem Drehbuch noch rechnet
```

Ebenso einer, der dabei erst beginnt, weil die Island bis dahin stand. `welt` holt ihren Tick 1 hier bei 67 Millisekunden nach, wo auch der Neustart liegt, und er rechnet bis 117:

```pycon
>>> run_session("""(defisland welt :tick 20 :out [(n Int :init 0)] (send 1 -> n))
... (port welt n)
... ;; @ 2 welt :stands 0.05
... ;; @ 2 welt :takes 0.05
... ;; === restart 4""", 6)
Traceback (most recent call last):
ValueError: ein Neustart liegt nicht in einem Tick, der nach dem Drehbuch noch rechnet
```

Eine Aufnahme sagt damit, was [[LAG-29]] verlangt: eine Zeile für jeden Tick, der so lange rechnete, dass es jemand merkt. Beginnen mehrere Ticks einer schnellen Island zwischen zwei Ticks von `show`, braucht auch jeder davor eine: Von 240 Ticks in der Sekunde liegt Tick 1 bei 4 Millisekunden, und eine Zeile mit `@ 0` allein meinte Tick 0. Hier rechnet er bis 24, und `main` liest bei 17 erst Tick 0:

```fuga clean value=0,1,8
(defisland welt :tick 240 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
(port welt n)
;; @ 0 welt :takes 0.0001
;; @ 0 welt :takes 0.02
```

## Modell

Welchen Tick eine Zeile meint, steht fest, sobald eine Fassung beginnt und das Drehbuch gelesen ist: Wann ihre Ticks beginnen, hängt nur an ihm. Ein Tick vor einem Swap bleibt, was er in der alten Fassung war.

```python
def lasting(name, text, trees):
    if name not in ('main', *written_islands(trees)):
        raise ValueError(f'{name or "nichts"} ist keine Island, deren Ticks lange rechnen')
    return positive(text)


def takes_long(islands, line):
    num, den = line.value
    islands.host.takes.append((line.word, SHOW.time(line.k), num * SECOND // den))


def busy_ticks(islands):
    """Which tick of this version each line means: the next that its island begins, and no two lines the same. What a line
    means that belongs to the version before stays."""
    now, islands.busy = islands.now, {n: found for n, found in islands.busy.items() if found[1][1] < islands.now}
    for n, (name, since, lasts) in enumerate(islands.host.takes):
        if n not in islands.busy and name in names_of(islands):
            clock = islands.clock(name)
            k = clock.next_run(first_from(clock, now))
            while clock.begins(k) < since or any(who == name and clock.moment(k) <= moment for who, moment, _ in islands.busy.values()):
                k = clock.next_run(k + 1)
            islands.busy[n] = name, clock.moment(k), clock.begins(k) + lasts
    islands.unordered = [(at, name) for name, moment, ends in islands.busy.values() if name in names_of(islands)
                         for at in others_go_on(islands, name, moment, ends)]


def others_go_on(islands, name, moment, ends):
    """When, while this tick computes, an island goes on that stood still together with this one, and this one has more to catch up:
    then the other may have to wait for that (LAG-11)."""
    clock, stands = islands.clock(name), islands.host.stands
    after = clock.next_run(next(k for k in itertools.count(first_from(clock, islands.now)) if clock.due(k) > moment[1]))
    return [end for who, start, end in stands if who != name and moment[0] <= end < ends and clock.known(after) < end
            and any(one in (None, name) and begins < end and start < stops for one, begins, stops in stands)]


HOST_LINES[':takes'] = lasting, takes_long
SCRIPT_READ.append(busy_ticks)
```
