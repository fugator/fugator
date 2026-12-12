---
type: rule
id: PORT-24
title: "Die Island show"
status: decided
source: "korpus/befunde.md E15"
decisions:
  - "[[ADR-0056]]"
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

`show` sendet in jedem ihrer Ticks jedes Control, mit dem Wert, auf dem sein Fader steht; bevor jemand ihn bewegt, mit dem `:default` der Deklaration. Im Modell bewegt nur `faders` einen Fader ([[61-ports]]); was dort steht, liest es wie ein Literal ([[NUM-10]]).

```python
def show_sends(islands, k):
    """What show sends in tick k: (control, value) for every control, in the order of their declarations."""
    sent = []
    for declared in islands.controls:
        name, default = declared.items[1].text, option(read_parts(declared, 1)[1], ':default')
        moved = [j for j in islands.faders.get(name, {}) if j <= k]
        if not moved and default is None:
            not_modelled('sources', f'der Fader von {name} hat noch keinen Wert')
        sent.append((name, number_of(Atom(repr(islands.faders[name][max(moved)]), declared.line)) if moved
                     else evaluate(default, defined_env(islands.trees), Run({}, {}, island=turn_of(islands, 'show', k, ())))))
    return sent
```
