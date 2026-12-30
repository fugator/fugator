---
type: rule
id: SIGN-05
title: "Welches `defop` ein Rechenzeichen meint"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0130]]"
implementation: "`own_call`; den Befund gibt `no_sign`"
---
# SIGN-05 Welches `defop` ein Rechenzeichen meint

> Ein Rechenzeichen zwischen zwei Werten, von denen mindestens einer einen eigenen Typ hat, und ein `-` vor einem solchen Wert ist der Aufruf des `defop`, der es für ihre Typen festlegt; gibt es keinen, ist es `E-TYP-09`.

Satz N8 zu Karte 1 ([[ADR-0130]]). Eine Matrix mal einen Vektor:

```fuga clean value=8.0
(defrecord Matrix (a Float) (b Float) (c Float) (d Float))
(defrecord Vektor (x Float) (y Float))
(defop * [(m Matrix) (v Vektor)] -> Vektor
  (Vektor :x (+ (* m.a v.x) (* m.b v.y))
          :y (+ (* m.c v.x) (* m.d v.y))))
(let [m (Matrix :a 1.0 :b 0.5 :c 0.0 :d 1.0)
      v (* m (Vektor :x 2.0 :y 4.0))]
  (+ v.x v.y))
```

Andersherum gibt es sie nicht, und der Prüfer rät es nicht (P1). Die Meldung nennt, was das Programm hat:

```fuga finding=E-TYP-09@6
(defrecord Matrix (a Float) (b Float) (c Float) (d Float))
(defrecord Vektor (x Float) (y Float))
(defop * [(m Matrix) (v Vektor)] -> Vektor v)
(let [m (Matrix :a 1.0 :b 0.5 :c 0.0 :d 1.0)
      v (Vektor :x 2.0 :y 4.0)]
  (* v m))
```

Ohne jede Festlegung, mit einer Zahl daneben und mit einem Vektor der Bibliothek:

```fuga finding=E-TYP-09@2
(defrecord Meter (wert Float))
(+ (Meter :wert 1.0) (Meter :wert 2.0))
```

```fuga finding=E-TYP-09@2
(defrecord Meter (wert Float))
(+ (Meter :wert 1.0) 1.0)
```

```fuga finding=E-TYP-09@2
(defrecord Meter (wert Float))
(* (vec2 1.0 2.0) (Meter :wert 1.0))
```

Das `-` vor einem Wert ist ein eigenes; das mit zwei Parametern hilft ihm nicht, und umgekehrt (P4):

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop - [(a Meter) (b Meter)] -> Meter a)
(- (Meter :wert 2.0))
```

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop - [(a Meter)] -> Meter a)
(- (Meter :wert 2.0) (Meter :wert 1.0))
```

Ein `+` mit einem Argument bleibt `E-AUFRUF-01` ([[LIB-03]]):

```fuga finding=E-AUFRUF-01@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(+ (Meter :wert 2.0))
```

Mehr als zwei Argumente rechnen von links ([[LIB-04]], P3), und jeder Schritt sucht sein `defop`: erst `Float` mal `Meter`, dann `Meter` mal `Meter`:

```fuga clean value=24.0
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter (Meter :wert (* k m.wert)))
(defop * [(a Meter) (b Meter)] -> Float (* a.wert b.wert))
(* 2.0 (Meter :wert 3.0) (Meter :wert 4.0))
```

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (+ (Meter :wert 1.0) (Meter :wert 2.0) (Meter :wert 3.0))]
  m.wert)
```

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(+ (Meter :wert 1.0) (Meter :wert 2.0) 3.0)
```

Ist der Typ eines Arguments noch offen, wartet der Prüfer, bis ihn etwas festlegt, hier der Aufruf des `fn`. Eine leere Liste legt nichts fest, und die Festlegungen des Zeichens tun es auch nicht; das ist `E-TYP-01` ([[TYPE-13]]):

```fuga clean value=4.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [f (fn [x] (+ x x))
      m (f (Meter :wert 2.0))]
  m.wert)
```

```fuga clean value=6.0
(defrecord Matrix (a Float) (d Float))
(defrecord Vektor (x Float) (y Float))
(defop * [(m Matrix) (v Vektor)] -> Vektor
  (Vektor :x (* m.a v.x) :y (* m.d v.y)))
(let [m (Matrix :a 2.0 :d 1.0)
      f (fn [v] (* m v))
      v (f (Vektor :x 1.0 :y 4.0))]
  (+ v.x v.y))
```

