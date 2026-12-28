---
type: rule
id: SWAP-46
title: "Gleiche Namen in beiden Fassungen"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`reads` und `names_by_hints` ([[69-swap]]) geben dem, was ein Zuordnungshinweis nennt, in beiden Fassungen denselben Namen; `changed` vergleicht damit, und `keys_of_steps` ([[STEP-34]])"
---
# SWAP-46 Gleiche Namen in beiden Fassungen

> Vergleicht der Swap den Text beider Fassungen, bleibt ein Name, der in beiden steht und den kein Zuordnungshinweis nennt, er selbst; zwei andere sind genau dann gleich, wenn beide nach einem Zuordnungshinweis dasselbe nennen oder etwas, das genau dessen Wert hat.

Satz 16 ([[ADR-0144]]). Der Swap vergleicht den Text eines `every-when`-Körpers ([[EVERY-20]]: „wenn der Swap seinen Code ändert: ihn selbst, seine Literale oder etwas, das er aufruft“). `h` hält, was `t` im ersten Tick war. Wer `t` umbenennt, holt keinen neuen Wert:

```fuga clean value=10,10,110,110
(let [t (+ (prev t 0) 1)
      h (every-when (= t 1) (* 10 t))]
  h)
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)
      h (every-when (= takt 1) (* 10 takt))]
  (+ 100 h))
```

In SZ-02 („Ein Klick, kürzer als ein Bild“) fällt der Klick in Tick 4, und `merker` hebt ihn bis zum Bild in Tick 6 auf. Heißt `merker` nach Tick 4 `blitz`, kommt er trotzdem erst mit dem Bild:

```fuga clean value=false,false,false,false,false,true,true,true,false
(let [t      (+ (prev t 0) 1)
      klick  (= t 4)
      bild   (= (mod t 3) 0)
      merker (if klick true (if (prev bild false) false (prev merker false)))]
  (every-when bild merker))
;; === swap 4
(Moved [main merker] [main blitz])
(let [t      (+ (prev t 0) 1)
      klick  (= t 4)
      bild   (= (mod t 3) 0)
      blitz  (if klick true (if (prev bild false) false (prev blitz false)))]
  (every-when bild blitz))
```

Ebenso bleibt ein Balken stehen, der auf jeden vierten Tick die Höhe übernimmt:

```fuga clean value=10,10,10,10,50,50,50,50,90
(let [t     (+ (prev t 0) 1)
      kick  (= (mod t 4) 1)
      hoehe (* 10 t)]
  (every-when kick hoehe))
;; === swap 2
(Moved [main hoehe] [main pegel])
(let [t     (+ (prev t 0) 1)
      kick  (= (mod t 4) 1)
      pegel (* 10 t)]
  (every-when kick pegel))
```

Ändert sich sonst etwas am Körper, läuft er im nächsten Tick:

```fuga clean value=10,10,60,60
(let [t (+ (prev t 0) 1)
      h (every-when (= t 1) (* 10 t))]
  h)
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)
      h (every-when (= takt 1) (* 20 takt))]
  h)
```

Ebenso der Name eines `defop`, den der Körper aufruft:

```fuga clean value=10,10,110,110
(defop mal [(x Int)] -> Int (* 10 x))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (mal t)))
;; === swap 2
(Moved [mal] [zehnmal])
(defop zehnmal [(x Int)] -> Int (* 10 x))
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (= t 1) (zehnmal t))))
```

Bekommen der `defop` und sein Eingang neue Namen, nennt der zweite Zuordnungshinweis den `defop` in jeder Fassung mit seinem Namen dort:

```fuga clean value=10,10,110,110
(defop mal [(x Int)] -> Int (* 10 x))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (mal t)))
;; === swap 2
(Moved [mal] [zehnmal])
(Moved [mal x] [zehnmal hoehe])
(defop zehnmal [(hoehe Int)] -> Int (* 10 hoehe))
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (= t 1) (zehnmal t))))
```

Oder ein Eingang darin, auch wenn er heißt wie der `defop`:

```fuga clean value=10,10,110,110
(defop f [(x Int)] -> Int (* 10 x))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (f t)))
;; === swap 2
(Moved [f x] [f y])
(defop f [(y Int)] -> Int (* 10 y))
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (= t 1) (f t))))
```

