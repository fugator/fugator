---
type: rule
id: SWAP-64
title: "Ein Bild in einer neuen Größe"
status: decided
decisions:
  - "[[ADR-0176]]"
---
# SWAP-64 Ein Bild in einer neuen Größe

> Gibt ein Swap einem Raster im Startwert einer Zelle eine andere Größe, liest `prev` das Raster, das dabei in der Zelle liegt, danach in dieser Größe.

Satz aus [[ADR-0176]], so wie er bis dahin als Auslegung stand. E17 Regel 10 rechnet die Größe eines Rasters beim Swap um; welche Größe die neue ist, sagt [[RASTER-77]] nur für eine geänderte Bezugsgröße: die im Startwert in diesem Tick. Hier gilt dasselbe für eine Größe, die der Swap im Text ändert. Umgerechnet wird wie dort ([[RASTER-58]]). Aus einem Bild mit halber Auflösung wird eines mit voller, bei 4 × 1:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],4x1[0.25;0.375;0.625;0.75],4x1[0.25;0.375;0.625;0.75] size=4x1
(let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  s)
```

`:resize` gilt auch hier ([[RASTER-71]], [[RASTER-72]]):

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],4x1[0.25;0.25;0.75;0.75] size=4x1
(let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize :nearest)]
  s)
```

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],4x1[0.125;0.375;0.625;0.875] size=4x1
(let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [art :reset
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize art)]
  s)
```

Eine Zelle hinter `:resize` läuft in jedem Tick, in dem das `prev` läuft, nicht erst in dem nach dem Swap ([[INCR-01]]), und im vierten Tick ist `k` schon 4:

```fuga clean value=gpu[3.0],gpu[5.0],gpu[7.0],gpu[6.0] size=2x1
(let [s (+ (prev s (generate (pixels 2 1) (fn [p] p.uv.x))
              :resize (let [k (+ (prev k 0) 1)] (if (> k 3) :reset :nearest)))
           1.0)]
  (sum s))
;; === swap 3
(let [s (+ (prev s (generate (pixels 4 1) (fn [p] p.uv.x))
              :resize (let [k (+ (prev k 0) 1)] (if (> k 3) :reset :nearest)))
           1.0)]
  (sum s))
```

Eine Wirkung darin geschieht in jedem Tick ([[EFFECT-08]], [[EFFECT-09]]):

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75] effects=1->q,1->q size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize (if (do (send 1 -> q) true) :nearest :reset))]
  s)
```

Sie geschieht an ihrer Stelle im Text, also nach dem, was davor steht ([[EFFECT-14]]), und einmal, auch wo der Startwert keinen Wert hat:

```fuga finding=W-ZUSTAND-03@2 value=2x1[0.0;0.0],2x1[2.0;2.0] effects=1->q;2->q,1->q;2->q size=2x1
(let [a (fill (rel 1.0) 1.0)]
  (prev (do (send 1 -> q) (* a 2.0)) (fill (rel 1.0) 0.0) :resize (if (do (send 2 -> q) true) :nearest :reset)))
```

```fuga finding=W-HINWEIS-30@2 value=_,2x1[0.5;0.5] effects=1->q,2->q size=2x1
(let [t (+ (prev t 0) 1)
      s (prev s (if (= t 1) (raise "x") (fill (rel 1.0) 0.5)) :resize (if (do (send t -> q) true) :nearest :reset))]
  s)
```

Steht weder eine Zelle noch eine Wirkung darin, rechnet es nur, wo ein Bild umzurechnen ist, wie hinter einem Namen. Hat es keinen Wert, fehlt er sonst niemandem ([[INCR-04]]), auch nicht nach einem Swap, der die Größe nur anders schreibt:

```fuga finding=W-HINWEIS-30@1 value=2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [s (prev s (generate (pixels 2 1) (fn [p] p.uv.x)) :resize (if (raise "x") :reset :nearest))]
  s)
```

```fuga finding=W-HINWEIS-30@1,W-HINWEIS-30@4 value=2x1[0.5;0.5],2x1[0.5;0.5],2x1[0.5;0.5],2x1[0.5;0.5] size=2x1
(let [s (prev s (fill (rel 1.0) 0.5) :resize (if (raise "x") :reset :nearest))]
  s)
;; === swap 2
(let [s (prev s (fill (pixels 2 1) 0.5) :resize (if (raise "x") :reset :nearest))]
  s)
```

Ändert der Swap die Größe, hat `s` im dritten Tick keinen, und das Bild wartet:

```fuga finding=W-HINWEIS-30@5 value=2x1[0.25;0.75],2x1[0.25;0.75],_,4x1[0.125;0.375;0.625;0.875] size=2x1
(let [s (prev s (generate (pixels 2 1) (fn [p] p.uv.x)) :resize :nearest)]
  s)
;; === swap 2
(let [t (+ (prev t 2) 1)
      s (prev s (generate (pixels 4 1) (fn [p] p.uv.x)) :resize (if (if (= t 3) (raise "x") true) :reset :nearest))]
  s)
```

Auch ein Zweig darin hat dann noch keinen Eintritt, den ein Swap verlieren könnte ([[SWAP-12]]):

```fuga clean value=2x1[0.5;0.5],2x1[0.5;0.5],2x1[1.5;1.5] size=2x1
(let [s (prev s (fill (rel 1.0) 0.5) :resize (if (entered?) :reset :nearest))]
  s)
;; === swap 2
(let [s (prev s (fill (rel 1.0) 0.5))]
  (+ s 1.0))
```

