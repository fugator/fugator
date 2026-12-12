---
type: rule
id: PORT-27
title: "Der Takt von show"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-27 Der Takt von show

> `show` rechnet auf dem Raster mit 120 Hz, und ihre Nachrichten tragen die Zeit ihres Ticks.

Aus Z9 ([[ADR-0056]]), zweiter Satz, mit E15 („eingebaute Island `show` mit festem Takt (Standard 120 Hz)“) und F2, Antwort A ([[ISLAND-02]]).

Die Island `c` rechnet mit 50 Hz. Der Fader springt in Tick 5 von `show` (41,667 ms); Tick 2 von `c` (40 ms) liegt davor, Tick 3 (60 ms) danach:

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (defisland c :tick 50 (control helligkeit))'''
>>> island_values(text, 'c', 4, faders={'helligkeit': {5: 0.3}})
[0.800000011920929, 0.800000011920929, 0.800000011920929, 0.30000001192092896]
```

Tick 6 von `show` liegt bei 50 ms, zur selben Zeit wie Tick 1 einer Island mit 20 Hz. Eine Nachricht liest erst ein Tick nach ihrer Sendezeit ([[ISLAND-03]]), also liest `d` den neuen Wert in Tick 2 (100 ms):

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (defisland d :tick 20 (control helligkeit))'''
>>> island_values(text, 'd', 3, faders={'helligkeit': {6: 0.3}})
[0.800000011920929, 0.800000011920929, 0.30000001192092896]
```

## Modell

```python
SHOW = Clock(120)
```
