---
type: rule
id: DEVICE-91
title: "osc"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`type_osc` meldet `E-TYP-09` wie jeden Typfehler ([[TYPE-04]])"
---
# DEVICE-91 osc

> `(osc adresse x …)` ist eine `OscMessage` aus einer Adresse und Werten vom Typ `Float`, `Int`, `Bool`, `String`, eines Vektors oder `Color`.

Satz N91 zu P16 ([[ADR-0124]]). Ein Vektor gibt je Richtung ein Argument, eine `Color` ihre vier Kanäle, wie beim Lesen ([[DEVICE-11]]). `(osc "/blob" 3 (vec2 0.5 0.25))` hat drei Argumente:

```pycon
>>> [str(v) for v, e in run_ticks(read('(osc "/blob" 3 (vec2 0.5 0.25))\n(let [m (osc "/a" true "x" (rgb 1.0 0.5 0.25))] m)'), 1)]
['/a[true|"x"|1.0|0.5|0.25|1.0]']
>>> str(run_ticks(read('(osc "/blob" 3 (vec2 0.5 0.25))'), 1)[0][0])
'/blob[3|0.5|0.25]'
```
```fuga finding=E-TYP-09@1
(osc "/a" (list 1 2))
```
```fuga finding=E-TYP-09@1
(osc 3 1.0)
```
```fuga finding=E-AUFRUF-01@1
(osc)
```

## Modell

```python
OSC_MESSAGE = Con('OscMessage')
LIBRARY_TYPES['OscMessage'] = OSC_MESSAGE
LIBRARY_NAMES.append('OscMessage')
library_calls('osc')


@dataclass(frozen=True)
class OscMessage:
    address: str
    arguments: tuple

    def __str__(self):
        return self.address + (f"[{'|'.join(show_value(a) for a in self.arguments)}]" if self.arguments else '')


HOLDS['OscMessage'] = lambda value, args, holds: isinstance(value, OscMessage) and not args


@typer('osc')
def type_osc(node, t):
    if len(node.items) < 2:
        t.report('E-AUFRUF-01', node.line, 'osc hat eine Adresse und Werte')
        return OSC_MESSAGE
    address, *values = [type_of(a, t) for a in node.items[1:]]
    t.expect(Con('String'), address, node.items[1].line, 'die Adresse von osc')

    def check():
        for got in (seen(v, t) for v in values):
            if got != ANY and show_type(got) not in ONE_VALUE and show_type(got) not in NUMBERS:
                t.report('E-TYP-09', node.line, f'{show_type(got)} geht nicht in eine OscMessage')
    t.at_end.append(check)
    return OSC_MESSAGE


@form('osc')
def eval_osc(node, env, run):
    address, *values = [evaluate(a, env, run) for a in node.items[1:]]
    return OscMessage(address, tuple(x for v in values for x in (
        v.components if isinstance(v, Vector) else v.channels if isinstance(v, Color) else (v,))))
```
