---
type: rule
id: SWAP-58
title: "Zustand auf der GPU ist flüchtig"
status: proposed
source: "korpus/befunde.md B1 Regel 1"
---
# SWAP-58 Zustand auf der GPU ist flüchtig

> GPU-Werte (`Texture`, `GpuValue`, Pool ohne `:domain :cpu`; Wortlaut nach W7) sind **flüchtig**.

Aus B1 Regel 1, Satz 3. Flüchtig heißt: Ein Swap darf den Wert verlieren, ohne dass jemand es bestätigt (B1 Regel 3, letzte Zeile der Tabelle: „Verlust bestätigt: niemand“). Findet ein flüchtiger Wert in Fassung B seinen Platz, bleibt er wie jeder andere ([[SWAP-08]], [[SWAP-10]]). Ein Bild, das sich mit jedem Tick aufhellt, wächst weiter, auch wenn der Swap ändert, was daneben steht:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[30.0;30.0],2x1[40.0;40.0] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 2
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  (* 10.0 s))
```

Ebenso eine Rückkopplung, die das vorige Bild Texel für Texel liest, wie ein Schweif, der ausklingt; der Swap ändert nur, wie hell er gezeigt wird:

```fuga clean value=2x2[0.5;0.5|0.5;0.5],2x2[0.75;0.75|0.75;0.75],2x2[1.75;1.75|1.75;1.75] size=2x2
(let [leer (generate (rel 1.0) (fn [p] 0.0))
      r (generate (rel 1.0) (fn [p] (+ 0.25 (* 0.5 (texel (prev r leer) p.px)))))]
  (* r 2.0))
;; === swap 2
(let [leer (generate (rel 1.0) (fn [p] 0.0))
      r (generate (rel 1.0) (fn [p] (+ 0.25 (* 0.5 (texel (prev r leer) p.px)))))]
  (* r 4.0))
```

Fällt die Rückkopplung weg, gilt der Swap sofort:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[0.5;0.5] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 2
(fill (rel 1.0) 0.5)
```

Dieselbe Änderung an einer Zahl auf der CPU braucht `confirm` ([[SWAP-12]]); ohne läuft Fassung A weiter:

```fuga clean value=1.0,2.0,3.0
(let [s (+ (prev s 0.0) 1.0)]
  s)
;; === swap 2
0.5
```

Ebenso ein Pool auf der GPU und ein `GpuValue`, den ein `readback` liest:

```fuga clean value=gpu<1|_|_>,gpu<1|1|_>,0
(let [ps (append (prev ps (pool Int :capacity 3)) [1])]
  ps)
;; === swap 2
0
```

```fuga clean value=0.5,2.0,7.0 size=2x1
(let [m (mean (fill (rel 1.0) 2.0) :else 0.0)]
  (readback m 0.5))
;; === swap 2
7.0
```

Der Zustand eines Elements liegt dort, wo sein Pool liegt. Hier zählt jeder Platz eines Pools auf der GPU seine Ticks, und der Zähler darf verschwinden:

```fuga clean value=gpu<1|1>,gpu<2|2>,gpu<0|1> size=2x1
(for-each [p (pool Int :capacity 2 :init (fn [i] i))]
  (let [n (+ (prev n 0) 1)] n))
;; === swap 2
(pool Int :capacity 2 :init (fn [i] i))
```

Was ein `readback` länger zurück sah, als es in der neuen Fassung blickt ([[GPU-57]]), hält es danach nicht mehr. Hat es einen Weg in die Logik, ist das ein Verlust ([[SWAP-59]]). Hier geht `:delay` von 3 auf 2 und wieder auf 3, und in dem Tick, für den es keinen Wert hat, gibt es seinen Startwert:

