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

Den Typ eines Rasters kennt der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]). Neben einer Zahl oder einem Raster anderer Art hält das Modell darum an, auch an einem Wert auf der GPU:

```fuga clean open=raster-signatures
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send 1.0 -> p)
  (send r -> p))
```

```fuga clean open=raster-signatures
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send (mean r :else 0.0) -> p)
  (send 1.0 -> p))
```

Zeigt der Text zwei Raster derselben Art, rechnet es; allein geht jedes hinaus, wie es ist ([[PORT-34]]):

```fuga clean value=() effects=2x1x1[1.0;1.0]->p;2x1x1[2.0;2.0]->p;gpu[1.0]->q ticks=1
(let [r (generate (vox 2 1 1) (fn [p] 1.0))]
  (send r -> p)
  (send (generate (vox 2 1 1) (fn [p] 2.0)) -> p)
  (send (mean r :else 0.0) -> q))
```

## Modell

```python
def main_port_type(node, got, t):
    """The type a send gives to an output of main: the type of the sends before it (PORT-34, PORT-35)."""
    if any(n is node for n in t.facts.notes.get('main-targets', [])):
        target = node.items[3].text
        first, want = t.facts.notes.setdefault('main-port-types', {}).setdefault(target, (node, got))
        t.expect(want, got, node.items[1], f'was main an {target} sendet')
        if first is not node:
            t.unknown_beside([first.items[1], node.items[1]], node.line, f'was main an {target} sendet')
```