Haben beide keinen, ist es der Fehler des Startwerts, der im Text zuerst steht ([[FAIL-19]]):

```fuga finding=W-HINWEIS-31@3,W-HINWEIS-30@6,W-HINWEIS-30@6 value="ok","ok","start","ok" effects=-,-,3->q,4->q size=2x1
(let [t (+ (prev t 0) 1)
      s (prev s (generate (pixels 2 1) (fn [p] p.uv.x)))]
  (match (catch (+ s 1.0)) ((Ok _) "ok") ((Err e) e.text)))
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (+ (prev s (if (= t 3) (raise "start") (generate (pixels 4 1) (fn [p] p.uv.x))) :resize (if (do (send t -> q) (if (= t 3) (raise "art") true)) :nearest :reset)) 1.0)]
  (match (catch s) ((Ok _) "ok") ((Err e) e.text)))
```

Ein Nachbild wird kleiner und leuchtet weiter nach. Die Größe steht hier an einem Namen, wie bei einem Startwert, den mehrere brauchen:

```fuga finding=W-HINWEIS-39@2,W-HINWEIS-39@6 value=2x1[1.0;1.0],2x1[1.5;1.5],1x1[1.75] size=2x1
(let [leer (fill (rel 1.0) 0.0)
      s (+ (* 0.5 (prev s leer)) (fill (size-of leer) 1.0))]
  s)
;; === swap 2
(let [leer (fill (rel 0.5) 0.0)
      s (+ (* 0.5 (prev s leer)) (fill (size-of leer) 1.0))]
  s)
```

Lässt der Swap die Größe im Startwert, wie sie ist, bleibt auch die in der Zelle, selbst wenn beide verschieden sind. Hier ist der Startwert ein einziger Texel, und der Swap ändert nur seinen Wert:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (pixels 1 1) 0.0)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (pixels 1 1) 0.5)))]
  s)
```

Dieselbe Größe, anders geschrieben, ist keine andere:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (pixels 1 1) 0.0)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (rel 0.5) 0.0)))]
  s)
```

Liest kein `prev` die Zelle gleich nach dem Swap, wird das Bild umgerechnet, sobald eines sie liest:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],1x1[0.0],1x1[0.0],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< t 5)
    (fill (pixels 1 1) 0.0)
    (let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))] s)))
```

Scheitert der Startwert in dem Tick, steht die Größe noch nicht fest, und der Wert fehlt; im nächsten ist er da:

```fuga finding=W-HINWEIS-30@6 value=2x1[0.25;0.75],2x1[0.25;0.75],_,1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (prev s (if (= t 3) (raise "x") (generate (rel 0.5) (fn [p] p.uv.x))))]
  s)
```

Es geht um die Zelle, nicht um das Bild. Hier hält `u` dasselbe Bild wie `s`; der Swap schreibt nur die Größe von `s` anders, und `u` behält seine, obwohl sein Startwert ein einziger Texel ist:

```fuga clean value=1x1[0.0],2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))
      u s]
  (prev u (fill (pixels 1 1) 0.0)))
;; === swap 2
(let [s (prev s (generate (pixels 2 1) (fn [p] p.uv.x)))
      u s]
  (prev u (fill (pixels 1 1) 0.0)))
```

Liest ein Feldpfad nur eine Komponente der Texel ([[RASTER-81]]), geht es um das Bild, zu dem sie gehört. `s.x` hat nach dem Swap die Größe des neuen Startwerts, und danach wieder die, in der die neue Fassung `s` rechnet:

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],2x1[0.25;0.75] size=2x1
(let [s (generate (rel 1.0) (fn [p] p.uv))]
  (prev s.x (fill (rel 1.0) 0.0)))
;; === swap 2
(let [s (generate (rel 1.0) (fn [p] p.uv))]
  (prev s.x (fill (rel 0.5) 0.0)))
```

Liest die neue Fassung eine andere Komponente, liegt dasselbe Bild in der Zelle, und seine Größe misst sich an dem Startwert, den die alte Fassung dafür schrieb. Bleibt der, bleibt das Bild:

```fuga clean value=1x1[0.0],2x1[0.25;0.75],2x1[0.5;0.5] size=2x1
(let [s (generate (pixels 2 1) (fn [p] p.uv))]
  (prev s.x (fill (pixels 1 1) 0.0)))
;; === swap 2
(let [s (generate (pixels 2 1) (fn [p] p.uv))]
  (prev s.y (fill (pixels 1 1) 0.0)))
```

Ändert er sich, wird es umgerechnet, auch wo die alte Fassung das Bild ganz las:

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],2x1[0.25;0.75] size=2x1
(let [s (generate (pixels 2 1) (fn [p] p.uv))
      v (prev s (fill (pixels 2 1) (vec2 0.0 0.0)))]
  v.x)
;; === swap 2
(let [s (generate (pixels 2 1) (fn [p] p.uv))]
  (prev s.x (fill (pixels 1 1) 0.0)))
```

Schrieb die alte Fassung für dieselbe Komponente einen Startwert, gilt der, auch wenn sie das Bild daneben noch in einer anderen Größe begann:

```fuga finding=W-HINWEIS-02@2 value=[1x1[0.0]|2x1[0.0;0.0]],[2x1[0.25;0.75]|2x1[0.5;0.5]],[2x1[0.25;0.75]] size=2x1
(let [s (generate (pixels 2 1) (fn [p] p.uv))]
  [(prev s.x (fill (pixels 1 1) 0.0)) (prev s.y (fill (pixels 2 1) 0.0))])