```fuga clean value=0.0,0.0,0.0,1.0,3.0,0.0,4.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      g (mean (fill (rel 1.0) t) :else 0.0)]
  (readback g 0.0 :delay 3))
;; === swap 4
(let [t (+ (prev t 0.0) 1.0)
      g (mean (fill (rel 1.0) t) :else 0.0)]
  (readback g 0.0 :delay 2))
;; === swap 5
(let [t (+ (prev t 0.0) 1.0)
      g (mean (fill (rel 1.0) t) :else 0.0)]
  (readback g 0.0 :delay 3))
```

Liest es in der neuen Fassung einen Namen und vorher einen eigenen Ausdruck, hält es nicht mehr, was der zuletzt gab, denn jetzt blickt es auf den Namen zurück ([[PREV-02]]). Was es davor sah, gibt es noch; im Tick danach fehlt ihm ein Wert:

```fuga clean value=0.0,0.0,1.0,2.0,0.0,4.0,5.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0 :delay 2))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      h (mean (fill (rel 1.0) t) :else 0.0)]
  (readback h 0.0 :delay 2))
```

Umgekehrt ebenso, solange `h` eine Zelle bleibt, hier wegen des ersten `readback`:

```fuga clean value=[0.0|0.0],[1.0|0.0],[2.0|1.0],[3.0|2.0],[4.0|0.0],[5.0|4.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      h (mean (fill (rel 1.0) t) :else 0.0)]
  [(readback h 0.0) (readback h 0.0 :delay 2)])
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      h (mean (fill (rel 1.0) t) :else 0.0)]
  [(readback h 0.0) (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0 :delay 2)])
```

Blickt danach nichts mehr auf `h` zurück, hat sein Wert in der neuen Fassung keinen Platz, und das `readback` beginnt neu ([[SWAP-62]]):

```fuga clean value=0.0,0.0,1.0,0.0,0.0,4.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      h (mean (fill (rel 1.0) t) :else 0.0)]
  (readback h 0.0 :delay 2))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      h (mean (fill (rel 1.0) t) :else 0.0)]
  (readback (+ h 0.0) 0.0 :delay 2))
```

Ein Feldpfad blickt auf den Namen vor seinem Punkt zurück ([[LET-07]]) und hält den ganzen Wert dieses Namens. Was ein `readback` sah, geht deshalb nur mit, wenn es auch danach einen Wert desselben Typs hält. Was ein eigener Ausdruck gab, ist kein Wert, aus dem der Feldpfad ein Feld läse; das `readback` beginnt neu:

```fuga clean value=0.0,0.0,1.0,0.0,0.0,4.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))]
  (readback (+ v.x 0.0) 0.0 :delay 2))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))]
  (readback v.x 0.0 :delay 2))
```

Umgekehrt ebenso, auch wo `v` eine Zelle bleibt, und zwischen zwei Namen von verschiedenem Typ:

```fuga clean value=[0.0|0.0],[1.0|0.0],[2.0|1.0],[3.0|0.0],[4.0|0.0],[5.0|4.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))]
  [(readback v.x 0.0) (readback v.x 0.0 :delay 2)])
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))]
  [(readback v.x 0.0) (readback (+ v.x 0.0) 0.0 :delay 2)])
```

```fuga clean value=[0.0|0.0],[1.0|0.0],[2.0|1.0],[3.0|0.0],[4.0|0.0],[5.0|40.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))
      h (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)]
  [(readback v.x 0.0) (readback v.x 0.0 :delay 2)])
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))
      h (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)]
  [(readback v.x 0.0) (readback h 0.0 :delay 2)])
```

Haben beide Namen denselben Typ, gibt es im ersten Tick nach dem Swap noch, was es sah, wie ohne Feldpfad:

```fuga clean value=[0.0|0.0|0.0],[1.0|10.0|0.0],[2.0|20.0|1.0],[3.0|30.0|2.0],[4.0|40.0|30.0],[5.0|50.0|40.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))
      w (mean (fill (rel 1.0) (vec2 (* 10.0 t) 0.0)) :else (vec2 0.0 0.0))]
  [(readback v.x 0.0) (readback w.x 0.0) (readback v.x 0.0 :delay 2)])
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))
      w (mean (fill (rel 1.0) (vec2 (* 10.0 t) 0.0)) :else (vec2 0.0 0.0))]
  [(readback v.x 0.0) (readback w.x 0.0) (readback w.x 0.0 :delay 2)])
```