```fuga finding=E-TYP-01@3
(defrecord Meter (wert Float))
(defop + [(m Meter) (ms (List Meter))] -> Meter m)
(+ (Meter :wert 1.0) [])
```

Auch bei einem Namen mit mehreren Gebräuchen wartet er, und das Zeichen legt den Typ des Namens nicht fest: `(= k 0.5)` macht aus `k` ein `Float`, ob es davor oder danach steht. Falsch ist dann das Zeichen, nicht der Vergleich:

```fuga finding=E-TYP-09@5
(defrecord Bruch (z Int) (n Int))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(let [k 2
      a (= k 0.5)
      b (/ k (Bruch :z 1 :n 2))]
  b)
```

```fuga finding=E-TYP-09@4
(defrecord Bruch (z Int) (n Int))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(let [k 2
      b (/ k (Bruch :z 1 :n 2))
      a (= k 0.5)]
  b)
```

Das ändert auch ein anderer Name mit mehreren Gebräuchen nicht, hier `b`:

```fuga finding=E-TYP-09@5
(defrecord Bruch (z Int) (n Int))
(defop / [(k Int) (b Bruch)] -> Float 100.0)
(let [k 2
      a (= k 0.5)
      b (/ k (Bruch :z 1 :n 2))]
  (+ b b))
```

Ein Fehler anderswo ändert nicht, welches Zeichen ein Aufruf meint. `f` hat in Zeile 6 einen anderen Typ als in Zeile 5; das `+` in Zeile 4 ist trotzdem das eigene, und weil dieses Zustand hat, ist auch sein Aufruf im `fn` falsch:

```fuga finding=E-FREI-01@2,E-REIN-01@4,E-TYP-10@6
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (prev a b))
(let [f (fn [x] 1)
      g (fn [m] (+ m (Meter :wert 1.0)))
      c (f 1)
      d (f true)]
  (g (Meter :wert 2.0)))
```

Legt erst der Aufruf den Typ des Parameters fest, ist das Argument dort falsch und nicht das `x` im Körper ([[TYPE-32]]):

```fuga finding=E-TYP-09@5
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (Meter :wert 1.0)
      f (fn [x] (+ m x))]
  (f 2.0))
```

`|>` setzt wie immer das erste Argument ein ([[DEFOP-29]], Z5):

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop * [(m Meter) (k Float)] -> Meter (Meter :wert (* k m.wert)))
(let [m (|> (Meter :wert 3.0) (* 2.0))]
  m.wert)
```

Ein eigenes Rechenzeichen darf andere rufen, auch in einem `fold`. 0 plus 1/2 plus 1/3 sind 5/6 (P6):

```fuga clean value=56
(defrecord Bruch (z Int) (n Int))
(defop + [(a Bruch) (b Bruch)] -> Bruch
  (Bruch :z (+ (* a.z b.n) (* b.z a.n)) :n (* a.n b.n)))
(let [s (fold (Bruch :z 0 :n 1)
              [(Bruch :z 1 :n 2) (Bruch :z 1 :n 3)]
              (fn [a b] (+ a b)))]
  (+ (* 10 s.z) s.n))
```

`sum` und `mean` rechnen nicht über eigene Typen, denn welcher Bruch 0 ist, weiß die Bibliothek nicht ([[COLL-50]], P6):

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(sum [(Meter :wert 1.0) (Meter :wert 2.0)])
```

Ruft ein Rechenzeichen sich selbst, läuft es bis zur Grenze der Tiefe, wie jeder Operator ([[PURE-29]], Z2):

```fuga clean value=_
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (+ a b))
(let [m (+ (Meter :wert 1.0) (Meter :wert 2.0))]
  m.wert)
```

`prev` darf außen stehen, beim Aufrufer (Z3): 0.5, 1.0 und 1.5 Meter in drei Ticks:

```fuga clean value=0.5,1.0,1.5
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [weg (+ (prev weg (Meter :wert 0.0)) (Meter :wert 0.5))]
  weg.wert)
```

