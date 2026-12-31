---
type: rule
id: GPU-41
title: "Strings, Maps und Listen wechselnder Länge im GPU-Körper"
status: decided
diagnostic: E-GPU-04
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-41 Strings, Maps und Listen wechselnder Länge im GPU-Körper

> Strings, Maps und Listen wechselnder Länge im GPU-Körper sind ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Strings, Maps, Listen wechselnder Länge im GPU-Körper“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 16 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-04`; der Ausweg ist die CPU (F77, F79, F80). F79, die Liste `quellen` in `generate`; mit `(bounded quellen 8)` geht es ([[GPU-42]]):

```fuga finding=E-GPU-04@2 size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (fold 0.0 quellen (fn [a q] (+ a q))))))
```

```fuga clean value=2x1[1.75;1.75] size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (fold 0.0 (bounded quellen 8) (fn [a q] (+ a q))))))
```

Eine Liste mit fester Länge ist keine Liste wechselnder Länge und direkt lesbar, auch nach einem `for-each` ([[COLL-66]], [[COLL-67]]); nach einem `append` steht die Länge nicht fest ([[COLL-68]]):

```fuga clean value=2x1[1.75;1.75] size=2x1
(let [quellen [0.5 0.25 1.0]]
  (generate (rel 1.0) (fn [p] (fold 0.0 quellen (fn [a q] (+ a q))))))
```

```fuga clean value=2x1[3.5;3.5] size=2x1
(let [quellen (for-each [q [0.5 0.25 1.0]] (* q 2.0))]
  (generate (rel 1.0) (fn [p] (sum quellen))))
```

```fuga finding=E-GPU-04@2 size=2x1
(let [quellen (append [0.5] [0.25 1.0])]
  (generate (rel 1.0) (fn [p] (sum quellen))))
```

Auch eine Liste, die erst im GPU-Körper keine feste Länge mehr hat, ist der Fehler, etwa ein `if` zwischen zwei Listen mit fester Länge oder ein `filter` ([[COLL-68]]); er steht, wo sie entsteht, und über `bounded` geht es:

```fuga finding=E-GPU-04@3 size=2x1
(let [a [1.0] b [2.0 3.0]]
  (generate (rel 1.0) (fn [p]
    (let [q (if (= p.px.x 0) a b)]
      (sum q)))))
```

```fuga clean value=2x1[1.0;5.0] size=2x1
(let [a [1.0] b [2.0 3.0]]
  (generate (rel 1.0) (fn [p] (sum (bounded (if (= p.px.x 0) a b) 2)))))
```

```fuga finding=E-GPU-04@4 size=2x1
(let [a [1.0 2.0 3.0]]
  (generate (rel 1.0) (fn [p]
    (|> a
        (filter (fn [x] (< 1.5 x)))
        (for-each [x] (* x 2.0))
        (sum)))))
```

```fuga clean value=2x1[5.0;5.0] size=2x1
(let [a [1.0 2.0 3.0]]
  (generate (rel 1.0) (fn [p] (sum (bounded (|> a (filter (fn [x] (< 1.5 x)))) 3)))))
```

Auch ein `let` um eine solche Liste hat keine feste Länge; der Name, den es bindet, hat sie:

```fuga finding=E-GPU-04@2 size=2x1
(let [a [1.0 2.0]]
  (generate (rel 1.0) (fn [p] (sum (let [b a] b)))))
```

```fuga clean value=2x1[3.0;3.0] size=2x1
(let [a [1.0 2.0]]
  (generate (rel 1.0) (fn [p] (let [b a] (sum b)))))
```

Der Fehler steht nur einmal da, wo die Liste entsteht, und nicht noch einmal, wo eine Kette aus `|>` oder ein `match` sie weitergibt:

```fuga finding=E-GPU-04@5 size=2x1
(let [a [1.0 2.0]]
  (generate (rel 1.0) (fn [p]
    (sum (|> a
             (for-each [x] (* x 2.0))
             (filter (fn [x] (< 1.5 x))))))))
```

```fuga finding=E-GPU-04@4 size=2x1
(let [a [1.0 2.0] w (Some 1.0)]
  (generate (rel 1.0) (fn [p] (sum
    (match w
      ((Some x) (filter a (fn [y] (< x y))))
      ((None) a))))))
