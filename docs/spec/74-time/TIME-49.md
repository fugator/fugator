---
type: rule
id: TIME-49
title: "Eine gezählte Zeit läuft nicht um"
status: proposed
decisions:
  - "[[ADR-0180]]"
---
# TIME-49 Eine gezählte Zeit läuft nicht um

> Eine Zeit, die die Runtime selbst zählt und dem Programm gibt, bleibt an der Grenze ihres Typs stehen, statt umzulaufen.

Satz N8 ([[ADR-0180]], ohne Karte). Gezählt sind `tick-dt`, `time-true`, `since-enter`, `state-time`, `age`, `playhead` und `time-scaled`. Eine `Duration` reicht gut 420 Tage weit. Liefe sie dort um, wäre `(> (time-true leer) (seconds 30.0))` in einer Ausstellung auf einmal falsch, obwohl der Raum weiter leer ist. Was ein Programm mit `+` und `-` rechnet, läuft weiter um ([[TIME-07]]); `(seconds x)` bleibt schon an der Grenze ([[TIME-17]]).

Eine Island mit `:replicate :exact` nimmt ihre Periode ganz, auch eine von 40.000.000 Sekunden, mehr als eine `Duration` fasst. Gezählt ist es die größte ([[TIME-17]]):

```fuga clean value=36310200.0,36310200.0
(defisland langsam :tick (block 400000000 :of 10) :replicate :exact
  :out [(dt Float :init 36310200.0)]
  (send (seconds tick-dt) -> dt))
(port langsam dt)
```

Was ein Operator nur für sich zählt, hat keine solche Grenze. `(pulse-rate 10.0)` gibt danach weiter seine zehn Pulse in der Sekunde ([[STATE-34]]):

```pycon
>>> cells, pulses = {((), '(entered?)'): True, ((0,), '(state)'): ShowTime(2**63 - 1)}, 0
>>> for k in range(600):
...     pulse, cells = tick(read('(pulse-rate 10.0)'), cells)[:2]
...     pulses += pulse
>>> pulses
100
```

Fehlt einer Zeit nur noch eine Einheit bis zur Grenze, steht sie im Tick danach dort:

```pycon
>>> def after(text, place, held):
...     """What the program gives in a tick at whose beginning this cell holds this."""
...     return tick(read(text), {((), '(entered?)'): True, place: held})[0]
>>> nearly, last = Duration(2**63 - 2), Duration(2**63 - 1)
>>> [after(text, ((0,), '(state)'), nearly) == last for text in ('(time-true true)', '(since-enter)')]
[True, True]
>>> after('(time-scaled 1.0)', ((0,), '(state)'), ShowTime(2**127 - 2)) == ShowTime(2**127 - 1)
True
>>> after('(time-scaled -1.0)', ((0,), '(state)'), ShowTime(1 - 2**127)) == ShowTime(-2**127)
True
>>> stueck, kopf = '(Timeline stueck (Marker m 0:01))\n(playhead stueck)', ((1,), '(playhead)')
>>> after(stueck, kopf, replace(tick(read(stueck), {})[1][kopf], at=2**63 - 2)) == last
True
>>> automat = '(defenum Z (A) (B))\n(let [z (states (A) ((A) (to (B) :when (< (state-time) (seconds 1))))) t (state-time z)] [z t])'
>>> halt = ((1, 1, 1), '(states)')
>>> after(automat, halt, replace(tick(read(automat), {})[1][halt], time=2**63 - 2))[1] == last
True
>>> innen = '(defenum Z (A) (B))\n(states (A) ((A) (to (B) :when (= (state-time) (seconds 40000000)))))'
>>> after(innen, ((1,), '(states)'), replace(tick(read(innen), {})[1][(1,), '(states)'], time=2**63 - 2))
Case(name='B', payload=())
```

Das Alter eines Geräts, das seit 40.000.000 Sekunden schweigt:

```pycon
>>> islands = islands_of(read('(Gpio a :pin 17)\n(age a)'), since={'a': 0})
>>> compute(islands, 'main', 60 * 40000000, {})[0] == Duration(2**63 - 1)
True
```

```pycon
>>> time_counted(Duration, 2**63 - 1) == Duration(2**63 - 1), time_counted(Duration, 2**63) == Duration(2**63 - 1)
(True, True)
>>> time_counted(ShowTime, 2**127) == ShowTime(2**127 - 1), time_counted(ShowTime, -2**127 - 1) == ShowTime(-2**127)
(True, True)
>>> time_counted(ShowTime, -2**127) == ShowTime(-2**127), time_counted(Duration, 5)
(True, Duration(units=5))
```

## Modell

```python
def time_counted(kind, units):
    """A time that the runtime counts: of this type, at its bound where the number of units lies outside it."""
    bound = 2**(WIDTH[kind] - 1)
    return kind(max(-bound, min(bound - 1, units)))
```
