---
type: rule
id: FIND-12
title: "Eine falsch geschriebene Form ist ein Loch"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`apart` und `nameless` in [[20-expressions]]; der Typ ist der eines Lochs ([[54-types]])"
---
# FIND-12 Eine falsch geschriebene Form ist ein Loch

> Eine falsch geschriebene Form und jeder Gebrauch des Namens, den sie nennt, gelten dem Prüfer wie ein Loch.

Satz S5d zu P5 ([[ADR-0109]]). Ein Loch passt an jede Stelle ([[TYPE-06]]). Kein zweiter Befund sagt, dass das `if` keine Zahl ist:

```fuga finding=E-FORM-02@1
(+ (if true) 1)
```

Ein Loch legt auch nicht fest, welchen Typ der Parameter von `f` hat. Das tut `(f 1)`, und `true` und `false` passen nicht dazu:

```fuga finding=E-FORM-02@2,E-TYP-10@4,E-TYP-10@5
(let [f (fn [x] 1)]
  (+ (f (if true))
     (+ (f 1)
        (+ (f true)
           (f false)))))
```

`f` ist falsch geschrieben, und sein Aufruf bekommt keinen Befund, gleich mit welchen Argumenten; was in den Argumenten steht, prüft der Prüfer weiter:

```fuga finding=E-FORM-03@1
(defop f [x] -> Int 1)
(not (f 1 2 3))
```

```fuga finding=E-FORM-03@1,E-TYP-09@2
(defop f [x] -> Int 1)
(f (+ true 1))
```

Auch ob `f` Events liest oder gibt ([[EVERY-11]]), weiß der Prüfer nicht, und er fragt nicht danach:

```fuga finding=E-FORM-03@1
(defop f [x] -> Int 1)
(every-when true (f 1))
```

Ebenso wenig weiß er, welche Zahl ein falsch geschriebenes `g` gibt. Hängt eine Größe daran, können die beiden Raster nach der Reparatur in jedem Tick gleich groß sein ([[RASTER-24]]), und kein Hinweis sagt, dass `+` scheitern kann. Das richtige `g` im ersten Programm gibt in jedem Tick eine andere Größe, und die Zelle behält ihre erste ([[RASTER-76]]):

```fuga finding=W-HINWEIS-30@4 value=1x1[2.0],_
(defop g [(x Int)] -> Int x)
(let [t (+ (prev t 0) 1)
      a (fill (pixels (g t) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=E-FORM-03@1
(defop g [(x x Int)] -> Int x)
(let [t (+ (prev t 0) 1)
      a (fill (pixels (g t) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=E-FORM-03@1
(defop g [(x Int)] x)
(let [a (fill (pixels (g 1) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

```fuga finding=E-FORM-03@1
(defop g [(x x Int)] -> Int x)
(let [a (fill (pixels (fold 0 [1 2] g) 1) 1.0)
      s (+ (prev s a) a)]
  s)
