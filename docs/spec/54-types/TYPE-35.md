---
type: rule
id: TYPE-35
title: "Befunde neben einem Loch"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`hole` in [[54-types]]: Ein Loch hat einen Typ, den noch nichts festlegt; was am Ende noch an ihm hängt, lässt `settle` offen, und `whatever_there` sucht, was bei jedem Typ dort falsch wäre. `fields_meet` gibt dem Feld eines Werts einen Typ, auch wenn der des Werts offen bleibt. `in_sight` in [[20-expressions]] nennt die Namen, die ein Ausdruck dort gebrauchen kann"
---
# TYPE-35 Befunde neben einem Loch

> Neben einem Loch meldet der Prüfer einen Befund der Typen, wenn es bei jedem Ausdruck an dessen Stelle einen gäbe, auch bei einem von einem Typ, den das Programm noch nicht nennt, und sonst keinen.

Satz N10 ([[ADR-0150]]), Karte 2: „Die, die auf jeden Fall bleiben“. Er steht an der Stelle von [[TYPE-07]]. Das Programm der Karte: Neben der Zahl `n` kann in das Loch nur eine Zahl, also ist `a` eine, und `not` nimmt einen `Bool`:

```fuga finding=E-TYP-09@2 unfinished=1
(let [n 1  a (if true n _)]
  (not a))
```

Welcher Zweig zuerst steht, ist gleich:

```fuga finding=E-TYP-09@2 unfinished=1
(let [n 1  a (if true _ n)]
  (not a))
```

```fuga finding=E-FUNKTION-01@1,E-TYP-09@2 unfinished=1
(let [n (if true (fn [x] _) (fn [y] true))]
  (+ 1 (n 1)))
```

```fuga finding=E-FUNKTION-01@1,E-TYP-09@2 unfinished=1
(let [n (if true (fn [y] true) (fn [x] _))]
  (+ 1 (n 1)))
```

Auch an einem Rechenzeichen, das neben dem Loch keinen `Bool` nimmt, was auch immer dort steht:

```fuga finding=E-TYP-09@1 unfinished=1
(+ _ true)
```

Ebenso, wo der Prüfer sonst wartet, bis er den Typ kennt. Was `filter` gibt, ist eine Sammlung oder sind Events, also kein `Bool`; an eine Liste hängt `append` an, und `first` gibt eine `Option`:

```fuga finding=E-TYP-06@1 unfinished=1
(not (filter _ (fn [x] true)))
```

```fuga finding=E-TYP-06@1 unfinished=1
(not (append _ [1]))
```

```fuga finding=E-TYP-09@2 unfinished=1
(let [x _]
  (not (first x)))
```

```fuga finding=E-TYP-11@2 unfinished=1
(let [a (first _)]
  a.n)
```

```fuga finding=E-TYP-11@2 unfinished=1
(let [a (= _ 1)]
  a.n)
```

Steht dort in der falschen Reihenfolge auch noch eine Liste, wo der `fn` hingehört, sind es zwei:

```fuga finding=E-TYP-06@1,E-TYP-09@2 unfinished=1
(not (filter _
  [1]))
```

Was `+` und `max` hier geben, ist nie eine Funktion, was auch immer im Loch steht ([[LIB-14]], [[LIB-33]]). Falsch ist also nur der Ausdruck, der nicht dazu passt ([[TYPE-25]]), und das `if` gibt keine Funktion:

```fuga finding=E-TYP-09@3 unfinished=2
(if true
  (+ 1 _)
  (fn [a] 1))
```

```fuga finding=E-TYP-09@3 unfinished=1
(let [x (max _ 1.0)
      y (if true x
          (fn [a] 1))]
  y)
```

```fuga finding=E-TYP-09@3 unfinished=1
(let [x (+ _ (vec2 1.0 2.0))
      y [x
         (fn [a] 1)]]
  y)
```

Zwei Fehler, die beide immer da sind, stehen beide da:

```fuga finding=E-TYP-09@2,E-TYP-09@3 unfinished=2
(let [d (dot (vec2 1.0 2.0)
             (ivec2 1 _))]
  (mod d 2))
```

Was in zwei Löchern steht, hängt nicht davon ab, ob daneben ein Name steht. Vor dem letzten Ausdruck darf nur ein `Unit` stehen ([[LET-12]]), und davon gibt `min` kein kleinstes:

```fuga finding=E-TYP-12@1 unfinished=1,1
(min _ _)
1
```

```fuga finding=E-TYP-12@1 unfinished=1,1
(let [a 1] (min _ _))
1
```

Ein Loch, dessen Typ feststeht, macht nichts offen, was denselben Typ hat. Hier ist das Loch ein `Float`, ein Raster daraus oder ein `Vec2`:

```fuga finding=E-TYP-09@2 unfinished=1
(defop f [(x Float)] -> Float _)
(not (sin 1.0))
```

```fuga finding=E-TYP-09@2 unfinished=1
(let [a (rgb _ 1.0 1.0)]
  (not (sin 1.0)))
```

```fuga finding=E-TYP-11@3,E-TYP-11@4 unfinished=1
(defop f [] -> Vec2 _)
(let [a (vec2 1.0 1.0)
      b a.q
      c a.q]
  1)
```

Hat jeder Ausdruck einen Befund, aber nicht jeder denselben, steht der da, den ein Ausdruck bekäme, der an die Stelle des Lochs passt. Eine Größe hat hier in Zeile 2 immer eine Stelle, die `floor` nicht rundet; dass `generate` keine Zahl nimmt, sagt der Prüfer nicht:

