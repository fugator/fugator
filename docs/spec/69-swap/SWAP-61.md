---
type: rule
id: SWAP-61
title: "Was der Inhalts-Hash umfasst"
status: proposed
source: "nd-abschluss.md N2 bis N5, Schritt 5"
---
# SWAP-61 Was der Inhalts-Hash umfasst

> Der Hash geht über den eigenen Ausdruck; der eigene Name zählt nicht, freie Namen zählen als Namen, Wert-Literale zählen nicht (B5).

Schritt 5, Satz 2. Der eigene Ausdruck ist, was die Bindung an den Namen bindet, bei einer Zelle ohne Namen die Form selbst. Zugleich mit dem Namen darf sich ein Wert-Literal ändern, hier der Schritt von 1.0 auf 10.0:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[12.0;12.0] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 2
(let [spur (+ (prev spur (fill (rel 1.0) 0.5)) 10.0)]
  spur)
```

Ein Struktur-Literal zählt ([[SWAP-25]]), hier die Größe; `spur` beginnt neu:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],1x1[1.0] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 2
(let [spur (+ (prev spur (fill (rel 0.5) 0.0)) 1.0)]
  spur)
```

Ein freier Name zählt als Name, nicht als das, was er bindet. Hier ändert der Swap `start` und `schritt`, und der Hash bleibt:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[7.0;7.0] size=2x1
(let [start (fill (rel 1.0) 0.0)
      schritt 1.0
      s (+ (prev s start) schritt)]
  s)
;; === swap 2
(let [start (generate (rel 1.0) (fn [p] 9.0))
      schritt (+ 2.0 3.0)
      spur (+ (prev spur start) schritt)]
  spur)
```

Heißt auch ein freier Name anders, ist es ein anderer Hash:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[1.0;1.0] size=2x1
(let [start (fill (rel 1.0) 0.0)
      s (+ (prev s start) 1.0)]
  s)
;; === swap 2
(let [leer (fill (rel 1.0) 0.0)
      spur (+ (prev spur leer) 1.0)]
  spur)
```

Auch ein Name, den der Ausdruck selbst bindet, wie der Parameter eines `fn`, zählt hier als Name. Der Satz sagt es nicht: Er nennt nur den eigenen Namen, der nicht zählt, und freie, die zählen. Bleibt `p`, findet das Bild seinen Platz; heißt es daneben `q`, beginnt es neu:

```fuga clean value=2x1[1.25;1.75],2x1[2.25;2.75],2x1[3.25;3.75] size=2x1
(let [s (+ (prev s (generate (rel 1.0) (fn [p] p.uv.x))) 1.0)]
  s)
;; === swap 2
(let [spur (+ (prev spur (generate (rel 1.0) (fn [p] p.uv.x))) 1.0)]
  spur)
```

```fuga clean value=2x1[1.25;1.75],2x1[2.25;2.75],2x1[1.25;1.75] size=2x1
(let [s (+ (prev s (generate (rel 1.0) (fn [p] p.uv.x))) 1.0)]
  s)
;; === swap 2
(let [spur (+ (prev spur (generate (rel 1.0) (fn [q] q.uv.x))) 1.0)]
  spur)
```

Ein Aufruf zählt mit seinem Namen; was der Operator rechnet, gehört nicht zum eigenen Ausdruck:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[5.0;5.0] size=2x1
(defop heller [(x (Texture Float))] -> (Texture Float) (+ x 1.0))
(let [s (heller (prev s (fill (rel 1.0) 0.0)))]
  s)
;; === swap 2
(defop heller [(x (Texture Float))] -> (Texture Float) (+ (* 2.0 x) 1.0))
(let [spur (heller (prev spur (fill (rel 1.0) 0.0)))]
  spur)
```

Die Zelle eines Namens und die einer Form sind zweierlei, auch wo beide denselben Ausdruck haben. Hier hält `b` das Bild für das `prev`, und das `every-when` hält es für sich; beide finden ihren Platz:

```fuga clean value=[2x1[1.0;1.0]|2x1[0.0;0.0]],[2x1[1.0;1.0]|2x1[1.0;1.0]],[2x1[1.0;1.0]|2x1[1.0;1.0]] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      b (every-when (= t 9.0) (+ (fill (rel 1.0) 0.0) t))]
  [b (prev b (fill (rel 1.0) 0.0))])
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      c (every-when (= t 9.0) (+ (fill (rel 1.0) 0.0) t))]
  [c (prev c (fill (rel 1.0) 0.0))])
```

Wo nicht feststeht, ob ein geändertes Literal Struktur ist, steht auch der Hash nicht fest (Kasten `structure`); das Modell verfolgt einen Feldpfad nicht, und eine der beiden Fassungen genügt ([[SWAP-54]]). Hier hängt die Größe nur in der alten an einem:

```fuga clean open=structure size=2x1 ticks=4
(defop leer [(x Float) (y Float)] -> (Texture Float)
  (let [m (vec2 x y)] (fill (rel m.x) m.y)))
(let [s (+ (prev s (leer 1.0 0.5)) 1.0)]
  s)
;; === swap 2
(defop leer [(x Float) (y Float)] -> (Texture Float)
  (fill (rel 1.0) y))
(let [spur (+ (prev spur (leer 1.0 0.25)) 1.0)]
  spur)
```

Ein Loch ist kein Wert-Literal. Mit ihm ist der Ausdruck ein anderer, und das Bild beginnt neu:

```fuga clean value=2x1[1;1],2x1[2;2],2x1[1;1],2x1[2;2] unfinished=3
(let [s (+ (prev s (fill (pixels 2 1) 0)) (if true 1 5))] s)
;; === swap 2
(let [u (+ (prev u (fill (pixels 2 1) 0)) (if true 1 _))] u)
```

## Modell

```python
OWN_NAME = '(own)'                    # stands for the name of a cell in its own expression; no name in Fuga looks like it


def content_seen(x, side, top):
    """The expression of a cell as its hash sees it: a form with a gap for each literal and for its own name, and the literals."""
    calls, place, name, node = x
    uses = {u.path for u in side.facts.uses if name and u.binding and (cell_place(u.binding, side.facts), u.binding.name) == (place, name)}
    return parted(named_as(top.reads(side)(node, tuple(k for at in calls for k in at + (AT,))), lambda path: OWN_NAME if path in uses else None))


def same_content(x, y, side, top):
    """Have a cell of A and one of this version the same content: the same but for literals that only give a value (SWAP-24)?"""
    (form, xs), (other, ys) = content_seen(x, top.a, top), content_seen(y, side, top)
    if (x[2] is None) != (y[2] is None) or form != other:
        return False
    pairs = [(m, n) for m, n in zip(xs, ys) if m.text != n.text]
    if any(m.path in top.a.fixed or n.path in side.fixed or top.a.types.get(m.path) != side.types.get(n.path) for m, n in pairs):
        return False
    if any(m.path in top.a.unclear or n.path in side.unclear for m, n in pairs):
        not_modelled('structure', 'ob ein Literal Struktur ist, von dem der Inhalts-Hash abhängt')
    return True
```
