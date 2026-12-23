---
type: rule
id: EFFECT-06
title: "Eine Ebene abschalten"
status: decided
decisions:
  - "[[ADR-0041]]"
implementation: "kein eigener Code: Eine Ebene ist ein Raster, `over` legt sie übereinander, und das `if` ist das von [[35-if]]; dass `(when an funken)` keine Ebene ist, sieht der Prüfer an `over` ([[DRAW-05]])"
---
# EFFECT-06 Eine Ebene abschalten

> Eine Ebene schaltet man ab, indem man sie in ein `if` stellt, dessen anderer Zweig eine leere Ebene ist.

Aus F5, Antwort A ([[ADR-0041]]), als Satz N5. Nach K4 hat `(when c k)` den Typ `Unit` ([[ADR-0003]]); eine Ebene hat einen Wert, den andere brauchen, und steht deshalb nicht in einem `when`. kern 7 Nr. 20 nennt in einer Klammer "`when` für eine Wirkung oder Ebene", ebenso NF Abschnitt 5 Nr. 13 (`brainstorming/nf-abschluss.md`); dieser Zusatz gilt jetzt nur für Wirkungen. Den Namen der leeren Ebene gibt die Bibliothek (NM); `leer` in den Beispielen steht für ihn.

Mit `an` wahr liegt `funken` über dem Hintergrund, mit `an` falsch die leere Ebene.

```fuga clean value=() size=2x1
(let [an true
      hintergrund (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 0.0)))
      funken (generate (rel 1.0) (fn [p] (rgb 1.0 0.0 0.0)))
      leer (generate (rel 1.0) (fn [p] (rgba 0.0 0.0 0.0 0.0)))]
  (output main (over hintergrund (if an funken leer))))
```

```pycon
>>> ebenen = """(let [an ?
...       hintergrund (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 0.0)))
...       funken (generate (rel 1.0) (fn [p] (rgb 1.0 0.0 0.0)))
...       leer (generate (rel 1.0) (fn [p] (rgba 0.0 0.0 0.0 0.0)))]
...   (output main (over hintergrund (if an funken leer))))"""
>>> [str(v) for an in ('true', 'false') for port, v, line in run_ticks(read(ebenen.replace('?', an)), 1, (1, 1))[0][1]]
['1x1[(1.0 0.0 0.0 1.0)]', '1x1[(0.0 0.0 0.0 1.0)]']
```

Mit `when` ist es nach dem Satz ein Fehler: `(when an funken)` hat den Typ `Unit` und ist keine Ebene. Mit zwei Farben für die Ebenen und ohne `output` sieht das der Prüfer an `over`, das keinen Wert vom Typ `Unit` nimmt ([[DRAW-05]]):

```fuga finding=E-TYP-09@4
(let [an true
      hintergrund (rgb 0.0 0.0 0.0)
      funken (rgb 1.0 1.0 1.0)]
  (over hintergrund (when an funken)))
```

Eine Wirkung schaltet man weiter mit `when` ab ([[EFFECT-18]]):

```fuga clean value=() effects=1->p
(let [an true]
  (when an (send 1 -> p)))
```
