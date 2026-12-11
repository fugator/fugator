---
type: rule
id: PORT-24
title: "Die Island show"
status: decided
source: "E15 (kern 7 Nr. 8)"
decisions:
  - "[[ADR-0056]]"
---
# PORT-24 Die Island show

> Die Show-Engine rechnet Controls als eingebaute Island `show` mit festem Takt (Standard 120 Hz).

Wortgleich aus E15, wie [[ADR-0056]] es unter Z1 zitiert; kern 7 Nr. 8 sagt: „Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz).“ Den Takt als Einstellung kennt das Modell nicht (NK, Venue); es rechnet `show` mit 120 Hz ([[PORT-27]]). In den Beispielen sagt `faders`, ab welchem Tick von `show` ein Control welchen Wert hat; vorher hat es seinen `:default` ([[60-islands]]).

Der Fader springt in Tick 1 von `show` (8,333 ms) auf 0.3; `main` liest es in Tick 1 (16,667 ms):

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit)'''
>>> island_values(text, 'main', 3, faders={'helligkeit': {1: 0.3}})
[0.8, 0.3, 0.3]
```
