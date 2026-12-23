---
type: rule
id: COLL-12
title: "bounded schneidet nach n Elementen ab"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-12 `bounded` schneidet nach n Elementen ab

> `(bounded xs n)` schneidet nach n Elementen ab, und die Runtime warnt.

Der dritte Satz von Z10 ([[ADR-0052]]). Das Ergebnis ist eine `Seq` (kern 5.1):

```fuga clean value=[1|2]
(bounded [1 2 3] 2)
```

Hat `xs` nicht mehr als n Elemente, bleibt es, wie es ist:

```fuga clean value=[1|2|3]
(bounded [1 2 3] 5)
```

Die Warnung der Runtime zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]). Ein n unter null zählt wie null ([[COLL-63]]).

Was `bounded` mit einem `Float` macht, sagen die Typen, und das Modell hält an:

```fuga finding=E-TYP-09@1
(bounded [1 2 3] 1.5)
```

Einen Wert auf der GPU sieht der Prüfer nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(bounded (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0) 5)
```

Was `bounded` aus Events macht, sagt kein entschiedener Text (Kasten `signatures` in [[20-expressions]]). Den Typ von `merge` kennt der Prüfer nicht, und das Modell hält beim Rechnen an:

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(bounded (merge (port takt e) (port takt e)) 2)
```

## Modell

```python
@form('bounded')
def eval_bounded(node, env, run):
    xs, n = [evaluate(a, env, run) for a in call_parts(node)[0]]
    no_events(xs, f'bounded in Zeile {node.line}')
    return Items(elements(xs, node)[:bound(n)])
```