```

Ebenso ein `xfade`, auch mit Angaben vor seinen Zweigen; dass es Listen nicht mischt, meldet der Prüfer daneben ([[FADE-20]]):

```fuga finding=E-TYP-12@4,E-GPU-04@5,E-GPU-04@6 size=2x1
(defenum Look (Hell) (Dunkel))
(let [xs (filter [0.5 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (sum
    (xfade (Hell) :inactive :freeze
      ((Hell) xs)
      ((Dunkel) [1.0]))))))
```

Ebenso bei Listen, die der Körper selbst anlegt ([[GPU-29]]):

```fuga finding=E-GPU-04@2,E-GPU-04@3 size=2x1
(generate (rel 1.0) (fn [p] (sum (if (= p.px.x 0)
  [1.0]
  [1.0 2.0]))))
```

Ein `filter` über einem `filter` gibt die Elemente des inneren weiter, also steht der Fehler nur dort:

```fuga finding=E-GPU-04@4 size=2x1
(let [a [1.0 2.0]]
  (generate (rel 1.0) (fn [p]
    (sum (filter
           (filter a (fn [x] (< 1.5 x)))
           (fn [x] (< x 3.0)))))))
```

Eine `Seq` ist begrenzt und bleibt es nach `filter`, `for-each` und in beiden Zweigen eines `if`; ist nur ein Zweig eine, ist es der Fehler ([[COLL-70]]):

```fuga clean value=2x1[2.0;12.0] size=2x1
(let [a [1.0 2.0 3.0 4.0]]
  (generate (rel 1.0)
            (fn [p] (sum (if (= p.px.x 0)
                             (filter (bounded a 2) (fn [x] (< 1.5 x)))
                             (for-each [x (bounded a 3)] (* x 2.0)))))))
```

```fuga finding=E-GPU-04@2 size=2x1
(let [a [1.0 2.0]]
  (generate (rel 1.0) (fn [p] (sum (if (= p.px.x 0) (bounded a 1) a)))))
```

Ein String ist ein Wert ([[TYPE-19]]). Im GPU-Körper ist er `E-GPU-04`, ob er dort steht oder von außen kommt:

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (if (= "a" "a") 1.0 2.0)))
```

Er steht an jedem String, nicht noch einmal am Vergleich:

```fuga finding=E-GPU-04@2,E-GPU-04@3 size=2x1
(generate (rel 1.0) (fn [p] (if (=
  "a"
  "b") 1.0 2.0)))
```

```fuga finding=E-GPU-04@2 size=2x1
(let [s "a"]
  (generate (rel 1.0) (fn [p] (if (= s "a") 1.0 2.0))))
```

Ebenso das Feld eines Records:

```fuga finding=E-GPU-04@3 size=2x1
(defrecord Marke (name String) (hoehe Float))
(let [m (Marke :name "a" :hoehe 0.5)]
  (generate (rel 1.0) (fn [p] (let [n m.name] m.hoehe))))
```

```fuga clean value=2x1[0.5;0.5] size=2x1
(defrecord Marke (name String) (hoehe Float))
(let [m (Marke :name "a" :hoehe 0.5)]
  (generate (rel 1.0) (fn [p] m.hoehe)))
```

Das gilt auch, wo der Name selbst der Texel ist, und wo ein anderer Typ stehen müsste; dort kommt `E-TYP-09` dazu:

```fuga finding=E-GPU-04@2 size=2x1
(let [s "a"]
  (generate (rel 1.0) (fn [p] s)))
```

```fuga finding=E-GPU-04@2,E-TYP-09@2 size=2x1
(let [s "a"]
  (generate (rel 1.0) (fn [p] (if s 1.0 2.0))))
```

Vergleicht der Körper zwei Werte, die einen String tragen, vergleicht er auch den String ([[IFACE-02]], [[IFACE-14]]), ob er in einem `Some`, im Payload eines eigenen Enums oder in einem Feld steht, und bei `not=` ebenso ([[MATH-26]]). Falsch ist dann der Vergleich, und der Befund steht, wo er beginnt ([[FIND-07]]):

```fuga finding=E-GPU-04@3 size=2x1
(let [s (Some "a")]
  (generate (rel 1.0) (fn [p]
    (if (= s
           s) 1.0 2.0))))
```

```fuga finding=E-GPU-04@4 size=2x1
(defenum Marke (Name String) (Keine))
(let [s (Name "a")]
  (generate (rel 1.0) (fn [p]
    (if (not=
           (Keine)
           s) 1.0 2.0))))
```

```fuga finding=E-GPU-04@5 size=2x1
(defrecord Lampe (name String) (hell Float))
(derive Eq Lampe)
(defop gleich [(a Lampe) (b Lampe)] -> Bool (= a b))
(let [l (Lampe :name "a" :hell 0.5)]
  (generate (rel 1.0) (fn [p] (if (gleich l l) 1.0 2.0))))
```

`contains?` vergleicht ebenso ([[TEXT-05]]). Ein Operator, der mit `:where` ein `Eq` verlangt, zählt als einer, der vergleicht ([[IFACE-15]]), auch wenn sein Körper es nicht tut, denn wer ihn ruft, sieht nur seine Signatur; der Befund steht am Aufruf:

```fuga finding=E-GPU-04@2 size=2x1
(let [xs [(Some "a") (Some "b")] s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (contains? xs s) 1.0 2.0))))
```

```fuga finding=E-GPU-04@3 size=2x1
(defop gleich [(a t) (b t)] -> Bool :where [(Eq t)] (= a b))
(let [s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (gleich s s) 1.0 2.0))))
```

```fuga finding=E-GPU-04@3 size=2x1
(defop gleich [(a (Option t)) (b (Option t))] -> Bool :where [(Eq t)] (= a b))
(let [s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (gleich s s) 1.0 2.0))))
```

```fuga finding=E-GPU-04@3 size=2x1
(defop nimm [(a t)] -> Bool :where [(Eq t)] true)
(let [s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (nimm s) 1.0 2.0))))
```

```fuga finding=E-GPU-04@3 size=2x1
(defop nimm [(a (Option t))] -> Bool :where [(Eq t)] true)
(let [s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (nimm s) 1.0 2.0))))
```

Ebenso, wenn ein `let` außerhalb des GPU-Körpers den Operator an einen Namen bindet; verglichen wird, wo der Körper ihn ruft ([[FN-05]]):

```fuga finding=E-GPU-04@4 size=2x1
(defop gleich [(a t) (b t)] -> Bool :where [(Eq t)] (= a b))
(let [s (Some "a") g gleich]
  (generate (rel 1.0) (fn [p] (if
    (g s s) 1.0 2.0))))
```

```fuga finding=E-GPU-04@4 size=2x1
(defop nimm [(a t)] -> Bool :where [(Eq t)] true)
(let [s (Some "a") g nimm]
  (generate (rel 1.0) (fn [p] (if
    (g s) 1.0 2.0))))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop gleich [(a t) (b t)] -> Bool :where [(Eq t)] (= a b))
(let [g gleich x (g "a" "a")]
  (generate (rel 1.0) (fn [p] (if x 1.0 2.0))))
```

Steht der GPU-Körper selbst in einem Operator mit Typvariablen, hat er die Typen jedes Aufrufs dieses Operators ([[GPU-80]]), auch über einen zweiten Operator, der ihn ruft. Der Befund steht im Körper, wo er auch mit `(s String)` stünde:

```fuga finding=E-GPU-04@2 size=2x1
(defop zeig [(s t)] -> (Texture Float) :where [(Eq t)]
  (generate (rel 1.0) (fn [p] (if (= s s) 1.0 2.0))))
(zeig "a")
```

```fuga finding=E-GPU-04@2 size=2x1
(defop zeig [(s t)] -> (Texture Float) :where [(Eq t)]
  (generate (rel 1.0) (fn [p] (if (= s s) 1.0 2.0))))
(defop beide [(a u) (b u)] -> (Texture Float) :where [(Eq u)]
  (zeig (pair a b)))
(beide "a" "b")
```

```fuga finding=E-GPU-04@3 size=2x1
(defop gleich [(a u) (b u)] -> Bool :where [(Eq u)] (= a b))
(defop zeig [(s t)] -> (Texture Float) :where [(Eq t)]
  (generate (rel 1.0) (fn [p] (if (gleich s s) 1.0 2.0))))
(zeig (Some "a"))
```

```fuga finding=E-GPU-04@2 size=2x1
(defop zeig [(xs (List t)) (s t)] -> (Texture Float) :where [(Eq t)]
  (generate (rel 1.0) (fn [p] (if (contains? (bounded xs 2) s) 1.0 2.0))))
(zeig [(Some "a") (Some "b")] (Some "a"))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop zeig [(s t)] -> (Texture Float) :where [(Eq t)]
  (generate (rel 1.0) (fn [p] (if (= s s) 1.0 2.0))))
(zeig (Some 1))
```

Ebenso, wo der GPU-Körper ihn über einen Namen des Operators vergleicht:

```fuga finding=E-GPU-04@3 size=2x1
(defop zeig [(s t)] -> (Texture Float) :where [(Eq t)]
  (let [f (fn [x] (= x x))]
    (generate (rel 1.0) (fn [p] (if (f s) 1.0 2.0)))))
(zeig (Some "a"))
```

```fuga finding=E-GPU-04@4 size=2x1
(defop gleich [(a u) (b u)] -> Bool :where [(Eq u)] (= a b))
(defop zeig [(s t)] -> (Texture Float) :where [(Eq t)]
  (let [g gleich]
    (generate (rel 1.0) (fn [p] (if (g s s) 1.0 2.0)))))
(zeig (Some "a"))
```

Steht der Aufruf des Operators im GPU-Körper, zählen nur die Typen dieses Aufrufs; der Vergleich zweier Strings hier läuft auf der CPU:

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop gleich [(a t)] -> Bool :where [(Eq t)]
  (let [f (fn [x] (= x x))] (f a)))