```fuga clean value=10,10,110,110
(defop f [(f Int)] -> Int (* 10 f))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (f t)))
;; === swap 2
(Moved [f f] [f y])
(defop f [(y Int)] -> Int (* 10 y))
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (= t 1) (f t))))
```

Auch die Variable eines `for-each`, in dem ein anderes steht:

```fuga clean value=[[10|20]|[20|40]],[[10|20]|[20|40]],[[110|120]|[120|140]]
(let [t (+ (prev t 0) 1)]
  (for-each [y [1 2]]
    (for-each [x [10 20]]
      (every-when (= t 1) (* x y t)))))
;; === swap 2
(Moved [main t] [main takt])
(Moved [main for-each y] [main for-each zeile])
(Moved [main for-each for-each x] [main for-each for-each spalte])
(let [takt (+ (prev takt 0) 1)]
  (for-each [zeile [1 2]]
    (for-each [spalte [10 20]]
      (+ 100 (every-when (= takt 1) (* spalte zeile takt))))))
```

Oder eine Bindung in einer einzelnen Instanz, die ein Element darin liest:

```fuga clean value=15,15,115,115
(defop z [(t Int)] -> Int
  (let [faktor (* 5 t)]
    (fold 0 (for-each [x [1 2]] (every-when (= t 1) (* x faktor)))
      (fn [a b] (+ a b)))))
(let [t (+ (prev t 0) 1) a (z t)] a)
;; === swap 2
(Moved [main a z faktor] [main a z mal])
(defop z [(t Int)] -> Int
  (let [mal (* 5 t)]
    (fold 100 (for-each [x [1 2]] (every-when (= t 1) (* x mal)))
      (fn [a b] (+ a b)))))
(let [t (+ (prev t 0) 1) a (z t)] a)
```

Ein gruppierter Draht, den ein Element liest:

```fuga clean value=[2|3],[2|3],[102|103],[102|103]
(let [t (+ (prev t 0) 1)]
  (for-each [x [1 2]] (every-when (= t 1) (+ x t))))
;; === swap 2
(Moved [main t] [main t takt t])
(defop takt [] -> Int (let [t (+ (prev t 0) 1)] t))
(let [t (takt)]
  (for-each [x [1 2]] (+ 100 (every-when (= t 1) (+ x t)))))
```

Nennt ein Zuordnungshinweis einen Namen nur in einem Element, ist er in den anderen ein anderer. Das zweite Element holt seinen Wert neu:

```fuga clean value=[3|5],[3|5],[3|7],[3|7]
(let [t (+ (prev t 0) 1)]
  (for-each [x [1 2]]
    (let [n (* 2 x)] (every-when (= t 1) (+ n t)))))
;; === swap 2
(Moved [main for-each (key 0) n] [main for-each (key 0) m])
(let [t (+ (prev t 0) 1)]
  (for-each [x [1 2]]
    (let [m (* 2 x)] (every-when (= t 1) (+ m t)))))
```

Ebenso in einem `for-each`, das in einem anderen steht. Nur das zweite Element im ersten hält seinen Wert, die 21:

```fuga clean value=[[11|21]|[21|41]],[[11|21]|[21|41]],[[13|21]|[23|43]],[[13|21]|[23|43]]
(let [t (+ (prev t 0) 1)]
  (for-each [x [1 2]]
    (for-each [y [10 20]]
      (let [n (* x y)] (every-when (= t 1) (+ n t))))))
;; === swap 2
(Moved [main for-each (key 0) for-each (key 1) n] [main for-each (key 0) for-each (key 1) m])
(let [t (+ (prev t 0) 1)]
  (for-each [x [1 2]]
    (for-each [y [10 20]]
      (let [m (* x y)] (every-when (= t 1) (+ m t))))))
```

Ruft der Körper eine Methode, gehört ihr Code dazu ([[EVERY-20]]), und auch ihre Namen sind darin sie selbst:

```fuga clean value=10,10,110,110
(definterface Mass [t] (mass [(a t)] -> Int))
(instance Mass Int (mass [a] (* 10 a)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (mass t)))
;; === swap 2
(Moved [main t] [main takt])
(definterface Mass [t] (mass [(a t)] -> Int))
(instance Mass Int (mass [a] (* 10 a)))
(let [takt (+ (prev takt 0) 1)]
  (+ 100 (every-when (= takt 1) (mass takt))))
```

Eine Bindung im Körper selbst:

```fuga clean value=3,3,103,103
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (let [k (* 2 t)] (+ k 1))))
;; === swap 2
(Moved [main k] [main doppelt])
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (= t 1) (let [doppelt (* 2 t)] (+ doppelt 1)))))
```

```fuga clean value=[2|10],[2|10],[102|110],[102|110]
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (for-each [x [t 5]] (* 2 x))))
;; === swap 2
(Moved [main for-each x] [main for-each hoehe])
(let [t (+ (prev t 0) 1)]
  (for-each [h (every-when (= t 1) (for-each [hoehe [t 5]] (* 2 hoehe)))]
    (+ 100 h)))
```

Was hinter dem Punkt steht, bleibt im Text. `p.x` ist `q.x` und nicht `q.y`:

```fuga clean value=1,1,101,101
(defrecord Punkt (x Int) (y Int))
(let [t (+ (prev t 0) 1)
      p (Punkt :x t :y 7)]
  (every-when (= t 1) p.x))
;; === swap 2
(Moved [main p] [main q])
(defrecord Punkt (x Int) (y Int))
(let [t (+ (prev t 0) 1)
      q (Punkt :x t :y 7)]
  (+ 100 (every-when (= t 1) q.x)))
```

```fuga clean value=1,1,7,7
(defrecord Punkt (x Int) (y Int))
(let [t (+ (prev t 0) 1)
      p (Punkt :x t :y 7)]
  (every-when (= t 1) p.x))
;; === swap 2
(Moved [main p] [main q])
(defrecord Punkt (x Int) (y Int))
(let [t (+ (prev t 0) 1)
      q (Punkt :x t :y 7)]
  (every-when (= t 1) q.y))
```

Er vergleicht auch den Text der Schritte eines Ablaufs ([[STEP-34]]: „über gleichen umgeschriebenen Text“). Der Ablauf steht im zweiten Schritt, wenn `h` in `hoehe` umbenannt wird, und bleibt dort; mit dem dritten sieht man die neue Fassung:

```fuga clean value=5,5,5,10,10,10,4
(let [h 5]
  (sequence
    (stay h :for 0.05)
    (stay (* 2 h) :for 0.05)
    (stay 3)))
;; === swap 5
(Moved [main h] [main hoehe])
(let [hoehe 5]
  (sequence
    (stay hoehe :for 0.05)
    (stay (* 2 hoehe) :for 0.05)
    (stay 4)))
```

In einem laufenden `together` sieht er am Text, welcher Teil schon fertig ist ([[STEP-55]]); die 1 ist neu und geht hinaus, die 5 kein zweites Mal:

```fuga clean effects=5->p,1->p,-,3->p,-
(let [h 5]
  (sequence (together (send h -> p) (wait 0.05)) (send 2 -> p)))
;; === swap 1
(Moved [main h] [main hoehe])
(let [hoehe 5]
  (sequence (together (send 1 -> p) (send hoehe -> p) (wait 0.05)) (send 3 -> p)))
```

Und er vergleicht den Text von Aufrufen und Formen ohne eigenen Namen ([[SWAP-05]], [[SWAP-19]]). Aus `a` wird `c`, und davor kommt ein neuer Zähler: `(zaehler c)` ist der alte `(zaehler a)`.

```fuga clean value=1,2,703,1404
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [a 1] (zaehler a))
;; === swap 2
(Moved [main a] [main c])
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [c 1 e 7]
  (+ (* 100 (zaehler e)) (zaehler c)))
```

Ebenso, wo er dem Weg zur Kapazität eines Pools oder zu seinem `:init` nicht folgt und stattdessen den Text nimmt ([[SWAP-28]], [[SWAP-32]]); hätte der umbenannte Name dort einen anderen Text gegeben, hielte das Modell am Kasten `shapes` an:

```fuga clean value=<1|_>,<1|2>,<1|2>
(defrecord Mass (kap Int))
(let [m (Mass :kap 2)
      ps (append (prev ps (pool Int :capacity m.kap :domain :cpu)) [1])]
  ps)
;; === swap 1
(Moved [main m] [main mass])
(defrecord Mass (kap Int))
(let [mass (Mass :kap 2)
      ps (append (prev ps (pool Int :capacity mass.kap :domain :cpu)) [2])]
  ps)
```

```fuga clean value=5,5,0,15,15
(let [t (+ (prev t 0) 1)
      s 5]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] s)))] (fold 0 ps (fn [a p] (+ a p))))))
;; === swap 2
(let [t (+ (prev t 0) 1)
      s 5]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] s)))] (fold 0 ps (fn [a p] (+ a p))))))
;; === swap 3
(Moved [main s] [main start])
(let [t (+ (prev t 0) 1)
      start 5]
  (if (= t 3) 0 (let [ps (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] start)))] (fold 0 ps (fn [a p] (+ a p))))))
```

Beim Gruppieren behält der Draht seinen Namen: `t` ist jetzt der Aufruf von `takt`, und die Zelle darin heißt `wert`. Außen hat `t` noch genau ihren Wert, und der Text, der `t` liest, ist derselbe. `h` holt nichts neu, auch nicht, wenn die Gruppe wieder aufgelöst wird:

```fuga clean value=10,10,110,110,210
(let [t (+ (prev t 0) 1)
      h (every-when (= t 1) (* 10 t))]
  h)
;; === swap 2
(Moved [main t] [main t takt wert])
(defop takt [] -> Int (let [wert (+ (prev wert 0) 1)] wert))
(let [t (takt)
      h (every-when (= t 1) (* 10 t))]
  (+ 100 h))
;; === swap 4
(Moved [main t takt wert] [main t])
(let [t (+ (prev t 0) 1)
      h (every-when (= t 1) (* 10 t))]
  (+ 200 h))
```

Ebenso findet `(zaehler a)` seinen Stand, wenn `a` gruppiert wird und davor ein neuer Zähler kommt:

```fuga clean value=1,2,703,1404
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [a (every-when (entered?) 1)] (zaehler a))
;; === swap 2
(Moved [main a] [main a g wert])
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(defop g [] -> Int (let [wert (every-when (entered?) 1)] wert))
(let [a (g) e 7]
  (+ (* 100 (zaehler e)) (zaehler a)))
```

Ein Name, den niemand nennt, bleibt er selbst, auch wo er den Wert des Genannten hat. `c` ist nur ein anderer Name für `t` und wandert in den Operator `g`; `t` ist, was es war:

```fuga clean value=10,10,110,110
(let [t (+ (prev t 0) 1)
      c t
      h (every-when (= t 1) (* 10 t))]
  h)
;; === swap 2
(Moved [main c] [main c g c])
(defop g [(t Int)] -> Int (let [c t] c))
(let [t (+ (prev t 0) 1)
      c (g t)
      h (every-when (= t 1) (* 10 t))]
  (+ 100 h))
```

Ebenso, wenn beim Umbenennen die Rechnung eine andere wird: `d` ist das alte `c`, aber nicht mehr `t`.

```fuga clean value=10,10,110,110
(let [t (+ (prev t 0) 1)
      c t
      h (every-when (= t 1) (* 10 t))]
  h)
;; === swap 2
(Moved [main c] [main d])
(let [t (+ (prev t 0) 1)
      d (* 3 t)
      h (every-when (= t 1) (* 10 t))]
  (+ 100 h))
```

Steht der Name nur noch in einer der beiden Fassungen, zählt der Wert. `k` war ein anderer Name für `t`; es ist weg, und der Körper liest `takt`:

```fuga clean value=10,10,110,110
(let [t (+ (prev t 0) 1)
      k t]
  (every-when (= t 1) (* 10 k)))
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)]
  (+ 100 (every-when (= takt 1) (* 10 takt))))
```

Jede Island und jeder `defop` hat seine eigenen Namen. Dass auch in `halb` etwas `k` heißt, ändert daran nichts:

```fuga clean value=10,10,110,110
(defop halb [(v Int)] -> Int (let [k (/ v 2)] k))
(let [t (+ (prev t 0) 1)
      k t]
  (every-when (= t 1) (* 10 k)))
;; === swap 2
(Moved [main t] [main takt])
(defop halb [(v Int)] -> Int (let [k (/ v 2)] k))
(let [takt (+ (prev takt 0) 1)]
  (+ 100 (every-when (= takt 1) (* 10 takt))))
```

Und in einem `defop`, der jetzt anders heißt, stehen noch seine Namen; `t` nennt darin niemand:

```fuga clean value=10,10,110,110
(defop z [(s Int)] -> Int
  (let [t (+ (prev t 0) s)
        c t
        h (every-when (= t 1) (* 10 t))]
    (+ h (* 0 c))))
(let [a (z 1)] a)
;; === swap 2
(Moved [z] [y])
(Moved [z c] [y c g c])
(defop g [(t Int)] -> Int (let [c t] c))
(defop y [(s Int)] -> Int
  (let [t (+ (prev t 0) s)
        c (g t)
        h (every-when (= t 1) (* 10 t))]
    (+ 100 h (* 0 c))))
(let [a (y 1)] a)
```

Haben die Genannten zweier Zuordnungshinweise in einer der Fassungen denselben Wert, zählen beide für den Vergleich als einer. `a` ist `t`; `t` wird umbenannt und `a` gruppiert:

```fuga clean value=8,8,108,108
(let [t (+ (prev t 0) 1)
      a t
      b (every-when (= t 1) (+ a 7))]
  b)
;; === swap 2
(Moved [main t] [main takt])
(Moved [main a] [main a g a])
(defop g [(v Int)] -> Int (let [a v] a))
(let [takt (+ (prev takt 0) 1)
      a (g takt)
      b (every-when (= takt 1) (+ a 7))]
  (+ 100 b))
```

Auch wo der Körper vorher den einen Namen las und jetzt den anderen:

```fuga clean value=8,8,108,108
(let [t (+ (prev t 0) 1)
      a t]
  (+ (* 0 a) (every-when (= t 1) (+ t 7))))
;; === swap 2
(Moved [main t] [main takt])
(Moved [main a] [main b])
(let [takt (+ (prev takt 0) 1)
      b takt]
  (+ 100 (every-when (= takt 1) (+ b 7))))
```

Eine Bindung oder ein Eingang in einem Operator, den der Körper aufruft, heißt ebenso gleich, ob die Stelle über den Aufruf geht oder im `defop` beginnt:

```fuga clean value=3,3,103,103
(defop z [(x Int)] -> Int (let [n (* 2 x)] (+ n 1)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (z t)))
;; === swap 2
(Moved [main z n] [main z m])
(defop z [(x Int)] -> Int (let [m (* 2 x)] (+ m 1)))
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (= t 1) (z t))))
```

```fuga clean value=3,3,103,103
(defop y [(x Int)] -> Int (z x))
(defop z [(x Int)] -> Int (let [n (* 2 x)] (+ n 1)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (y t)))
;; === swap 2
(Moved [main y z x] [main y z wert])
(Moved [z n] [z m])
(defop y [(x Int)] -> Int (z x))
(defop z [(wert Int)] -> Int (let [m (* 2 wert)] (+ m 1)))
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (= t 1) (y t))))
```

```fuga clean value=3,3,103,103
(defop y [(x Int)] -> Int (z x))
(defop z [(x Int)] -> Int (let [n (* 2 x)] (+ n 1)))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (y t)))
;; === swap 2
(Moved [y z n] [y z m])
(defop y [(x Int)] -> Int (z x))
(defop z [(x Int)] -> Int (let [m (* 2 x)] (+ m 1)))
(let [t (+ (prev t 0) 1)]
  (+ 100 (every-when (= t 1) (y t))))
```

Eine Funktion, die der Körper von außen bekommt ([[EVERY-25]]), liest Namen von dort, wo sie steht. Für sie gilt, was ein Zuordnungshinweis dort nennt. `halte` holt nichts neu, wenn in `main` das `k` umbenannt wird:

```fuga clean value=4,4,104,104
(defop halte [(t Int) (q (Fn [Int] Int))] -> Int (every-when (= t 1) (+ t (q 1))))
(let [t (+ (prev t 0) 1) k 2]
  (halte t (fn [x] (+ x k))))
;; === swap 2
(Moved [main k] [main l])
(defop halte [(t Int) (q (Fn [Int] Int))] -> Int (every-when (= t 1) (+ t (q 1))))
(let [t (+ (prev t 0) 1) l 2]
  (+ 100 (halte t (fn [x] (+ x l)))))
```

Steht sie in einem Element, gilt der Hinweis für dieses. Das zweite holt seinen Wert neu:

```fuga clean value=[4|6],[4|6],[4|8],[4|8]
(defop halte [(t Int) (q (Fn [Int] Int))] -> Int (every-when (= t 1) (+ t (q 1))))
(let [t (+ (prev t 0) 1)]
  (for-each [y [1 2]]
    (let [k (* 2 y)] (halte t (fn [x] (+ x k))))))
;; === swap 2
(Moved [main for-each (key 0) k] [main for-each (key 0) l])
(defop halte [(t Int) (q (Fn [Int] Int))] -> Int (every-when (= t 1) (+ t (q 1))))
(let [t (+ (prev t 0) 1)]
  (for-each [y [1 2]]
    (let [l (* 2 y)] (halte t (fn [x] (+ x l))))))
```

Kommt ein Operator im selben Swap in einen neuen, sagt die Stelle in jeder Fassung ihren Weg:

```fuga clean value=3,3,103,103
(defop halte [(t Int)] -> Int (let [k (* 2 t)] (every-when (= t 1) (+ k 1))))
(let [t (+ (prev t 0) 1) h (halte t)] h)
;; === swap 2
(Moved [main h] [main h aussen w])
(Moved [main h halte k] [main h aussen w halte l])
(defop halte [(t Int)] -> Int (let [l (* 2 t)] (every-when (= t 1) (+ l 1))))
(defop aussen [(t Int)] -> Int (let [w (halte t)] w))
(let [t (+ (prev t 0) 1) h (aussen t)] (+ 100 h))
```

Nennt die Stelle nur einen der beiden Aufrufe, ist es im anderen ein anderer Name, und dessen Wert wird neu geholt:

```fuga clean value=[3|21],[3|21],[3|61],[3|61]
(defop z [(x Int)] -> Int (let [n (* 2 x)] (+ n 1)))
(let [t (+ (prev t 0) 1)]
  [(every-when (= t 1) (z t)) (every-when (= t 1) (z (* 10 t)))])
;; === swap 2
(Moved [main (z 1) n] [main (z 1) m])
(defop z [(x Int)] -> Int (let [m (* 2 x)] (+ m 1)))
(let [t (+ (prev t 0) 1)]
  [(every-when (= t 1) (z t)) (every-when (= t 1) (z (* 10 t)))])
```

Hat der Draht danach nicht mehr genau seinen Wert, ist der Text ein anderer. Hier kommt beim Gruppieren ein `(* 2 …)` dazu, und `h` wird neu geholt:

```fuga clean value=10,10,60,60
(let [t (+ (prev t 0) 1)
      h (every-when (= t 1) (* 10 t))]
  h)
;; === swap 2
(Moved [main t] [main t takt wert])
(defop takt [] -> Int (let [wert (+ (prev wert 0) 1)] wert))
(let [t (* 2 (takt))
      h (every-when (= t 1) (* 10 t))]
  h)
```

Ein Eingang hat den Wert nicht in diesem Sinn, denn jeder Aufruf gibt ihm einen anderen. `n` war die Zelle in `z` und ist jetzt der Eingang, der ihren Wert bekommt; `z` holt neu:

```fuga clean value=10,10,130,130
(defop z [(s Int)] -> Int
  (let [n (+ (prev n 0) s)] (every-when (= n 1) (* 10 n))))
(let [a (z 1)] a)
;; === swap 2
(Moved [main a z n] [main m])
(defop z [(n Int)] -> Int
  (every-when (= n 1) (* 10 n)))
(let [m (+ (prev m 0) 1) a (z m)] (+ 100 a))
```

