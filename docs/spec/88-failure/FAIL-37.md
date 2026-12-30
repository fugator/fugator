---
type: rule
id: FAIL-37
title: "Hinweis: Hier kann etwas scheitern, und dann bleibt etwas stehen"
status: decided
diagnostic: W-HINWEIS-30
decisions:
  - "[[ADR-0125]]"
---
# FAIL-37 Hinweis: Hier kann etwas scheitern, und dann bleibt etwas stehen

> Kann an einer Stelle etwas scheitern, ein Aufruf ([[FAIL-34]]) oder die Verknüpfung zweier Raster, deren Größe erst zur Laufzeit feststeht, und bliebe dann eine Zelle, eine Wirkung, ein Ausgang oder ein Port ohne Wert, gibt `check` dort einen Hinweis und nennt, was ohne Wert bliebe.

Satz S10a zu P10 ([[ADR-0125]]), aus `ne-abschluss.md` 5.2a, „`check` dazu“. Er steht an der Stelle, die scheitern kann, und nicht dort, wo etwas stehen bleibt:

```fuga finding=W-HINWEIS-30@2 value=1,2,3 effects=2->p,-,-
(let [i (+ (prev i 0) 1)]
  (send (at! [1 2] i) -> p)
  i)
```

Der Wert von `main` ist nur ein Blick auf das Programm ([[TICK-01]]); fehlt er, bleibt nichts stehen:

```fuga clean value=2
(let [x (at! [1 2] 1)] x)
```

Gefangen ist es kein Hinweis mehr:

```fuga clean value=1,2,3 effects=2->p,0->p,0->p
(let [i (+ (prev i 0) 1)]
  (send (try (at! [1 2] i) :else 0) -> p)
  i)
```

Eine Zelle behält ihren alten Wert, auch wenn weiter unten ein `try` fängt:

```fuga finding=W-HINWEIS-30@2 value=2,0,0
(let [t (+ (prev t 0) 1)
      z (+ (prev z 0) (at! [1 2] t))]
  (try z :else 0))
```

Der Hinweis nennt alles, was stehen bliebe, in der Folge des Textes, auch den Zustand, der hinter einer fehlenden Bedingung nicht läuft ([[FAIL-06]]):

```pycon
>>> p = '(let [t (+ (prev t 0) 1)\n      an (at! [true] t)]\n  (when an\n    (let [n (+ (prev n 0) 1)] (send n -> p))))'
>>> [f.text for f in fails_unseen(gather(read(p)))]
['hier kann etwas scheitern (at! in Zeile 2); dann bleibt ohne neuen Wert: die Zelle n, die Wirkung an p']
```

In einem `defop` nennt er, was der Körper selbst hält. Was mit seinem Ergebnis geschieht, steht am Aufruf, der dann selbst scheitern kann:

```fuga finding=W-HINWEIS-30@4 value=(),_ effects=1->p,-
(defop lies [(i Int)] -> Int
  (at! [1] i))
(let [t (+ (prev t -1) 1)]
  (send (lies t) -> p))
```

Unter einem zweiten Namen ist es derselbe Aufruf ([[FN-05]]):

```fuga finding=W-HINWEIS-30@5 value=(),_ effects=1->p,-
(defop lies [(i Int)] -> Int
  (at! [1] i))
(let [t (+ (prev t -1) 1)
      z lies]
  (send (z t) -> p))
```

Zwei Raster, von denen der Text nicht zeigt, dass sie gleich groß sind, können an ihrer Größe scheitern ([[RASTER-24]]). Der Port bleibt dann stehen:

```fuga finding=W-HINWEIS-30@5 value=_ effects=- size=4x2
(let [k 0.25
      a (generate (rel k) (fn [p] 1.0))
      b (generate (rel 0.5) (fn [p] 1.0))]
  (send
    (+ a b) -> p))
```

Zeigt der Text, dass sie gleich groß sind, auch durch Namen hindurch, gibt es keinen Hinweis. Durch einen Operator, der sich selbst aufruft, folgt ihm `check` nicht:

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(let [r (fill (pixels 2 1) 1.0)
      z (+ (prev z r) (let [q r] q))]
  z)
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(defop gleich [(r (Texture Float))] -> (Texture Float) r)
(let [r (fill (pixels 2 1) 1.0)
      z (+ (prev z r) (gleich r))]
  z)
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(defop gleich [(r (Texture Float))] -> (Texture Float) r)
(let [r (fill (pixels 2 1) 1.0)
      g gleich
      z (+ (prev z r) (g r))]
  z)
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(defop plus [(a (Texture Float)) (b (Texture Float))] -> (Texture Float)
  (+ a b))
(let [r (fill (pixels 2 1) 1.0)
      g plus
      z (g (prev z r) r)]
  z)
```

Ebenso durch eine Methode und durch einen `fn`; kommen mehrere Instanzen in Frage, müssen alle dieselbe Größe zeigen:

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(definterface Plus [t] (plus [(a t) (b t)] -> t))
(instance Plus (Texture Float)
  (plus [a b] (+ a b)))
(let [r (fill (pixels 2 1) 1.0)
      z (plus (prev z r) r)]
  z)
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(definterface Reicht [t] (reicht [(x t) (r (Texture Float))] -> (Texture Float)))
(instance Reicht Int (reicht [x r] r))
(let [r (fill (pixels 2 1) 1.0)
      z (+ (prev z r) (reicht 1 r))]
  z)
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(let [r (fill (pixels 2 1) 1.0)
      f (fn [a b] (+ a b))
      g (fn [a] (f a r))
      z (g (prev z r))]
  z)
```

```fuga finding=W-HINWEIS-30@2 value=_,_
(let [r (fill (pixels 2 1) 1.0)
      f (fn [a b] (+ a b))
      z (f (prev z r) (fill (pixels 1 1) 1.0))]
  z)
```

Auch wenn der `fn` sein eigenes Ergebnis bekommt:

```fuga finding=W-HINWEIS-39@2 value=2x1[0.5;0.5],2x1[0.375;0.375]
(let [r (fill (pixels 2 1) 1.0)
      f (fn [a] (* 0.5 a))
      z (+ (f (f (prev z r))) (f (f r)))]
  z)
```

```fuga finding=W-HINWEIS-39@2,W-HINWEIS-30@3 value=_,_
(let [r (fill (pixels 2 1) 1.0)
      f (fn [a] (* 0.5 a))
      z (+ (f (f (prev z r))) (f (f (fill (pixels 1 1) 1.0))))]
  z)
```

Geht ein `fn` auch dorthin, wo der Text seine Argumente nicht zeigt, zählt nicht nur der Aufruf mit seinem Namen:

```fuga finding=W-HINWEIS-30@2 value=_ effects=-
(let [r (fill (pixels 2 1) 1.0)
      f (fn [a b] (+ a b))
      g (fn [h] (h r (fill (pixels 1 1) 1.0)))
      s (f r r)]
  (send (g f) -> p))
```