```

Ebenso, wenn nur sein `:where` falsch geschrieben ist:

```fuga finding=E-FORM-03@1
(defop f [(x t)] -> Int :where [(Eq)] 1)
(not (f 1 2))
```

Ein falsch geschriebenes Interface verlangt nichts, und keine Instanz passt nicht zu ihm; ihre Körper prüft der Prüfer:

```fuga finding=E-FORM-03@1
(definterface Form)
(derive Form Bool)
(defop f [(x t)] -> Int :where [(Form t)] 1)
(f 1)
```

```fuga finding=E-FORM-03@1,E-TYP-09@3
(definterface Form)
(instance Form Float (flaeche [x] (* x x)))
(instance Form Bool (flaeche [x] (+ true 1)))
2
```

Auch ein Typ, dessen Definition falsch geschrieben ist, passt an jede Stelle, und der Prüfer hält nicht an ihm an:

```fuga finding=E-FORM-03@1
(defrecord Punkt x)
(defop f [(p Punkt)] -> Int 1)
(f 2)
```

Ebenso ein `Stored`, dem eine Angabe fehlt oder dessen Angaben nicht stimmen, auch wenn sein `:type` dasteht ([[STORE-09]], [[STORE-10]], [[STORE-11]]). Im dritten Programm ist offen, welches der beiden `Stored` gemeint ist:

```fuga finding=E-FORM-03@1
(Stored n :type Int)
(not (stored n))
```

```fuga finding=E-FORM-03@1
(Stored n :type Int :else 0 :file 3)
(not (stored n))
```

```fuga finding=E-FORM-03@1,E-NAME-02@2
(Stored n :type Int :else 0 :const true)
(Stored n :type Int :else 0)
(not (stored n))
```

Hat ein Operator noch eine zweite Definition, geht der Prüfer von einem Gebrauch seines Namens in keine der beiden hinein. Ob das `zahl` nach der Reparatur Zustand hat, weiß er nicht, auch nicht, wo es als Funktion steht oder ein Vorgabewert es ruft:

```fuga finding=E-FORM-03@2,E-NAME-02@2
(defop zahl [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop zahl)
(let [f (fn [x] (+ x (zahl)))] (f 1))
```

```fuga finding=E-FORM-03@2,E-NAME-02@2
(defop zahl [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(defop zahl)
(defop zwei [(g (Fn [Int] Int))] -> Int (+ (g 1) (g 2)))
(zwei zahl)
```

```fuga finding=E-FORM-03@2,E-NAME-02@2
(defop zahl [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop zahl)
(defop g [(x Int) :k (k Int :default (zahl))] -> Int (+ x k))
(g 1)
```

Wer eine Funktion bekommt, kann sie im GPU-Körper rufen, und dort ist `(count ps)` richtig, wie bei dem `zeichne` in [[GPU-80]]. Ob ein falsch geschriebenes `zeichne` das nach der Reparatur tut, weiß der Prüfer nicht:

```fuga finding=E-FORM-03@1
(defop zeichne)
(let [ps (pool Int :capacity 2)]
  (zeichne (fn [x] (if x (count ps) 0))))
```

```fuga finding=E-FORM-03@1
(defop zeichne)
(zeichne (fn [p] (if (< (count (pool Int :capacity 2)) 1) 1 0)))
```

```fuga finding=E-FORM-04@3
(let [ps (pool Int :capacity 2)]
  (+ (zeichne (fn [x] (if x (count ps) 0)))
     (let [y 1] (defop zeichne [(g (Fn [Bool] Int))] -> Int 1) y)))
```

```fuga finding=E-FORM-02@1
(let [z (if true)
      ps (pool Int :capacity 2)]
  (z (fn [x] (if x (count ps) 0))))
```

Ebenso, wo ein weiterer Name oder ein `defop` die Funktion oder das Loch weiterreicht:

```fuga finding=E-FORM-03@1
(defop zeichne)
(let [ps (pool Int :capacity 2)
      z  (let [] zeichne)
      y  z]
  (y (fn [x] (if x (count ps) 0))))
```

Oder wo ein Aufruf erst gibt, was die Funktion bekommt ([[FIND-17]]):

```fuga finding=E-FORM-03@1
(defop zeichne)
(let [ps (pool Int :capacity 2)
      z  (zeichne true)]
  (z (fn [x] (if x (count ps) 0))))
```

```fuga finding=E-FORM-03@1
(defop zeichne)
(defop weiter [(g (Fn [Bool] Int))] -> Int (zeichne g))
(let [ps (pool Int :capacity 2)]
  (weiter (fn [x] (if x (count ps) 0))))
```

Auch was eine falsch geschriebene Form mit einer Funktion tut, zeigt erst die Reparatur, hier an einer Kette, in der `zeichne` ohne Klammern steht ([[DEFOP-31]]):

```fuga finding=E-FORM-03@3
(defop zeichne [(g (Fn [Bool] Int))] -> (Volume Int)
  (generate (vox 2 1 1) (fn [p] (g true))))
(|> (fn [x] (if x (count (pool Int :capacity 2)) 0)) zeichne)
```

Eine Liste ruft nicht, was in ihr steht, auch wenn vorn ein falsch geschriebenes `if` steht, und das Programm selbst auch nicht:

```fuga finding=E-FORM-02@1,W-HINWEIS-30@1
(let [y [(if true) (at! [1] 1)]] (prev y [0 0]))
```

```fuga finding=E-FORM-03@1,E-FUNKTION-02@2,E-TYP-09@2
(defop zeichne)
(fn [x] (if x (count (pool Int :capacity 2)) 0))
```

Hier meint `zeichne` nicht die falsch geschriebene Definition, sondern das `fn` aus dem `let`, und das ruft `g` auf der CPU:

```fuga finding=E-FORM-03@1,E-TYP-09@4
(defop zeichne)
(let [ps (pool Int :capacity 2)
      zeichne (fn [g] (g true))]
  (zeichne (fn [x] (if x (count ps) 0))))
```

Ob ein `xfade` mit dem `lerp` des Programms mischt, das scheitern kann ([[FAIL-37]]), und ob ein `pulse-every` in einem `fn` steht, weiß der Prüfer auch erst, wenn sie richtig geschrieben sind:

```fuga finding=E-FORM-03@3
(defenum S (A) (B))
(instance Lerp Int (lerp [a b t] (first! [a])))
(send (xfade (A) :zeit 0.1 ((A) 1) ((B) 2)) -> p)
```

```fuga finding=E-FORM-03@1
(let [f (fn [] (pulse-every 0))] (f))
```

```fuga finding=E-FORM-03@1
(let [f (fn [] (pulse-every 2 :phase -1))] (f))
```

```fuga finding=E-FORM-03@1
(let [f (fn [] (pulse-every "jeden zweiten"))] (f))
```

Auch was für eine Sammlung sie ist, sagt eine falsch geschriebene Form nicht ([[COLL-65]], [[COLL-13]]):

```fuga finding=E-FORM-02@1
(append (if true (range 3)) [2])
```

```fuga finding=E-FORM-02@1
(for-each [x (if true (range 3)) :key x] (prev x 0))
```

Auch nicht, ob es Events sind und die Länge offen ist ([[EACH-31]], [[COLL-57]]), hier im falsch geschriebenen `if` und im falsch geschriebenen `let`:

```fuga finding=E-FORM-02@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [xs (if true (port takt e))]
  (for-each [x xs] (prev x 0)))
```

```fuga finding=E-FORM-03@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [xs (let [y] (port takt e))]
  (for-each [x xs] (prev x 0)))
```

Im GPU-Körper meldet der Prüfer für das, was ein `fold` von einem falsch geschriebenen `if` bekommt, dasselbe wie für ein Loch, nur die leere Liste und das falsche `fn`:

```fuga finding=E-FORM-02@1,E-GPU-04@1,E-TYP-09@1 size=1x1
(generate (rel 1.0) (fn [p] (fold [] (if 1) (fn [a x] x))))
```

```fuga finding=E-GPU-04@1,E-TYP-09@1 size=1x1 unfinished=1
(generate (rel 1.0) (fn [p] (fold [] _ (fn [a x] x))))
```

Ein Leser einer Island mit einem Fehler im Kopf bekommt keinen Befund, auch nicht für einen Ausgang, den ihr Kopf nicht nennt ([[PORT-18]]):

```fuga finding=E-FORM-03@1
(defisland z :tick 60 :resume :out [(n Int :init 0)] (send 1 -> n))
(port z n)
```

```fuga finding=E-FORM-03@1
(defisland z :tick 60 :resume 3 :out [(n Int :init 0)] (send 1 -> n))
(port z m)
```

Auch ein Rechenzeichen, das nicht so geschrieben ist, wie es muss, ändert an Zahlen nichts. Ob es ein eigenes ist und für welche Typen, zeigt erst die Reparatur; ein Aufruf mit einem eigenen Typ gilt darum wie ein Loch ([[FIND-12]]), und `E-NAME-04` kommt nicht dazu. Hier fehlt der Pfeil; dass `(+ 1 true)` falsch ist, bleibt:

```fuga finding=E-FORM-03@2,E-TYP-09@4
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] Meter a)
(+ (Meter :wert 1.0) (Meter :wert 2.0))
(+ 1 true)
```

Ebenso, wo ein Parameter falsch geschrieben ist, wo ein Zeichen an der falschen Stelle steht und wo der Typ falsch geschrieben ist, für den es ist:

```fuga finding=E-FORM-03@2
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter Float)] -> Meter a)
(+ (Meter :wert 1.0) (Meter :wert 2.0))
```

```fuga finding=E-FORM-04@2
(defrecord Meter (wert Float))
(let [] (defop + [(a Meter) (b Meter)] -> Meter a))
(+ (Meter :wert 1.0) (Meter :wert 2.0))
```

```fuga finding=E-FORM-03@1
(defrecord Meter wert Float)
(defop + [(a Meter) (b Meter)] -> Meter a)
(+ (Meter :wert 1.0) (Meter :wert 2.0))
```

Ebenso, wo der Typ eines Parameters einen Vorsatz hat, den niemand kennt, oder ein Feldpfad ist:

```fuga finding=E-NAME-07@2
(defrecord Meter (wert Float))
(defop + [(a Meter) (b q/Meter)] -> Meter a)
(+ (Meter :wert 1.0) (Meter :wert 2.0))
```

```fuga finding=E-TYP-03@2,E-TYP-09@4
(defrecord Meter (wert Float))
(defop + [(a Meter) (b x.y)] -> Meter a)
(+ (Meter :wert 1.0) (Meter :wert 2.0))
(+ 1 true)
```

```fuga finding=E-FORM-03@1,E-FORM-03@2
(defop + [(a Meter) (b Meter)] Meter a)
(defop + [(a Meter) (b Meter)] Meter a)
(+ 1 2)
```

```fuga finding=E-FORM-03@1
(defop +)
1
```

Auch eine Definition, die richtig geschrieben ist, gilt so, wenn sie steht, wo der Prüfer nichts liest, wie am Kopf eines Aufrufs oder unter einem Namen, den er nicht kennt:

```fuga clean open=values
((defrecord S (y Float)) 1)
(let [s (S :y 1.0)]
  s.y)
```

```fuga clean open=library
(foo (defrecord S (y Float)) (defop f [(x Int)] -> Int x))
(let [s (S :y true)
      z (f true)]
  (if z s.z 1))
```

```fuga clean open=library
(foo (defop f [x] -> Int 1))
(f 1)
```

Ebenso, wo nur ein Typ sie nennt; der Prüfer hält nur an `foo` an:

```fuga clean open=library
(foo (defrecord p (a Int)))
(derive Lerp p)
```

Das gilt in ihrem Modul. `F` meint im ersten Modul die Definition an falscher Stelle, nicht das `F` in `fx`, und `glow` in `fx` bleibt, was es ist ([[MOD-16]]):

```fuga finding=E-FORM-04@2
(use fx)
(let [z 1] (defenum F (A)))
(defop f [(x F)] -> Int 1)
;; ---
(module fx)
(defrecord F (n Int))
```

```fuga finding=E-FORM-04@2,E-TYP-09@6
(use fx)
(let [z 1] (defop glow [] -> Int 1))
;; ---
(module fx)
(defop glow [] -> Int 2)
(defop hell [] -> Bool (glow))
```
