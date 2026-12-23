---
type: rule
id: FADE-20
title: "`xfade` braucht `Lerp`"
status: decided
decisions:
  - "[[ADR-0070]]"
diagnostic: E-TYP-12
implementation: "`lerped` hier, gerufen von `type_xfade` in [[63-transitions]]; den Befund gibt [[IFACE-01]]"
---
# FADE-20 `xfade` braucht `Lerp`

> Hat der Typ der Zweige keine Instanz von `Lerp`, ist das `xfade` `E-TYP-12`.

Aus P9 ([[ADR-0070]]); der Fehlerfall „`xfade` ohne `Lerp`“ aus kern 10.4. Der Typ steht beim Übersetzen fest und die Gewichte nicht; deshalb ist es ein Fehler, auch wenn nur ein Zweig läuft:

```fuga finding=E-TYP-12@4
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l ((Hell) 1) ((Dunkel) 2)))
```

Mit `1.0` und `2.0` gibt es Werte ([[FADE-19]]). Über einem Raster kennt nur die Bibliothek `lerp`, und dort hält das Modell an:

```fuga clean open=library
(defenum Look (Hell) (Dunkel))
(xfade (Hell) ((Hell) (generate (vox 2 1 1) (fn [p] 1.0))) ((Dunkel) (generate (vox 2 1 1) (fn [p] 0.0))))
```

## Modell

```python
def over_raster(typ, node, t):
    """Over a raster only the library knows lerp."""
    def raster():
        if is_raster(seen(typ, t)):
            leave_open(t.facts, 'library', f'lerp über einem Raster in Zeile {node.line}')
    t.known(typ, raster)


def lerped(typ, node, t):
    """The type has an instance of Lerp (N19, through :where as IFACE-03 says); over a raster only the library knows lerp."""
    over_raster(typ, node, t)
    t.facts.notes.setdefault('instantiated', {})[node.path] = {'t': typ}     # which instance, the run asks here (lerp_here)
    for need in WHERE:
        need('Lerp', typ, node, t)
```