(let [n (gleich "a")]
  (generate (rel 1.0) (fn [p] (if (gleich 1) 1.0 2.0))))
```

Ebenso, wenn sein bloßer Name der Delegate ist:

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop eins [(x t)] -> Float (let [y x] 1.0))
(let [k (eins "a")]
  (generate (rel 1.0) eins))
```

Gibt der Operator eine Funktion, zählen die Typen des Aufrufs, der sie gegeben hat, und in der Vorgabe eines Parameters die des Aufrufs im GPU-Körper. Die Strings stehen hier nur auf der CPU:

```fuga clean value=2x1[2.0;2.0] size=2x1
(defop gleich-wie [(x t)] -> (Fn [t] Bool) :where [(Eq t)] (fn [y] (= x y)))
(let [a (gleich-wie "a") b (a "b") f (gleich-wie 1.0)]
  (generate (rel 1.0) (fn [p] (if (f p.uv.x) 1.0 2.0))))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop eins [(x t) :k (k (Fn [t] t) :default (fn [y] y))] -> Float (let [z (k x)] 1.0))
(let [a (eins "a")]
  (generate (rel 1.0) (fn [p] (eins p.uv.x))))
```

Hier liest der GPU-Körper den String, den die Funktion eingefangen hat, und der Fehler steht an ihrem Aufruf:

```fuga finding=E-GPU-04@3 size=2x1
(defop halb-mit [(x t)] -> (Fn [Float] Float) (fn [y] (let [z x] (* 0.5 y))))
(let [f (halb-mit "a")]
  (generate (rel 1.0) (fn [p] (f p.uv.x))))
```

Ruft er sich selbst mit einem anderen Typ, zählen auch die Typen dieses Aufrufs:

```fuga finding=E-GPU-04@2 size=2x1
(defop tief [(s t) (n Int)] -> (Texture Float) :where [(Eq t)]
  (let [a (generate (rel 1.0) (fn [p] (if (= s s) 1.0 2.0)))]
    (if (< n 1) a (tief (Some s) (- n 1)))))
(tief "a" 1)
```

Auch eine Liste und eine Map stehen so im GPU-Körper:

```fuga finding=E-GPU-04@2 size=2x1
(defop zeig [(s t)] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (let [n s] 1.0))))
(zeig [1 2])
```

```fuga finding=E-GPU-04@2 size=2x1
(defop zeig [(s t)] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (let [n s] 1.0))))
(zeig {1 2})
```

`<` und `hash` lesen ebenso jedes Feld, wo `derive` sie schreibt ([[IFACE-07]]):

```fuga finding=E-GPU-04@4 size=2x1
(defrecord Lampe (name String) (hell Float))
(derive Ord Lampe)
(let [l (Lampe :name "a" :hell 0.5)]
  (generate (rel 1.0) (fn [p] (if (< l l) 1.0 2.0))))
```

```fuga finding=E-GPU-04@4 size=2x1
(defrecord Lampe (name String) (hell Float))
(derive Hash Lampe)
(let [l (Lampe :name "a" :hell 0.5)]
  (generate (rel 1.0) (fn [p] (hash-float l))))
```

Mit einem Wert zu viel ([[FIND-16]]), mit zwei verschiedenen Typen ([[TYPE-20]]) und bei einem Typ ohne `=` oder `<` ([[IFACE-01]], [[IFACE-22]]) vergleicht er nichts, und eine Funktion trägt nicht, was sie nimmt oder gibt; dort bleibt der andere Fehler allein:

```fuga finding=E-AUFRUF-01@2 size=2x1
(let [s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (= s s s) 1.0 2.0))))
```

```fuga finding=E-TYP-09@2 size=2x1
(let [s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (= 1 s) 1.0 2.0))))
```

```fuga finding=E-TYP-12@2 size=2x1
(let [s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (< s s) 1.0 2.0))))
```

```fuga finding=E-TYP-12@3 size=2x1
(defrecord Lampe (name String))
(let [l (Lampe :name "a")]
  (generate (rel 1.0) (fn [p] (if (= l l) 1.0 2.0))))
```

```fuga finding=E-FUNKTION-04@2 size=2x1
(let [f (fn [x] (is x None)) y (f (Some "a"))]
  (generate (rel 1.0) (fn [p] (if (= f f) 1.0 2.0))))
```

Benutzen darf er einen Wert, der einen String trägt, solange er ihn weder liest noch vergleicht, wie einen Record mit einer Liste ([[GPU-28]]) und einen mit einem `Id` ([[ID-08]]):

```fuga clean value=2x1[0.5;0.5] size=2x1
(defrecord Lampe (name String) (hell Float))
(let [l (Lampe :name "a" :hell 0.5) s (Some "a")]
  (generate (rel 1.0) (fn [p] (if (is s None) 1.0 l.hell))))
```

Was ein Name von außerhalb bei sich rechnet, rechnet dort und nicht im GPU-Körper; der Vergleich zweier Strings hier läuft auf der CPU, und `n` ist 1:

```fuga clean value=2x1[1;1] size=2x1
(let [n (count (filter [0.5] (fn [x] (= "a" "a"))))]
  (generate (rel 1.0) (fn [p] n)))
```

Auch in einem Operator, dessen bloßer Name im GPU-Körper steht: Der Name steht für den `fn`, der den Operator dort aufruft ([[FN-05]]), und der Befund steht am Namen, hier in einem `let` und als Argument; am `let` dazu am Aufruf `(g …)`, der zu ihm führt, wie bei einem `fn` dort:

```fuga finding=E-GPU-04@3,E-GPU-04@4 size=2x1
(defop pruef [(x Float)] -> Float (if (= "a" "a") x 1.0))
(generate (rel 1.0) (fn [p]
  (let [g pruef]
    (g p.uv.x))))
```

```fuga finding=E-GPU-04@4 size=2x1
(defop pruef [(x Float)] -> Float (if (= "a" "a") x 1.0))
(defop wende [(g (Fn [Float] Float)) (x Float)] -> Float (g x))
(generate (rel 1.0) (fn [p]
  (wende pruef p.uv.x)))
```

Bindet ein `let` außerhalb des GPU-Körpers den Namen, steht der Befund allein am Aufruf im GPU-Körper, auch über einen zweiten Namen und ebenso bei einem `fn`:

