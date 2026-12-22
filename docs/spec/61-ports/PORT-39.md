---
type: rule
id: PORT-39
title: "Den :slew eines Control wertet der Host aus"
status: decided
decisions:
  - "[[ADR-0099]]"
diagnostic: E-FREI-01
implementation: "`slew_by_host` in [[PORT-39]] meldet nach [[PURE-58]] ein `:slew`, das liest, Zustand hat oder wirkt"
---
# PORT-39 Den `:slew` eines Control wertet der Host aus

> Den `:slew` eines Control wertet der Host außerhalb eines Ticks aus.

Aus F3 ([[ADR-0099]], ohne Karte), wie [[PORT-37]] für den `:default`: Aus `:slew` und dem Bereich folgt der Schritt, mit dem `show` den Wert zum Fader führt ([[SRC-14]], [[SRC-15]]); fest steht er vor dem ersten Tick. Damit gilt [[PURE-58]], und was in `:slew` liest, Zustand hat oder wirkt, ist `E-FREI-01`.

`:slew` liest ein anderes Control:

```fuga finding=E-FREI-01@2
(Control d :default 0.1)
(Control c :default 0.5 :range [0 1] :slew (control d))
(control c)
```

Ein `:slew`, das nur rechnet:

```fuga clean value=0.5,0.5,0.5
(Control c :default 0.5 :range [0 1] :slew (* 0.1 2.0))
(control c)
```

## Modell

```python
@rule('PORT-39')
def slew_by_host(facts):
    for node in facts.notes.get('controls', []):
        slew = option(read_parts(node, 1)[1], ':slew')
        if slew is not None and host_not_free(slew, facts):
            yield Finding('E-FREI-01', node.line, f'der :slew des Control in Zeile {node.line} ist nicht umgebungsfrei')
```