```fuga finding=E-TYP-09@2 unfinished=1
(generate _
  (fn [p] (floor p)))
```

```fuga finding=E-TYP-09@3 unfinished=1
(let [g _]
  (generate g
    (fn [p] (floor p))))
```

Passt nichts, ist es der Ausdruck mit den wenigsten Befunden. Ein `Int` für `n` ist in Zeile 2 richtig und in Zeile 3 falsch, eine Liste wäre es in beiden:

```fuga finding=E-TYP-09@3 unfinished=1
(let [n _
      a (+ (prev a 0) n)
      b (+ n 0.5)]
  b)
```

Auch einen anderen Fehler am selben Aufruf sieht der Prüfer so. `vec2` hat zwei Komponenten, was auch immer die dritte wäre:

```fuga finding=E-AUFRUF-01@1 unfinished=1
(vec2 1.0 2.0 _)
```

Mit einem passenden Ausdruck ist es keiner:

```fuga clean value=_ unfinished=1,1
(+ 1 (or-else (first _) _))
```

```fuga clean value=_ unfinished=1,1
(let [a (or-else (first _) _)]
  a.n)
```

```fuga clean value=_ unfinished=1
(generate _ (fn [p] 1.0))
```

Passend ist auch ein Raster. Mit ihm rechnet `max` je Texel ([[RASTER-31]]), und `count` zählt die Texel ([[RASTER-54]]):

```fuga clean value=_ unfinished=1
(count (max 1 _))
```

```fuga clean value=gpu[2]
(count (max 1 (fill (vox 2 1 1) 1.0)))
```

Ebenso einer aus `Bool`, den `not` umkehrt und `count` zählt:

```fuga clean value=_ unfinished=1
(let [x _
      a (not x)]
  (count x))
```

Ein Loch ist ein Ausdruck und hat einen Typ. Zwei Gebräuche, die sich widersprechen, tun es bei jedem; der Befund steht, wo er bei einem Parameter stünde:

```fuga finding=E-TYP-09@2 unfinished=1
(let [x _
      a (+ x 1)]
  (not x))
```

```fuga finding=E-TYP-10@3 unfinished=2
(let [f (fn [x] x)
      a (f _)
      b (if (f true) 1 (f 1))]
  b)
```

Ebenso an einem Feld, auch an dem eines Felds: Was dort steht, ist eine Zahl oder ein `Bool`, aber nicht beides.

```fuga finding=E-TYP-09@3 unfinished=1
(let [p _]
  (if (= p.ort.x 1)
    (not p.ort.x)
    false))
```

Die Antwort eines `wait-for` ist ein `Bool` oder ein `Option` ([[STEP-12]]), und die `1` passt zu keinem:

```fuga finding=E-TYP-09@4 unfinished=2
(sequence
  (let [x (wait-for _ :timeout 0.02)]
    (send (= x
             1) -> p)))
```

Gibt eine Schleife das Loch weiter, wie es ist, bleibt es dabei:

```fuga finding=E-TYP-09@3 unfinished=1
(let [p (fold _ (range 3) (fn [a i] (let [l a m l] m)))]
  (if (= p.x 1)
    (not p.x)
    false))
```

Das ist gleich, wie der Wert zu seinem Namen kommt: als Element dessen, was im Loch steht, als Parameter einer Funktion oder aus zwei Schleifen, von denen eine die andere weitergibt:

```fuga finding=E-TYP-09@3 unfinished=1
(for-each [p _]
  (if (= p.x 1)
    (not p.x)
    false))
```

```fuga finding=E-TYP-09@3 unfinished=4
(let [f (fn [p]
          (if (= p.x 1)
              (not p.x)
              false))] (f _))
```

```fuga finding=E-TYP-09@4 unfinished=1
(let [u (fold _ (range 3) (fn [a i] a))
      v (iterate u 2 (fn [a i] (let [l a] l)))]
  (if (= u.x 1)
    (not v.x)
    false))
```

Was es für einen Typ hat, sagen erst alle Gebräuche des Namens zusammen ([[TYPE-02]]). Hier ist `p` ein `Vec2` und `p.x` ein `Float`, also ist nur das `not` falsch:

```fuga finding=E-TYP-09@2 unfinished=1
(let [p _
      a (not p.x)
      b (+ p.x 1.0)
      c (if true p (vec2 1.0 2.0))]
  b)
```

```fuga finding=E-TYP-09@3 unfinished=4
(let [f (fn [p]
          (if (= p (vec2 1.0 2.0))
              (not p.x)
              (< p.x 1.0)))] (f _))
```

Es genügt, dass die Gebräuche offen lassen, welcher Wert es ist. Mit 1 rechnet auch ein Vektor, und `length` nimmt mehrere; das Feld `x` hat trotzdem einen Typ, und passen zwei Gebräuche nicht dazu, steht es an beiden:

```fuga finding=E-TYP-09@4 unfinished=1
(let [p _
      a (+ p 1)
      b (sin p.x)]
  (not p.x))
```

```fuga clean value=1.0 unfinished=1
(let [p _
      a (length p)
      n 1
      b (= n p.x)
      c (sin p.x)]
  n)
```

```fuga finding=E-TYP-09@3,E-TYP-09@4 unfinished=1
(let [p _
      a (= p.x 1.0)
      b (not p.x)]
  (not p.x))
```