Wandert ein Körper in eine neue Definition, heißt ihr Eingang darum am besten wie der Draht, den er las. Dann nennt niemand den Namen, er bleibt er selbst, und der Wert bleibt stehen. Wird im selben Swap auch der Draht umbenannt, nennt ein Zuordnungshinweis den Namen, und der Körper holt neu; in zwei Swaps nacheinander nicht:

```fuga clean value=8,8,8,8
(let [t (+ (prev t 0) 1)
      a (every-when (= t 1) (+ t 7))]
  a)
;; === swap 2
(Moved [main a] [main a g a])
(defop g [(t Int)] -> Int
  (let [a (every-when (= t 1) (+ t 7))] a))
(let [t (+ (prev t 0) 1) a (g t)] a)
;; === swap 3
(Moved [main t] [main takt])
(defop g [(t Int)] -> Int
  (let [a (every-when (= t 1) (+ t 7))] a))
(let [takt (+ (prev takt 0) 1) a (g takt)] a)
```

```fuga clean value=8,8,10,10
(let [t (+ (prev t 0) 1)
      a (every-when (= t 1) (+ t 7))]
  a)
;; === swap 2
(Moved [main a] [main a g a])
(Moved [main t] [main takt])
(defop g [(t Int)] -> Int
  (let [a (every-when (= t 1) (+ t 7))] a))
(let [takt (+ (prev takt 0) 1) a (g takt)] a)
```

Ein Name, den kein Zuordnungshinweis nennt, zählt, wie er dasteht, auch wo ihn vorher ein Draht band und jetzt ein Eingang. Der Draht heißt draußen jetzt `u`, der Körper liest weiter `s`:

```fuga clean value=8,8,108,108
(let [t (+ (prev t 0) 1) s (* 1 t) a (every-when (= t 1) (+ s 7))] a)
;; === swap 2
(Moved [main a] [main a g a])
(defop g [(t Int) (s Int)] -> Int (let [a (every-when (= t 1) (+ s 7))] a))
(let [t (+ (prev t 0) 1) u (* 1 t) a (g t u)] (+ 100 a))
```

Verschieden sind zwei, die verschiedene Zuordnungshinweise nennen:

```fuga clean value=5,5,107,107
(let [t (+ (prev t 0) 1) a 5 b 7]
  (every-when (= t 1) a))
;; === swap 2
(Moved [main a] [main x])
(Moved [main b] [main y])
(let [t (+ (prev t 0) 1) x 5 y 7]
  (+ 100 (every-when (= t 1) y)))
```

Verschieden sind auch zwei, die gleich geschrieben sind und nicht mehr dasselbe nennen. `b` ist jetzt das alte `a`, das alte `b` ist weg; `(+ b b)` ist nicht `(+ a b)`, und der Wert wird neu geholt:

```fuga clean value=11,11,6,6
(let [a (+ (prev a 0) 1)
      b (+ (prev b 0) 10)]
  (every-when (= a 1) (+ a b)))
;; === swap 2 confirm
(Moved [main a] [main b])
(let [b (+ (prev b 0) 1)]
  (every-when (= b 1) (+ b b)))
```

Wird aus einem Operator in jeder Instanz ein anderer, gilt der Name der Instanz; beide halten ihren Wert:

```fuga clean value=[1|10],[1|10],[101|10],[101|10]
(defop z [(x Int) (c Bool)] -> Int (let [n (+ 0 x)] (every-when c n)))
(let [t (+ (prev t 0) 1) a (z t (= t 1)) b (z (* 10 t) (= t 1))] [a b])
;; === swap 2
(Moved [main a z n] [main a eins m])
(Moved [main b z n] [main b zwei k])
(defop eins [(x Int) (c Bool)] -> Int (let [m (+ 0 x)] (every-when c m)))
(defop zwei [(x Int) (c Bool)] -> Int (let [k (+ 0 x)] (every-when c k)))
(let [t (+ (prev t 0) 1) a (eins t (= t 1)) b (zwei (* 10 t) (= t 1))] [(+ 100 a) b])
```