;; === swap 2
(let [s (generate (pixels 2 1) (fn [p] p.uv))]
  [(prev s.x (fill (pixels 1 1) 0.0))])
```

Liegt das Bild noch ungelesen da, wenn der nächste Swap kommt, zählt weiter die Größe von damals. Der Zweig läuft hier in Tick 1 und 4, und dazwischen wird aus 2x1 erst 1x1 und dann aus `s.x` `s.y`:

```fuga clean value=2x1[0.0;0.0],2x1[9.0;9.0],2x1[9.0;9.0],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)]
  (if (or (= t 1) (= t 4))
    (let [s (generate (pixels 2 1) (fn [p] p.uv))] (prev s.x (fill (pixels 2 1) 0.0)))
    (fill (rel 1.0) 9.0)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (or (= t 1) (= t 4))
    (let [s (generate (pixels 2 1) (fn [p] p.uv))] (prev s.x (fill (pixels 1 1) 0.0)))
    (fill (rel 1.0) 9.0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (or (= t 1) (= t 4))
    (let [s (generate (pixels 2 1) (fn [p] p.uv))] (prev s.y (fill (pixels 1 1) 0.0)))
    (fill (rel 1.0) 9.0)))
```

Ist der Zustand fest ([[SWAP-59]]), verliert er so auch Texel, und der Swap braucht `confirm`; ohne läuft Fassung A weiter:

```fuga clean value=0.0,2.0,6.0,12.0,20.0 size=2x1
(let [s (+ (prev s (fill (pixels 2 1) (vec2 0.0 0.0))) 1.0)
      n (+ (prev n 0.0) (readback (sum s.x) 0.0))]
  n)
;; === swap 2
(let [s (vec2 (+ (prev s.x (fill (pixels 1 1) 0.0)) 1.0) 0.0)
      n (+ (prev n 0.0) (readback (sum s.x) 0.0))]
  n)
```

Wird es größer, geht nichts verloren:

```fuga clean value=0.0,1.0,3.0,9.0,17.0 size=2x1
(let [s (+ (prev s (fill (pixels 1 1) (vec2 0.0 0.0))) 1.0)
      n (+ (prev n 0.0) (readback (sum s.x) 0.0))]
  n)
;; === swap 2
(let [s (vec2 (+ (prev s.x (fill (pixels 2 1) 0.0)) 1.0) 0.0)
      n (+ (prev n 0.0) (readback (sum s.x) 0.0))]
  n)
```

Umgerechnet wird nur das Bild, das beim Swap in der Zelle liegt. Was die neue Fassung selbst hineinlegt, behält seine Größe, auch wenn der Startwert eine andere hat. Hier zieht jeder Tick vom Bild das vorige ab; im ersten nach dem Swap passen die Größen nicht zusammen, danach wieder:

```fuga clean value=2x1[1.0;1.0],2x1[3.0;3.0],_,2x1[7.0;7.0],2x1[9.0;9.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      bild (fill (rel 1.0) (* t t))]
  (- bild (prev bild (fill (rel 1.0) 0.0))))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      bild (fill (rel 1.0) (* t t))]
  (- bild (prev bild (fill (rel 0.5) 0.0))))
```

Ebenso, wenn die Zelle nach dem Swap neu beginnt, auch wenn die neue Fassung dasselbe Bild wieder hineinlegt. Hier löst im zweiten Tick das `reset-when` aus ([[RESET-02]]):

```fuga clean value=2x1[0.0;0.0],1x1[0.0],2x1[1.0;1.0],2x1[1.0;1.0] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (fill (rel 1.0) 1.0))]
  (reset-when (= t 2) (let [s b] (prev s (fill (rel 1.0) 0.0)))))
;; === swap 1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (fill (rel 1.0) 1.0))]
  (reset-when (= t 2) (let [s b] (prev s (fill (rel 0.5) 0.0)))))
```

Und hier fehlt im zweiten Tick das Element 1 und kommt im dritten als neues wieder ([[EACH-18]]):

```fuga finding=W-KOSTEN-01@3,W-KOSTEN-01@7 value=[2x1[0.0;0.0]|2x1[0.0;0.0]],[1x1[1.0]],[1x1[0.0]|1x1[1.0]],[2x1[1.0;1.0]|1x1[1.0]] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (fill (rel 1.0) 1.0))]
  (for-each [x (if (= t 2) [2] [1 2]) :key x] (let [s b] (prev s (fill (rel 1.0) 0.0)))))
;; === swap 1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 1) (fill (rel 1.0) 1.0))]
  (for-each [x (if (= t 2) [2] [1 2]) :key x] (let [s b] (prev s (fill (rel 0.5) 0.0)))))
```

Nimmt der nächste Swap die Größe zurück, wird wieder umgerechnet, auch wenn er schon einen Tick später kommt:

```fuga finding=W-HINWEIS-39@2,W-HINWEIS-39@6,W-HINWEIS-39@10 value=2x1[1.0;1.0],2x1[1.5;1.5],1x1[1.75],2x1[1.875;1.875] size=2x1
(let [leer (fill (rel 1.0) 0.0)
      s (+ (* 0.5 (prev s leer)) (fill (size-of leer) 1.0))]
  s)
