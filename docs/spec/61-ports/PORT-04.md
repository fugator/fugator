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

## Modell

`read_port` liest einen Port einer Island oder ein Control aus `show`. Die Nachrichten, die schon gesendet sind, liegen im Lauf der Islands ([[61-ports]]); welcher Tick eine liest, sagt `arrival` ([[ISLAND-32]]). Was einem Tick zugestellt ist, liest er in der Folge von [[ISLAND-08]]. Mit `:latest` ist es die letzte Nachricht, die diesem Tick oder einem früheren zugestellt ist: Was ein Tick zuletzt gelesen hat, ist das, was ihm oder einem Tick vor ihm zuletzt zugestellt wurde. Vor der ersten Nachricht liest er den Startwert des Lesers ([[PORT-09]]). Ob der einmal gerechnet wird, beim ersten Lesen, und bis zur ersten Nachricht gilt, oder in jedem Tick neu, sagt der Satz nicht ([[NR-74]]). `held_start` rechnet ihn in jedem Tick und merkt sich, was der Leser beim ersten Lesen bekam; wo der Wert davon abweicht, gäben die beiden Antworten verschiedene Werte, und das Modell hält an.

```python
def in_order_letters(letters):
    order = in_order(tuple(l.message for l in letters))
    return sorted(letters, key=lambda l: order.index(l.message))


def held_start(turn, reader, value):
    """The start value of a reader in this tick, before the first message; NR-74 where it is not the one of its
    first read."""
    first = turn.islands.starts.setdefault((turn.name, reader.path), value)
    if first != value:
        open_question('NR-74', f'der Startwert des Lesers in Zeile {reader.line} ist in Tick {turn.k} {show_value(value)}, '
                               f'beim ersten Lesen war er {show_value(first)}')
    return value


def read_port(turn, sender, port, every, offset, start, reader):
    """What a tick reads from a port: every message delivered to it as events, or the last one delivered to it or an
    earlier tick; before the first, the start value of the reader."""
    own_output(turn, sender, port, reader)
    letters = [l for l in turn.islands.letters if l.message.sender == sender and l.port == port]
    if every is not None:
        read = [l for l in in_order_letters(letters) if turn.islands.arrival(l, turn, offset) == turn.k]
        return events_at(every, [l.value for l in read], [tick_order(l.message) for l in read])
    seen = [l for l in letters if turn.islands.arrival(l, turn, 0) <= turn.k]
    return in_order_letters(seen)[-1].value if seen else held_start(turn, reader, start())
```

`(port q n)` liest den Ausgang `n` der Island `q`: einen Event-Port und mit `:read :all` als Events seiner Art ([[PORT-05]], [[PORT-17]]), sonst mit `:latest`. Events an eine Island im Sample-Takt gehen um ihren Offset später ([[ISLAND-33]]).

```python
@form('port')
def eval_port(node, env, run):
    (q, n), pairs = read_parts(node, 2)
    turn = run.island
    entry = output_of(turn.islands.heads, q.text, n.text)
    every = events_of(port_kind(entry)) if is_events(entry) or all_read(pairs) else None
    offset = offset_of(turn.head, option(pairs, ':offset')) if is_events(entry) else 0
    return read_port(turn, q.text, n.text, every, offset,
                     lambda: of_port(entry, start_value(option(pairs, ':init'), entry.get(':init'), env, run), 'Startwert'), node)
```
