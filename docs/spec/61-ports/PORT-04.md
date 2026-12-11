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

Das Beispiel des Dokuments: `a` aus F2 und `c` mit 50 Hz. `island_values` gibt den Wert des Körpers einer Island in ihren ersten Ticks ([[60-islands]]). Tick 1 von `c` (20 ms) liest die Nachrichten der Ticks 0, 1 und 2 von `a`, Tick 2 (40 ms) die der Ticks 3 und 4:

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