```fuga clean value=[0.0|0.0|0.0],[1.0|10.0|0.0],[2.0|20.0|1.0],[3.0|30.0|2.0],[4.0|40.0|30.0],[5.0|50.0|40.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) t) :else 0.0)
      w (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)]
  [(readback v 0.0) (readback w 0.0) (readback v 0.0 :delay 2)])
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) t) :else 0.0)
      w (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)]
  [(readback v 0.0) (readback w 0.0) (readback w 0.0 :delay 2)])
```

Bleibt der Name, bleibt alles, was es sah, auch wo es danach ein anderes Feld liest oder der Name anders heißt ([[SWAP-60]]):

```fuga clean value=0.0,0.0,1.0,20.0,30.0,40.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t (* 10.0 t))) :else (vec2 0.0 0.0))]
  (readback v.x 0.0 :delay 2))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t (* 10.0 t))) :else (vec2 0.0 0.0))]
  (readback v.y 0.0 :delay 2))
```

```fuga clean value=0.0,0.0,1.0,2.0,3.0,4.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      v (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))]
  (readback v.x 0.0 :delay 2))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      hell (mean (fill (rel 1.0) (vec2 t 0.0)) :else (vec2 0.0 0.0))]
  (readback hell.x 0.0 :delay 2))
```

Auch ein weiterer Swap holt den Wert nicht zurück. Das zweite `readback` liest hier nur im dritten Tick `h`, und im vierten hat es wieder nichts gesehen:

```fuga clean value=[0.0|0.0],[10.0|1.0],[20.0|20.0],[30.0|0.0],[40.0|4.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      h (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)]
  [(readback h 0.0) (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0)])
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      h (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)]
  [(readback h 0.0) (readback h 0.0)])
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      h (mean (fill (rel 1.0) (* 10.0 t)) :else 0.0)]
  [(readback h 0.0) (readback (mean (fill (rel 1.0) t) :else 0.0) 0.0)])
```

Bleibt der Pool auf der GPU, zählt er weiter ([[SWAP-07]]):

```fuga clean value=gpu<1|1>,gpu<2|2>,gpu<30|30> size=2x1
(for-each [p (pool Int :capacity 2 :init (fn [i] i))]
  (let [n (+ (prev n 0) 1)] n))
;; === swap 2
(for-each [p (pool Int :capacity 2 :init (fn [i] i))]
  (let [n (+ (prev n 0) 1)] (* 10 n)))
```

Auch, was sich dort ein Operator merkt, bleibt. Für keines der Elemente ist es nach dem Swap wieder das erste Mal ([[STATE-03]]):

```fuga clean value=gpu<1|1>,gpu<0|0>,gpu<20|20> size=2x1
(for-each [p (pool Int :capacity 2 :init (fn [i] i))]
  (if (first?) 1 0))
;; === swap 2
(for-each [p (pool Int :capacity 2 :init (fn [i] i))]
  (if (first?) 10 20))
```

Ein Zuordnungshinweis gilt auch für ein Bild ([[SWAP-35]]). Hier heißt das Nachbild anders und klingt jetzt aus, und es beginnt dort, wo es war:

```fuga finding=W-HINWEIS-39@5 value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[3.0;3.0],2x1[2.5;2.5],2x1[2.25;2.25] size=2x1
(let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)]
  s)
;; === swap 3
(Moved [main s] [main nachbild])
(let [nachbild (+ (* 0.5 (prev nachbild (fill (rel 1.0) 0.0))) 1.0)]
  nachbild)
```

Es zählt der Typ der Zelle (B1 Regel 1, Satz 1). Eine Liste ist ein Wert der CPU, auch eine aus Texturen; sie zu verlieren braucht eine Bestätigung:

```fuga clean value=1,1,1 size=2x1
(let [bilder (prev bilder [(fill (rel 1.0) 1.0)])]
  (count bilder))
;; === swap 2
0
```

Ein Operator mit Zustand, der ein Bild oder einen `GpuValue` glättet oder verzögert, hält seinen Zustand auf der GPU, wie das `prev` von Hand:

```fuga clean value=2x1[1.0;1.0],2x1[1.1535181999206543;1.1535181999206543],2x1[30.0;30.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (smooth (fill (rel 1.0) t) 0.1))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 10.0 t)))
```

```fuga clean value=2x1[1.0;1.0],2x1[1.1535181999206543;1.1535181999206543],2x1[30.0;30.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)
      hell (smooth (mean (fill (rel 1.0) t) :else 0.0) 0.1)]
  (fill (rel 1.0) hell))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 10.0 t)))
```

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[1.0;1.0],2x1[2.0;2.0],2x1[5.0;5.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (delay (fill (rel 1.0) t) 0.03))
;; === swap 4
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) t))
```

Steht er in einem eigenen Operator mit einer Typvariablen, sagt der Aufruf, was sie ist ([[TYPE-08]]):

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[1.0;1.0],2x1[4.0;4.0] size=2x1
(defop spaet [(x a)] -> a (delay x 0.03))
(let [t (+ (prev t 0.0) 1.0)]
  (spaet (fill (rel 1.0) t)))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) t))
```

Glättet er eine Zahl, liegt sein Zustand auf der CPU, auch wenn sie danach in ein Bild geht, und Fassung A läuft weiter:

```fuga clean value=2x1[1.0;1.0],2x1[1.1535181999206543;1.1535181999206543],2x1[1.4369869232177734;1.4369869232177734] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (smooth t 0.1)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 10.0 t)))
```

Auch ein `delay` über einen Pool auf der GPU, neben einem Pool der CPU:

```fuga clean value=gpu<1.0|1.0>,gpu<1.0|1.0>,77.0 effects=2->q,2->q,-
(let [c (pool Int :capacity 2 :domain :cpu :init (fn [i] i))
      x (pool Float :capacity 2 :init (fn [i] 1.0))]
  (do (send (count c) -> q) (delay x 0.03)))
;; === swap 2
77.0
```

Ebenso, wo ein `do` oder ein `reset-when` um den Pool steht:

```fuga clean value=gpu<_|_>,gpu<_|_>,77.0 effects=2->q;2->r,2->q;2->r,-
(let [c (pool Int :capacity 2 :domain :cpu :init (fn [i] i))]
  (do (send (count c) -> q)
      (delay (do (send 2 -> r) (reset-when false (pool Float :capacity 2))) 0.03)))
;; === swap 2
77.0
```

Verzögert es den Pool auf der CPU, läuft Fassung A weiter:

```fuga clean value=<0|1>,<0|1>,<0|1>
(let [c (pool Int :capacity 2 :domain :cpu :init (fn [i] i))
      x (pool Float :capacity 2)]
  (delay c 0.03))
;; === swap 2
77.0
```

Zeigt der Text nicht, welchen der beiden es bekommt, weiß das Modell nicht, ob der Swap ihn verlieren darf, und hält an (Kasten `pool-domains` in [[64-collections]]):

```fuga clean open=pool-domains ticks=3
(let [c (pool Int :capacity 2 :domain :cpu :init (fn [i] i))
      x (pool Int :capacity 2)
      f (fn [p] p)]
  (do (send (count c) -> q) (delay (f x) 0.03)))
;; === swap 2
77.0
```

Kommt es für den Swap nicht darauf an, geht er. Hier verliert er nichts:

```fuga clean value=gpu<_|_>,gpu<1|_>,gpu<_|_>,gpu<2|_>
(let [c (pool Int :capacity 2 :domain :cpu)
      f (fn [p] (append p [1]))
      alt (prev neu (pool Int :capacity 2))
      neu (f alt)]
  alt)
;; === swap 2
(let [c (pool Int :capacity 2 :domain :cpu)
      f (fn [p] (append p [2]))
      alt (prev neu (pool Int :capacity 2))
      neu (f alt)]
  alt)
```

Kommt der Wert aus einem Operator, der sich selbst aufruft, folgt das Modell nur dem ersten Aufruf. Den Pool auf der CPU verliert der Swap auch dann nicht:

```fuga clean value=<1.0|1.0>,<1.0|1.0>,<1.0|1.0>
(defop rek [(n Int) (x a)] -> a (if (< n 1) x (rek (- n 1) x)))
(defop halt [(x a)] -> a (prev x x))
(halt (rek 2 (pool Float :capacity 2 :domain :cpu :init (fn [i] 1.0))))
;; === swap 2
77.0
```

Und ein Bild geht auch neben einem solchen Aufruf ohne Bestätigung:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[30.0;30.0],2x1[40.0;40.0] size=2x1
(defop rek [(n Int) (x Float)] -> Float (if (< n 1) x (rek (- n 1) x)))
(defop halt [(x (Texture Float))] -> (Texture Float) (prev x x))
(let [t (+ (prev t 0.0) (rek 2 1.0))]
  (if (> t 9.0) (halt (fill (rel 1.0) t)) (fill (rel 1.0) t)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 10.0 t)))
```

Hält ein `every-when` ein Bild, gehört alles, was es sich dazu merkt, etwa die Zeit seit dem letzten Lauf, zu dieser Zelle:

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[0.5;0.5] size=2x1
(let [t (+ (prev t 0) 1)
      b (every-when (= t 5) (fill (rel 1.0) 1.0))]
  b)
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (fill (rel 1.0) (if (= t 3) 0.5 0.0)))
```

Auch wo es noch keins hält. Hier scheitert das Bild in jedem Tick:

```fuga finding=W-HINWEIS-30@2 value=2x1[3.0;3.0],2x1[3.0;3.0],2x1[4.0;4.0] size=2x1
(let [t (+ (prev t 0) 1)]
  (try (every-when (= t 9) (if (< t 9) (raise "x") (fill (rel 1.0) 2.0))) :else (fill (rel 1.0) 3.0)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (fill (rel 1.0) (if (= t 3) 4.0 5.0)))
```

Im Wert eines `fill` liegt ein `GpuValue` ebenso auf der GPU wie daneben:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[9.0;9.0] size=2x1
(fill (rel 1.0) (let [m (+ (prev m (mean (fill (rel 1.0) 0.0) :else 0.0)) 1.0)] m))
;; === swap 2
(fill (rel 1.0) 9.0)
```

Ebenso, wo schon seine Bedingung scheitert:

```fuga finding=W-HINWEIS-30@1 value=_,_,2x1[1.0;1.0] size=2x1
(every-when (raise "c") (generate (rel 1.0) (fn [p] 1.0)))
;; === swap 2
(generate (rel 1.0) (fn [p] 1.0))
```

Steht der flüchtige Zustand in einem Zweig, darf der Swap auch den löschen: Außer ihm fragt dort niemand, ob der Zweig lief ([[SWAP-34]]). Das gilt für eine Rückkopplung, ein `every-when`, ein `smooth` über ein Bild, ein `readback` und den Zustand eines Elements:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[0.75;0.75] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (if (< t 9.0)
    (let [s (+ (prev s (fill (rel 1.0) 0.0)) 1.0)] s)
    (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 0.25 t)))
```

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[0.75;0.75] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (if (< t 9.0)
    (every-when (= t 5.0) (fill (rel 1.0) 1.0))
    (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 0.25 t)))