Ein Typ, den die Signatur offen lässt, ist kein eigener. Über ihm bleibt ein Rechenzeichen `E-TYP-09` ([[LIB-33]]):

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop doppelt [(x t)] -> t (+ x x))
```

Was herauskommt, sagt die Signatur. Der Prüfer hält sich daran, auch wo er auf den Typ einer Zahl wartet; ein `Bruch` ist kein `Float`:

```fuga finding=E-TYP-09@3
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Bruch (Bruch :z (* k b.z) :n b.n))
(defop wert [(b Bruch)] -> Float (* 2 b))
(wert (Bruch :z 1 :n 2))
```

Eine Typvariable im Ergebnis ist an jedem Aufruf neu, wie bei jedem `defop` ([[TYPE-05]]), hier einmal `Int` und einmal `Float`:

```fuga clean value=1
(defrecord Meter (wert Float))
(defop - [(a Meter) (b Meter)] -> (List t) [])
(let [m (Meter :wert 1.0)
      ints (if true (- m m) [1])
      floats (if false (- m m) [2.5])]
  (+ (count ints) (count floats)))
```

Auch der Startwert eines `prev` darf mit einem eigenen Zeichen gerechnet sein. 3 mal 1/2 ist 3/2, mal 5 sind es 15/2:

```fuga clean value=15
(defrecord Bruch (z Int) (n Int))
(defop * [(k Int) (b Bruch)] -> Bruch (Bruch :z (* k b.z) :n b.n))
(let [b (Bruch :z 1 :n 2)
      s (prev s (* 3 b))
      t (* 5 s)]
  t.z)
```

Passt keine Festlegung, was auch immer aus dem wird, was noch offen ist, steht der Befund gleich da, auch in einem `fn`, den niemand ruft ([[FN-09]]):

```fuga finding=E-TYP-09@4
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (Meter :wert 1.0)
      f (fn [x] (* x m))]
  1)
```

```fuga finding=E-TYP-09@3
(defrecord Meter (wert Float))
(defop * [(m Meter) (k Float)] -> Meter (Meter :wert (* k m.wert)))
(let [f (fn [x] (* x (Meter :wert 1.0)))]
  1)
```

Dass dann nichts mehr den Typ von `x` festlegt, ist kein zweiter Fehler ([[TYPE-20]]); `E-FUNKTION-02` gibt der Wert von `main` ([[FN-32]]):

```fuga finding=E-TYP-09@4,E-FUNKTION-02@3
(defrecord Meter (wert Float))
(defop * [(m Meter) (k Float)] -> Meter (Meter :wert (* k m.wert)))
(fn [x]
  (* x (Meter :wert 1.0)))
```

Ist noch kein Typ bekannt, aber schon, was herauskommen muss, prüft der Prüfer, ob das Zeichen das je ergibt. Hier muss es ein `Meter` sein; `(+ x x)` und `(- x)` können einer sein, `(- x x)` nicht:

```fuga clean value=1
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop - [(a Meter)] -> Meter (Meter :wert (- a.wert)))
(defop laenge [(m Meter)] -> Float m.wert)
(let [f (fn [x] (laenge (+ x x)))
      g (fn [x] (laenge (- x)))]
  1)
```

```fuga finding=E-TYP-09@5
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop - [(a Meter)] -> Meter (Meter :wert (- a.wert)))
(defop laenge [(m Meter)] -> Float m.wert)
(let [f (fn [x] (laenge (- x x)))]
  1)
```

```fuga clean value=1
(defrecord Meter (wert Float))
(defop - [(a Meter) (b Meter)] -> (List t) [])
(let [f (fn [x] (if true (- x x) [2.5]))]
  1)
```

Eine Sammlung, wo ein Element erwartet wird, behält ihren Code `E-TYP-06` mit dem Vorschlag `for-each` ([[COLL-03]]), ob der Prüfer ihren Typ gleich kennt oder erst durch den Aufruf eines `fn`; dann steht der Befund am Argument des Aufrufs ([[TYPE-32]]):

```fuga finding=E-TYP-06@4
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (Meter :wert 1.0)]
  (+ [m] m))
```

```fuga finding=E-TYP-06@5
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (Meter :wert 1.0)
      f (fn [x] (+ m x))]
  (f []))
```

Es sei denn, das Zeichen ist für die Sammlung festgelegt:

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop + [(ms (List Meter)) (m Meter)] -> Meter (fold m ms (fn [a b] (+ a b))))
(let [m (Meter :wert 2.0)
      summe (+ [m m] m)]
  summe.wert)
```

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(defop + [(ms (List Meter)) (m Meter)] -> Meter (fold m ms (fn [a b] (+ a b))))
(let [m (Meter :wert 2.0)
      f (fn [x] (+ [m m] x))
      summe (f m)]
  summe.wert)