```fuga finding=E-GPU-04@4 size=2x1
(defop pruef [(x Float)] -> Float (if (= "a" "a") x 1.0))
(let [g pruef
      h g]
  (generate (rel 1.0) (fn [p] (h p.uv.x))))
```

```fuga finding=E-GPU-04@3 size=2x1
(let [g (fn [x] (if (= "a" "a") x 1.0))
      h g]
  (generate (rel 1.0) (fn [p] (h p.uv.x))))
```

Außerhalb des GPU-Körpers ist er erlaubt:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [s "a"
      r (generate (rel 1.0) (fn [p] 1.0))]
  (if (= s "a") r r))
```

Ebenso eine Map ([[DATA-08]]); was aus ihr gerechnet wird, bevor der GPU-Körper beginnt, ist dort erlaubt:

```fuga finding=E-GPU-04@2 size=2x1
(let [m {1 0.5}]
  (generate (rel 1.0) (fn [p] (or-else (get m 1) 0.0))))
```

```fuga clean value=2x1[0.5;0.5] size=2x1
(let [m {1 0.5}
      x (or-else (get m 1) 0.0)]
  (generate (rel 1.0) (fn [p] x)))
```

Eine Liste, die der Text nicht als Liste zeigt, etwa der Payload eines Enums, den ein Muster im GPU-Körper bindet, hat keine feste Länge ([[COLL-68]]). Über `bounded` geht es ([[GPU-42]]):

```fuga finding=E-GPU-04@4 size=2x1
(defenum V (Viele (List Float)) (Keins))
(let [v (Viele [1.0 2.0])]
  (generate (rel 1.0)
            (fn [p] (match v ((Viele xs) (sum xs)) ((Keins) 0.0)))))
```

```fuga clean value=2x1[3.0;3.0] size=2x1
(defenum V (Viele (List Float)) (Keins))
(let [v (Viele [1.0 2.0])]
  (generate (rel 1.0) (fn [p] (match v ((Viele xs) (sum (bounded xs 4))) ((Keins) 0.0)))))
```

Welche Länge die Liste hat, die in einer Methode ankommt, verfolgt der Prüfer nicht; ruft ein GPU-Körper die Methode auf, hält er an (Kasten `fn-flow` in [[63-transitions]]):

```fuga clean open=fn-flow size=2x1
(definterface Summe [t] (summe [(xs t)] -> Float))
(instance Summe (List Float) (summe [xs] (sum xs)))
(let [xs [0.5 0.25]]
  (generate (rel 1.0) (fn [p] (summe (bounded xs 2)))))
```

Ebenso der Parameter eines Operators, den der GPU-Körper aufruft; der Fehler steht am Aufruf. Kommt dort eine `Seq` an, ist sie begrenzt, und der Körper darf sie lesen ([[COLL-69]]):

```fuga finding=E-GPU-04@3 size=2x1
(defop summe [(xs (List Float))] -> Float (sum xs))
(let [quellen [0.5 0.25 1.0]]
  (generate (rel 1.0) (fn [p] (summe quellen))))
```

```fuga clean value=2x1[1.75;1.75] size=2x1
(defop summe [(xs (List Float))] -> Float (sum xs))
(let [quellen [0.5 0.25 1.0]]
  (generate (rel 1.0) (fn [p] (summe (bounded quellen 3)))))
```

Das gilt auch für den Parameter eines `fn`, den der GPU-Körper an einen Operator gibt; es zählt, womit dieser ihn aufruft, hier über zwei Operatoren:

```fuga clean value=2x1x1[1;1]
(defop innen [(f (Fn [(List Int)] Int)) (xs (List Int))] -> Int (f xs))
(defop aussen [(f (Fn [(List Int)] Int)) (xs (List Int))] -> Int (innen f xs))
(let [w (range 2)]
  (generate (vox 2 1 1) (fn [p] (aussen (fn [q] (sum q)) w))))
```

```fuga finding=E-GPU-04@4
(defop innen [(f (Fn [(List Int)] Int)) (xs (List Int))] -> Int (f xs))
(defop aussen [(f (Fn [(List Int)] Int)) (xs (List Int))] -> Int (innen f xs))
(let [w [1 2]]
  (generate (vox 2 1 1) (fn [p] (aussen (fn [q] (sum q)) w))))
```

Es zählt jeder Aufruf im GPU-Körper für sich; was ein Aufruf auf der CPU in derselben Zeile übergibt, zählt nicht:

```fuga clean value=2x1[6.0;6.0] size=2x1
(defop summe [(xs (List Float))] -> Float (sum xs))
(let [a (append [1.0] [2.0]) c (summe a)] (generate (rel 1.0) (fn [p] (+ (summe (bounded a 2)) c))))
```

```fuga finding=E-GPU-04@5 size=2x1
(defop summe [(xs (List Float))] -> Float (sum xs))
(let [a (append [1.0] [2.0])]
  (generate (rel 1.0) (fn [p]
    (+ (summe (bounded a 2))
       (summe a)))))
```

Weiß der Prüfer von einem Aufruf nicht, welche Liste er übergibt, bleibt der Fehler eines anderen stehen, gleich in welcher Reihenfolge sie kommen. Hier übergibt ein Aufruf eine Liste ohne feste Länge und der andere, was die Methode `hell` gibt:

```fuga finding=E-GPU-04@3
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop mk [(xs (List Int)) (n Int)] -> Int (let [t (generate (vox 2 1 1) (fn [p] (sum xs)))] n))
(mk (hell [1]) (mk (append [1] [2]) 1))
```

```fuga finding=E-GPU-04@3
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop mk [(xs (List Int)) (n Int)] -> Int (let [t (generate (vox 2 1 1) (fn [p] (sum xs)))] n))
(mk (append [1] [2]) (mk (hell [1]) 1))
```

Ist kein Fehler sicher, hält er an:

```fuga clean open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop mk [(xs (List Int)) (n Int)] -> Int (let [t (generate (vox 2 1 1) (fn [p] (sum xs)))] n))
(mk (hell [1]) 1)
```

```fuga clean open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop summe [(xs (List Int))] -> Int (sum xs))
(let [a (hell [1])]
  (generate (vox 2 1 1) (fn [p] (summe a))))
```

Stehen die Aufrufe selbst im GPU-Körper, hat jeder seinen eigenen Fehler. Beim Aufruf in Zeile 7 meldet ihn der Prüfer, einmal am Aufruf und einmal in Zeile 8 am Namen `b`, und beim Aufruf in Zeile 6 hält er an:

```fuga finding=E-GPU-04@7,E-GPU-04@8 open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop summe [(xs (List Int))] -> Int (sum xs))
(let [a (hell [1])
      b (append [1] [2])]
  [(generate (vox 2 1 1) (fn [p] (summe a)))
   (generate (vox 2 1 1) (fn [p] (summe
                                   b)))])
