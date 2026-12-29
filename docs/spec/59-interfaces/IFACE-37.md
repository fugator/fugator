---
type: rule
id: IFACE-37
title: "derive Lerp und ein Feld, das ein Raster ist"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`declare_derives` in [[59-interfaces]] fragt am Feld nach dem Texel-Typ, `interpolated` in [[IFACE-28]] mischt."
---
# IFACE-37 `derive Lerp` und ein Feld, das ein Raster ist

> Am `derive Lerp` genügt einem Feld, das ein Raster ist, die Instanz seines Texel-Typs, und gemischt wird Texel für Texel.

Satz N2 ([[ADR-0150]]), Karte zu [[NR-122]], wie [[FADE-52]] es am `xfade` sagt. Ein `xfade` blendet damit eine ganze Bühne über, Bild und Helligkeit zusammen; `:time 0.06666667` macht vier Schritte daraus ([[FADE-32]]):

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.25],2x1[0.5;0.5],2x1[0.75;0.75],2x1[1.0;1.0] size=2x1 ticks=5
(defenum Teil (Strophe) (Refrain))
(defrecord Buehne (bild (Texture Float)) (hell Float))
(derive Lerp Buehne)
(let [t (+ (prev t 0) 1)
      m (xfade (if (< t 2) (Strophe) (Refrain)) :time 0.06666667
          ((Strophe) (Buehne :bild (fill (rel 1.0) 0.0) :hell 0.0))
          ((Refrain) (Buehne :bild (fill (rel 1.0) 1.0) :hell 1.0)))]
  m.bild)
```

Ein Feld aus `Color` und eines ohne Dimension mischen ebenso, und das Gewicht ist eine Zahl für den ganzen Record:

```fuga clean value=2x1[0.25;0.25] size=2x1
(defrecord Buehne (bild (Texture Color)))
(derive Lerp Buehne)
(let [m (lerp (Buehne :bild (fill (rel 1.0) (rgb 0 0 0))) (Buehne :bild (fill (rel 1.0) (rgb 0 1 0))) 0.25)]
  m.bild.g)
```

```fuga clean value=gpu[0.5] size=2x1
(defrecord Pegel (hell (GpuValue Float)))
(derive Lerp Pegel)
(let [a (fill (rel 1.0) 0.0)
      b (fill (rel 1.0) 2.0)
      m (lerp (Pegel :hell (mean a :else 0.0)) (Pegel :hell (mean b :else 0.0)) 0.25)]
  m.hell)
```

Hat das Raster einen Record als Texel, gilt dessen Instanz, auch eine eigene. Hier springt sie in der Mitte:

```fuga clean value=2x1[2;2] size=2x1
(defrecord Stufe (n Int))
(defrecord Buehne (bild (Texture Stufe)))
(instance Lerp Stufe (lerp [a b w] (if (< w 0.5) a b)))
(derive Lerp Buehne)
(let [m (lerp (Buehne :bild (fill (rel 1.0) (Stufe :n 1))) (Buehne :bild (fill (rel 1.0) (Stufe :n 2))) 0.5)]
  m.bild.n)
```

Ebenso bei einem Texel auf der GPU: Was die eigene Instanz gibt, liegt wieder dort:

```fuga clean value=gpu[(Aus)] size=2x1
(defenum Schalter (An) (Aus))
(instance Lerp Schalter (lerp [a b w] (match a ((An) b) ((Aus) a))))
(defrecord Pult (s (GpuValue Schalter)))
(derive Lerp Pult)
(let [p (Pult :s (texel (fill (rel 1.0) (Aus)) (ivec2 0 0)))
      m (lerp p p 0.5)]
  m.s)
```

Eine Instanz für das Raster selbst geht vor, wie in [[FADE-52]]:

```fuga clean value=2x1[1.0;1.0] size=2x1
(instance Lerp (Texture Float) (lerp [a b w] (if (< w 0.5) a b)))
(defrecord Buehne (bild (Texture Float)))
(derive Lerp Buehne)
(let [m (lerp (Buehne :bild (fill (rel 1.0) 0.0)) (Buehne :bild (fill (rel 1.0) 1.0)) 0.5)]
  m.bild)
```

Zwei Raster brauchen dieselbe Größe ([[RASTER-22]]). Mischt sich der Texel nicht, bleibt es beim Fehler am `derive` ([[IFACE-29]]):

```fuga finding=E-TYP-12@2 size=2x1
(defrecord Buehne (bild (Texture Int)))
(derive Lerp Buehne)
1
```

```fuga finding=E-TYP-12@3 size=2x1
(defrecord Stufe (n Int))
(defrecord Buehne (bild (Texture Stufe)))
(derive Lerp Buehne)
1
```

Für `Eq`, `Ord` und `Hash` genügt der Texel-Typ nicht; der Satz spricht nur von `Lerp`:

```fuga finding=E-TYP-12@2 size=2x1
(defrecord Buehne (bild (Texture Float)))
(derive Ord Buehne)
1
```
