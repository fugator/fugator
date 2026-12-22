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
Eine Zahl ohne Punkt ist ein `Int`, wie überall, wo niemand einen `Float` erwartet ([[NUM-08]]), auch hinter einem Namen:

```fuga clean value=() effects=/y[3|2]->q
(OscOut q :address "10.0.0.5" :port 9000)
(let [n 3] (send (osc "/y" n (+ 1 1)) -> q))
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

Nennt ein Programm einen eigenen Typ `OscMessage`, ist das ein anderer ([[MOD-05]]):

```fuga finding=E-TYP-09@3
(defrecord OscMessage (text String))
(defop lies [(m OscMessage)] -> String m.text)
(lies (osc "/a"))
```

Ein Raster und ein Wert auf der GPU gehen nicht hinein; zurück kommt ein Wert nur mit `readback` ([[GPU-11]]):

```fuga finding=E-TYP-09@1 size=2x1
(osc "/bild" (generate (rel 1.0) (fn [p] 1.0)))
```
```fuga finding=E-TYP-09@1 size=2x1
(osc "/hell" (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0))
```
```fuga clean open=raster-signatures size=2x1
(defop hell [] -> Float (generate (rel 1.0) (fn [p] 1.0)))
(osc "/hell" (hell))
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


HOLDS['OscMessage'] = lambda value, args, holds: isinstance(value, OscMessage)


@typer('osc')
def type_osc(node, t):
    if len(node.items) < 2:
        t.report('E-AUFRUF-01', node.line, 'osc hat eine Adresse und Werte')
        return OSC_MESSAGE
    address, *values = [type_of(a, t) for a in node.items[1:]]
    t.expect(Con('String'), address, node.items[1].line, 'die Adresse von osc')

    def check():
        for arg, got in ((a, seen(v, t)) for a, v in zip(node.items[2:], values)):
            if from_the_gpu(arg, got, t):
                t.report('E-TYP-09', node.line, f'{text_of(arg)} liegt auf der GPU und geht nicht in eine OscMessage')
            elif not isinstance(got, Var) and got != ANY and show_type(got) not in ONE_VALUE and show_type(got) not in NUMBERS:
                t.report('E-TYP-09', node.line, f'{show_type(got)} geht nicht in eine OscMessage')
    t.at_end.append(check)
    return OSC_MESSAGE


@form('osc')
def eval_osc(node, env, run):
    address, *values = [evaluate(a, env, run) for a in node.items[1:]]
    if any(raster_inside(v) for v in values):
        not_modelled('raster-signatures', f'osc in Zeile {node.line} mit einem Raster')
    return OscMessage(address, tuple(x for v in values for x in (
        v.components if isinstance(v, Vector) else v.channels if isinstance(v, Color) else (v,))))
```