Ein `Vec2` hat kein Feld `n`, und das steht an jedem Gebrauch:

```fuga finding=E-TYP-11@4,E-TYP-11@5 unfinished=1
(let [p _
      b (sin p.x)
      c (if true p (vec2 1.0 2.0))
      d (= p.n 1)
      e (not p.n)]
  b)
```

Ebenso, wo der Wert eine Zahl ist oder ein Raster aus Zahlen; dass `if` einen `Bool` nimmt und `+` eine Zahl, kommt nicht dazu:

```fuga finding=E-TYP-11@2,E-TYP-11@3 unfinished=4
(let [f (fn [p]
          (let [a (if p.x 1 2)
                b (+ p.x 1.0)]
            (sin p)))] (f _))
```

Auch ein Feld kann ein Raster sein, wie sein Wert eines aus Records ([[RASTER-81]]): `mean` nimmt eines ([[FN-08]]), und in einem GPU-Körper steht ein Wert der GPU für einen der CPU ([[GPU-79]]). Solange nichts sagt, welches von beiden es ist, widersprechen sich diese Gebräuche nicht:

```fuga clean value=2
(let [f (fn [p] (< p.x (mean p.x :else 0.0)))] 2)
```

```fuga clean value=_ unfinished=3
(let [f (fn [p]
          (let [g (generate (vox 1 1 1) (fn [q] (+ p.x 1.0)))]
            (+ p.x 1.0)))] (f _))
```

Rechnet dort aber `+` mit ihm, ist es ein Wert und kein Volumen, und neben einem steht es nicht:

```fuga finding=E-TYP-09@5 unfinished=5
(let [f (fn [p]
          (let [a (generate (vox 1 1 1) (fn [q] (+ p.x 1.0)))]
            (if true
                p.x
                (generate (vox 1 1 1) (fn [q] 1.0)))))] (f _))
```

Neben einem Wert der CPU, den ein GPU-Körper gebraucht, bleibt es einer:

```fuga clean value=_ unfinished=1
(let [p _
      a (generate (vox 1 1 1) (fn [q] (if true p.x 1.0)))]
  (if true
      p.x
      (mean (generate (vox 1 1 1) (fn [q] 1.0)) :else 0.0)))
```

Was ein GPU-Körper nicht nimmt, nimmt er auch als Feld nicht, wenn ein anderer Gebrauch sagt, was es ist, eine Liste ([[GPU-28]]) oder ein String ([[GPU-41]]):

```fuga finding=E-GPU-03@3 unfinished=1
(let [p _
      a (first p.x)]
  (generate (vox 1 1 1) (fn [q] p.x)))
```

```fuga finding=E-GPU-04@3 unfinished=1
(let [p _
      a (if true p.x "s")]
  (generate (vox 1 1 1) (fn [q] p.x)))
```

Ein Feld kann auch Ereignisse sein ([[COLL-74]]); `take` und `gather` nehmen beide solche:

```fuga clean value=_ unfinished=1
(let [p _
      a (take p.x 2)]
  (gather true p.x))
```

Für das Feld eines Felds gilt dasselbe. Neben `(+ p.a.x 1)` ist `p.a.x` kein `Bool`, und neben `(= p.a.x n)` ist `n` ein `Float`, weil der GPU-Körper einen `Float` dazuzählt:

```fuga finding=E-TYP-09@2 unfinished=1
(let [p _
      b (+ p.a.x 1)]
  (generate (vox 1 1 1) (fn [q] (if p.a.x 1.0 2.0))))
```

```fuga clean value=1.0 unfinished=2
(let [n 1
      p _
      a (= p.a.x n)
      b (generate (vox 1 1 1) (fn [q] (+ p.a.x 1.0)))]
  n)
```

```fuga clean value=1.0
(let [n 1
      f (fn [p] (if (= p.x n) (+ p.x 1.0) 2.0))]
  n)
```

Gibt ein GPU-Körper dem Wert einen zweiten Namen, ist es noch derselbe Wert, und so ist es mit seinem Feld:

```fuga finding=E-TYP-09@3 unfinished=1
(let [p _
      a (if p.x 1.0 2.0)]
  (generate (vox 1 1 1) (fn [q] (let [w p] (+ w.x 1.0)))))
```

```fuga finding=E-TYP-09@3 unfinished=1
(let [p _
      a (if p.a.x 1.0 2.0)]
  (generate (vox 1 1 1) (fn [q] (let [w p.a] (+ w.x 1.0)))))
```

Das Feld `x` von `p.a` ist aber nicht das von `p`:

```fuga clean value=_ unfinished=1
(let [p _
      a (not p.x)]
  (+ p.a.x 1))
```

An einem Parameter ist ein Loch erst, wenn ein Aufruf es bringt. Was `count` und `(+ … 1)` beide nehmen, ist nur ein Raster ([[RASTER-54]]), und das steht nicht neben der 2 ([[IF-01]]):

```fuga clean value=3
(let [f (fn [p] (if (= (count p.x) 1) (+ p.x 1) 2))]
  3)
```

```fuga finding=E-TYP-09@1 unfinished=2
(let [f (fn [p] (if (= (count p.x) 1) (+ p.x 1) 2))]
  (f _))
```

Eine Zahl hat kein Feld, ob sie ein `Int` ist oder ein `Float`, und eine Sammlung hat auch keines, was immer in ihr liegt:

```fuga finding=E-TYP-11@3,E-TYP-11@4 unfinished=1
(let [p _
      a (= p 1)
      b (if p.x 1 2)]
  (+ p.x 1.0))
```

```fuga finding=E-TYP-11@2,E-TYP-11@3
(let [p (* 2 3)
      a (not p.x)
      b (+ p.x 1)]
  b)
```

```fuga finding=E-TYP-11@2,E-TYP-11@3 unfinished=1
(let [p (append _ [1])
      a (not p.x)]
  (+ p.x 1))
```

```fuga finding=E-TYP-11@3,E-TYP-11@4 unfinished=1
(let [p _
      a (reverse p)
      b (not p.x)]
  (+ p.x 1))
```

Was mit seinem eigenen Feld einen Typ hat, ist auch nur eine Zahl, wenn das Feld eine ist:

```fuga finding=E-TYP-11@2,E-TYP-11@3 unfinished=1
(let [p _
      b (if true p.x p)
      c (= p.x 1.0)]
  1)
```

Umgekehrt ist eine Zahl keine Sammlung, auch wo erst ein anderer Name sagt, dass es eine ist, und gleich, welcher Gebrauch zuerst steht:

```fuga finding=E-TYP-07@4 unfinished=1
(let [p _
      n 1
      a (if true p.x n)
      b (first p.x)]
  1)
```

```fuga finding=E-TYP-10@4 unfinished=1
(let [p _
      n 1
      a (if true p n)
      b (first p)]
  1)
```

```fuga finding=E-TYP-07@1 unfinished=1
(first! (lerp 1 _ 0.5))
```

Was ein `prev` in seine Zelle schreibt, hat den Typ des Startwerts ([[PREV-12]]), auch wenn der ein Name des Lochs ist oder ein Feld davon. Hier schreiben beide einen `Bool`, und `+` nimmt keinen:

```fuga finding=E-TYP-09@3 unfinished=1
(let [p _
      s (not (prev s p))]
  (+ p 1))
```

```fuga finding=E-TYP-09@3 unfinished=1
(let [p _
      s (not (prev s p.x))]
  (+ p.x 1))
```

```fuga finding=E-TYP-09@3 unfinished=1
(let [p _
      s (not (prev p.x p.x))]
  (+ p.x 1))
```

Sagt ein anderer Gebrauch, dass das Loch ein `Bool` ist, ist es auch die Zelle, und dann ist das `+` falsch, nicht das, was der `prev` schreibt:

```fuga finding=E-TYP-09@2 unfinished=1
(let [p _
      s (+ (prev s p) 1)]
  (not p))
```

Neben einem `Vec2` ist `p.x` ein `Float`, und der Befund steht wie immer an dem, was der `prev` schreibt:

```fuga finding=E-TYP-05@3 unfinished=1
(let [p _
      c (= p (vec2 1.0 2.0))
      s (prev c p.x)]
  s)
```

Steht in einer Liste eine Funktion neben dem Loch, ist nur sie falsch ([[FN-27]]), denn in das Loch passt auch etwas anderes:

```fuga finding=E-FUNKTION-02@2 unfinished=1
[_
 (fn [x] x)]
```

Was ein Ausdruck dort heilt, meldet der Prüfer nicht. Hier fehlte `xs` ein Typ und `x` einer; `(append xs [1])` und `2.0` legten sie fest:

```fuga clean value=_ unfinished=1
(let [xs []] _)
```

```fuga clean value=1 unfinished=1,2
(let [f (fn [x] (+ x _))
      y (f _)]
  1)
```

Ebenso einen Namen aus einem Muster; mit `(= x 1)` im Loch hat er einen Typ:

```fuga clean value=_ unfinished=1
(match (Ok (raise "r")) ((Ok x) (if _ 1 2)) ((Err _) 3))
```

Das geht nur, wo der Name im Loch zu sehen ist. In Zeile 2 meint `x` die Liste aus Zeile 1 ([[LET-06]]):

```fuga clean value=_ unfinished=2
(let [x []]
  (let [a _
        x 1]
    a))
```

An die leere Liste in Zeile 3 kommt dagegen kein Ausdruck in Zeile 2 heran, auch kein `prev` ([[LET-04]]):

```fuga finding=E-TYP-01@3 unfinished=2
(let [x 1]
  (let [a _
        x []]
    a))
```

Ebenso eine Zahl ohne Punkt, die mit einem `Float` im Loch einer wäre ([[NUM-08]]): Mit `1.0` gibt `mix` eine `Float`, und 3000000000 ist als `Float` erlaubt:

```fuga clean value=_ unfinished=1
(+ _ (mix 2 3 0.5))
```

```fuga clean value=3000000000.0 unfinished=2
(let [n 3000000000
      a _]
  n)
```

```fuga clean value=_ unfinished=1
(let [p _]
  (+ p.farbe 3000000000))
```

Eine Zahl, an deren Typ das Loch nichts ändern kann, bleibt, was sie ohne es wäre. Hier macht der Aufruf mit 1 aus ihr einen `Int`, und dafür ist sie zu groß:

```fuga finding=E-TYP-09@1 unfinished=1
(pair _ (let [f (fn [x] (+ x 3000000000))]
  (f 1)))
```

Was ein Aufruf gibt, sagt auch nicht, was er nimmt. Das Loch hat hier den Typ dessen, was `size-of` oder `or-else` gibt, und eine Zahl nimmt keines von beiden ([[RASTER-86]], [[FAIL-31]]):