```

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop + [(m Meter) (ms (List Meter))] -> Meter (Meter :wert (* m.wert (float (count ms)))))
(let [m (Meter :wert 2.0)
      f (fn [x] (+ x [m m m]))
      summe (f m)]
  summe.wert)
```

Auch eine Funktion darf neben dem Wert stehen. Der Prüfer muss ihren Typ kennen, bevor er das Zeichen findet; der Name eines Operators nennt ihn, ein `fn` ohne Typen nicht:

```fuga clean value=9.0
(defrecord Meter (wert Float))
(defop quadrat [(x Float)] -> Float (* x x))
(defop * [(m Meter) (f (Fn [Float] Float))] -> Meter (Meter :wert (f m.wert)))
(let [m (* (Meter :wert 3.0) quadrat)]
  m.wert)
```

```fuga finding=E-TYP-01@3
(defrecord Meter (wert Float))
(defop * [(m Meter) (f (Fn [Float] Float))] -> Meter (Meter :wert (f m.wert)))
(* (Meter :wert 3.0) (fn [x] (* x x)))
```

Was hinter einem Loch steht, weiß der Prüfer nicht. Passen dazu zwei Festlegungen, nimmt er keine von beiden an, und der Ausdruck hat keinen Wert:

```fuga clean value=_ unfinished=4
(defrecord Meter (wert Float))
(defop * [(m Meter) (ms (List Meter))] -> Meter m)
(defop * [(m Meter) (ks (List Float))] -> Float m.wert)
(+ 1.0 (* (Meter :wert 1.0) [_]))
```

Auch was der Aufruf ergibt, weiß er dann nicht, so wenig wie bei einem Namen, den nur die Bibliothek kennt ([[TYPE-06]]):

```fuga clean value=_ unfinished=4
(defrecord Meter (wert Float))
(defop * [(m Meter) (ms (List Meter))] -> Meter m)
(defop * [(m Meter) (ks (List Float))] -> Float m.wert)
(let [x (* (Meter :wert 1.0) [_])]
  (= x 1.0))
```

Eine `Float` und ein `Meter` zugleich ist es aber nie ([[TYPE-35]]), und ein `=` hat `Meter` hier auch nicht:

```fuga finding=E-TYP-10@6,E-TYP-12@6 unfinished=4
(defrecord Meter (wert Float))
(defop * [(m Meter) (ms (List Meter))] -> Meter m)
(defop * [(m Meter) (ks (List Float))] -> Float m.wert)
(let [x (* (Meter :wert 1.0) [_])]
  (if (= x 1.0)
    (= x (Meter :wert 1.0))
    true))
```

Was ein eigenes Zeichen gibt, sagt seine Definition, auch bevor der Prüfer die Argumente kennt. Gibt es einen `Meter`, ist das keine Funktion, und falsch ist nur der Zweig daneben ([[TYPE-25]]):

```fuga finding=E-TYP-09@4 unfinished=3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter a)
(if true (+ _ (Meter :wert 1.0))
  (fn [x] 1))
```

Gibt es eine Funktion, ist der Aufruf auch dort richtig, wo nur eine Funktion stehen darf, zwischen zwei Werten und vor einem:

```fuga clean
(defrecord Gerade (steigung Float))
(defop + [(a Gerade) (b Gerade)] -> (Fn [Float] Float)
  (fn [x] (* x (+ a.steigung b.steigung))))
(defop bei-zwei [(f (Fn [Float] Float))] -> Float (f 2.0))
(let [summe (fn [a b] (bei-zwei (+ a b)))]
  1)
```

```fuga clean
(defrecord Gerade (steigung Float))
(defop - [(a Gerade)] -> (Fn [Float] Float)
  (fn [x] (- 0.0 (* x a.steigung))))
(defop bei-zwei [(f (Fn [Float] Float))] -> Float (f 2.0))
(let [minus (fn [a] (bei-zwei (- a)))]
  1)
```

Ebenso, wenn erst das Loch sagt, welche von zwei Definitionen gemeint ist:

```fuga clean unfinished=7
(defrecord Gerade (steigung Float))
(defop + [(a Gerade) (b (List Int))] -> (Fn [Float] Float)
  (fn [x] x))
(defop + [(a Gerade) (b (List Bool))] -> (Fn [Float] Float)
  (fn [x] (- 0.0 x)))
(defop bei-zwei [(f (Fn [Float] Float))] -> Float (f 2.0))
(bei-zwei (+ (Gerade :steigung 1.0) [_]))
```

Mit `:gpu` am Zeichen hält das Modell an, wie an jedem `defop` damit (Kasten `options` in [[52-defop]]), und meldet am Aufruf nichts:

```fuga clean open=options
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter :gpu "plus" a)
(+ (Meter :wert 1.0) (Meter :wert 2.0))
```

Was in einem Argument falsch ist, wird dort gemeldet, wo es steht, auch im dritten:

```fuga finding=E-NAME-07@5
(module haupt)
(use geo :as g)
(+ (g/Meter :wert 1.0)
   (g/Meter :wert 2.0)
   (g/Meter :wert (g/drei)))
;; ---
(module geo)
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
```

Fehlt das Zeichen für zwei Typen, ist das ein Fehler, und er hat einen Befund. Der steht an einer Sammlung, die neben einem Element steht ([[TYPE-27]]), sonst am ersten Argument, dessen Typ an dieser Stelle in keiner Zeile des Zeichens steht ([[TYPE-26]]); passen die zwei nur zusammen nicht, steht er am späteren ([[TYPE-27]]):

```fuga finding=E-TYP-06@5
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (Meter :wert 1.0)]
  (+ m
     [m]))
```

```fuga finding=E-TYP-09@4
(defrecord Meter (wert Float))
(let [m (Meter :wert 1.0)]
  (+
    m
    m))
```

```fuga finding=E-TYP-09@5
(defrecord Meter (wert Float))
(defop + [(a Meter) (k Float)] -> Meter (Meter :wert (+ a.wert k)))
(let [m (Meter :wert 1.0)]
  (+ 2.0
     m))
```

```fuga finding=E-TYP-09@6
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (Meter :wert 1.0)]
  (+ m
     m
     2.0))
```

Legen zwei Definitionen dieselben Typen fest, ist nur das der Fehler ([[SIGN-03]]). Was der Aufruf ergibt, weiß der Prüfer dann nicht und meldet dort nichts:

```fuga finding=E-NAME-02@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter a)
(defop + [(a Meter) (b Meter)] -> Float 1.0)
(let [m (Meter :wert 1.0)
      x (list (+ m m))]
  (= x []))
```

Auch eine leere Liste neben dem Aufruf bekommt dann keinen Befund, wie neben einem Loch ([[TYPE-33]]):

```fuga finding=E-NAME-02@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter a)
(defop + [(a Meter) (b Meter)] -> Float 1.0)
(let [m (Meter :wert 1.0)]
  [(+ m m) []])
```

Er nennt, was das Programm hat, oder die Zeile, die fehlt. Von mehr als zwei Argumenten nennt er den ersten Schritt, der nicht geht; was dieser ergäbe, weiß der Prüfer nicht ([[TYPE-31]]):

```pycon
>>> text = '(defrecord Meter (wert Float))\n(let [m (Meter :wert 1.0)]\n  (+ 1.0\n     m))'
>>> [(f.code, f.line, f.text) for f in typing(gather(read(text))).found.values()]
[('E-TYP-09', 4, '+ mit Float und Meter gibt es nicht; schreibe (defop + [(a Float) (b Meter)] -> … …)')]
>>> text = '(defop + [(a Meter) (b Meter)] -> Meter a)\n(defrecord Meter (wert Float))\n(let [m (Meter :wert 1.0)]\n  (+\n    m\n    1.0))'
>>> [(f.code, f.line, f.text) for f in typing(gather(read(text))).found.values()]
[('E-TYP-09', 6, '+ mit Meter und Float gibt es nicht; das Programm hat (+ Meter Meter)')]
>>> text = '(defrecord Meter (wert Float))\n(let [m (Meter :wert 1.0)]\n  (+ m\n     1.0\n     m))'
>>> [(f.line, f.text.partition(';')[0]) for f in typing(gather(read(text))).found.values()]
[(3, '+ mit Meter und Float gibt es nicht')]
```