;; === swap 2
(let [leer (fill (rel 0.5) 0.0)
      s (+ (* 0.5 (prev s leer)) (fill (size-of leer) 1.0))]
  s)
;; === swap 3
(let [leer (fill (rel 1.0) 0.0)
      s (+ (* 0.5 (prev s leer)) (fill (size-of leer) 1.0))]
  s)
```

Bis ein `prev` es liest, wartet das Bild. Hier liest nur jeder dritte Tick, und bis dahin hält das `every-when` das alte:

```fuga clean value=2x1[1.25;1.75],2x1[1.25;1.75],2x1[2.25;2.75],2x1[2.25;2.75],2x1[2.25;2.75],1x1[3.5],1x1[3.5],1x1[3.5],1x1[4.5] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 3) 0) (+ 1.0 (prev b (generate (rel 1.0) (fn [p] p.uv.x)))))]
  b)
;; === swap 4
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 3) 0) (+ 1.0 (prev b (generate (rel 0.5) (fn [p] p.uv.x)))))]
  b)
```

Liest das `prev` in jedem Tick und das Bild bleibt trotzdem in der Zelle, wird es jedes Mal umgerechnet:

```fuga clean value=2x1[0.0;0.0],2x1[0.25;0.75],1x1[0.5],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 9) (generate (rel 1.0) (fn [p] p.uv.x)))]
  (prev b (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0) 1)
      b (every-when (= t 9) (generate (rel 1.0) (fn [p] p.uv.x)))]
  (prev b (fill (rel 0.5) 0.0)))
```

Einmal gelesen und wieder in die Zelle gelegt, ist es ein Bild der neuen Fassung. Hat der Startwert später in einem Tick eine andere Größe, bleibt es, wie es ist, auch wenn der Swap an seiner Größe nichts geändert hat:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],1x1[0.5],1x1[0.5],1x1[0.5] size=2x1
(let [t (+ (prev t 0) 1)
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (prev s (if (< t 5) (fill (rel 0.5) 0.0) (fill (pixels 1 2) 0.0)))]
  s)
```

Was ein `try` mit `:hold` hält, hat ebenfalls einen Startwert, den hinter `:hold`, und wird mit ihm umgerechnet. Hier misslingt das Bild vom dritten bis zum fünften Tick:

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[1.0;1.0],2x1[1.0;1.0],1x1[1.0],1x1[1.0] size=2x1
(let [t (+ (prev t 0) 1)]
  (try (if (and (> t 2) (< t 6)) (raise "x") (fill (rel 1.0) 1.0)) :hold (fill (rel 1.0) 0.0)))
;; === swap 4
(let [t (+ (prev t 0) 1)]
  (try (if (and (> t 2) (< t 6)) (raise "x") (fill (rel 0.5) 1.0)) :hold (fill (rel 0.5) 0.0)))
```

Ein Operator mit Zustand, der über ein Bild rechnet, beginnt mit dessen erstem Wert ([[STATE-25]]). Ändert der Swap die Größe dort, rechnet er in der neuen weiter, `smooth` mit seinem Stand und `delay` mit den Bildern, die noch unterwegs sind:

```fuga clean value=2x1[1.0;1.0],2x1[1.1535181999206543;1.1535181999206543],2x1[1.4369869232177734;1.4369869232177734],1x1[1.830456256866455] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (smooth (fill (rel 1.0) t) 0.1))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)]
  (smooth (fill (rel 0.5) t) 0.1))
```

```fuga clean value=2x1[1.25;1.75],2x1[1.25;1.75],2x1[1.25;1.75],2x1[2.25;2.75],1x1[3.5],1x1[4.5] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (delay (generate (rel 1.0) (fn [p] (+ t p.uv.x))) 0.03))
;; === swap 4
(let [t (+ (prev t 0.0) 1.0)]
  (delay (generate (rel 0.5) (fn [p] (+ t p.uv.x))) 0.03))
```

Ist das Bild fest, weil es einen Weg in die Logik hat ([[SWAP-59]]), ist ein kleineres ein Verlust („kleineres Raster“, E17 Regel 9) und braucht `confirm`; ohne läuft Fassung A weiter:

```fuga clean value=0.0,2.0,6.0,12.0,20.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

```fuga clean value=0.0,2.0,6.0,9.0,13.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2 confirm
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

Steht ein Verlust fest, kommt es auf die übrigen Bilder nicht an. Ob `b` kleiner wird, weiß das Modell hier nicht, denn sein Startwert hat zwei Größen; `a` wird es sicher, und Fassung A läuft weiter:

```fuga clean value=0.0,5.0,10.0,15.0,20.0 size=4x1
(let [t (+ (prev t 0) 1)
      b (prev b (fill (pixels 1 1) 1.0))
      a (prev a (fill (rel 1.0) 1.0))
      n (+ (prev n 0.0) (readback (+ (sum a) (sum b)) 0.0))]
  n)
;; === swap 2
(let [t (+ (prev t 0) 1)
      b (prev b (if (> t 9) (fill (pixels 2 1) 1.0) (fill (pixels 3 1) 1.0)))
      a (prev a (fill (rel 0.5) 1.0))
      n (+ (prev n 0.0) (readback (+ (sum a) (sum b)) 0.0))]
  n)
```

Ob es kleiner wird, sagt die Bezugsgröße, die der Lauf gerade hat, auch nach einem anderen Swap und nach einem Neustart:

```fuga clean value=0.0,2.0,6.0,0.0,2.0,6.0 size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === restart 3
;; === swap 5
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