```

Das gilt auch, wenn einer der Aufrufe in einer Methode steht. Was dort ankommt, verfolgt der Prüfer nicht:

```fuga finding=E-GPU-04@4 open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(defop summe [(xs (List Int))] -> Int (sum xs))
(instance Hell Int (hell [x] (summe [x])))
(let [b [1 2]] (generate (vox 2 1 1) (fn [p] (summe b))))
```

Und es gilt, wenn eine Funktion ihre Liste erst weitergibt, hier durch ein `if`:

```fuga finding=E-GPU-04@4,E-GPU-04@5
(let [k [1 2]
      g (fn [q] (sum (if true q k)))]
  (generate (vox 2 1 1) (fn [p] (+
    (g (range 2))
    (g k)))))
```

```fuga finding=E-GPU-04@7,E-GPU-04@8 open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(let [k [1 2]
      m (hell [1])
      g (fn [q] (sum (if true q k)))]
  (generate (vox 2 1 1) (fn [p] (+
    (g (range 2))
    (g m)))))
```

Kommt eine Liste auf zwei Wegen, muss auf beiden eine `Seq` ankommen ([[COLL-69]]). Hier ist der eine Weg `[5 6]`, das ein Aufruf übergibt:

```fuga finding=E-GPU-04@2
(defop mk [(xs (List Int))] -> (Volume Int) (let [ys (if true xs (range 2))]
  (generate (vox 2 1 1) (fn [p] (sum ys)))))
(mk [5 6])
```

Gibt ein Aufruf eine Liste, zeigt der Text ihre Länge nicht, auch wenn die Liste im Text steht:

```fuga finding=E-GPU-04@3 size=2x1
(let [a [1.0 2.0]
      f (fn [] a)]
  (generate (rel 1.0) (fn [p] (sum (f)))))
```

Gibt sie ein Operator, den das Modell nicht kennt, weiß der Prüfer nicht, ob sie begrenzt ist; er meldet nichts, und das Modell hält am Kasten `library` in [[20-expressions]] an:

```fuga clean open=library size=2x1
(let [q (neighbours 1)]
  (generate (rel 1.0) (fn [p] (sum (for-each [o q] (* 2.0 o))))))
```

Steht der GPU-Körper selbst in einer Funktion mit Parameter, zählt, was deren Aufrufe übergeben:

```fuga clean value=2x1[0.75;0.75] size=2x1
(let [flaeche (fn [xs] (generate (rel 1.0) (fn [p] (sum xs))))]
  (flaeche (bounded [0.5 0.25] 2)))
```

```fuga finding=E-GPU-04@1 size=2x1
(let [flaeche (fn [xs] (generate (rel 1.0) (fn [p] (sum xs))))]
  (+ (flaeche (bounded [0.5 0.25] 2)) (flaeche [0.5 0.25])))
```

Geht die Liste durch zwei Aufrufe, zählt, was der äußere übergibt:

```fuga clean value=0.75 size=2x1
(defop innen [(xs (List Float))] -> Float (sum xs))
(defop flaeche [(xs (List Float))] -> (GpuValue Float)
  (mean (generate (rel 1.0) (fn [p] (innen xs))) :else 0.0))
(readback (flaeche (bounded [0.5 0.25] 2)) 0.75)
```

Ruft sie niemand auf, zeigt der Text nur eine Liste ohne Länge:

```fuga finding=E-GPU-04@2 size=2x1
(defop flaeche [(xs (List Float))] -> Float
  (mean (generate (rel 1.0) (fn [p] (sum xs))) :else 0.0))
1
```

Das gilt auch, wo die Liste erst durch ein `if` geht, dessen anderer Zweig eine `Seq` gibt, und für die Listen in einer Liste:

```fuga finding=E-GPU-04@2
(defop flaeche [(xs (List Int))] -> (Volume Int) (let [ys (if true xs (range 2))]
  (generate (vox 2 1 1) (fn [p] (sum ys)))))
1
```

```fuga finding=E-GPU-04@3,W-KOSTEN-01@2
(defop flaechen [(xss (List (List Int)))] -> (List (Volume Int)) (for-each [xs xss]
  (generate (vox 2 1 1) (fn [p]
    (sum (if true xs (range 2)))))))
1
```

Ebenso die Liste, die eine Funktion gibt, die der Operator bekommt:

```fuga finding=E-GPU-04@2
(defop flaeche [(f (Fn [Int] (List Int)))] -> (Volume Int) (let [ys (if true (f 2) (range 2))]
  (generate (vox 2 1 1) (fn [p] (sum ys)))))
1
```

Ruft eine Funktion nur sich selbst auf, ruft sie niemand auf, und ein `fn`, den ein Operator gibt, ist damit nicht aufgerufen:

```fuga finding=E-GPU-04@3
(defop flaeche [(xs (List Int)) (n Int)] -> (Volume Int)
  (if (= n 0)
    (generate (vox 2 1 1) (fn [p] (sum (if true xs (range 2)))))
    (flaeche xs (- n 1))))
1
```

```fuga finding=E-GPU-04@1
(defop mach [(n Int)] -> (Fn [(List Int)] (Volume Int)) (fn [q] (generate (vox n 1 1) (fn [p] (sum (if true q (range 2)))))))
(let [g (mach 2)] 1)
```

Passt der Aufruf nicht zu den Parametern, bleibt es bei dem einen Fehler ([[FIND-16]]):

```fuga finding=E-AUFRUF-01@2
(defop flaeche [(xs (List Int)) (n Int)] -> (Volume Int) (generate (vox n 1 1) (fn [p] (sum xs))))
(flaeche (range 2))
```

Ruft das Programm die Funktion auf, zählt nur, was die Aufrufe übergeben, auch bei einem `fn` in einem Operator oder in dem, was ein Operator gibt:

```fuga clean value=2x1x1[1;1]
(defop flaeche [(xs (List Int))] -> (Volume Int)
  (let [g (fn [q] (generate (vox 2 1 1) (fn [p] (sum q))))] (g xs)))
(flaeche (range 2))
```

```fuga clean value=2x1x1[1;1]
(let [mach (fn [n] (fn [q] (generate (vox n 1 1) (fn [p] (sum q)))))
      g    (mach 2)]
  (g (range 2)))
```

```fuga finding=E-GPU-04@2
(defop flaeche [(xs (List Int))] -> (Volume Int)
  (let [g (fn [q] (generate (vox 2 1 1) (fn [p] (sum q))))] (g xs)))
(flaeche [1 2])
```

Steht im Programm noch ein Loch, kann aus ihm ein Aufruf werden, der eine `Seq` übergibt ([[FIND-17]]); dann meldet der Prüfer hier noch nichts:

```fuga clean value=_ unfinished=3
(defop flaeche [(xs (List Int))] -> (Volume Int) (let [ys (if true xs (range 2))]
  (generate (vox 2 1 1) (fn [p] (sum ys)))))