```

```fuga clean value=2x1[1.0;1.0],2x1[1.1535181999206543;1.1535181999206543],2x1[30.0;30.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (if (< t 9.0) (smooth (fill (rel 1.0) t) 0.1) (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 10.0 t)))
```

```fuga clean value=0.5,2.0,6.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      m (mean (fill (rel 1.0) 2.0) :else 0.0)]
  (if (< t 9.0) (readback m 0.5) 0.0))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (* 2.0 t))
```

```fuga clean value=gpu<1|1>,gpu<2|2>,gpu<0|1> size=2x1
(for-each [p (pool Int :capacity 2 :init (fn [i] i))]
  (if (< p 9) (let [n (+ (prev n 0) 1)] n) 0))
;; === swap 2
(pool Int :capacity 2 :init (fn [i] i))
```

Ebenso der Zustand eines Operators, den der Zweig aufruft. Hier hält `halt` ein Bild, danach eine Zahl, und dann läuft Fassung A weiter:

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[0.75;0.75] size=2x1
(defop halt [(x a)] -> a (prev x x))
(let [t (+ (prev t 0.0) 1.0)]
  (if (< t 9.0) (halt (fill (rel 1.0) 1.0)) (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 0.25 t)))
```

```fuga clean value=1.0,1.0,1.0 size=2x1
(defop halt [(x a)] -> a (prev x x))
(let [t (+ (prev t 0.0) 1.0)]
  (if (> t 9.0) (halt 0.0) 1.0))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (* 0.25 t))
```

Fragt ein `(entered?)` nach dem Zweig, ist sein Verlust einer, und Fassung A läuft weiter:

```fuga clean value=2x1[5.0;5.0],2x1[6.0;6.0],2x1[7.0;7.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (if (< t 9.0)
    (let [s (+ (prev s (fill (rel 1.0) 0.0)) (if (entered?) 5.0 1.0))] s)
    (fill (rel 1.0) 0.0)))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)]
  (fill (rel 1.0) (* 0.25 t)))
```

## Modell

`of_cell` sagt, zu welcher Zelle eine andere gehört: Was eine Form sich neben ihrem Wert merkt, gehört zu ihm. `on_gpu` sagt, ob diese auf der GPU liegt; wo der Text und nicht der Wert es sagt, wie bei einem `every-when`, das noch nichts oder nichts mehr hält, sieht `gives_gpu` nach, was die Aufrufe darum einer Typvariablen und einem Parameter geben. `transient` sagt, welche Zellen einer Island flüchtig sind, und `fleeting` dasselbe für den Text, auch für das, was noch nicht lief ([[SWAP-34]]); die übrigen auf der GPU nimmt [[SWAP-59]] aus.

