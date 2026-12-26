---
type: rule
id: SRC-16
title: "Der Fader steht zuerst auf dem :default"
status: decided
decisions:
  - "[[ADR-0090]]"
---
# SRC-16 Der Fader steht zuerst auf dem `:default`

> Bis etwas den Fader eines Controls bewegt, steht er auf dem `:default`, und von diesem Wert geht `show` aus.

Aus F4 ([[ADR-0090]]), als Satz N16. Im Modell bewegen den Fader das Drehbuch, `faders=` ([[ADR-0091]]) und die Cues ([[99-cues]]). Ohne `:slew` sendet `show` in ihrem Tick 0 den `:default`; mit `:slew` geht `v` von ihm aus ([[SRC-15]]).

Nichts bewegt den Fader; auch mit `:slew` bleibt der Wert auf dem `:default`:

```fuga clean value=0.25,0.25,0.25
(Control w :default 0.25 :range [0 1] :slew 0.2)
(control w)
```

Der Fader geht schon in Tick 0 von `show` auf 1.0. `show` geht vom `:default` 0.5 aus und sendet in Tick 0 einen Schritt darüber:

```pycon
>>> text = '''(Control w :default 0.5 :range [0 1] :slew 0.2)
... (defisland licht :tick 120 (control w))
... ;; @ 0 w 1.0'''
>>> island_values(text, 'licht', 4)
[0.5, 0.5416666865348816, 0.5833333730697632, 0.6250000596046448]
```

## Modell

```python
def fader_of(islands, name, k, start):
    """Where the fader of a control stands in tick k of show: where the script and faders= moved it last, else on
    the :default; None for a control without :default that nothing moved yet (SRC-09)."""
    moved = [j for j in islands.faders.get(name, {}) if j <= k]
    return islands.faders[name][max(moved)] if moved else start
```
