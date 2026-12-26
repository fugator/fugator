---
type: rule
id: SWAP-69
title: "Welches Bild noch das von vorher ist"
status: interpretation
source: "Auslegung von [[SWAP-64]], „das Raster, das dabei in der Zelle liegt“"
implementation: "`after_swap` in [[SWAP-64]]: Es ist dasselbe Objekt."
---
# SWAP-69 Welches Bild noch das von vorher ist

> Legt die neue Fassung das Bild, das beim Swap in einer Zelle lag, nur wieder in diese Zelle, ist es noch dasselbe Bild, solange die Zelle nicht neu beginnt; rechnet sie es neu, ist es ein anderes, auch wenn jedes Texel gleich bleibt.

[[SWAP-64]] rechnet das Bild um, das beim Swap in der Zelle liegt; was die neue Fassung hineinlegt, behält seine Größe. Offen ist dort, was gilt, wenn sie das alte Bild selbst wieder hineinlegt. Weitergereicht wird es durch einen Namen, eine Zelle, einen Zweig, einen Aufruf oder einen Record. `s` ist hier in jedem Tick das Bild, das `b` aus dem ersten hält, und `prev` liest es in der neuen Größe:

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],1x1[0.5],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      s b]
  (prev s (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      s b]
  (prev s (fill (rel 0.5) 0.0)))
```

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],1x1[0.5] size=2x1
(defop durch [(x (Texture Float)) (an Bool)] -> (Texture Float) (if an x (fill (rel 1.0) 9.0)))
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      s (durch b (> t 0))]
  (prev s (fill (rel 1.0) 0.0)))
;; === swap 2
(defop durch [(x (Texture Float)) (an Bool)] -> (Texture Float) (if an x (fill (rel 1.0) 9.0)))
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      s (durch b (> t 0))]
  (prev s (fill (rel 0.5) 0.0)))
```

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],1x1[0.5] size=2x1
(defrecord Schicht (bild (Texture Float)) (nr Int))
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      oben (Schicht :bild b :nr t)
      s oben.bild]
  (prev s (fill (rel 1.0) 0.0)))
;; === swap 2
(defrecord Schicht (bild (Texture Float)) (nr Int))
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      oben (Schicht :bild b :nr t)
      s oben.bild]
  (prev s (fill (rel 0.5) 0.0)))
```

Rechnet sie es, ist es ein neues, auch bei `(+ b 0.0)`. Nur im ersten Tick nach dem Swap liegt noch das alte in der Zelle:

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      s (+ b 0.0)]
  (prev s (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      s (+ b 0.0)]
  (prev s (fill (rel 0.5) 0.0)))
```

Ebenso eine Komponente, die sie einem gehaltenen Bild entnimmt:

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv)))
      s b.x]
  (prev s (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv)))
      s b.x]
  (prev s (fill (rel 0.5) 0.0)))
```

Auch eine Überblendung rechnet ihr Bild, selbst wenn nur einer ihrer Zweige läuft und der es nur weiterreicht:

```fuga finding=W-HINWEIS-30@3,W-HINWEIS-30@10 value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],2x1[0.25;0.75] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      s (xfade (Some t) :time 0.1
          ((Some n) b)
          (_        (fill (rel 1.0) 5.0)))]
  (prev s (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)))
      s (xfade (Some t) :time 0.1
          ((Some n) b)
          (_        (fill (rel 1.0) 5.0)))]
  (prev s (fill (rel 0.5) 0.0)))
```

Beginnt die Zelle nach dem Swap neu, etwa in einem `reset-when` oder in einem neuen Element, liegt in ihr nichts mehr von vorher. Legt die neue Fassung dasselbe Bild hinein, ist es eines, das sie hineinlegt, und behält seine Größe; die Beispiele dazu stehen in [[SWAP-64]].

Das ist nicht entschieden. Dagegen spricht, dass ein Programm sonst nirgends sieht, ob ein Bild dasselbe ist oder nur gleich aussieht. Gälte dagegen jedes Bild, das die neue Fassung in die Zelle legt, als ihres, bliebe ein gehaltenes Bild in seiner alten Größe, sobald ein Tick vergeht, in dem es niemand liest: Im Beispiel mit `(= (mod t 3) 0)` in [[SWAP-64]] käme die neue Größe nie an.