```python
def of_cell(cell, side):
    """The cell this one belongs to: itself where a name holds it or where it is the bit of a context, else the value of its form,
    also for what an every-when notes at its context (ENTER-08)."""
    place, name = cell
    if name in (ENTRY, ENTRIES) or names_cell(cell, side.facts.bindings, side):
        return cell
    return (name[1] if isinstance(name, tuple) and name[0] == ENTRY else place), None


def within_gpu_body(place, side):
    """Does this place, of the text or of the run, lie in an element of a pool on the GPU?"""
    loops = [written(place[:i]) for i, step in enumerate(place) if isinstance(step, tuple)] or loops_around(written(place), side)
    return any('gpu-pool' in known(n, kinds_in(n, side.facts), side.facts) for n in map(side.nodes.get, loops))


UNSAID = []               # while a swap runs: whether a pool whose side the text does not show lies on the GPU; and the lines where it asked (swap)


def gives_gpu(node, calls, side):
    """Does an expression give a raster, a value or a pool on the GPU, in the operator to which these calls lead?"""
    typ = substituted(final_type(node, typing(side.facts)), types_at(sum((at + (AT,) for at in calls), ()), tuple(side.trees)))
    if getattr(typ, 'name', '') == 'Pool':
        there = [pool_on_gpu(n, typing(side.facts)) for n, _ in pool_sources(node, calls, side, [])]
        if None in there:
            UNSAID.append(node.line)
        return all(UNSAID[0] if on is None else on for on in there)
    return bool(shape(typ))


def on_gpu(cell, state, side):
    """Does this cell lie on the GPU: a raster or a pool there, what an operator with state keeps to give one, what a readback
    waits for, what an every-when notes for one that it does not hold, or anything in an element of such a pool?"""
    own = of_cell(cell, side)
    value, form = state.get(own), side.nodes.get(site(own))
    return (isinstance(value, Raster) or isinstance(value, Pool) and value.gpu or within_gpu_body(own[0], side)
            or value is None and head_of(form) == 'every-when' and gives_gpu(form, calls_around(own), side)
            or cell[1] in CELL_TYPES and gives_gpu(side.nodes[site(cell)], calls_around(cell), side)
            or own[1] is None and built_in(side.nodes[site(own)], side.facts) == 'readback')


def readback_of(cell, side):
    """The readback that notes something in this cell; None for any other cell."""
    form = side.nodes.get(site(cell))
    return form if of_cell(cell, side)[1] is None and built_in(form, side.facts) == 'readback' else None


def awaited(cell, side):
    """The cell of the name whose value a readback gives a tick later, for what the readback notes beside it; None for any other cell."""
    form = readback_of(cell, side)
    b = form and binding_at(form.items[1], side)
    return b and name_in_run(b, cell[0], side)


def noted_type(cell, side):
    """The type of what a readback has seen: that of the name it looks at, also where it reads a field of it (LET-07), else that of
    its own expression."""
    name = awaited(cell, side)
    return cell_type(name, side) if name else side.types.get(readback_of(cell, side).items[1].path)


def looks_elsewhere(cell, there, pairs, top):
    """Does what a readback of A noted say nothing to that of B, where these pairs say which cell of A each of B takes over? The
    name it looked at has no place in B (SWAP-62), or that of B looks at a value of another type."""
    looked = awaited(cell, top.a)
    if looked and looked not in pairs.values():
        return True
    return None not in (readback_of(cell, top.a), readback_of(there, top.b)) and noted_type(cell, top.a) != noted_type(there, top.b)


def misses_last(cell, there, top):
    """Did the readback look at a name in A and in B at an expression of its own, whose value of the last tick nobody noted?"""
    return awaited(cell, top.a) is not None and readback_of(there, top.b) is not None and awaited(there, top.b) is None


def out_of_reach(cell, side):
    """Is it what a readback saw longer ago than it looks back in this version (GPU-57), or what its own expression gave,
    where it reads the cell of a name in this one (PREV-02)?"""
    name = cell[1]
    return (name is None and awaited(cell, side) is not None
            or isinstance(name, tuple) and name[0] == READBACK and name[-1] > delay_of(readback_parts(side.nodes[site(cell)])[2]))


def fleeting(side, island):
    """The state in the text of an island that a swap may lose without a confirmation, whether or not it has run: its place
    and the calls that lead to it."""
    names = {p.place: p.target.binding for p in side.facts.notes.get('prevs', []) if p.target and p.target.binding}
    there = [(p, calls) for root, calls in bodies_run(side, island) for p in state_places(side.facts)
             if lies_in(p, root) and p in side.nodes and head_of(side.nodes[p]) != 'xfade'
             and (gives_gpu(side.nodes[p], calls, side) or within_gpu_body(p, side) or built_in(side.nodes[p], side.facts) == 'readback')]
    kept = read_back(side, island) if there else ()
    cells = [(cell_place(names[p], side.facts), names[p].name) if p in names else (p, None) for p, calls in there]
    return [(p, calls) for (p, calls), cell in zip(there, cells) if expression_of(cell, side, calls) not in kept]


def transient(state, side, island):
    """The cells of an island that a swap may lose without a confirmation."""
    there = [c for c in state if on_gpu(c, state, side)]
    kept = read_back(side, island) if there else ()
    return {c for c in there if expression_of(of_cell(c, side), side) not in kept}
```
