---
type: rule
id: PORT-24
title: "Die Island show"
status: decided
source: "korpus/befunde.md E15"
decisions:
  - "[[ADR-0056]]"
implementation: "`show_sends` in [[72-sources]]: was `show` in jedem ihrer Ticks sendet"
---
# PORT-24 Die Island show

> Die Show-Engine rechnet Controls als eingebaute Island `show` mit festem Takt (Standard 120 Hz).

Wortgleich aus E15, wie [[ADR-0056]] es unter Z1 zitiert; kern 7 Nr. 8 sagt: „Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz).“ Den Takt als Einstellung kennt das Modell nicht (NK, Venue); es rechnet `show` mit 120 Hz ([[PORT-27]]). In den Beispielen sagt `faders`, ab welchem Tick von `show` ein Control welchen Wert hat; vorher hat es seinen `:default` ([[61-ports]]).

Der Fader springt in Tick 1 von `show` (8,333 ms) auf 0.3; `main` liest es in Tick 1 (16,667 ms):

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit)'''
>>> island_values(text, 'main', 3, faders={'helligkeit': {1: 0.3}})
[0.800000011920929, 0.30000001192092896, 0.30000001192092896]
```

## Modell

Was `show` in einem Tick sendet, rechnet `show_sends` in [[72-sources]]: ein Control, wenn sich sein Wert ändert, mit dem Wert, auf dem sein Fader steht, nach `:range` und `:slew`; bevor jemand ihn bewegt, mit dem `:default` der Deklaration. Dass `show` ein Control nur sendet, wenn sein Wert sich ändert, ändert nicht, was ein Leser liest: Mit `:latest` liest er die letzte Nachricht, und `:read :all` gibt es an einem Control nicht ([[PORT-41]]; [[ADR-0091]], T3). Im Modell bewegen `faders` und das Drehbuch einen Fader ([[72-sources]]); was in `faders` steht, liest es wie ein Literal ([[NUM-10]]).