```fuga finding=E-TYP-09@2 unfinished=1
(readback _
  (size-of 1))
```

```fuga finding=E-TYP-09@2 unfinished=1
(if true _
  (size-of 1))
```

```fuga finding=E-TYP-09@2 unfinished=1
(readback _
  (or-else 1 2))
```

Hier kann das Loch nur sagen, welchen Typ das zweite `y` hat, nicht den des ersten ([[LET-06]]):

```fuga finding=E-TYP-01@1,E-TYP-09@1 unfinished=2
(size-of (fn [y] (fn [y]
  _)))
```

Auch dass nichts festlegt, was `min-of` hier nimmt ([[TYPE-29]]), bleibt falsch, und dass `mean` ([[RASTER-54]]) mit `Bool` rechnen soll:

```fuga finding=E-TYP-01@1 unfinished=2
(min-of (raise "x") :else
  _)
```

```fuga finding=E-TYP-07@1 unfinished=2
(mean (not (raise "x")) :else
  _)
```

Erst wenn feststeht, was das erste Argument von `or-else` ist, sagt das zweite etwas. Hier legt es nichts fest, also ist die Zahl ein `Int` ([[NUM-08]]), wo immer das Loch steht:

```fuga finding=E-TYP-01@1,E-TYP-09@3 unfinished=2
(+ (or-else (raise "x")
     _)
   3000000000)
```

```fuga finding=E-TYP-01@2,E-TYP-09@3 unfinished=1
(readback _
  (or-else (raise "x")
    3000000000))
```

Den Typ einer Zelle legt ihr Startwert allein fest ([[PREV-07]]), auch wenn das `prev` über einem Loch steht. Ist der Startwert selbst eines, sagt es der Ausdruck dort:

```fuga finding=E-TYP-09@3 unfinished=2
(let [g 1
      n (prev _ g)]
  (not n))
```

```fuga finding=E-TYP-09@3 unfinished=1
(let [x (prev x _)]
  (if (not x)
    (+ x 1)
    2))
```

```fuga clean value=_ unfinished=1
(let [x (+ (prev x _) 1)] x)
```

Ebenso, wenn der Typ des Startwerts erst aus dem Loch folgt: Mit `[1]` dort hat er einen, nur kein `Bool` wird aus einer Summe. Was ohne das Loch offen bleibt, wie die Elemente von `[]`, bleibt es ([[TYPE-29]]):

```fuga clean value=_ unfinished=1
(let [n (prev n (sum _))]
  (+ n 1))
```

```fuga finding=E-TYP-09@2 unfinished=1
(let [n (prev n (sum _))]
  (if n 1 2))
```

```fuga finding=E-TYP-01@1 unfinished=1
(let [p (prev p (pair [] (sum _)))]
  1)
```

Ob im Startwert `a` eine `Float` steht, sagt vielleicht erst das Loch; dass eine Liste darin steht, sagt schon der Text. Eine Liste passt also in die Zelle, eine Zahl nicht:

```fuga clean value=_ unfinished=4
(let [a [1]
      w [2.0]
      b (prev w a)]
  (pair _ b))
```

```fuga finding=E-TYP-05@3 unfinished=4
(let [a [1]
      w 2
      b (prev w a)]
  (pair _ b))
```

Das geht auch weiter: Welchen Typ das `raise` hat, sagt die Summe, und deren Typ sagt das Loch:

```fuga clean value=_ unfinished=2
(+ (raise "x")
   (sum _))
```

```fuga finding=W-HINWEIS-30@1 value=_ unfinished=1
(let [n (prev n (+ (raise "x") (sum _)))]
  (+ n 1))
```

Ohne ein Loch sagt niemand mehr, was die Summe ist. Dann hat der Startwert keinen ganzen Typ ([[PREV-08]]), und das bleibt der einzige Befund, denn womit `true` nicht zusammenpasst, weiß der Prüfer nicht:

```fuga finding=E-TYP-01@2
(let [n true
      x (prev n (sum (raise "x")))]
  1)
```

In einem Ablauf kann ein Loch ein Warteschritt werden, auch hinter `let` oder `if`, und dann haben die Werte aller Schritte dessen Typ ([[STEP-17]]). Die Zahl hinter `:times` ist keiner:

```fuga clean value=_ unfinished=1
(sequence _
  (stay (raise "x")))
```

```fuga clean value=_ unfinished=2
(sequence
  (if _
      (stay (raise "x"))
      (stay (raise "y"))))
```

```fuga finding=E-TYP-01@3 unfinished=2
(sequence
  (repeat :times _
    (stay (raise "x") :for 0.05)))
```

Ruft jemand auf, was die Zelle hält, hat jeder Ausdruck im Loch einen Befund: eine Zahl `E-TYP-09` am Aufruf, eine Funktion `E-FUNKTION-02` ([[FN-27]]). Gemeldet wird der, den ein passender bekäme, und zum Aufruf passt nur eine Funktion:

```fuga finding=E-FUNKTION-02@1 unfinished=1
(let [x (prev x _)]
  (x 1))
```

```fuga finding=E-FUNKTION-02@1 unfinished=1
(let [x (prev x _)
      f (fn [g] (g 1))]
  (f x))
```

Schreibt ein `prev` eine Liste seiner eigenen Zelle hinein, passt sie zu keinem Startwert, und der Code ist der, den die Zelle hat ([[PREV-12]]):

```fuga finding=E-TYP-05@2 unfinished=2
(let [y (list
          (prev y _))]
  y)
```