```fuga finding=W-HINWEIS-30@5 value=2x1[2.0;2.0],2x1[2.0;2.0]
(definterface Reicht [t] (reicht [(x t) (r (Texture Float))] -> (Texture Float)))
(instance Reicht Int (reicht [x r] r))
(instance Reicht Bool (reicht [x r] (fill (pixels 1 1) 1.0)))
(defop dazu [(x s) (r (Texture Float))] -> (Texture Float) :where [(Reicht s)]
  (+ r (reicht x r)))
(let [z (dazu 1 (fill (pixels 2 1) 1.0))]
  (prev z z))
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(let [r (fill (pixels 2 1) 1.0)
      z (+ (prev z r) (match (Some 1) ((Some _) r) ((None) r)))]
  z)
```

```fuga finding=W-HINWEIS-30@4 value=2x1[2.0;2.0],2x1[3.0;3.0]
(defop weiter [(r (Texture Float)) (n Int)] -> (Texture Float)
  (if (< n 1) r (weiter r (- n 1))))
(let [r (fill (pixels 2 1) 1.0)
      z (+ (prev z r) (weiter r 1))]
  z)
```

Ein Zweig, der anders groß ist, genügt, und ebenso ein Raster, dessen Größe sich mit einer Zahl ändert: Die Zelle behält die Größe vom Anfang ([[RASTER-76]]).

```fuga finding=W-HINWEIS-30@4 value=_,2x1[2.0;2.0]
(let [t (+ (prev t 0) 1)
      r (fill (pixels 2 1) 1.0)
      s (fill (pixels 1 1) 1.0)
      z (+ (prev z r) (if (< t 2) s r))]
  z)
```

```fuga finding=W-HINWEIS-30@3 value=1x1[2.0],_
(let [n (+ (prev n 0) 1)
      a (fill (pixels n 1) 1.0)
      z (+ (prev z a) a)]
  z)
```

Gleich geschrieben sind zwei Größen nur dann gleich, wenn auch das gleich ist, was im Text steht. Zwei `random` sind zwei Aufrufstellen ([[RAND-02]]), und jede gibt ihre eigene Zahl; derselbe Name dagegen steht für einen Wert:

```fuga finding=W-HINWEIS-30@3 ticks=2
(let [r (fill (pixels (+ 1 (floor-int (* 3.0 (random 1)))) 1) 1.0)
      s (fill (pixels (+ 1 (floor-int (* 3.0 (random 1)))) 1) 1.0)]
  (send (+ r s) -> p))
```

```fuga clean ticks=1
(let [r (fill (pixels (+ 1 (floor-int (* 3.0 (random 1)))) 1) 1.0)]
  (send (+ r r) -> p))
```

Ebenso zwei Zellen, die jede für sich zählen, zwei `(entered?)`, die in verschiedenen Zweigen stehen können, und zwei Aufrufe eines Operators, in dem so etwas steht. Zwei Blicke auf dieselbe Zelle sind einer:

```fuga finding=W-HINWEIS-30@1 ticks=2
(send (+ (let [t (+ (prev t 0) 1)] (fill (pixels t 1) 1.0))
         (let [t (+ (prev t 0) 1)] (fill (pixels t 1) 1.0))) -> p)
```

```fuga clean ticks=2
(let [t (+ (prev t 1) 1)
      r (fill (pixels (prev t 1) 1) 1.0)
      s (fill (pixels (prev t 1) 1) 1.0)]
  (send (+ r s) -> p))
```

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@3,W-HINWEIS-30@4 value=_,() effects=-,1x1[2.0]->p
(let [t (+ (prev t 0) 1)
      r (fill (pixels (prev t 1) 1) 1.0)
      s (fill (pixels (prev t 2) 1) 1.0)]
  (send (+ r s) -> p))
```

```fuga finding=W-HINWEIS-30@2 ticks=2
(defop z [] -> Int (if (entered?) 1 2))
(send (+ (fill (pixels (z) 1) 1.0) (fill (pixels (z) 1) 1.0)) -> p)
```

```fuga finding=W-HINWEIS-30@3 ticks=2
(defop z [] -> (Texture Float)
  (fill (pixels (+ 1 (floor-int (* 3.0 (random 1)))) 1) 1.0))
(send (+ (z) (z)) -> p)
```

```fuga finding=W-HINWEIS-30@6 effects=-,-,2x1[2.0;2.0]->p
(let [t (+ (prev t 0) 1)
      k 2
      r (fill (pixels (prev k 1) 1) 1.0)]
  (when (> t 1)
    (let [j 2]
      (send (+ r (fill (pixels (prev j 1) 1) 1.0)) -> p))))
```

Das gilt auch, wo der Blick auf das Element eines `for-each` oder auf einen Parameter geht:

```fuga finding=W-KOSTEN-01@2 ticks=1
(for-each [x [1 2] :key x]
  (send (+ (fill (pixels (prev x 1) 1) 1.0) (fill (pixels (prev x 1) 1) 1.0)) -> p))
```

```fuga clean ticks=1
(defop u [(k Int)] -> (Texture Float)
  (+ (fill (pixels (prev k 1) 1) 1.0) (fill (pixels (prev k 1) 1) 1.0)))
(send (u 2) -> p)
```

Ein `fn` liest dort, wo er steht ([[RAND-02]]): Zwei Aufrufe desselben `fn` geben dieselbe Zahl, zwei `fn` mit demselben Text nicht.

```fuga finding=W-HINWEIS-03@2,W-HINWEIS-03@2 ticks=1
(let [g (fn [x] (fill (pixels (+ x (floor-int (* 3.0 (random 1)))) 1) 1.0))]
  (send (+ (g 1) (g 1)) -> p))
```

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@3 ticks=1
(let [g (fn [s x] (+ x (floor-int (* 3.0 (random 1)))))
      r (fill (pixels (fold 0 [1 2] g) 1) 1.0)
      s (fill (pixels (fold 0 [1 2] g) 1) 1.0)]
  (send (+ r s) -> p))
```

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@4,W-HINWEIS-30@5 ticks=1
(let [g (fn [s x] (+ x (floor-int (* 3.0 (random 1)))))
      h (fn [s x] (+ x (floor-int (* 3.0 (random 1)))))
      r (fill (pixels (fold 0 [1 2] g) 1) 1.0)
      s (fill (pixels (fold 0 [1 2] h) 1) 1.0)]
  (send (+ r s) -> p))
```

```fuga finding=W-HINWEIS-03@1,W-HINWEIS-30@2 ticks=1
(defop h [] -> Int (let [g (fn [x] (+ x (floor-int (* 3.0 (random 1)))))] (g 1)))
(send (+ (fill (pixels (h) 1) 1.0) (fill (pixels (h) 1) 1.0)) -> p)
```

```fuga clean ticks=1
(let [g (fn [s x] (+ s x))
      r (fill (pixels (fold 0 [1 2] g) 1) 1.0)
      s (fill (pixels (fold 0 [1 2] g) 1) 1.0)]
  (send (+ r s) -> p))
```

Steht der Name eines Operators für eine Funktion, ist jeder solche Name ein `fn` für sich ([[FN-05]]); ein `let`, das ihn bindet, gibt nur diesem einen einen Namen. Oben hat jeder seine eigenen Zufallszahlen ([[RAND-11]]), und in den Ticks 1 und 4 sind die Raster verschieden groß; darunter ist es ein `fn`, und sie sind immer gleich:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@3,W-HINWEIS-30@4 value=_,(),(),_
(defop g [(s Int) (x Int)] -> Int (+ x (floor-int (* 3.0 (random 1)))))
(let [r (fill (pixels (fold 0 [1 2] g) 1) 1.0)
      s (fill (pixels (fold 0 [1 2] g) 1) 1.0)]
  (send (+ r s) -> p))
```

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@4 value=(),(),(),()
(defop g [(s Int) (x Int)] -> Int (+ x (floor-int (* 3.0 (random 1)))))
(let [f g
      r (fill (pixels (fold 0 [1 2] f) 1) 1.0)
      s (fill (pixels (fold 0 [1 2] f) 1) 1.0)]
  (send (+ r s) -> p))