(count [_])
```

Geht die Funktion an eine Methode, kann diese sie aufrufen. Womit, verfolgt der Prüfer nicht, also hält er an:

```fuga clean open=fn-flow
(definterface Wende [t] (wende [(x t) (f (Fn [(List Int)] (Volume Int)))] -> (Volume Int)))
(instance Wende Int (wende [x f] (f (range 3))))
(let [f (fn [xs] (generate (vox 2 1 1) (fn [p] (sum (if true xs (range 2))))))]
  (wende 1 f))
```

Daran ändert ein Aufruf nichts, dem der Prüfer folgt:

```fuga clean open=fn-flow
(definterface Wende [t] (wende [(x t) (f (Fn [(List Int)] (Volume Int)))] -> (Volume Int)))
(instance Wende Int (wende [x f] (f [1 2])))
(let [f (fn [xs] (generate (vox 2 1 1) (fn [p] (sum xs))))]
  [(f (range 2)) (wende 1 f)])
```

Auch wenn nur eine andere an die Methode geht, die sie weitergibt. Hier bekommt `f` so eine Liste ohne feste Länge:

```fuga clean open=fn-flow
(definterface Wende [t] (wende [(x t) (g (Fn [(Fn [(Fn [(List Int)] (Volume Int))] (Volume Int))] (Volume Int)))] -> (Volume Int)))
(instance Wende Int (wende [x g] (g (fn [k] (k (append [1] [2]))))))
(let [f (fn [xs] (generate (vox 2 1 1) (fn [p] (sum xs))))
      g (fn [h] (h f))]
  [(f (range 2)) (wende 1 g)])
```

Eine Zahl, die an eine Methode geht, bringt keine Liste irgendwohin, auch nicht als Element einer `Seq`:

```fuga finding=E-GPU-04@4
(definterface Nimm [t] (nimm [(x t)] -> t))
(instance Nimm Int (nimm [x] x))
(defop f [(xs (List Int))] -> (Volume Int) (let [ys (if true xs (range 2))]
  (generate (vox 2 1 1) (fn [p] (sum ys)))))
(count (for-each [x (range 3)] (nimm x)))
```

Ebenso, wenn ein Operator sich mit einer neuen Funktion um die alte selbst aufruft:

```fuga clean open=fn-flow
(defop kette [(g (Fn [(List Int)] (Volume Int))) (xs (List Int)) (n Int)] -> (Volume Int)
  (if (= n 0) (g xs) (kette (fn [ys] (g ys)) (append [1] [2]) (- n 1))))
(kette (fn [q] (generate (vox 2 1 1) (fn [p] (sum q)))) (range 2) 1)
```

Und was neben dem Parameter eine Methode gibt, weiß er auch dort nicht, wo ein Loch der Aufruf werden kann:

```fuga clean unfinished=4 open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(defop f [(xs (List Int))] -> (Volume Int) (let [ys (if true xs (hell [1]))] (generate (vox 2 1 1) (fn [p] (sum ys)))))
(count [_])
```

Was eine Methode gibt, sieht der Prüfer nicht. Ist es eine Liste, hält das Modell an (Kasten `fn-flow` in [[63-transitions]]), denn ihre Länge kann feststehen, wie hier. Dass die Methode die Liste im GPU-Körper anlegt, ist daneben der Fehler aus [[GPU-29]]:

```fuga finding=E-GPU-04@3 open=fn-flow size=2x1
(definterface Folge [t] (folge [(n t)] -> (List Float)))
(instance Folge Int (folge [n] (bounded [0.5 0.25] 2)))
(readback (mean (generate (rel 1.0) (fn [p] (sum (folge 3)))) :else 0.0) 0.75)
```

Ruft das Programm die Methode außerhalb auf, legt der GPU-Körper nichts an, und das Modell hält nur an:

```fuga clean open=fn-flow size=2x1
(definterface Folge [t] (folge [(n t)] -> (List Float)))
(instance Folge Int (folge [n] (bounded [0.5 0.25] 2)))
(let [xs (folge 3)] (readback (mean (generate (rel 1.0) (fn [p] (sum xs))) :else 0.0) 0.75))
```

Gibt ein anderer Zweig eine Liste ohne feste Länge, ist es ein Fehler, was die Methode auch gibt:

```fuga finding=E-GPU-04@4 size=2x1
(definterface Folge [t] (folge [(n t)] -> (List Float)))
(instance Folge Int (folge [n] (bounded [0.5 0.25] 2)))
(let [ys (if true (folge 3) (append [0.5] [0.25]))]
  (readback (mean (generate (rel 1.0) (fn [p] (sum ys))) :else 0.0) 0.75))
```

Steht das `if` selbst im GPU-Körper, hängt am Unbekannten nur, ob auch die Stelle, an der es steht, den Fehler hat. Hier hat Zeile 4 ihn sicher, denn der Zweig `k` ist keine `Seq`, und am Zweig `m` hält der Prüfer an:

```fuga finding=E-GPU-04@4 open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(let [k [1 2] m (hell [1])]
  (generate (vox 2 1 1) (fn [p] (sum (if true m k)))))
```

Stehen die Zweige in eigenen Zeilen, sagt erst `m`, wo der Fehler steht: Gibt `hell` eine `Seq`, steht er am `if`, gibt es eine Liste ohne feste Länge, an `m`. Dann hält der Prüfer nur an:

```fuga clean open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(let [k [1 2] m (hell [1])]
  (generate (vox 2 1 1) (fn [p] (sum (if true
    m
    k)))))
```

Ebenso, wenn `m` nur ein zweiter Name im GPU-Körper ist:

```fuga clean open=fn-flow
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(let [k [1 2] h (hell [1])]
  (generate (vox 2 1 1) (fn [p]
    (let [m
            h]
      (sum (if true m k))))))
```

Ebenso neben einem Loch. Was in ihm stehen wird, kann eine Liste fester Länge sein; das `if` darum hat auch dann keine ([[COLL-68]]):

```fuga finding=E-GPU-04@3 unfinished=3
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (for-each [t ps]
    (let [xs (if true _ [2 3])]
      (count xs))))
```

Eine Animation gilt im GPU-Körper wie eine Liste wechselnder Länge ([[ANIM-24]], [[ADR-0105]]).

Ein Loch ist keine Liste, deren Länge wechselt ([[TYPE-35]]):

```fuga clean value=_ size=3x1 unfinished=2
(defop summe [(xs (List Float))] -> Float (sum xs))
(generate (rel 1.0) (fn [p] (summe _)))
```

```fuga clean value=_ size=3x1 unfinished=2
(defop summe [(xs (List Float))] -> Float (sum xs))
(let [xs _] (generate (rel 1.0) (fn [p] (summe xs))))
```

Ebenso ein Blatt, das weder eine Zahl noch eine Uhrzeit noch ein Tag ist; es gilt wie ein Loch ([[READ-20]], [[TYPE-36]]). Neben ihm meldet der Prüfer nur, was der Körper anlegt ([[GPU-29]]):

```fuga finding=E-GPU-04@2,E-BLATT-01@3 size=1x1
(generate (rel 1.0) (fn [p]
  (sum (if true (bounded [1.0] 1)
    3a))))
