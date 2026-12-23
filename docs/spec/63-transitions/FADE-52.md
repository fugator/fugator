---
type: rule
id: FADE-52
title: "Lerp für ein Raster"
status: decided
decisions:
  - "[[ADR-0111]]"
implementation: "`where_holds` in [[59-interfaces]] fragt am Raster nach der Instanz des Texel-Typs; gemischt wird mit `over_texels` in [[66-gpu]]."
---
# FADE-52 Lerp für ein Raster

> Wo ein Typ eine Instanz von `Lerp` braucht, am `xfade`, in `:where` oder an einem Operator der Bibliothek, genügt einem Raster die Instanz seines Texel-Typs, und gemischt wird Texel für Texel.

Satz N5, die Antwort „A: Ja, jeder Bildpunkt für sich“ auf Karte K3 ([[ADR-0111]]). Der Wortlaut von [[FADE-20]] bleibt: Die Instanz darf vom Texel-Typ kommen. Der Schluss von SZ-11 im Kleinen, bei 1 × 1; `:time 0.06666667` macht vier Schritte daraus ([[FADE-32]]), und gezeigt ist das Rot:

```fuga clean value=1x1[1.0],1x1[1.0],1x1[0.75],1x1[0.5],1x1[0.25],1x1[0.0] size=1x1 ticks=6
(defenum Teil (Laeuft) (Ende))
(let [t (+ (prev t 0) 1)
      k (if (< t 3) (Laeuft) (Ende))
      bild (xfade k :time 0.06666667
             ((Ende) (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 0.0))))
             (_      (generate (rel 1.0) (fn [p] (rgb 1.0 0.5 0.25)))))]
  bild.r)
```

`Int` hat keine Instanz von `Lerp`, also hat ein Raster aus `Int` auch keine, und zwei Raster brauchen dieselbe Größe ([[RASTER-22]]):

```fuga finding=E-TYP-12@2 size=2x1
(defenum Look (Hell) (Dunkel))
(xfade (Hell) ((Hell) (fill (rel 1.0) 1)) ((Dunkel) (fill (rel 1.0) 2)))
```

```fuga finding=E-GROESSE-01@2 size=2x2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) ((Hell) (fill (rel 1.0) 1.0)) ((Dunkel) (fill (rel 0.5) 2.0)))
```

Ein Raster aus Records braucht die Instanz des Records und mischt, wie sie es sagt, nicht Feld für Feld (Folgerung Z9):

```fuga finding=E-TYP-12@4 size=2x1
(defenum Look (Hell) (Dunkel))
(defrecord Stoffe (a Float) (b Float))
(let [c (fill (rel 1.0) (Stoffe :a 0.0 :b 1.0))]
  (xfade (Hell) ((Hell) c) ((Dunkel) c)))
```

In `:where` steht `t` hier für ein ganzes Raster ([[RASTER-87]]), und die Instanz von `Float` genügt:

```fuga clean value=2x1[0.375;0.625] size=2x1
(defop halbweg [(x t) (y t)] -> t :where [(Lerp t)] (lerp x y 0.5))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (halbweg a (fill (rel 1.0) 0.5)))
```

```fuga finding=E-TYP-12@2 size=2x1
(defop halbweg [(x t) (y t)] -> t :where [(Lerp t)] (lerp x y 0.5))
(halbweg (fill (rel 1.0) 1) (fill (rel 1.0) 2))
```

Mit einem Wert auf der GPU mischt es ebenso:

```fuga clean value=gpu[0.5] size=2x1
(defenum Look (Hell) (Dunkel))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (xfade (Hell) ((Hell) (mean a :else 0.0)) ((Dunkel) (max-of a :else 0.0))))
```

Gemischt werden die Texel, wie sie im Raster liegen, und erst das Ergebnis liegt wieder in 16 Bit ([[RASTER-50]]); das Grün hier ist 0,41, einmal gerundet:

```fuga clean value=2x1[0.409912109375;0.409912109375] size=2x1
(let [a (fill (rel 1.0) (rgb 0.1 0.2 0.3))
      b (fill (rel 1.0) (rgb 0.7 0.9 0.13))
      c (lerp a b 0.3)]
  c.g)
```

```fuga clean value=2x1[0.199951171875;0.199951171875],2x1[0.433349609375;0.433349609375],2x1[0.66650390625;0.66650390625] ticks=3 size=2x1
(defenum Seite (Links) (Rechts))
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (Links) (Rechts))
      c (xfade s :time 0.05
          ((Links) (fill (rel 1.0) (rgb 0.1 0.2 0.3)))
          ((Rechts) (fill (rel 1.0) (rgb 0.7 0.9 0.13))))]
  c.g)
```