```

Ein Operator gibt für andere Argumente eine andere Größe, für dieselben dieselbe, auch wenn er sich selbst aufruft:

```fuga finding=W-HINWEIS-30@3 ticks=2
(defop f [(k Int)] -> (Texture Float)
  (if (> k 1) (fill (pixels 1 1) 1.0) (fill (pixels 2 1) 1.0)))
(send (+ (f 1) (f 2)) -> p)
```

```fuga clean ticks=1
(defop f [(k Int)] -> (Texture Float)
  (if (> k 1) (fill (pixels 1 1) 1.0) (fill (pixels 2 1) 1.0)))
(send (+ (f 1) (f 1)) -> p)
```

```fuga finding=W-HINWEIS-30@2 ticks=1
(defop fak [(n Int)] -> Int (if (< n 1) 1 (* n (fak (- n 1)))))
(send (+ (fill (pixels (fak 2) 1) 1.0) (fill (pixels (fak 3) 1) 1.0)) -> p)
```

```fuga clean ticks=1
(defop fak [(n Int)] -> Int (if (< n 1) 1 (* n (fak (- n 1)))))
(send (+ (fill (pixels (fak 2) 1) 1.0) (fill (pixels (fak 2) 1) 1.0)) -> p)
```

```fuga finding=W-HINWEIS-30@4 ticks=1
(defenum E (A (x Int)) (B))
(defop f [(e E)] -> (Texture Float)
  (match e ((A x) (fill (pixels x 1) 1.0)) ((B) (fill (pixels 1 1) 1.0))))
(send (+ (f (A 1)) (f (A 2))) -> p)
```

```fuga clean ticks=1
(defenum E (A (x Int)) (B))
(defop f [(e E)] -> (Texture Float)
  (match e ((A x) (fill (pixels x 1) 1.0)) ((B) (fill (pixels 1 1) 1.0))))
(send (+ (f (A 2)) (f (A 2))) -> p)
```

Bei einem `match` zählen auch die Muster:

```fuga finding=W-HINWEIS-30@5 value=_ effects=-
(defenum E (A) (B) (C))
(let [e (A)
      r (match e ((A) (fill (pixels 1 1) 1.0)) (_ (fill (pixels 2 1) 1.0)))
      s (match e ((B) (fill (pixels 1 1) 1.0)) (_ (fill (pixels 2 1) 1.0)))]
  (send (+ r s) -> p))
```

Auch `max` und `c/max` sind zwei Texte, denn `max` ist hier ein eigener Operator ([[MOD-21]]). Die Größen sind verschieden, und das Ersatzbild kommt:

```fuga clean value=1x1x1[9.0]
(use core :as c)
(defop max [(a Int) (b Int)] -> Int 3)
(try (+ (generate (vox (max 1 2) 1 1) (fn [p] 1.0))
        (generate (vox (c/max 1 2) 1 1) (fn [p] 2.0)))
  :else (generate (vox 1 1 1) (fn [p] 9.0)))
```

Ein Name in einem Muster steht für den Teil des Werts, den das `match` ansieht, nicht für eine Größe:

```fuga clean ticks=1
(match (Some 2)
  ((Some x) (send (+ (fill (pixels x 1) 1.0) (fill (pixels x 1) 1.0)) -> p))
  ((None) (nothing)))
```

```fuga finding=W-HINWEIS-30@3 value=_ effects=-
(defenum E (A (x Int) (y Int)))
(match (A 1 2)
  ((A x y) (send (+ (fill (pixels x 1) 1.0) (fill (pixels y 1) 1.0)) -> p)))
```

```fuga clean ticks=1
(let [m (Some 2)
      a (match m ((Some x) (fill (pixels x 1) 1.0)) ((None) (fill (pixels 1 1) 1.0)))
      b (match m ((Some x) (fill (pixels x 1) 1.0)) ((None) (fill (pixels 1 1) 1.0)))]
  (send (+ a b) -> p))
```

```fuga finding=W-HINWEIS-30@3 value=_ effects=-
(defenum E (A (x Int)))
(defop f [(e E)] -> (Texture Float) (match e ((A x) (fill (pixels x 1) 1.0))))
(send (+ (f (A 1)) (f (A 2))) -> p)
```

```fuga finding=W-HINWEIS-30@5 value=_ effects=-
(defenum E (A (x Int) (y Int)))
(let [e (A 1 2)
      r (match e ((A x y) (fill (pixels x 1) 1.0)))
      s (match e ((A y x) (fill (pixels x 1) 1.0)))]
  (send (+ r s) -> p))
```

In zwei Läufen eines `for-each` steht der Name für zwei Elemente, in einem für eines:

```fuga finding=W-HINWEIS-01@1,W-KOSTEN-01@2 ticks=1
(for-each [x [1 2] :key x]
  (send (+ (fill (pixels x 1) 1.0) (fill (pixels x 1) 1.0)) -> p))
```

`size-of` ist die Größe des Rasters:

```fuga clean ticks=1
(let [r (fill (pixels 2 1) 1.0)]
  (send (+ r (fill (size-of r) 2.0)) -> p))