Der bloße Name des Zeichens steht für den `fn`, der es an seinem Ort aufruft ([[FN-05]]); dort legen die Typen der Argumente fest, welches `defop` gilt:

```fuga clean value=6.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (fold (Meter :wert 1.0) [(Meter :wert 2.0) (Meter :wert 3.0)] +)]
  m.wert)
```

```fuga clean value=6
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [f +] (f 1 2 3))
```

## Modell

```python
def own_call(head, args, node, t):
    """The type of a call of + - * / where an argument has a type of the program: the result of the own sign for the
    types of the arguments, once they are known whole, or a finding where no own sign fits what is known of them, whatever
    the rest becomes (FN-09). None where no argument has such a type."""
    if not any(is_record(seen(a, t), t) or is_enum(seen(a, t), t) for a in args):
        return None
    if any(b.name == f'{head}()' or b.name.startswith(head) and node.path not in t.signatures for node, b in t.facts.notes.get('defop-names', [])):
        t.facts.note('unread-signs', node.path)
        return ANY                                        # one with :gpu, which the checker does not read (box options), or one that is not written as it must be (FIND-12)

    def fitting():
        given = fn_type([seen(a, t) for a in args], UNIT_TYPE)
        return [sig for sig in own_signatures(head, len(args), t) if fits(fn_type(sig.positional, UNIT_TYPE), given, t.trail)]
    if not fitting():
        return no_sign(head, args, node, t)
    expect_float(head, args, node, t)
    out = t.var(node.line, left=WAITS)
    out.valued = not any(has_function(sig.result) for sig in own_signatures(head, len(args), t))
    t.facts.notes.setdefault('own-waits', []).append((args, out))

    def check():
        found = fitting()
        if not found:
            t.give_up(no_sign(head, args, node, t), out)
        elif len(found) == 1:                             # else a type is a hole, or two definitions have the same types (SIGN-03)
            t.facts.notes.setdefault('own-calls', {})[(node.path, len(up_to(node).items))] = found[0].name
            t.becomes(own_result(found[0], node, t), out, node)
        else:
            t.give_up(out)
    t.soon(check, lambda: not fitting() or not any(open_vars(seen(a, t)) for a in args))
    return out


def numbers_first(t):
    """A literal beside an own type that nothing fixes is an Int (NUM-08) before the others are, for what its sign then gives may fix
    another. Not yet one that may still become a Float: it is what such a call gives, or an open type stands beside it."""
    waits, own = ([([v for a in args for v in open_vars(seen(a, t))], open_vars(out)) for args, out in t.facts.notes.get(key, [])]
                  for key in ('waits', 'own-waits'))
    late = {v for args, out in own if args for v in out} | {v for args, out in waits if not all(v.number for v in args) for v in args}
    first = [v for args, out in own for v in args if v.number and v not in late]
    for v in first:
        unify(v, INT, t.trail)
    if first:
        waiting(t)
        numbers_first(t)


def no_sign(head, args, node, t):
    """The program has no own sign for these types: one finding for the call, at the argument that is wrong. That is a
    collection beside the value, as E-TYP-06 (COLL-03, TYPE-27); else the first whose type stands there in no row of the
    sign (TYPE-26); else, where they only do not fit together, the later (TYPE-27)."""
    types = [seen(a, t) for a in args]
    codes = [mismatch(FLOAT, typ, 'E-TYP-09') for typ in types]
    never = [k for k, typ in enumerate(types) if not in_a_row(head, k, typ, len(types), t)]
    k = codes.index('E-TYP-06') if 'E-TYP-06' in codes else (never + [len(types) - 1])[0]
    t.report(codes[k], t.origin(argument(node, k)).line, no_own_sign(head, types, t))
    t.give_up(*args)
    return ANY


def no_own_sign(head, types, t):
    """What the finding says: what the program has for the sign, or how to write what is missing."""
    types = [show_type(typ) for typ in types]
    params = ' '.join(f'({name} {typ})' for name, typ in zip('ab', types))
    has = ', '.join(written_sign(sig.name) for sig in own_signatures(head, len(types), t))
    way = f'das Programm hat {has}' if has else f'schreibe (defop {head} [{params}] -> … …)'
    return written_name(f"{head} mit {' und '.join(types)} gibt es nicht; {way}")


OWN.append(own_call)
NUMBERS.append(numbers_first)
```
