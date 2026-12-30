---
type: rule
id: PORT-04
title: "Was :latest und :all lesen"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-04 Was :latest und :all lesen

> `:latest` liest von den Nachrichten, die diesem Tick zugestellt sind, die letzte in der Folge von ISLAND-08; ist ihm keine zugestellt, liest es, was es zuletzt gelesen hat, und vor der ersten Nachricht den Startwert. `:all` liest alle, die diesem Tick zugestellt sind, in dieser Folge, als Events.

Aus Z4 ([[ADR-0056]]). E15 sagt „letzter Wert vor dem eigenen Tick“ und „ein Eintrag pro `send` seit dem vorigen eigenen Tick“ ([[PORT-03]]); welche Nachrichten einem Tick zugestellt sind, sagt [[ISLAND-03]], in welcher Folge [[ISLAND-08]]. E13: „Die Bedeutung von Wert-Ports bleibt "letzter Wert vor dem Tick des Empfängers".“

Das Beispiel des Dokuments: `a` aus F2 und `c` mit 50 Hz. `island_values` gibt den Wert des Körpers einer Island in ihren ersten Ticks ([[61-ports]]). Tick 1 von `c` (20 ms) liest die Nachrichten der Ticks 0, 1 und 2 von `a`, Tick 2 (40 ms) die der Ticks 3 und 4:

```pycon
>>> a = '''(defisland a :tick 120 :out [(n Int :init -1)]
...   (let [k (+ (prev k -1) 1)] (send k -> n)))
... '''
>>> island_values(a + '(defisland c :tick 50 (port a n))', 'c', 3)
[-1, 2, 4]
>>> island_values(a + '(defisland c :tick 50 (count (port a n :read :all)))', 'c', 3)
[0, 3, 2]
```

Ist einem Tick keine Nachricht zugestellt, liest `:latest`, was es zuletzt gelesen hat. `b` rechnet mit 30 Hz; was es in Tick 1 (33,333 ms) sendet, liest erst Tick 3 von `main` (50 ms), und Tick 2 liest noch einmal 0:

```fuga clean value=-1,0,0,1,1,2
(defisland b :tick 30 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(port b n)
```

Eine Zahl, die nicht endlich ist, wird nicht gesendet ([[PORT-53]]): `:latest` liest weiter den Wert davor, und bei `:all` fehlt sie.

```fuga clean value=0.0,1.0,1.0,3.0
(defisland a :tick 60 :out [(p Float :init 0.0)]
  (let [t (+ (prev t 0) 1)] (send (if (= t 2) (/ 0.0 0.0) (float t)) -> p)))
(port a p)
```

Auch über einen Swap, der einer Island einen anderen Takt gibt, zählt die Folge der Sendezeiten ([[ISLAND-06]]). Der Block der alten Fassung hat die Zeiten bis 25 ms schon gerechnet, und die neue Fassung beginnt bei 16,7 ms. Tick 2 von `main` (33,3 ms) sind also die 4, gesendet bei 25 ms, und die 5, gesendet bei 16,7 ms, zugestellt, und er liest die 4:

```fuga clean value=0,2,4,6,7
(defisland logik :tick 120 :block 4 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)] (send t -> n)))
(port logik n)
;; === swap 1
(defisland logik :tick 60 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)] (send t -> n)))
(port logik n)
```

`:all` liest sie in derselben Folge, zuerst die 3 des alten Blocks und die 5 der neuen Fassung, beide bei 16,7 ms gesendet, dann die 4:

```fuga clean value=0,12,354,6,7
(defisland logik :tick 120 :block 4 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)] (send t -> n)))
(fold 0 (port logik n :read :all) (fn [a b] (+ (* 10 a) b)))
;; === swap 1
(defisland logik :tick 60 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)] (send t -> n)))
(fold 0 (port logik n :read :all) (fn [a b] (+ (* 10 a) b)))
```

Was der Leser zuletzt gelesen hat, bleibt das Letzte, auch wenn er mit dem Swap seinen Takt wechselt. `hoert` gibt weiter, was es liest; sein erster Tick nach dem Swap (33,3 ms) liest noch einmal die 4:

```fuga clean value=0,2,4,4,6,8
(defisland logik :tick 120 :block 4 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)] (send t -> n)))
(defisland hoert :tick 1000 :in [(n Int :from logik)] :out [(m Int :init 0)]
  (send n -> m))
(port hoert m)
;; === swap 2
(defisland logik :tick 120 :block 4 :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)] (send t -> n)))
(defisland hoert :tick 60 :in [(n Int :from logik)] :out [(m Int :init 0)]
  (send n -> m))
(port hoert m)
```

## Modell