```

```fuga finding=E-BLATT-01@1 size=1x1
(let [xs 3a ys (range 2)]
  (generate (rel 1.0) (fn [p]
    (sum (if true (bounded ys 2) xs)))))
```

Eine Klammer ohne Namen am Kopf liest der Prüfer nicht (Kasten `values` in [[20-expressions]]); ob aus ihr eine Liste kommt, weiß er nicht. Hier meldet er nur die leere Liste, die im Körper angelegt wird ([[GPU-29]]), und dass eine Liste kein Texel ist:

```fuga finding=E-TYP-09@1,E-GPU-04@2 open=values size=3x1
(generate (rel 1.0) (fn [p]
  (fold [] ((if true 1 2)) (fn [a x] x))))
```

Haben zwei Operatoren einen Namen ([[TYPE-33]]), kann ein Aufruf den einen oder den anderen meinen. Bringt er dem ersten keine `Seq`, ist die Liste bei jeder Reparatur eine, die ihn behält; bringt er eine, kann sie passen:

```fuga finding=E-GPU-04@3,E-NAME-02@4
(defop mk [(xs (List Int))] -> (Volume Int)
  (let [ys (if true xs (range 2))]
    (generate (vox 2 1 1) (fn [p] (sum ys)))))
(defop mk [(x Float)] -> Float x)
(mk [5 6])
```

```fuga finding=E-NAME-02@4
(defop mk [(xs (List Int))] -> (Volume Int)
  (let [ys (if true xs (range 2))]
    (generate (vox 2 1 1) (fn [p] (sum ys)))))
(defop mk [(x Float)] -> Float x)
(mk (range 2))
```

Ein zweiter Aufruf, der passt, ändert am ersten nichts:

```fuga finding=E-GPU-04@3,E-NAME-02@4
(defop mk [(xs (List Int))] -> (Volume Int)
  (let [ys (if true xs (range 2))]
    (generate (vox 2 1 1) (fn [p] (sum ys)))))
(defop mk [(x Float)] -> Float x)
(let [a (mk [5 6]) b (mk (range 2))] 1)
```

Was ein Ausgang von zwei Islands eines Namens gibt, zeigt ebenso erst die Reparatur:

```fuga finding=E-NAME-02@2 size=2x1
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [xs (for-each [x (port takt e)] x)]
  (generate (rel 1.0) (fn [p] (count xs))))
```

Steht neben einem String ein Loch, ist nur der String falsch; ins Loch passt auch etwas anderes, sobald er weg ist ([[FIND-17]]):

```fuga finding=E-GPU-04@1 unfinished=2 size=2x1
(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) "a"
  _)))
```

```fuga finding=E-GPU-04@1 unfinished=2,3 size=2x1
(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) "a" (if true
  _
  _))))
```

```fuga finding=E-GPU-04@1 unfinished=2 size=2x1
(generate (rel 1.0) (fn [p] (match (Some 1) ((Some n) "a") (_
  _))))
```

```fuga finding=E-GPU-04@1,E-GPU-04@2 unfinished=3 size=2x1
(generate (rel 1.0) (fn [p] (match (Some 1)
  ((Some n) "a")
  (_ _))))
```

```fuga finding=E-GPU-04@1 unfinished=2,2 size=2x1
(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) "a"
  (match (Some 1) ((Some n) _) (_ _)))))
```

```fuga finding=E-GPU-04@1,E-TYP-08@2 unfinished=2 size=2x1
(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) "a"
  (do 1 _))))
```

Ebenso, wenn der String aus einem anderen `fn` kommt:

```fuga finding=E-GPU-04@2 unfinished=4 size=2x1
(let [h (fn [f] (generate (rel 1.0) f))
      a (h (fn [p] "a"))
      b (h (fn [p] (let [q 1]
        _)))]
  1)
```

Auch über einen Namen:

```fuga finding=E-GPU-04@2 unfinished=1 size=2x1
(let [s _]
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) "a"
    s))))
```

Verlangt der Aufruf selbst einen String, ist jeder Inhalt des Lochs falsch, auch neben einem, der dasteht, und am Ende eines `fn`:

```fuga finding=E-GPU-04@3 unfinished=3 size=2x1
(defop laut [(s String)] -> Float 1.0)
(generate (rel 1.0) (fn [p] (laut
  _)))
```

```fuga finding=E-GPU-04@3,E-GPU-04@4,E-GPU-04@5 unfinished=4,5 size=2x1
(defop laut [(s String)] -> Float 1.0)
(generate (rel 1.0) (fn [p] (laut
  (if true
    _
    _))))
```

```fuga finding=E-GPU-04@2,E-GPU-04@3 unfinished=3 size=2x1
(defop laut [(s String)] -> Float 1.0)
(generate (rel 1.0) (fn [p] (laut (if true "a"
  _))))
```

```fuga finding=E-GPU-04@3 unfinished=3 size=2x1
(defop fest [(f (Fn [Float] String))] -> Float 1.0)
(generate (rel 1.0) (fn [p] (fest (fn [x]
  _))))
```

Mit einer Map ist es dasselbe:

```fuga finding=E-GPU-04@3 unfinished=3 size=2x1
(defop fest [(f (Fn [Float] (Map Int Float)))] -> Float 1.0)
(generate (rel 1.0) (fn [p] (fest (fn [x]
  _))))
```

```fuga finding=E-GPU-04@2,E-GPU-04@3 unfinished=4 size=2x1
(let [m {1 0.5}]
  (generate (rel 1.0) (fn [p] (let [n (if (< p.uv.x 0.5)
      m
      _)] 1.0))))
```

## Modell

```python
def bodies_only(facts):
    return [place for place, line in gpu_bodies(facts) if line is None]


def entry(way, facts):
    """The first call on a way to a body that stands in a GPU body; None where none does."""
    return next((node_at(facts, call) for call in way if any(lies_in(call, place) for place in bodies_only(facts))), None)


def asked(ask, things):
    """What this says of each of these things, and the stops at those of which the model does not know it."""
    said, stops = [], []
    for thing in things:
        try:
            said.append(ask(thing))
        except Unspecified as stop:
            stops.append(stop)
    return said, stops


