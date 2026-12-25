---
type: rule
id: DEVICE-43
title: "Danach ist es still"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-43 Danach ist es still

> Verschwindet ein Gerät, liefert es als Letztes an `held`, `level` und `audio`, was vor der ersten Nachricht galt.

Satz N43 zu F4 ([[ADR-0124]]). Ein Licht, das dem Mikrofon folgt, geht damit aus und bleibt nicht zufällig hell stehen; „Klang hält nie“ (NE 6.3) gilt so auch am Eingang.

```fuga clean value=0.0,0.5,0.0
(AudioIn mic)
(port mic level)
;; @ 1 mic level 0.5
;; @ 3 mic :gone
```
```fuga clean value=0,2,0
(Keyboard tasten)
(count (port tasten held))
;; @ 1 tasten held ["Shift" "A"]
;; @ 3 tasten :gone
```

Auch wenn beides vor dem ersten Tick geschieht:

```fuga clean value=false,false
(Gpio knopf :pin 17)
(port knopf held)
;; @ 0 knopf held true
;; @ 0 knopf :gone
```

Ein anderer Ausgang behält seinen letzten Wert ([[DEVICE-40]]); nur `bodies` an einem `Tracker` wird leer ([[TRACK-11]]). Ob der Satz auch gilt, wo ein `OscIn` oder `Serial` einen eigenen Ausgang `held`, `level` oder `audio` nennt, ist offen ([[NR-218]]).

## Modell

```python
def back_to_start(islands, device):
    """(output, value) for held, level and audio: what holds before the first message."""
    out = []
    for port in ('held', 'level', 'audio'):
        if named_by_program(islands, device, port):
            open_question('NR-218', f'ob {device} an {port} liefert, was vor der ersten Nachricht galt')
        entry = islands.heads.outside.get((device, port))
        if entry is not None:
            out.append((port, evaluate(entry.get(':init'), defined_env(islands.trees), Run({}, {}))))
    return out


LETTING_GO.append(back_to_start)
```