Ebenso, wenn der Startwert der Parameter `a` ist und in die Zelle der `fn` selbst käme. Ein Gebrauch von `x` im Loch darunter könnte sagen, welchen Typ `a` hat, aber eine Funktion, die sich selbst nimmt, hat keinen:

```fuga finding=E-TYP-05@2 unfinished=4
(let [x (fn [a]
          (prev x
                a))
      y _]
  1)
```

Dasselbe gilt für den `:default` eines Controls ([[SRC-25]]):

```fuga clean open=holes unfinished=1
(Control c :default (sum _))
(+ (control c) 1)
```

Ob etwas auf der GPU liegt, ob es Events sind oder ein Pool, und ob ein Körper nur wirkt, sagt oft erst das Loch. Was drum herum steht, passt dann, wenn es mit einem Ausdruck dort passte:

```fuga clean value=0 unfinished=1
(readback (count _) 0)
```

```fuga clean value=false unfinished=1
(let [ps _]
  (changed? (readback (count ps) 0)))
```

```fuga clean value=[] unfinished=1
(let [m (mean _ :else 0.0)]
  (for-each [x (list Float)] (= m x)))
```

Eine Zahl ist `count` hier wie dort, und kein Text passt dazu:

```fuga finding=E-TYP-09@2 unfinished=1
(let [ps _]
  (+ "a" (count ps)))
```

Der Prüfer sieht einen Operator auch dort, wo ein `fn` ihn nur mit einem Loch ruft; der andere Aufruf bringt eine Textur:

```fuga clean value=_ size=3x1 unfinished=2
(let [f (fn [t k] (texel t k))
      g (fn [b] (let [m (f b (ivec2 0 0))] (generate (rel 1.0) (fn [p] (f _ p.px)))))]
  (g (generate (rel 1.0) (fn [p] p.uv.x))))
```

```fuga clean value=1 unfinished=2
(defop f [(es (Events Int))] -> (Events Int)
  (for-each [e _] (+ e 1)))
1
```

```fuga clean open=library unfinished=2
(defop f [(ps (Pool Int))] -> (Pool Int)
  (for-each [p _] (+ p 1)))
1
```

```fuga clean value=1 unfinished=2
(defop f [(xs (List Int))] -> (List Int)
  (for-each [x _] (+ x 1)))
1
```

```fuga finding=E-TYP-06@2 unfinished=2
(defop f [(xs (List Int))] -> Int
  (for-each [x _] (+ x 1)))
1
```

```fuga clean value=[1|2] unfinished=2
(let [xs [1 2]]
  (for-each [x xs] _)
  xs)
```

Steht im Körper kein Loch, wird aus ihm keine Wirkung mehr, auch wenn der Prüfer seinen Typ nicht kennt ([[EFFECT-05]]):

```fuga finding=E-PORT-03@2,E-TYP-08@2
(let [xs [1 2]]
  (for-each [x xs] (control c))
  xs)
```

```fuga clean open=library
(defop f [(es Quatsch)] -> (Events Int)
  (for-each [e es] (+ e 1)))
1
```

```fuga clean value=_ unfinished=1
(fold 0 (for-each [i _] 1) (fn [s x] (+ s x)))
```

Auch eine Liste fester Länge ([[COLL-66]]) kann im Loch stehen, und das `for-each` darüber behielte sie ([[COLL-67]]):

```fuga clean open=library unfinished=1
(let [xs _]
  (generate (px 2 1) (fn [p] (or-else (first xs) 0.0))))
```

```fuga clean open=library unfinished=1
(let [xs (for-each [x _] 1.0)]
  (generate (px 2 1) (fn [p] (or-else (first xs) 0.0))))
```

```fuga clean open=library
(let [_ [0.5 0.25]]
  (generate (px 2 1) (fn [p] (or-else (first xs) 0.0))))
```

```fuga clean open=library unfinished=1
(let [xs (for-each [x [1.0 2.0]  y _] x)]
  (generate (px 2 1) (fn [p] (or-else (first xs) 0.0))))
```

Oder eine `Seq`, und `filter` darüber gibt auch eine; an `append` steht keine ([[COLL-65]]):

```fuga clean open=library unfinished=1
(generate (px 2 1) (fn [p] (sum (filter _ (fn [x] (< 1.5 x))))))
```

```fuga finding=E-GPU-04@2 open=library unfinished=1
(let [xs (append _ [1.0])]
  (generate (px 2 1) (fn [p] (or-else (first xs) 0.0))))
```

`fill` gibt mit jeder Größe ein Raster; dazu steht auch hier nur der eine Befund ([[RASTER-82]]):

```fuga finding=E-GPU-04@1 open=library unfinished=1
(generate (px 2 1) (fn [p] (fill _ 1.0)))
```

Gibt der Körper einen Wert, ist das Ergebnis über jeder Sammlung eine Sammlung und nie `Unit`:

```fuga finding=E-TYP-06@2 unfinished=2
(defop f [] -> Unit
  (for-each [x _] 1))
1
```

```fuga clean value=_ unfinished=2
(AudioOut boxen)
(output boxen _)
```

```fuga finding=E-TYP-09@4 unfinished=2
(AudioOut boxen)
(let [a _]
  (output boxen a)
  (output boxen 0.5))
```

Eine Instanz gibt es, wenn eine zu dem passt, was um das Loch herum steht ([[IFACE-11]]):