def lines_unbounded(node, facts, unknown):
    """Where a list that need not be a Seq arrives at this expression in a GPU body (COLL-69): its own line in the body itself,
    else the line of each call in a GPU body on a way to it. The model stops where that hangs on what the checker does not
    follow; of the calls, unknown takes these stops, and the lines of the others stand (FIND-02)."""
    found, inside = following(facts), [place for place in bodies_only(facts) if lies_in(node.path, place)]
    ways, by_line = found.arriving(node), {}

    def may_call(hole, form):                            # what stands in the GPU body does not call the function around it
        return not (lies_in(hole.path, form.path) and any(lies_in(hole.path, place) for place in inside))

    def arrives(way):                                    # a Seq
        kinds = ways[way].kinds
        if False not in kinds:                           # else a list arrives in one branch that is none for sure
            part = Shape(of_parameters(kinds) or kinds)  # nor is a parameter one that no call gives anything
            may_come = part.kinds == of_parameters(kinds) and any(    # nothing calls the function here yet, and what comes into a hole may (FIND-17)
                may_call(hole, form) for form in functions_around((*way, node.path)[0], facts) for hole in naming_holes(form, facts))
            if found.lost(node, ways[way] if may_come else part):
                not_modelled('fn-flow', f'ob in Zeile {node.line} eine Seq ankommt')
            if may_come:
                return True
        return kinds == {True} or UNHEARD.kinds <= kinds

    def unbounded(some):
        said, stops = asked(arrives, some)
        if stops and all(said):                          # a list that is none for sure counts, whatever the others are
            raise stops[0]
        return not all(said)

    def called_at(way):
        if any(lies_in((*way, node.path)[0], inst.path) for inst in facts.notes.get('instance-forms', [])):
            not_modelled('fn-flow', f'was in Zeile {node.line} in einer Methode ankommt')
        call = entry(way, facts)
        return way, None if call is None else call.line
    if inside:
        return {node.line} if unbounded(ways) else set()
    calls, stops = asked(called_at, ways)
    for way, line in calls:
        by_line.setdefault(line, []).append(way)
    by_line.pop(None, None)                              # no call on this way stands in a GPU body
    said, others = asked(lambda line: (line, unbounded(by_line[line])), by_line)
    unknown += stops + others
    return {line for line, yes in said if yes}


def value_matched(node, facts):
    """The value of the match whose pattern binds the name at this node; None where none does."""
    values = {branch_place(m, k): m.items[1] for m in facts.notes.get('matches', []) for k, branch in enumerate(match_parts(m)[1])}
    return next((values[use.binding.place] for use in facts.uses if use.path == node.path and use.binding is not None and use.binding.place in values), None)


def gives_on(node, facts):
    """The expressions whose value or elements this one gives on, as far as it stands in the same GPU body."""
    if is_name(node):
        e = bound_expression(node, facts) or value_matched(node, facts)
        return [] if e is None or not any(lies_in(e.path, b) and lies_in(node.path, b) for b, line in gpu_bodies(facts)) else [e]
    head, args = built_in(node, facts), node.items[1:]
    if head == 'for-each':
        return [c for name, c in each_parts(node)[0]]
    if head in IN_PARENTHESES:
        return [pair.items[1] for pair in (args[1:] if head == 'match' else xfade_parts(node)[2])]
    return args[-1:] if head == 'let' else args


def out_of_field(node, facts, seen=()):
    """Is this a field that GPU-28 reports, or a name in the same GPU body for what a match or a let takes out of one, also
    through further names?"""
    return changes_size(node, typing(facts)) or is_name(node) and node.path not in seen and any(
        out_of_field(e, facts, (*seen, node.path)) for e in gives_on(node, facts))


def is_made(node, facts):
    return isinstance(node, Seq) and (node.open == '[' or built_in(node, facts) in MADE)


def named_there(node, facts, name):
    """The lines at which a GPU body has a list or a map at this node."""
    return lines_where(lambda typ: getattr(resolved(typ), 'name', '') == name, final_type(node, typing(facts)), node, facts)


def loose_lists(facts, unknown):
    """The function that gives the lines at which a list of no fixed length stands at a node in a GPU body, however it came
    there, other than under bounded (COLL-66 to COLL-68). unknown: a list that takes the stops of the calls that the checker
    does not follow."""
    bodies, t = gpu_bodies(facts), typing(facts)
    bounded = bounded_lists(facts)

    def loose(node):
        kind = collection_kind(node, facts)
        if not named_there(node, facts, 'List') or node.path in bounded or not kinds_of(node, facts) or fixed_length(node, facts, unknown=math.inf) is not None:
            return set()                                  # also where a hole may be a Seq (TYPE-35)
        return set(reported(node, bodies)) if kind == 'list' else set() if kind == 'seq' else lines_unbounded(node, facts, unknown)
    return loose


def lines_open(node, loose, facts):
    """The lines at which what this node gives on is reported, if a list arrives there of which the checker does not know it."""
    found, todo = {}, [node]
    while todo:
        for e in gives_on(todo.pop(), facts):
            if e.path not in found and asked(loose, [e])[1]:
                found[e.path] = e.line
                todo.append(e)
    return set(found.values())


def not_of_a_part(lines, node, loose, facts):
    """Those of these lines that this node has itself: what it gives on is reported at that part, in a function for each
    call of its own."""
    parts = gives_on(node, facts)
    said, stops = asked(loose, parts)
    there = set().union(*said)
    if any(is_made(e, facts) for e in parts) or there and any(lies_in(node.path, body) for body in bodies_only(facts)):
        return set()
    if lines_open(node, loose, facts) - {node.line}:
        raise stops[0]                                   # it stands there or in this line, nobody knows
    return lines - there


@rule('GPU-41')
def list_on_the_gpu(facts):
    """A list whose length is not fixed, in a GPU body: where it comes into the body or forms there, once. What is made
    there, GPU-29 reports, and a field, GPU-28."""
    bodies, t, unknown = gpu_bodies(facts), typing(facts), []
    loose = loose_lists(facts, unknown)
    lines = set()
    for node in [node_at(facts, path) for path in t.types if any(lies_in(path, place) for place, line in bodies)]:
        with place(facts):
            here = set() if isinstance(node, Atom) and not is_name(node) or is_made(node, facts) else loose(node)
            if here and not out_of_field(node, facts):
                lines |= not_of_a_part(here, node, loose, facts)
    facts.undetermined += dict.fromkeys(map(str, unknown))
    for line in sorted(lines):
        yield Finding('E-GPU-04', line, 'eine Liste wechselnder Länge im GPU-Körper; (bounded liste n)')
    lines = set(met_on_the_gpu(STRING, facts))
    maps = functools.partial(named_there, name='Map')
    for node in [node_at(facts, path) for path in t.types]:
        if not out_of_field(node, facts) and not typed_from_beside(node, facts, maps):      # a field with a map: GPU-28
            lines |= maps(node, facts)
    for line in sorted(lines):
        yield Finding('E-GPU-04', line, 'ein String oder eine Map im GPU-Körper')
```
