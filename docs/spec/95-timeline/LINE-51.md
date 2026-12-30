---
type: rule
id: LINE-51
title: "Ein Bild, das rechnet"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`eval_texture_of` in [[LINE-17]]"
---
# LINE-51 Ein Bild, das rechnet

> An `texture` gibt der `fn` eines `Clip` ein Raster aus `Color` mit zwei Dimensionen in der Bezugsgröße der Island.

Aus dem Dokument des Pakets ([[ADR-0195]]). Es liegt über den `Clip` davor wie ein Film ([[LINE-17]]) und blendet wie er ([[LINE-34]]): Bei 3 s ist noch die Hälfte da.

```pycon
>>> show_value(run_text('''(Timeline stueck
...   (Track v (Clip (fn [t] (generate (rel 1.0) (fn [p] (rgba 1.0 0.5 0.0 1.0)))) 0:00 :until 0:04 :fade-out 2.0)))
... (texture stueck.v (seconds 3.0))''', 1, (2, 1))[0][0])
'2x1[(0.5 0.25 0.0 0.5);(0.5 0.25 0.0 0.5)]'
```

Ein Film und eine Rechnung in einer Spur, und eine Rechnung auf dem Film:

```pycon
>>> pictures('''(Control hell :default 0.5)
... (Video a :file "a.mp4")
... (Timeline stueck (Track v (Clip a 0:00 :until 0:02) (Clip (fn [t] (* (control hell) (texture a t))) 0:02)))
... (let [n (+ (prev n -1) 1)] (texture stueck.v (seconds (if (= n 0) 1.0 4.0))))
... ;; @ 0 a (Video :fps 10 :duration 60.0 :size 1 1)''', 2)
[10.0, 10.0]
```

Eine Zahl, ein Raster aus Zahlen und ein Volumen sind keins:

```fuga finding=E-TYP-09@2,E-TYP-09@3,E-TYP-09@4 size=2x1
(Timeline stueck
  (Track a (Clip (fn [t] 1.0) 0:00))
  (Track b (Clip (fn [t] (generate (rel 1.0) (fn [p] 1.0))) 0:00))
  (Track c (Clip (fn [t] (generate (vox 2 2 2) (fn [p] (rgba 1.0 0.5 0.0 1.0)))) 0:00)))
[(texture stueck.a (seconds 3.0)) (texture stueck.b (seconds 3.0)) (texture stueck.c (seconds 3.0))]
```

Hat es eine andere Größe, scheitert die Form in diesem Tick ([[RASTER-24]]); das Modell zeigt den fehlenden Wert als `_`:

```fuga clean value=_ size=2x1
(Timeline stueck
  (Track v (Clip (fn [t] (generate (rel 0.5) (fn [p] (rgba 1.0 0.5 0.0 1.0)))) 0:00)))
(texture stueck.v (seconds 3.0))
```