```

Ein Raster in einer Zelle behält die Größe vom Anfang. Steht sie im Text, ist sie in jedem Tick dieselbe; liest der Text etwas, das im nächsten Tick anders sein kann, zeigt er das nicht:

```fuga finding=W-HINWEIS-30@2 value=1x1[2.0],_
(let [a (fill (pixels (if (entered?) 1 2) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=W-HINWEIS-30@2 value=1x1[2.0],1x1[3.0]
(let [a (fill (pixels (+ 1 (floor-int (seconds now))) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=W-HINWEIS-30@3 value=1x1[2.0],_
(defisland i :tick 60 :out [(n Int :init 1)] (send 2 -> n))
(let [a (fill (pixels (port i n) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=W-HINWEIS-30@3 value=1x1[2.0],1x1[3.0]
(Control c :default 1)
(let [a (fill (pixels (control c) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(let [a (fill (pixels (count [1 2]) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(let [xs [1 2]
      a (fill (pixels (count xs) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=W-HINWEIS-30@3
(Images bilder :folder "fotos/" :watch true)
(let [a (fill (pixels (count bilder) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

Das gilt auch hinter einem Aufruf und hinter einem Blick zurück:

```fuga finding=W-HINWEIS-30@3 value=1x1[2.0],1x1[3.0]
(defop z [] -> Int (+ 1 (floor-int (seconds now))))
(let [a (fill (pixels (z) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0]
(defop z [] -> Int (+ 1 1))
(let [a (fill (pixels (z) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=W-HINWEIS-30@4 value=1x1[2.0],1x1[3.0],_
(let [t (+ (prev t 0) 1)
      u t
      a (fill (pixels (prev u 1) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=W-KOSTEN-02@2,W-HINWEIS-30@3 value=2x1[2.0;2.0],_
(defop g [(s Int) (x Int)] -> Int (+ x (floor-int (* 60.0 (seconds now)))))
(let [a (fill (pixels (fold 0 [1 2] g) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

Ein Bild von außen und eine Kamera behalten ihre Größe, und eine Rückkopplung darüber ist kein Grund für einen Hinweis; zwei Bilder können verschieden groß sein:

```fuga finding=W-HINWEIS-39@3 ticks=1 size=1x1
(Image bild :file "a.png")
(let [t (texture bild)
      z (+ (* 0.9 (prev z t)) (* 0.1 t))]
  (output main z))
```

```fuga finding=W-HINWEIS-39@3 ticks=1
(Camera kamera :size [1 1])
(let [t (port kamera image)
      z (+ (* 0.9 (prev z t)) (* 0.1 t))]
  (output main z))
```

```fuga finding=W-HINWEIS-30@3 ticks=1 size=1x1
(Image bild :file "a.png")
(Image zwei :file "b.png")
(output main (+ (texture bild) (texture zwei)))
```

Eine Island kann dagegen im nächsten Tick ein anderes Raster senden:

```fuga finding=W-HINWEIS-30@4,W-HINWEIS-39@4 open=island-rasters
(defisland a :tick 60 :out [(r (Texture Float) :init (fill (pixels 1 1) 0.0))]
  (send (fill (pixels 1 1) 1.0) -> r))
(let [t (port a r)
      z (+ (* 0.9 (prev z t)) (* 0.1 t))]
  (output main z))
```

In einem Tick liest dagegen derselbe Text dasselbe:

```fuga clean ticks=1
(send (+ (fill (pixels (floor-int (seconds now)) 1) 1.0)
         (fill (pixels (floor-int (seconds now)) 1) 1.0)) -> p)
```

```fuga finding=W-HINWEIS-30@1 ticks=1
(send (+ (fill (pixels (floor-int (seconds now)) 1) 1.0)
         (fill (pixels (floor-int (seconds tick-dt)) 1) 1.0)) -> p)
```

Das Feld eines Records ist so groß, wie es dort steht, wo der Record geschrieben ist, wie auch immer der Name vor dem Punkt heißt:

```fuga finding=W-HINWEIS-30@4 value=_ effects=-
(defrecord P (r (Texture Float)))
(let [a (P :r (fill (pixels 1 1) 1.0))
      b (let [a (P :r (fill (pixels 2 1) 1.0))] a.r)]
  (send (+ a.r b) -> p))
```

```fuga finding=W-HINWEIS-30@4 value=1x1[2.0],_
(defrecord P (r (Texture Float)))
(let [t (+ (prev t 0) 1)
      a (P :r (fill (pixels t 1) 1.0))
      s (+ (prev s a.r) a.r)]
  s)
```

```fuga clean ticks=2
(defrecord P (r (Texture Float)))
(let [a (P :r (fill (pixels 1 1) (seconds now)))
      s (+ (prev s a.r) a.r)]
  s)
```

```fuga clean ticks=2
(defrecord P (n Int) (r (Texture Float)))
(defop g [(p P)] -> (Texture Float)
  (let [q (with p :n 2) s (+ (prev s p.r) q.r)] s))
(g (P :n 1 :r (fill (pixels 1 1) (seconds now))))
```

```fuga clean ticks=2
(defrecord P (r (Texture Float)))
(defrecord O (p P))
(let [a (O :p (P :r (fill (pixels 1 1) (seconds now))))
      s (+ (prev s a.p.r) a.p.r)]
  s)
```

```fuga finding=W-HINWEIS-30@5 value=1x1[2.0],_
(defrecord P (r (Texture Float)))
(defop baut [(n Int) (r (Texture Float))] -> P (P :r r))
(let [t (+ (prev t 0) 1)
      a (baut 1 (fill (pixels t 1) 1.0))
      s (+ (prev s a.r) a.r)]
  s)
```

Zwei Felder sind zwei Werte, auch hinter einer Zelle und hinter einem Aufruf, und das Schlüsselwort eines Aufrufs ist kein Feld:

```fuga finding=W-HINWEIS-30@3 value=_ effects=-
(defrecord S (a Int) (b Int))
(let [st (prev st (S :a 1 :b 2))]
  (send (+ (fill (pixels st.a 1) 1.0) (fill (pixels st.b 1) 1.0)) -> p))
```

```fuga finding=W-HINWEIS-30@3 value=(),_ effects=1x1[2.0]->q,-
(defrecord P (n Int) (m Int))
(let [p (P :n 1 :m 2)]
  (send (+ (fill (pixels (prev p.n 1) 1) 1.0) (fill (pixels (prev p.m 1) 1) 1.0)) -> q))
```

```fuga finding=W-HINWEIS-30@4 value=_ effects=-
(defrecord S (a Int) (b Int))
(defop mk [(n Int)] -> S (if (> n 5) (S :a 1 :b 2) (mk (+ n 1))))
(let [q (mk 1)]
  (send (+ (fill (pixels q.a 1) 1.0) (fill (pixels q.b 1) 1.0)) -> p))
```

```fuga finding=W-HINWEIS-30@4 value=_ effects=-
(defrecord S (r (Texture Float)))
(defop mk [:r (r (Texture Float))] -> S (S :r (fill (pixels 2 1) 1.0)))
(let [q (mk :r (fill (pixels 1 1) 1.0))]
  (send (+ q.r (fill (pixels 1 1) 1.0)) -> p))
```

Steht ein Loch in der Größe oder statt des Operators, der sie rechnet, zeigt der Text nichts, was dagegen spricht, und es gibt keinen Hinweis ([[FIND-17]]); ein Zweig ohne Loch genügt dafür:

```fuga clean value=_ unfinished=2
(let [r (fill (pixels 1 1) 1.0)]
  (send (+ r (fill (pixels _ 1) 1.0)) -> p))
```

```fuga clean value=_ unfinished=2
(let [r (fill (pixels 1 1) 1.0)]
  (send (+ r (fill (pixels (_ 2) 1) 1.0)) -> p))
```

```fuga finding=W-HINWEIS-30@3 value=_ unfinished=2
(let [r (fill (pixels 1 1) 1.0)
      s (if (> 1 2) _ (fill (pixels 2 1) 1.0))]
  (send (+ r s) -> p))
```

```fuga finding=W-HINWEIS-30@3 value=_ unfinished=2
(let [r (fill (pixels 1 1) 1.0)
      s (if (> 1 2) (fill (pixels _ 1) 1.0) (fill (pixels 2 1) 1.0))]
  (send (+ r s) -> p))
```

Ebenso, wo erst das Loch sagt, worauf ein `prev` zurückblickt, welche Instanz ein Aufruf nimmt oder ob zwei Zweige gleich groß sind:

```fuga clean value=(),_ effects=1x1[2.0]->p,- unfinished=3
(let [t (+ (prev t 1) 1)
      r (fill (pixels (prev t 1) 1) 1.0)
      s (fill (pixels (prev _ 1) 1) 1.0)]
  (send (+ r s) -> p))
```

```fuga finding=W-HINWEIS-30@4 value=_ unfinished=3
(let [t (+ (prev t 1) 1)
      r (fill (pixels (prev t 1) 1) 1.0)
      s (fill (pixels (prev _ 2) 1) 1.0)]
  (send (+ r s) -> p))
```

Im Loch kann auch der einzige Name stehen, den es dort gibt:

```fuga clean value=(),_ effects=1x1[2.0]->p,- unfinished=3
(let [n 3]
  (send (+ (fill (pixels (prev n 1) 1) 1.0)
           (fill (pixels (prev _ 1) 1) 1.0)) -> p))
```

Was auf eine Zahl im Text zurückblickt oder auf anderes, was dort fest steht, bleibt gleich. Hier kann im Loch `n` stehen, im dritten Programm kein solcher Name:

```fuga clean value=2x1[2.0;2.0],2x1[3.0;3.0] unfinished=2
(let [n 3
      k (prev _ 2)
      z (+ (prev z (fill (pixels k 1) 1.0)) (fill (pixels k 1) 1.0))]
  z)
```

```fuga clean value=1x1[2.0],1x1[3.0] unfinished=2
(let [n true
      k (if (prev _ true) 1 2)
      z (+ (prev z (fill (pixels k 1) 1.0)) (fill (pixels k 1) 1.0))]
  z)
```

```fuga finding=W-HINWEIS-30@2 value=2x1[2.0;2.0],2x1[3.0;3.0] unfinished=1
(let [k (prev _ 2)
      z (+ (prev z (fill (pixels k 1) 1.0)) (fill (pixels k 1) 1.0))]
  z)
```

```fuga clean value=_ unfinished=5
(definterface Reicht [t]
  (reicht [(x t) (r (Texture Float))] -> (Texture Float)))
(instance Reicht Int (reicht [x r] r))
(let [r (fill (pixels 2 1) 1.0)
      z (+ (prev z r) (reicht _ r))]
  z)
```

Auch ein Feld kann im Loch stehen, aber kein `t` aus einem anderen `let`:

```fuga clean value=(),_ effects=1x1[2.0]->q,- unfinished=3
(defrecord P (n Int) (m Int))
(let [p (P :n (+ (prev p.n 1) 1) :m 2)]
  (send (+ (fill (pixels (prev p.n 1) 1) 1.0) (fill (pixels (prev _ 1) 1) 1.0)) -> q))
```

```fuga finding=W-HINWEIS-30@1 value=(),_ effects=1x1[2.0]->p,- unfinished=2
(send (+ (let [t (+ (prev t 0) 1)] (fill (pixels t 1) 1.0))
         (let [t (+ (prev _ 0) 1)] (fill (pixels t 1) 1.0))) -> p)
```

In einem Zweig kann wieder ein `if` stehen. Unten passt keine Größe zu der anderen, was auch in den Löchern steht:

```fuga finding=W-HINWEIS-30@2 effects=-,-
(let [c true d false r (fn [n] (fill (pixels n 1) 1.0))]
  (send (+ (if c (if d (r 2) (r 2)) (r 3))
           (if c (r 5) (r 3))) -> q))
```

```fuga finding=W-HINWEIS-30@2 effects=-,- unfinished=2,2
(let [c true]
  (send (+ (if c (fill (pixels 2 _) 1.0) (fill (pixels _ 3) 1.0))
           (fill (pixels 5 3) 1.0)) -> q))
```

```fuga clean effects=-,- unfinished=2,2
(let [c true]
  (send (+ (if c (fill (pixels 2 _) 1.0) (fill (pixels _ 3) 1.0))
           (fill (pixels 2 3) 1.0)) -> q))
```

Hier sagt jede Instanz eine Größe, und keine ist die von `r`; im zweiten Programm ist es die für `Float`:

```fuga finding=W-HINWEIS-30@7 value=_ unfinished=7
(definterface Malt [t]
  (mal [(x t) (r (Texture Float))] -> (Texture Float)))
(instance Malt Int (mal [x r] r))
(instance Malt Float (mal [x r] (* x r)))
(let [r (fill (pixels 2 1) 1.0)
      s (fill (pixels 3 1) 1.0)
      z (+ (prev z r) (mal _ s))]
  z)
```

```fuga clean value=_ unfinished=7
(definterface Malt [t]
  (mal [(x t) (r (Texture Float))] -> (Texture Float)))
(instance Malt Int (mal [x r] r))
(instance Malt Float (mal [x r] (fill (pixels 2 1) x)))
(let [r (fill (pixels 2 1) 1.0)
      s (fill (pixels 3 1) 1.0)
      z (+ (prev z r) (mal _ s))]
  z)
```

```fuga clean value=_ unfinished=2
(let [c true
      a (if c _ (fill (pixels 1 1) 1.0))
      b (if c (fill (pixels 2 1) 1.0) (fill (pixels 1 1) 1.0))]
  (send (+ a b) -> p))
```

```fuga clean value=_ unfinished=2
(let [c true
      a (if c _ (fill (pixels 1 1) 1.0))
      b (fill (pixels 1 1) 1.0)]
  (send (+ a b) -> p))
```

```fuga finding=W-HINWEIS-30@4 value=_ unfinished=2
(let [c true
      a (if c _ (fill (pixels 1 1) 1.0))
      b (if c (fill (pixels 2 1) 1.0) (fill (pixels 3 1) 1.0))]
  (send (+ a b) -> p))
```

```fuga clean value=_ unfinished=2
(let [c true
      r (if c _ (fill (pixels 1 1) 1.0))
      z (+ (prev z r) (fill (pixels 1 1) 1.0))]
  z)
```

```fuga clean value=() effects=1x1[2.0]->p unfinished=3
(let [c true d false
      x (fill (pixels 1 1) 1.0)
      a (if c (if d _ x) x)
      b (if c (if d (fill (pixels 2 1) 1.0) x) x)]
  (send (+ a b) -> p))
```

```fuga finding=W-HINWEIS-30@5 value=() effects=1x1[2.0]->p unfinished=3
(let [c true d false
      x (fill (pixels 1 1) 1.0)
      a (if c (if d _ x) x)
      b (if d (fill (pixels 2 1) 1.0) x)]
  (send (+ a b) -> p))
```

Auch in einem `fn` kann es an der Größe scheitern, und dann fehlt der Wert dem, der ihn aufruft:

```fuga finding=W-HINWEIS-30@3
(let [r (fill (pixels 2 1) 1.0)
      z (fold r [1 2] (fn [a n]
          (+ a (fill (pixels n 1) 1.0))))]
  (prev z r))
```

```fuga finding=E-FUNKTION-02@1
(fn [x] (+ (fill (pixels 1 1) 1.0) (fill (pixels x 1) 1.0)))
```

Auch die Zelle eines `prev` ohne Namen behält ihren Wert, und auch aus einem Zweig eines `xfade` kommt keiner:

```fuga finding=W-ZUSTAND-03@1,W-HINWEIS-30@2 value=0,2
(prev
  (at! [1 2] 1) 0)
```

```fuga finding=W-HINWEIS-30@5 value=0.0,1.0,1.0
(defenum Szene (Tag) (Nacht))
(let [t (+ (prev t 0) 1)
      hell (xfade (if (< t 2) (Tag) (Nacht))
             ((Tag) 1.0)
             ((Nacht) (at! [0.5] t)))]
  (prev hell 0.0))
```

Was an einen Parameter `_` geht, braucht niemand ([[FAIL-02]]), außer es ist ein Raster, aus dem der Aufruf seine Größe hat:

```fuga clean value=0,2
(defop zweiter [(_ Int) (x Int)] -> Int x)
(let [y (zweiter (at! [1] 1) 2)] (prev y 0))
```

```fuga clean value=0,2
(let [f (fn [_ x] x)
      y (f (at! [1] 1) 2)]
  (prev y 0))
```

```fuga finding=W-HINWEIS-30@4 value=2x1[1.0;1.0],2x1[1.0;1.0]
(defop zweiter [(_ Float) (x Float)] -> Float x)
(let [r (fill (pixels 2 1) 1.0)
      y (zweiter
          (at! [r] 1) 2.0)]
  (prev y r))
```

Rekursion ist kein Hinweis, obwohl sie an ihrer Grenze scheitern kann ([[PURE-59]]); fast kein Operator kommt je dorthin:

```fuga clean value=() effects=3->p
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(send (tief 3) -> p)
```

Woher der Wert fehlt, ist gleich: aus dem letzten Ausdruck eines Körpers, durch einen Namen, den ein `fn` von außen liest, oder durch eine Kette. Ein Ausdruck vor dem letzten fehlt niemandem ([[FAIL-04]]):

```fuga finding=W-HINWEIS-30@3 value=0,2
(let [y (do
          (nothing)
          (at! [1 2] 1))]
  (prev y 0))
```

```fuga finding=W-HINWEIS-30@1 value=_
(let [x (at! [1] 1)
      z (+ (prev z 0)
           (fold 0 [1 2] (fn [a y] (+ a x))))]
  z)
```

```fuga clean value=0,5
(let [y (do (when (at! [true] 1) (nothing)) 5)]
  (prev y 0))
```

Auch der Name eines Elements oder eines Musters kann eine Zelle haben ([[EACH-13]]). Sie bleibt stehen, wo das fehlt, woraus er seinen Wert hat, und nicht, wo erst der Körper scheitert:

```fuga finding=W-HINWEIS-30@2 value=_
(for-each [x
           (at! [[1] [2]] 5) :key x]
  (prev x 0))
```

```fuga finding=W-HINWEIS-30@2 value=_
(match
  (at! [(Some 1)] 5)
  ((Some x) (prev x 0))
  ((None) 0))
```

```fuga clean value=_
(match (Some 1)
  ((Some x) (+ (at! [1] x) (prev x 0)))
  ((None) 0))
```

Eine Wirkung im Körper eines `defop`, die vor dem steht, was scheitert, geschieht ([[EFFECT-12]]):

```fuga clean value=_ effects=1x1[0.5]->main
(defop malt [(h Float)] -> Int
  (do (output main (fill (pixels 1 1) h))
      (at! [1] 1)))
(malt 0.5)
```

Sind zwei Größen schon im Text verschieden, ist das ein Fehler ([[RASTER-22]]) und kein Hinweis; einer in einer anderen Zeile bleibt:

```fuga finding=E-GROESSE-01@2,W-HINWEIS-30@3 size=2x1
(let [n (+ (prev n 0) 1)
      a (+ (fill (rel 1.0) 1.0) (fill (rel 0.5) 1.0))
      z (+ (prev z (fill (pixels 1 1) 0.0)) (fill (pixels n 1) 1.0))]
  z)
```

Auf oberster Ebene steht nichts darum herum:

```fuga finding=W-HINWEIS-30@1 effects=2->p
(send (at! [1 2] 1) -> p)
```

Vor der ersten Nachricht steht an einem Port sein `:init`, an einem Control sein `:default` ([[PORT-06]], [[PORT-29]]). Scheitern sie, bleibt der Port ohne Wert, auch an einem Gerät und an einem Port unter `:in`:

```fuga finding=W-HINWEIS-30@1,W-HINWEIS-30@2,W-HINWEIS-30@4 value=_,_ effects=0.5->w,0.5->w
(Control c :default (at! [0.8] 3))
(OscIn s :port 9000 :out [(n Float :at "/a" :init (at! [0.25] 1))])
(defisland a :tick 60
  :in [(w Float :from main :init (at! [0.5] 2))]
  w)
(send 0.5 -> w)
(control c)
```

Auch ein `Stored` und ein `File` haben einen Ausgang, den die Show liest (`kern.md` 1.3), und ihr `:else` ist sein erster Wert ([[STORE-16]], [[FILE-43]]):

```fuga finding=W-HINWEIS-30@1,W-HINWEIS-30@2 value=_
(Stored s :type Int :else (at! [1] 3) :file "s.json")
(File f :file "f.json" :type Int :else (at! [1] 3) :watch true)
(+ (stored s) (file f))
```

Wie die Hinweise nennen, was stehen bliebe:

```pycon
>>> for p in ('(output main (at! [(fill (pixels 1 1) 1.0)] 1))',
...           '(defop malt [(h Float)] -> Unit (output main (fill (pixels 1 1) h)))\n(malt (at! [0.5] 1))',
...           '(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))\n(send (at! [1] 1) -> q)',
...           '(hold-when true (at! [1] 1) :init 0)',
...           '(defisland a :tick 60 :out [(n Int :init (at! [1] 1))] (send 1 -> n))',
...           '(let [z (|> (at! [[1]] 1) (for-each [x] (let [n (+ (prev n 0) x)] n)))] z)',
...           '(sequence (wait (at! [1.0] 1)) (send 1 -> p))',
...           '(sequence (stay (at! [1] 1) :for 1.0) (stay 0))',
...           '(let [x (sequence (stay (at! [1] 1)))] (prev x 0))',
...           '(sequence (when (at! [true] 1) (wait 1.0)) (send 1 -> p))',
...           '(defenum W (A) (B))\n(let [y (xfade (A) :time (at! [1.0] 1) ((A) 1.0) ((B) 2.0))] (prev y 0.0))',
...           '(defenum W (A) (B))\n(let [y (xfade (A) :time 1.0 ((A) (at! [1.0] 1)) ((B) 2.0))] (prev y 0.0))',
...           '(Stored s :type Int :else (at! [1] 3))',
...           '(File f :file "f.json" :type Int :else (at! [1] 3) :watch true)'):
...     [f.text.partition('ohne neuen Wert: ')[2] for f in fails_unseen(gather(read(p)))]
['der Ausgang main']
['die Wirkung in malt']
['die Wirkung an q']
['die Zelle eines hold-when']
['der Port n']
['die Zelle n']
['der Zustand von sequence in Zeile 1']
[]
['die Zelle x']
['der Zustand von sequence in Zeile 1']
['der Zustand von xfade in Zeile 2, die Zelle y']
['die Zelle y']
['der Ausgang s']
['der Ausgang f']
```

Nennt keine Zelle, keine Wirkung, kein Ausgang und kein Port den Wert, der fehlt, bleibt nichts stehen. Der Zustand eines `xfade` ist die Zeit seiner Blende, und die hängt an keinem Zweig, was vor den Zweigen auch steht; und ein `prev` über einem Eingang blickt auf das zurück, was von außen kommt, nicht auf einen Ausdruck im Text:

```fuga clean value=1.0
(defenum S (A) (B))
(xfade (A) :time 0.1 :inactive :reset ((A) (first! [1.0])) ((B) 0.0))
```

```fuga clean value=_ effects=1->n ticks=1
(defisland i :tick 60 :in [(z Int :init 0)] :out [(o Int :init 0)] (send (prev z 0) -> o))
(do (send 1 -> n) (at! [1] 1))
```

Das Bild eines Geräts behält seine Größe ([[DEVICE-35]]). Beginnt ein `port` mit einem `:init` anderer Größe, wechselt sie mit dem ersten Bild, und die Zelle hat noch die alte ([[RASTER-76]]):

```fuga finding=W-HINWEIS-30@4 value=3x1
(Camera k :size [2 1])
(let [b (port k image :init (generate (pixels 3 1) (fn [p] (rgb 0.0 0.0 0.0))))
      spur
        (lerp (prev spur b) b 0.5)]
  (size-of spur))
```

```fuga clean value=2x1
(Camera k :size [2 1])
(let [b (port k image :init (generate (pixels 2 1) (fn [p] (rgb 0.0 0.0 0.0))))
      spur (lerp (prev spur b) b 0.5)]
  (size-of spur))
```

```fuga clean value=2x1
(Camera k :size [2 1])
(let [b (port k image)
      spur (lerp (prev spur b) b 0.5)]
  (size-of spur))
```

Seine Größe steht in seiner Deklaration, also zeigt der Text sie, auch neben einem Raster derselben Größe:

```fuga clean value=2x1
(Camera k :size [2 1])
(let [b (port k image :init (generate (size-of (port k image)) (fn [p] (rgb 0.0 0.0 0.0))))
      spur (lerp (prev spur b) b 0.5)]
  (size-of spur))
```

```fuga clean value=2x1
(Camera k :size [2 1])
(let [b (port k image)
      spur (lerp (prev spur b) (generate (pixels 02 1) (fn [p] (rgb 0.0 0.0 0.0))) 0.5)]
  (size-of spur))
```

Ein Gerät ohne Bild hat keine:

```fuga clean value=2x1[0.0;0.0]
(Control k)
(+ (port show k :init (fill (pixels 2 1) 0.0)) (fill (pixels 2 1) 0.0))
```

Lässt ein Loch die eine oder die andere Größe offen, gibt es keinen Hinweis ([[FIND-17]]):

```fuga clean unfinished=2
(Camera k :size [2 1])
(let [b (port k image :init (generate (pixels _ 1) (fn [p] (rgb 0.0 0.0 0.0))))
      spur (lerp (prev spur b) b 0.5)]
  (size-of spur))
```

```fuga clean open=signatures unfinished=1
(Camera k :size _)
(let [b (port k image :init (generate (pixels 3 1) (fn [p] (rgb 0.0 0.0 0.0))))
      spur (lerp (prev spur b) b 0.5)]
  (size-of spur))
```

Ein `readback` über einem Namen hält dessen Wert wie ein `prev` ([[GPU-54]]), auch wo der Name schon den Aufruf verdeckt, der scheitern kann:

```fuga finding=W-HINWEIS-30@1 value=0.0,1.0
(let [s (first! [(mean (fill (pixels 2 1) 1.0) :else 0.0)])] (readback s 0.0))
```

Was eine Methode tut, zählt wie der Körper eines `defop`, auch wo die Bibliothek mit ihr mischt ([[IFACE-28]]):

```fuga finding=W-HINWEIS-30@2 value=() effects=1->p
(instance Lerp Int (lerp [a b t] (first! [a])))
(send (lerp 1 2 0.5) -> p)
```

```fuga finding=W-HINWEIS-30@2 value=0,1
(instance Lerp Int (lerp [a b t] (first! [a])))
(let [s (smooth (count [1]) 0.1)] (prev s 0))
```

```fuga finding=W-HINWEIS-30@3 effects=1->p value=()
(defenum S (A) (B))
(instance Lerp Int (lerp [a b t] (first! [a])))
(send (xfade (A) :time 0.1 ((A) 1) ((B) 2)) -> p)
```

```fuga finding=W-HINWEIS-30@3 value=() effects=0->p
(definterface Z [t] (zeig [(a t) (b t)] -> t))
(instance Z Int (zeig [a b] (first! [a])))
(send (fold 0 [1 2] zeig) -> p)
```

```fuga clean value=() effects=0->p
(definterface Z [t] (zeig [(a t) (b t)] -> t))
(instance Z Int (zeig [a b] a))
(send (fold 0 [1 2] zeig) -> p)
```

Ein `smooth` hält, was es mischt ([[STATE-24]]); scheitert das Mischen, bekommt sein Zustand keinen neuen Wert:

```fuga finding=W-HINWEIS-30@2 value=1
(instance Lerp Int (lerp [a b t] (first! [a])))
(smooth (count [1]) 0.1)
```

```fuga clean value=1
(instance Lerp Int (lerp [a b t] (first! [a])))
(lerp 1 2 0.5)
```

Die zweite von zwei Islands desselben Namens hat ihre Ports wie die erste:

```fuga finding=E-NAME-02@2,W-HINWEIS-30@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland a :tick 60 :out [(n Int :init (at! [1] 0))] (send 1 -> n))
1
```

Welche Methode `doppelt` meint und welches `L`, zeigt erst die Reparatur ([[TYPE-33]]). Was dann scheitern kann und wie groß `a` ist, weiß noch niemand:

```fuga finding=E-NAME-02@2
(definterface Doppelt [t] (doppelt [(x t)] -> t))
(definterface Zweifach [t] (doppelt [(x t)] -> Int))
(send (doppelt (at! [1 2] 1)) -> e)
```

```fuga finding=E-NAME-02@2
(defrecord L (n Int))
(defenum L (A) (B))
(let [l (L :n 1)
      a (fill (pixels l.n 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=E-NAME-02@2
(defop breite [] -> Int 1)
(defop breite [] -> Int 2)
(send (+ (fill (pixels (breite) 1) 1.0) (fill (pixels 2 1) 1.0)) -> r)
```

Zwei Größen, in denen der Name nicht steht, zeigt der Text wie sonst:

```fuga finding=E-NAME-02@2,W-HINWEIS-30@5
(defop breite [] -> Int 1)
(defop breite [] -> Int 2)
(let [i (+ (prev i 0) 1)]
  (send (breite) -> b)
  (send (+ (fill (pixels i 1) 1.0) (fill (pixels 2 1) 1.0)) -> r))
```

Ruft noch niemand den Operator, zeigt der Text nicht, wie groß `src` ist:

```fuga finding=W-HINWEIS-30@2 value=1
(defop nachleuchten [(src (Texture Float))] -> (Texture Float)
  (let [x (max src (* 0.5 (prev x (fill (size-of src) 0.0))))]
    x))
1
```

In einem Loch kann ein Aufruf stehen, der es zeigt ([[FIND-17]]), aber nicht in einem, das im Operator selbst steht:

```fuga clean value=_ unfinished=4
(defop nachleuchten [(src (Texture Float))] -> (Texture Float)
  (let [x (max src (* 0.5 (prev x (fill (size-of src) 0.0))))]
    x))
_
```

```fuga finding=W-HINWEIS-30@2 value=1 unfinished=3
(defop nachleuchten [(src (Texture Float))] -> (Texture Float)
  (let [x (max src (* 0.5 (prev x (fill (size-of src) 0.0))))]
    (+ x _)))
1
```

Ein Aufruf im Loch gibt für `n` eine Zahl. Um 1 größer ist eine andere, auch wenn sie erst ein zweiter Operator weitergibt:

```fuga finding=W-HINWEIS-30@2 value=_ unfinished=3
(defop spur [(n Int)] -> (Texture Float)
  (let [x (max (fill (pixels n 1) 1.0) (prev x (fill (pixels (+ n 1) 1) 2.0)))] x))
_
```

```fuga clean value=_ unfinished=3
(defop spur [(a Int) (b Int)] -> (Texture Float)
  (let [x (max (fill (pixels a 1) 1.0) (prev x (fill (pixels b 1) 2.0)))] x))
_
```

```fuga finding=W-HINWEIS-30@2 value=_ unfinished=4
(defop spur [(a Int) (b Int)] -> (Texture Float)
  (let [x (max (fill (pixels a 1) 1.0) (prev x (fill (pixels b 1) 2.0)))] x))
(defop breiter [(n Int)] -> (Texture Float) (spur n (+ n 1)))
_
```

```fuga clean value=_ unfinished=4
(defop spur [(a Int) (b Int)] -> (Texture Float)
  (let [x (max (fill (pixels a 1) 1.0) (prev x (fill (pixels b 1) 2.0)))] x))
(defop gleich [(n Int)] -> (Texture Float) (spur n n))
_
```

Kein Aufruf gibt `src` die Größe, die der Operator selbst zählt, und wo eine Zahl im Text stehen muss, steht kein Aufruf ([[HOLE-05]]):

```fuga finding=W-HINWEIS-30@3 value=_ unfinished=5
(defop wachsen [(src (Texture Float))] -> (Texture Float)
  (let [n (+ (prev n 1) 1)
        x (max (fill (pixels n 1) 1.0) (prev x src))]
    x))
_
```

```fuga finding=W-HINWEIS-30@2 value=1 unfinished=4
(defop nachleuchten [(src (Texture Float))] -> (Texture Float)
  (let [x (max src (* 0.5 (prev x (fill (size-of src) 0.0))))]
    x))
(let [xs (history 1 :depth _)] 1)
```

Geht eine Funktion dorthin, wo der Prüfer ihr nicht folgt, ändert ein Loch daneben nichts:

```fuga finding=W-HINWEIS-30@4 value=_ unfinished=6
(defop je [(g (Fn [(Texture Float) (Texture Float)] (Texture Float)))]
  -> (Texture Float)
  (g (fill (pixels 2 1) 1.0) (fill (pixels 3 1) 2.0)))
(let [f (fn [a b] (+ a b))]
  (send (je f) -> p)
  _)
```

Legt erst das Loch fest, welche Methode läuft, steht der Hinweis nur, wo jede scheitert:

```fuga clean value=_ unfinished=4
(definterface Teilt [t] (teile [(x t)] -> Int))
(instance Teilt Int (teile [x] x))
(instance Teilt String (teile [x] (raise "kein Teil")))
(send (teile _) -> p)
```

```fuga finding=W-HINWEIS-30@4 value=_ unfinished=4
(definterface Teilt [t] (teile [(x t)] -> Int))
(instance Teilt Int (teile [x] (raise "eine Zahl")))
(instance Teilt String (teile [x] (raise "kein Teil")))
(send (teile _) -> p)
```

```fuga clean value=_ unfinished=4
(definterface Teilt [t] (teile [(x t)] -> Int))
(instance Teilt Int (teile [x] x))
(instance Teilt String (teile [x] (raise "kein Teil")))
(let [z teile] (send (z _) -> p))
```

Zahlen mischt die Bibliothek selbst:

```fuga clean value=_ unfinished=3,3
(defrecord V (x Float))
(instance Lerp V (lerp [a b t] (raise "nie")))
(send (mix _ _ 0.5) -> p)
```

```fuga finding=W-HINWEIS-30@3 value=_ unfinished=3
(defrecord V (x Float))
(instance Lerp V (lerp [a b t] (raise "immer")))
(send (mix (V :x 1.0) _ 0.5) -> p)
```

Hängt eine Kette von Bildern an einem Schalter und beginnt mit einem Loch, sagt der Prüfer so schnell etwas dazu wie sonst:

```fuga clean value=_ unfinished=2
(let [an true
      a (if an _ (fill (pixels 1 1) 1.0))
      b (if an (* a 0.5) a)
      c (if an (* b 0.5) b)
      d (if an (* c 0.5) c)
      e (if an (* d 0.5) d)
      f (if an (* e 0.5) e)
      g (if an (* f 0.5) f)
      h (if an (* g 0.5) g)]
  (send (+ h (fill (pixels 1 1) 1.0)) -> p))
```

Welches `nachleuchten` ein Aufruf meint, zeigt erst die Reparatur ([[TYPE-33]]):

```fuga finding=E-NAME-02@4 size=2x1
(defop nachleuchten [(src (Texture Float))] -> (Texture Float)
  (let [x (max src (* 0.5 (prev x (fill (size-of src) 0.0))))]
    x))
(defop nachleuchten [] -> Int 1)
(nachleuchten (fill (rel 1.0) 1.0))
```

Zeigt der einzige Aufruf zwei Größen, die nicht gleich sind, bleibt der Hinweis bei jeder Reparatur, die dieses `nl` behält:

```fuga finding=W-HINWEIS-30@2,E-NAME-02@3
(defop nl [(a (Texture Float)) (b (Texture Float))] -> (Texture Float)
  (let [x (max a (prev x b))] x))
(defop nl [] -> Int 1)
(nl (fill (pixels 3 1) 1.0) (fill (pixels 2 1) 1.0))
```

Ebenso zeigt erst die Reparatur, ob ein Aufruf eine Methode meint. Ihr `prev` ist dort in jedem Fall ein Fehler ([[PURE-22]]):

```fuga finding=E-FREI-01@3,E-NAME-02@4
(definterface N [t] (nl [(r t)] -> (Texture Float)))
(defrecord R (t (Texture Float)))
(instance N R (nl [r] (let [x (max r.t (prev x (fill (size-of r.t) 0.0)))] x)))
(defop nl [] -> Int 1)
(nl (R :t (fill (pixels 3 1) 1.0)))
```

## Modell

```python
@rule('FAIL-37')
def fails_unseen(facts):
    places = [(call, what, False) for call, what in failing(facts).values()]
    places += [(n, f'{n.items[0].text} über zwei Raster, deren Größen der Text nicht zeigt', True) for n in loose_sizes(facts)]
    for node, what, outward in places:
        kept = kept_after(node.path, facts, resting=True, outward=outward, into=False)
        if any(node.path == n.path for n, _ in facts.notes.get('state-calls', [])):      # it fails in its own work, where a smooth mixes
            kept = [k for k in cells_kept(facts) if k.path == node.path] + kept
        if kept:
            yield Finding('W-HINWEIS-30', node.line, f'hier kann etwas scheitern ({what}); dann bleibt ohne neuen Wert: {", ".join(dict.fromkeys(k.name for k in kept))}')
```