`read_port` liest einen Port einer Island, eines Geräts oder von `show`: ein Control, einen Trigger oder was die Show an einen Eingang ohne `:from` sendet ([[72-sources]]). Die Nachrichten, die schon gesendet sind, liegen im Lauf der Islands je Sender und Port nach ihrer Sendezeit, die eines Ticks in der Folge des Sendens ([[61-ports]]); für einen Sender ist das die Folge von [[ISLAND-08]]. Welcher Tick eine liest, sagt `arrival` ([[ISLAND-32]]). `arrived` sucht von der letzten Nachricht an rückwärts und hört auf, wo keine frühere mehr später gelesen ist, so dass ein Lauf über viele Ticks nicht in jedem Tick jede Nachricht ansieht ([[ADR-0091]], T3). Mit `:latest` ist es die letzte Nachricht des letzten Ticks, dem eine zugestellt ist, dieses oder eines früheren: Was ein Tick zuletzt gelesen hat, ist das, was ihm oder einem Tick vor ihm zuletzt zugestellt wurde. Vor der ersten Nachricht liest er den Startwert des Lesers ([[PORT-09]]). Den rechnet er bei jedem Lesen neu, bis die erste Nachricht da ist ([[PORT-40]]).

```python
def in_order_letters(letters):
    order = in_order(tuple(l.message for l in letters))
    return sorted(letters, key=lambda l: order.index(l.message))


UNFIT = []                # functions(islands, sender, port, value): the model stops where the host makes something of a value that no sentence says (86-devices)


def read_port(turn, sender, port, every, offset, start, reader):
    """What a tick reads from a port: every message delivered to it as events, or the last one delivered to it or an
    earlier tick; before the first, the start value of the reader."""
    if offset is not None:
        turn.islands.offsets.setdefault((turn.name, sender, port), set()).add(offset)
    there = list(arrived(turn, sender, port, offset))
    read = ([l for k, l in reversed(there) if k == turn.k] if every is not None
            else [max(there, key=lambda found: found[0])[1]] if there else [])      # of those of one tick the last sent, which stands first
    for l in read:
        for stop in UNFIT:
            stop(turn.islands, sender, port, l.value)
    if every is not None:
        return events_at(every, [l.value for l in read], [tick_order(l.message) for l in read])
    return read[0].value if read else start()   # computed at every read (PORT-40)


def arrived(turn, sender, port, offset):
    """The letters of a port that have arrived by this tick, the last sent first, each with the tick that reads it. The
    search ends where none before was read later than one that an earlier tick read: a tick is due at its send time or
    before (ISLAND-22), so whatever was sent until that one was due has left before it (ISLAND-32)."""
    past = None
    for l in reversed(turn.islands.letters.get((sender, port), [])):
        if past and l.message.sent <= past.leaves[1]:
            return
        k = turn.islands.arrival(l, turn, offset)
        if k < turn.k:
            past = past or l
        if k <= turn.k:
            yield k, l
```

Auch nach 100 Ticks sieht ein Tick nur die letzten Nachrichten an, hier die von diesem und dem vorigen Tick gelesene:

```pycon
>>> islands = islands_of(read('(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n)) (port a n)'))
>>> cells, done = {'main': {}, 'a': {}}, {'main': 0, 'a': 0}
>>> while done['main'] < 100:
...     _ = next_instant(islands, cells, done)
>>> main = turn_of(islands, 'main', 100, None)
>>> [k for k, l in arrived(main, 'a', 'n', None)]
[100, 99]
```

`(port q n)` liest den Ausgang `n` der Island `q`: einen Event-Port und mit `:read :all` als Events seiner Art ([[PORT-05]], [[PORT-17]]), sonst mit `:latest`. Events an eine Island im Sample-Takt gehen um ihren Offset später ([[ISLAND-33]]). `(port show c)` liest das Control `c` wie `(control c)` ([[PORT-26]]); einen Trigger und ein Gerät liest `port` wie den Ausgang einer Island ([[72-sources]]).

```python
@form('port')
def eval_port(node, env, run):
    (q, n), pairs = read_parts(node, 2)
    turn = run.island
    if q.text == 'show' and n.text in control_names(turn.islands):
        return read_control(turn, n.text, option(pairs, ':init'), env, run, node)
    entry = output_of(turn.islands.heads, q.text, n.text)
    every = events_of(port_kind(entry)) if is_events(entry) or all_read(pairs) else None
    return read_port(turn, q.text, n.text, every, written_offset(option(pairs, ':offset')) if is_events(entry) else None,
                     lambda: of_port(entry, start_value(option(pairs, ':init'), entry.get(':init'), env, run), 'Startwert', carried_from(q.text, turn.islands)), node)
```
