---
type: rule
id: RASTER-32
title: "Direkt passende Typen gehen vor"
status: decided
source: "E9 Regel 7"
decisions:
  - "[[ADR-0058]]"
implementation: "`call_method` und `Method.at` in [[59-interfaces]]."
---
# RASTER-32 Direkt passende Typen gehen vor

> Direkt passende Typen (Instanzen) gehen vor.

Der Satz aus E9 Regel 7, wörtlich ([[ADR-0058]], Z1.28). Hat ein Interface eine Instanz für `Float` und eine für `(Texture Float)`, nimmt der Aufruf mit einem Raster die zweite, ohne Lifting. Mit einem `Float` nimmt der Aufruf die Instanz für `Float` ([[IFACE-11]]); der Wert ist 1.0:

```fuga clean value=1.0
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(hell 1.0)
```

Vor [[ADR-0063]] stand hier dieses Beispiel und hielt an `library`. Typen an den Parametern der Methode einer Instanz sind `E-TYP-16` ([[IFACE-09]]); den großgeschriebenen Namen `T` definiert nichts, und dort hält das Modell dazu an ([[TYPE-09]]):

```fuga finding=E-TYP-16@2 open=library
(definterface Hell [T] (hell [(x T)] -> Float))
(instance Hell Float (hell [(x Float)] -> Float x))
(hell 1.0)
```

Mit einer Instanz für `(Texture Float)` nimmt der Aufruf sie, und es ist ein `Float`, kein Raster:

```fuga clean value=2.0 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(instance Hell (Texture Float) (hell [x] 2.0))
(hell (generate (rel 1.0) (fn [p] 1.0)))
```

Gibt es nur eine für `Float`, wird geliftet ([[IFACE-36]]):

```fuga clean value=2x1[1.0;1.0] size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(hell (generate (rel 1.0) (fn [p] 1.0)))
```

Dasselbe gilt für `Lerp`, auch wo ein `xfade` mischt ([[FADE-18]]): Hat das Programm eine Instanz für `(Texture Float)`, mischt sie die ganzen Raster, und nicht Texel für Texel ([[FADE-52]]). Gemischt ist hier beide Male, was die Instanz sagt, das Gewicht mal `p.uv.x`:

```fuga clean value=2x1[0.125;0.375] size=2x1
(instance Lerp (Texture Float) (lerp [a b w] (generate (rel 1.0) (fn [p] (* w p.uv.x)))))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (lerp a a 0.5))
```

```fuga clean value=2x1[5.0;5.0],2x1[0.0625;0.1875],2x1[0.125;0.375] ticks=3 size=2x1
(defenum Look (Hell) (Dunkel))
(instance Lerp (Texture Float) (lerp [a b w] (generate (rel 1.0) (fn [p] (* w p.uv.x)))))
(let [t (+ (prev t 0) 1)]
  (xfade (if (< t 2) (Hell) (Dunkel)) :time 0.06666667
    ((Hell) (fill (rel 1.0) 5.0))
    ((Dunkel) (fill (rel 1.0) 7.0))))
```

Verschieden große Raster gibt dann der Aufruf der Instanz ab, und `E-GROESSE-01` gibt es nicht ([[RASTER-22]]):

```fuga clean value=1x1[5.0]
(defenum Look (Hell) (Dunkel))
(instance Lerp (Texture Float) (lerp [a b w] a))
(xfade (Hell)
  ((Hell) (fill (pixels 1 1) 5.0))
  ((Dunkel) (fill (pixels 2 1) 7.0)))
```
