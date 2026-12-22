---
type: rule
id: PORT-37
title: "Den :default eines Control wertet der Host aus"
status: decided
decisions:
  - "[[ADR-0099]]"
diagnostic: E-FREI-01
implementation: "`default_by_host` in [[PORT-37]] meldet nach [[PURE-58]] einen `:default`, der liest, Zustand hat oder wirkt, auch in einem Operator, den er aufruft"
---
# PORT-37 Den `:default` eines Control wertet der Host aus

> Den `:default` eines Control wertet der Host außerhalb eines Ticks aus.

Aus F3, Antwort 1 ([[ADR-0099]], ohne Karte; beantwortet [[NR-73]]): Der Host stellt den Fader beim Start auf den `:default`, bevor eine Island ihren ersten Tick rechnet und bevor `show` sendet ([[SRC-16]]). Damit gilt [[PURE-58]]: Was im `:default` liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`, wie im Kopf einer Island ([[PORT-22]]). Wie [[PORT-37]] für die Grenzen [[PORT-38]] und für `:slew` [[PORT-39]].

Der `:default` liest `tick-rate`:

```fuga finding=E-FREI-01@1
(Control c :default tick-rate)
(control c)
```

Der `:default` hat Zustand:

```fuga finding=E-FREI-01@1
(Control c :default (let [x (+ (prev x 0.0) 1.0)] x))
(control c)
```

Ein `:default`, der nur rechnet, ist gültig, und `main` liest ihn, solange niemand den Fader bewegt:

```fuga clean value=0.75,0.75,0.75
(Control c :default (+ 0.5 0.25))
(control c)
```

Ebenso einer, der einen Operator aufruft, der nur rechnet; ruft er einen mit Zustand auf, ist es `E-FREI-01`:

```fuga clean value=0.5,0.5,0.5
(defop f [] -> Float 0.5)
(Control c :default (f))
(control c)
```

```fuga finding=E-FREI-01@3
(defop f [] -> Float
  (let [x (+ (prev x 0.0) 0.5)] x))
(Control c :default (f))
(control c)
```

## Modell

```python
def host_not_free(x, facts):
    """Does x read, have state or act, also in an operator it calls (PURE-58; as PORT-22 says for a head)?"""
    sure, cells = read_places(facts) + effect_places(facts), state_places(facts)
    stateful = [call.path for call, cell, read in derived(facts) if cell is not None]
    return found_in(x, sure, facts) or any(lies_in(p, x.path) for p in cells + stateful)


@rule('PORT-37')
def default_by_host(facts):
    for node in facts.notes.get('controls', []):
        default = option(read_parts(node, 1)[1], ':default')
        if default is not None and host_not_free(default, facts):
            yield Finding('E-FREI-01', node.line, f'der :default des Control in Zeile {node.line} ist nicht umgebungsfrei')
```
