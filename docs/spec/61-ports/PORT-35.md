---
type: rule
id: PORT-35
title: "Ein Ausgang von main mit zwei Typen"
status: decided
decisions:
  - "[[ADR-0073]]"
diagnostic: E-TYP-09
implementation: "`main_port_type` hier, mit `expect` aus [[54-types]]"
---
# PORT-35 Ein Ausgang von main mit zwei Typen

> Liefert ein `send` an einen Ausgang von `main` einen anderen Typ als ein `send` vor ihm, meldet der Prüfer `E-TYP-09`.

N33 zu F9, Karte 9 ([[ADR-0073]]).

```fuga finding=E-TYP-09@2
(send 1 -> p)
(send true -> p)
```

Der Befund steht in der Zeile des Werts ([[TYPE-26]]):

```fuga finding=E-TYP-09@3
(send 1 -> p)
(send
  true
  -> p)
```

An zwei Ausgänge darf `main` verschiedene Typen senden:

```fuga clean value=() effects=1->p;true->q ticks=1
(send 1 -> p)
(send true -> q)
```

`show` ist kein Ausgang von `main` ([[PORT-32]]):

```fuga clean open=builtin-targets
(send 1 -> p)
(send 1 -> show)
(send true -> show)
```

Eine Textur, ein Volumen und ein Wert auf der GPU haben einen anderen Typ als eine Zahl ([[RASTER-91]], [[GPU-79]]):

```fuga finding=E-TYP-09@3
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send 1.0 -> p)
  (send r -> p))
```

```fuga finding=E-TYP-09@3
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send (mean r :else 0.0) -> p)
  (send 1.0 -> p))
```

Zwei Volumen aus `Float` haben denselben:

```fuga clean value=() effects=2x1x1[1.0;1.0]->p;2x1x1[2.0;2.0]->p ticks=1
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send r -> p)
  (send (generate (vox 2 1 1) (fn [p] 2.0)) -> p))
```

## Modell

```python
def main_port_type(node, got, t):
    """The type a send gives to an output of main: the type of the sends before it (PORT-34, PORT-35)."""
    if any(n is node for n in t.facts.notes.get('main-targets', [])):
        target = node.items[3].text
        want = t.facts.notes.setdefault('main-port-types', {}).setdefault(target, got)
        t.expect(want, got, node.items[1], f'was main an {target} sendet')
```