Einmal bestätigt genügt. Der zweite Swap ändert an der Größe nichts mehr, obwohl das alte Bild noch wartet, und braucht kein `confirm`:

```fuga clean value=0.0,2.0,4.0,6.0,10.0,114.0,118.0,122.0,125.0 size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 4) 0) (+ 1.0 (prev b (fill (rel 1.0) 0.0))))
      n (+ (prev n 0.0) (readback (sum b) 0.0))]
  n)
;; === swap 4 confirm
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 4) 0) (+ 1.0 (prev b (fill (rel 0.5) 0.0))))
      n (+ (prev n 0.0) (readback (sum b) 0.0))]
  n)
;; === swap 5
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 4) 0) (+ 1.0 (prev b (fill (rel 0.5) 0.0))))
      n (+ (prev n 0.0) (readback (sum b) 0.0))]
  (+ 100.0 n))
```

Welche Größe ein Bild hatte, das noch wartet, gilt für das `prev`, das sie schrieb. Hier halten zwei die beiden Hälften desselben Bilds. Der erste Swap ändert nur für `s.x` etwas, der zweite für keines, und `s.y` behält seine zwei Texel:

```fuga finding=W-HINWEIS-02@3 value=[2x1[0.0;0.0]|1x1[0.0]],[2x1[0.25;0.75]|2x1[0.5;0.5]],[1x1[0.5]|2x1[0.5;0.5]],[1x1[0.5]|2x1[0.5;0.5]] size=2x1
(let [t (+ (prev t 0) 1)
      s (every-when (= t 1) (generate (pixels 2 1) (fn [p] p.uv)))]
  [(prev s.x (fill (pixels 2 1) 0.0)) (prev s.y (fill (pixels 1 1) 0.0))])
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (every-when (= t 1) (generate (pixels 2 1) (fn [p] p.uv)))]
  [(prev s.x (fill (pixels 1 1) 0.0)) (prev s.y (fill (pixels 1 1) 0.0))])
;; === swap 3
(let [t (+ (prev t 0) 1)
      s (every-when (= t 1) (generate (pixels 2 1) (fn [p] p.uv)))]
  [(prev s.x (fill (pixels 1 1) 0.0)) (prev s.y (fill (pixels 1 1) 0.0))])
```

Las die Fassung davor `s.y` nicht, zählt für es, was für die andere Hälfte noch wartet:

```fuga clean value=[2x1[0.0;0.0]],[2x1[0.25;0.75]],[],[1x1[0.5]],[1x1[0.5]] size=2x1
(let [t (+ (prev t 0) 1)
      s (every-when (= t 1) (generate (pixels 2 1) (fn [p] p.uv)))]
  [(prev s.x (fill (pixels 2 1) 0.0))])
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (every-when (= t 1) (generate (pixels 2 1) (fn [p] p.uv)))]
  (if (> t 4) [(prev s.x (fill (pixels 1 1) 0.0))] []))
;; === swap 3
(let [t (+ (prev t 0) 1)
      s (every-when (= t 1) (generate (pixels 2 1) (fn [p] p.uv)))]
  [(prev s.y (fill (pixels 1 1) 0.0))])
```

Auch dieselbe Größe, anders geschrieben, braucht keins, selbst wenn das Bild in der Zelle größer ist als der Startwert:

```fuga clean value=0.0,1.0,102.0,103.0 size=2x1
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (pixels 1 1) 0.0)))
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (rel 0.5) 0.0)))
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  (+ 100.0 n))
```

Ob ein Bild kleiner wird, misst sich am Bild in der Zelle, nicht am Startwert davor. Hier wird nur der Startwert größer, das Bild aber halb so breit, und Fassung A läuft weiter:

```fuga clean value=0.0,2.0,4.0,6.0 size=4x1
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (rel 0.25) 0.0)))
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (rel 0.5) 0.0)))
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  (+ 100.0 n))
```

Wartet es noch auf eine kleinere Größe, die schon bestätigt ist, zählt diese. Im vierten Tick wird es bestätigt schmaler, von 4 auf 1 Texel, im fünften ohne `confirm` wieder breiter, auf 2:

```fuga clean value=0.0,4.0,8.0,12.0,20.0,128.0,136.0,144.0,150.0 size=4x1
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 4) 0) (+ 1.0 (prev b (fill (rel 1.0) 0.0))))
      n (+ (prev n 0.0) (readback (sum b) 0.0))]
  n)
;; === swap 4 confirm
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 4) 0) (+ 1.0 (prev b (fill (rel 0.25) 0.0))))
      n (+ (prev n 0.0) (readback (sum b) 0.0))]
  n)
;; === swap 5
(let [t (+ (prev t 0) 1)
      b (every-when (= (mod t 4) 0) (+ 1.0 (prev b (fill (rel 0.5) 0.0))))
      n (+ (prev n 0.0) (readback (sum b) 0.0))]
  (+ 100.0 n))
```

Größer darf es ohne werden, außer mit `:resize :reset`, das alles verwirft; dort läuft wieder Fassung A weiter:

```fuga clean value=0.0,1.0,3.0,9.0,17.0 size=2x1
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

```fuga clean value=0.0,1.0,3.0,6.0,10.0 size=2x1
(let [s (+ (prev s (fill (rel 0.5) 0.0) :resize :reset) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [s (+ (prev s (fill (rel 1.0) 0.0) :resize :reset) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

Sagt erst der Tick, ob dort `:reset` steht, hält das Modell an (Kasten `gpu-state`):

```fuga clean open=gpu-state size=2x1 ticks=4
(let [t (+ (prev t 0) 1)
      s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (+ (prev s (fill (rel 1.0) 0.0) :resize (if (> t 9) :reset :nearest)) 1.0)
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

Ein Record ist ein Wert der CPU, auch einer mit einem Bild ([[SWAP-58]]). Sein Bild wird ebenso umgerechnet, kleiner aber nur mit `confirm`:

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 1.0) (fn [p] p.uv.x))) :n 1)]
  s.bild)
;; === swap 2
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 0.5) (fn [p] p.uv.x))) :n 1)]
  s.bild)
```

```fuga clean value=2x1[0.25;0.75],2x1[0.25;0.75],1x1[0.5] size=2x1
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 1.0) (fn [p] p.uv.x))) :n 1)]
  s.bild)
;; === swap 2 confirm
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (Lage :bild (prev s.bild (generate (rel 0.5) (fn [p] p.uv.x))) :n 1)]
  s.bild)
```

```fuga clean value=1x1[0.0],2x1[0.25;0.75],2x1[0.25;0.75],2x1[0.25;0.75] size=2x1
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (rel 1.0) (fn [p] p.uv.x)) :n 1))
      u s
      v (prev u (Lage :bild (fill (pixels 1 1) 0.0) :n 1))]
  v.bild)
;; === swap 2 confirm
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (pixels 2 1) (fn [p] p.uv.x)) :n 1))
      u s
      v (prev u (Lage :bild (fill (pixels 1 1) 0.0) :n 1))]
  v.bild)
```

Liest für jedes Bild ein eigenes `prev`, zählt für jedes sein eigener Startwert. Hier wird nur `b` größer, und das braucht kein `confirm`:

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@6 value=1x1[0.5],1x1[0.5],2x1[0.5;0.5] size=4x1
(defrecord Paar (a (Texture Float)) (b (Texture Float)))
(let [s (Paar :a (prev s.a (generate (rel 1.0) (fn [p] p.uv.x))) :b (prev s.b (generate (rel 0.25) (fn [p] p.uv.x))))]
  s.b)
;; === swap 2
(defrecord Paar (a (Texture Float)) (b (Texture Float)))
(let [s (Paar :a (prev s.a (generate (rel 1.0) (fn [p] p.uv.x))) :b (prev s.b (generate (rel 0.5) (fn [p] p.uv.x))))]
  s.b)
```

Ändert der Swap die Größe eines Bilds in einem Record, bleibt, was daneben liegt, wie es ist, auch eine Liste:

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@6 value=[1|2],[1|2],[1|2] size=2x1
(defrecord Paar (b (Texture Float)) (n (List Int)))
(let [s (Paar :b (prev s.b (fill (rel 0.5) 1.0)) :n (prev s.n [1 2]))]
  s.n)
;; === swap 1
(defrecord Paar (b (Texture Float)) (n (List Int)))
(let [s (Paar :b (prev s.b (fill (rel 1.0) 1.0)) :n (prev s.n [1 2]))]
  s.n)
```

Eine Größe hat nur, was ein `prev` liest. Steht ein `prev` allein in einem Zweig, merkt sich die Island an derselben Stelle auch, ob der Zweig lief ([[ENTER-04]]); das übernimmt der Swap, wie es ist. Hier zeigt das Stück ab Tick 3 das vorige Bild, und der Swap ändert nichts:

```fuga clean value=1.0,2.0,2.0,3.0
(defrecord Lage (bild Float) (n Int))
(let [t (+ (prev t 0) 1)
      s (Lage :bild (+ (prev s.bild 0.0) 1.0) :n t)]
  (if (< t 3) s.bild (prev s.bild 0.0)))
;; === swap 2
(defrecord Lage (bild Float) (n Int))
(let [t (+ (prev t 0) 1)
      s (Lage :bild (+ (prev s.bild 0.0) 1.0) :n t)]
  (if (< t 3) s.bild (prev s.bild 0.0)))
```

Beim Programm mit `u` und `v` hält das Modell ohne `confirm` an. Ob das Bild kleiner wird, muss es vor dem Swap wissen, und im Startwert eines ganzen Records folgt es der Größe nicht (Kasten `gpu-state`):

```fuga clean open=gpu-state size=2x1 ticks=4
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (rel 1.0) (fn [p] p.uv.x)) :n 1))]
  s.bild)
;; === swap 2
(defrecord Lage (bild (Texture Float)) (n Int))
(let [s (prev s (Lage :bild (generate (pixels 2 1) (fn [p] p.uv.x)) :n 1))]
  s.bild)
```

Bei Bildern in einer Liste kennt es die Größen auch mit `confirm` nicht und hält an, sobald der Swap am Startwert etwas ändert:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [bilder (prev bilder [(fill (rel 1.0) 1.0)])]
  (count bilder))
;; === swap 2 confirm
(let [bilder (prev bilder [(fill (rel 0.5) 1.0)])]
  (count bilder))
```

Ebenso, wenn erst der Tick sagt, welche Größe der Startwert in der alten Fassung gehabt hätte, und das Bild in der Zelle eine andere hat als der neue:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [t (+ (prev t 0) 1)
      start (if (< t 99) (fill (pixels 1 1) 0.0) (fill (rel 1.0) 0.0))
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s start))]
  s)
;; === swap 2
(let [t (+ (prev t 0) 1)
      start (if (< t 99) (fill (pixels 1 2) 0.0) (fill (rel 1.0) 0.0))
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s start))]
  s)
```

Bei einem festen Bild fragt es das schon beim Swap, wenn dort kein `confirm` steht:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [t (+ (prev t 0) 1)
      start (if (< t 99) (fill (pixels 1 1) 0.0) (fill (rel 1.0) 0.0))
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s start))
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
;; === swap 2
(let [t (+ (prev t 0) 1)
      s (if (= t 1) (generate (rel 1.0) (fn [p] p.uv.x)) (prev s (fill (rel 0.5) 0.0)))
      n (+ (prev n 0.0) (readback (sum s) 0.0))]
  n)
```

Und wenn zwei `prev` die Zelle lesen und ihr Startwert nicht dieselbe Größe hatte:

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@5 open=gpu-state size=2x1 ticks=4
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))]
  [s (prev s (fill (rel 0.5) 0.0))])
;; === swap 2
(let [s (prev s (generate (rel 0.5) (fn [p] p.uv.x)))]
  [s (prev s (fill (rel 0.5) 0.0))])
```

Und wenn ein Operator mit Zustand über eine Rückkopplung rechnet, deren Größe der Swap ändert:

```fuga clean open=gpu-state size=2x1 ticks=4
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  (smooth s 0.1))
;; === swap 2
(let [s (+ (prev s (fill (rel 0.5) 0.0)) 1.0)]
  (smooth s 0.1))
```

## Modell

`size_text` schreibt die Größe eines Rasters im Startwert als Text, soweit es ihr folgt. Ist er in beiden Fassungen gleich, hat der Swap an der Größe nichts geändert. Sonst merkt sich `sizes_before` jedes Raster, das in der Zelle liegt, mit den Texten der alten Größen, denn erst im Tick steht die Bezugsgröße fest. Führt ein Feldpfad in die Texel, merkt es sich das ganze Raster (`way_to`), und wo die alte Fassung diesen Pfad nicht las, zählt, was sie für einen anderen in dasselbe Raster schrieb oder was für den noch wartet (`beside`). Liest eine Form genau dieses Raster ([[SWAP-69]]), vergleicht `after_swap` die beiden Größen und rechnet um; was sie dann liest, ist ein neues. Beginnt eine Zelle neu, vergisst `leave` ([[61-ports]]), was für sie gemerkt war. Kann das Modell der alten Größe nicht folgen, hält es dort an, wenn das Bild eine andere hat als der neue Startwert. Was hinter `:resize` steht, lässt das `prev` aus [[RASTER-70]] weg. Es wartet wie eine Bindung (`waiting` in [[INCR-01]]), bis ein Bild umzurechnen ist; liegt ein Anfang eines Wegs darin, rechnet `reading_after_swap` es in jedem Tick. Ob ein festes Bild kleiner wird, fragt `gets_smaller` schon beim Swap, mit der Bezugsgröße aus dem Lauf; das Modell hält daran nur an, wenn kein Verlust schon feststeht.

```python
def size_text(node, calls, side):
    """The size of the raster that an expression in an instance gives, as a text; one that no longer computes (UNTRACED) where
    the model does not follow it."""
    node, calls = origin(node, calls, side)
    head = built_in(node, side.facts)
    if head in ('generate', 'fill', 'size-of'):
        return size_text(node.items[1], calls, side)
    if head in MEASURES:
        return f"({' '.join([head] + [traced(n, calls, side) for n in node.items[1:]])})"
    return traced(node, calls, side)


def fields_behind(form, cell):
    """The field path by which a prev reads the cell of a name (LET-07)."""
    return tuple(text_of(form.items[1]).split('.')[1:]) if cell[1] else ()


def beginnings(cell, side):
    """What a cell begins with: the start value of each prev that reads it, at an operator with state its first argument,
    each with the field path it stands for and the form it stands in."""
    if cell[1] in CELL_TYPES:
        form = side.nodes[site(cell)]
        return [((), start, form) for start in form.items[1:2]]
    forms = [side.nodes[p.place] for p in side.facts.notes.get('prevs', [])
             if p.head == 'prev' and ((p.place, None) == (site(cell), cell[1]) or p.target and p.target.binding and names_cell(cell, [p.target.binding], side))]
    return [(fields_behind(form, cell), form.items[2], form) for form in forms]


def way_to(value, fields, run):
    """How far a field path leads into this value, and what lies there: a raster has all that comes behind it, which stands for a
    part of its texels."""
    for i, name in enumerate(fields):
        if isinstance(value, Raster):
            return fields[:i], value
        value = field_of(value, name, run)
    return fields, value


def beside(fields, pairs, value, run):
    """What stands beside this field path in these pairs; where none has it, beside each path that leads to the same place in the
    value, as into the texels of one raster."""
    way = way_to(value, fields, run)[0]
    return [x for path, x in pairs if path == fields] or [x for path, x in pairs if way_to(value, path, run)[0] == way]


def start_sizes(cell, fields, value, side, run):
    """The texts of the sizes in what a cell with this value begins with behind this field path."""
    return set(beside(fields, [(path, size_text(start, calls_around(cell), side)) for path, start, form in beginnings(cell, side)], value, run))


def rasters_behind(value, fields, run):
    """The rasters that a field path reads in the value of a cell, as they lie there."""
    return [v for v in contents(way_to(value, fields, run)[1]) if isinstance(v, Raster) and v.size]


def sizes_before(value, cell, there, p, waits, run):
    """The rasters of a cell whose size in the start value the swap may change, each as (field path, raster, the texts of the
    sizes it had there); those of before an earlier swap where this very raster still lies there unread."""
    out, read_before = [], {path for path, start, form in beginnings(cell, p.a)}
    for fields in dict.fromkeys(path for path, start, form in beginnings(there, p.b)):
        now = start_sizes(there, fields, value, p.b, run)
        for raster in rasters_behind(value, fields, run):
            here = [(path, sizes) for path, r, sizes in waits if r is raster and (path == fields or fields not in read_before)]
            waited = beside(fields, here, value, run)
            was = set().union(*waited) or start_sizes(cell, fields, value, p.a, run)
            out += [(fields, raster, was)] if was != now else []
    return out


def measured(text, run):
    """The size that a text of size_text names, in texels; None where it no longer computes."""
    trees = [] if UNTRACED in text else read(text)
    return evaluate(trees[0], Env({}, {}), replace(run, types=types_of(trees))).dims if trees else None


def gets_smaller(value, waits, cell, there, p, run):
    """For each of these rasters that loses something at the size its cell begins with in B, texels or with :reset everything,
    True; for each of which the model does not know it, the stop that says so."""
    for path, start, form in beginnings(there, p.b):
        now = measured(size_text(start, calls_around(there), p.b), run)
        ways = {v and text_of(v) for v in values_shown(form.items[4], p.b.facts)} if without_resize(form) is not form else set()
        for raster, was in [(raster, was) for fields, raster, was in waits if fields == path]:
            texts = start_sizes(cell, path, value, p.a, run)
            sizes = [measured(text, run) for text in texts]
            known = now and len(sizes) == 1 and sizes[0]
            least = tuple(map(min, sizes[0], raster.size)) if known and was != texts else raster.size       # A had yet to read it at its size
            if now and (now == raster.size or sizes == [now]):
                continue
            smaller = now and any(n < m for n, m in zip(now, least))
            if now and not smaller and not ways & {':reset', None}:
                continue
            unknown = not known or not smaller and ways != {':reset'}
            yield Unspecified('gpu-state', f'ob das Bild in Zeile {form.line} kleiner wird') if unknown else True


def listed(value):
    """Does a raster stand in this value where the size of a start value names none for it, as in a list?"""
    if hasattr(value, 'fields'):
        return any(listed(v) for name, v in value.fields)
    return not isinstance(value, Raster) and any(isinstance(v, Raster) and v.size for v in contents(value))


def after_swap(held, cell, fields, begins, node, run, whole=None, resize=lambda: None):
    """What a form reads from its cell, of which this is the whole value where a field path leads into it: a raster that lay
    there when a swap changed the size in what the cell begins with, at the size it has there now (RASTER-77). It comes as
    another object, so that what was read once is no longer changed. begins gives the start value, resize what stands behind
    :resize; only a raster that is converted asks for that (INCR-04)."""
    waits = run.island and run.island.islands and run.island.islands.resized.get(run.island.name, {}).get(cell) or ()
    if waits and isinstance(held, tuple):                # what an operator with state keeps, or a list
        after = [after_swap(v, cell, fields, begins, node, run, None, resize) for v in held]
        return held if all(a is v for a, v in zip(after, held)) else type(held)(after)
    lie = list(contents(held)) if whole is None else rasters_behind(whole, fields, run)
    own = [sizes for path, raster, sizes in waits if path == fields and any(v is raster for v in lie)]
    if not own:
        return held
    start = begins()
    if isinstance(start, NoValue):
        raise Missing(start)
    if listed(start):
        raise Unspecified('gpu-state', f'welche Größe die Bilder in der Zelle in Zeile {node.line} nach dem Swap haben')
    before = [measured(text, run) for sizes in own for text in sizes]
    if into_cell(held_anew(held, start, ':nearest'), None, run) == held or isinstance(start, Raster) and before == [start.size]:
        return replace(held)
    if len(before) != 1 or None in before or not isinstance(start, Raster):
        raise Unspecified('gpu-state', f'ob der Swap die Größe in Zeile {node.line} ändert')
    return into_cell(held_anew(held, start, resize()), None, run)


def reading_after_swap(original):
    def eval_prev(node, env, run):
        found, cell, resizes = {}, cell_of(node, env), without_resize(node) is not node

        def part(k):
            """The start value or what stands behind :resize, which a tick computes once."""
            if k not in found:
                found[k] = tried(evaluate, node.items[k], env, run)
            return found[k]

        def resize():
            return all_of([part(4)])[0].text if resizes else None

        def read():
            value, whole = original(node, env, run), run.cells.get(cell)
            held = read_from_cell(node, cell, whole, run) if cell in run.cells else None
            anew = after_swap(held, cell, fields_behind(node, cell), lambda: part(2), node, run, whole, resize)
            return value if anew is held else from_cell(refilled(anew, lambda: part(2), run))
        value = tried(read)
        if resizes and not run.types.get((WAITS, written(node.items[4].path))):
            part(4)                                       # in every tick (INCR-01), behind what stands before it (EFFECT-14)
        return all_of([value])[0]
    return eval_prev


FORMS['prev'] = reading_after_swap(FORMS['prev'])
```