```fuga clean value=_ unfinished=3
(definterface Zaehlen [t] (zaehlen [(a t)] -> Int))
(instance Zaehlen (List Int) (zaehlen [a] 2))
(zaehlen [_])
```

```fuga finding=E-TYP-12@3 unfinished=3
(definterface Zaehlen [t] (zaehlen [(a t)] -> Int))
(instance Zaehlen (List Int) (zaehlen [a] 2))
(zaehlen [[_]])
```

```fuga finding=E-TYP-12@4 unfinished=4
(definterface Zaehlen [t] (zaehlen [(a t)] -> Int))
(definterface Andere [t] (andere [(a t)] -> Int))
(instance Zaehlen (List Int) (zaehlen [a] 2))
(andere [_])
```

Welches eigene Rechenzeichen gilt ([[SIGN-05]]), hängt hier nicht am Loch: Neben `Int` und `Float` ist die 2 ein `Int` ([[NUM-08]]), und `b` ist ein `B`:

```fuga clean value=_ unfinished=5
(defrecord B (n Int))
(defop * [(k Int) (b B)] -> B b)
(defop * [(k Float) (b B)] -> Float 1.0)
(let [b (* 2 (B :n 2))]
  (+ _ b.n))
```

Neben `true` nimmt `+` sonst nichts, ein eigenes aber vielleicht einen eigenen Typ, und den darf das Loch haben:

```fuga clean value=_ unfinished=3
(defrecord Licht (hell Float))
(defop + [(l Licht) (an Bool)] -> Licht (if an l (Licht :hell 0.0)))
(+ _ true)
```

Im Loch kann ein Name stehen, den nichts sonst braucht. Dann legt vielleicht erst der Ausdruck dort seinen Typ fest, auch in einer Form, in die der Prüfer nicht hineinsieht ([[FIND-02]], [[FIND-10]]):

```fuga clean open=library
(let [xs []]
  (punkte _))
```

```fuga finding=E-TYP-01@1 open=library
(let [xs []]
  (punkte 1))
```

```fuga clean value=_ unfinished=2
(let [xs []]
  (_ 1))
```

Der Name, in dessen Wert das Loch selbst steht, zählt dabei nicht. Zwar könnte dort `(prev w 0)` stehen und den Typ von `w` festlegen; dann hätte ein Ausdruck aber in `(let [w …] w)` einen Befund weniger als allein ([[ZS-22]]):

```fuga finding=E-TYP-01@3 unfinished=2
(let [v 1
      w (let [x _]
          (raise "x"))]
  w)
```

Ein `prev` liest die Zelle seiner Bindung; ist sein Startwert ein Loch, ist es also immer noch, was `y` ist:

```fuga finding=E-TYP-09@3 unfinished=2
(let [y true
      x (prev y _)]
  (+ x 1))
```

Einen Typ mit einem Feld `farbe` nennt dieses Programm nicht; wer das Loch füllt, schreibt vielleicht erst den Record dazu:

```fuga clean value=_ unfinished=1
(let [p _]
  p.farbe)
```

Mit dem Typ eines Werts sind auch die seiner Felder bekannt. Das Loch darf hier sagen, was `x` ist, und das `prev` ist trotzdem falsch, denn `first` gibt eine `Option`, und die Zelle von `z` hält eine Zahl:

```fuga finding=E-TYP-05@4 unfinished=3
(let [z 1
      x (raise "x")
      y _]
  (prev z (first x.farbe)))
```

Umgekehrt sagt der Typ eines Felds nicht, wessen Feld es ist. Das Loch sieht `farbe`, aber nicht `licht`:

```fuga finding=E-TYP-01@2 unfinished=1
(let [z     _
      farbe (let [licht (raise "x")] licht.farbe)]
  1)
```

Ebenso im Texel eines Rasters ([[RASTER-08]]), in `with`, als Schlüssel einer Animation ([[ANIM-03]]) und als Eckpunkt ([[DRAW-17]]); auch eine Instanz bekommt der neue Typ vielleicht noch:

```fuga clean value=_ unfinished=1
(let [t (generate (vox 2 1 1) (fn [p] _))]
  t.hell)
```

```fuga clean value=_ unfinished=1
(let [k _]
  (with k :hell (None)))
```

```fuga clean value=_ unfinished=1
(anim _)
```

```fuga clean value=_ unfinished=1
(let [a _]
  (pair a.farbe (mesh [a])))
```

```fuga clean value=_ unfinished=1
(let [a _]
  (pair a.farbe (mix a a 0.5)))
```

```fuga clean value=_ unfinished=1
(let [a _]
  (pair (with a :n 1) (hash a)))
```

```fuga clean value=_ unfinished=1
(let [a _]
  (pair (with a :n 1) (mesh [a])))
```

In einem Operator, den jemand aufruft, und in einem GPU-Körper gilt dasselbe; dort könnte in das Loch auch ein `String`, aber eben auch ein `Int`:

```fuga clean value=_ unfinished=2
(defop f [(x Int)] -> Int
  (hash _))
(f 1)
```

```fuga clean open=library unfinished=1
(generate (px 2 1) (fn [p] (float (hash _))))
```

Was `+` hier gibt, ist nie ein `Bool`; das steht einmal da, wo der `Bool` verlangt ist, und nicht auch am `+`:

```fuga finding=E-TYP-09@2 unfinished=1
(let [t (+ (prev t _) 1)]
  (not t))
```

Eine Zahl ist auch ein neuer Record nicht:

```fuga finding=E-TYP-11@2 unfinished=1
(let [a _]
  (pair a.farbe (mod a 2)))
```

Ebenso ist ein Eckpunkt nie die Zahl, die `range` braucht, auch keiner von einem neuen Typ:

```fuga finding=E-ZEICHNEN-01@2 unfinished=1
(let [v _
      c (curve [v])]
  (range v))
```

Eine Liste hat keine Instanz von `Lerp`, was auch immer in ihr liegt. Auch hier steht nur ein Befund, denn mit `[(vec2 1.0 2.0)]` für `a` wäre die Kurve richtig:

```fuga finding=E-TYP-12@3 unfinished=1
(let [a _]
  (pair (curve a)
        (lerp a a 0.5)))
```

Eine Funktion vergleicht nichts ([[FN-27]]). Hier steht nur dieser eine Befund, denn mit einem `fn` für `g` käme kein zweiter dazu:

```fuga finding=E-FUNKTION-04@3 unfinished=1
(let [g _
      f (fn [a b c d] (+ a (+ b (+ c d))))]
  (not= f g))
```

Welchen Typ das Feld hat, ist dann offen, aber es ist einer:

```fuga finding=E-TYP-09@3 unfinished=1
(let [p _]
  (if (not p.farbe)
    (+ p.farbe 1)
    2))
```

```fuga clean value=_ unfinished=1
(let [p _]
  (if (not p.farbe)
    (+ p.breite 1)
    2))
```

```fuga finding=E-TYP-09@4 unfinished=2
(defrecord Punkt (x Float))
(let [p _
      ps [p (Punkt :x 1.0)]]
  (not p.x))
```

Was die Felder eines Parameters sind, sagt niemand, solange niemand den `fn` ruft, ob ein Loch darin steht oder nicht:

```fuga clean value=3 unfinished=1
(let [f (fn [p] (if (= (count p.x) _) (+ p.x 1) 2))] 3)
```

```fuga clean value=3
(let [f (fn [p] (if (= (count p.x) 1) (+ p.x 1) 2))] 3)
```

```fuga finding=E-TYP-09@1 unfinished=1,1
(let [f (fn [p] (if (= (count p.x) _) (+ p.x 1) 2))] (f _))
```

Ebenso kann `q` hier noch auf der CPU oder auf der GPU liegen ([[GPU-79]]). Der Körper sagt nur, dass es dort ein `Float` ist, und auch das erst mit der Größe. Eine Sammlung wird aber auf keiner der beiden Seiten daraus:

```fuga clean value=1.0 unfinished=1
(let [z (fn [q] (let [a (generate _ (fn [p] (if true q p.uv.x)))] q.x))] 1.0)
```

```fuga clean value=1.0
(let [z (fn [q] (let [a (generate (pixels 2 2) (fn [p] (if true q p.uv.x)))] q.x))] 1.0)
```

```fuga finding=E-TYP-07@1 unfinished=1
(let [z (fn [q] (let [a (generate _ (fn [p] (if true q p.uv.x)))] (fold 0 q (fn [a x] a))))] 1.0)
```

Ein `Float` auf der GPU passt, ein `Int` nicht:

```fuga clean value=1.0 unfinished=2
(defop w [(g (GpuValue Float))] -> Int 1)
(let [z (fn [q] (let [a (generate _ (fn [p] (if true q p.uv.x)))] (w q)))] 1.0)
```

```fuga finding=E-TYP-09@2 unfinished=2
(defop w [(g (GpuValue Int))] -> Int 1)
(let [z (fn [q] (let [a (generate _ (fn [p] (if true q p.uv.x)))] (w q)))] 1.0)
```

Ruft jemand den `fn`, ist `q` das, was der Aufruf gibt, und ein `Float` hat kein Feld:

```fuga finding=E-TYP-11@1 unfinished=1,1
(let [z (fn [q] (let [a (generate _ (fn [p] (if true q p.uv.x)))] q.x))] (z _))
```

`count` gibt eine Zahl, auf der CPU oder auf der GPU, und nie ein Bild:

```fuga finding=E-TYP-09@1 unfinished=1
(texel (count _) (ivec2 0 0))
```

```fuga finding=E-TYP-09@1 unfinished=1
(let [n (count _)] (texel n (ivec2 0 0)))
```

Was an einer Stelle herauskommt, die der Prüfer nicht kennt, gilt ihm wie ein Loch ([[FIND-03]], [[FIND-12]]):

```fuga finding=E-TYP-09@1 open=library
(+ (punkte 1) true)
```

```fuga finding=E-FORM-03@1,E-TYP-09@2
(defop f [x] -> Int 1)
(+ (f 1) true)
```

Was aber wie ein Loch gilt, weil sein Name oder sein Typ schon einen Befund hat, dazu sagt [[TYPE-36]] etwas anderes.

Von einem Typ, den nur die Bibliothek kennt, weiß das Modell nichts, und neben einem Wert davon meldet es auch nicht, was bei jedem Typ falsch wäre:

```fuga clean open=library
(OscIn tisch :port 9000 :out [(x Wolke :init 1)])
(+ (port tisch x) true)
```

Was daneben feststeht, meldet es. `ys` hat Elemente vom Typ `Int`, was immer dort herauskommt:

```fuga finding=E-TYP-09@3 open=library
(OscIn tisch :port 9000 :out [(x Wolke :init 1)])
(let [ys (for-each [y (port tisch x)] 1)]
  (or-else (first ys) true))
```
