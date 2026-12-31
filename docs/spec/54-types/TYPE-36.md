---
type: rule
id: TYPE-36
title: "Kein zweiter Befund an einem ersten"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`of_name`, `give_up` und `still_open` in [[54-types]]: Was einen Befund hat und wie ein Loch gilt, hat den Typ `ANY`, der zu jedem passt; `healed_by_a_name` in [[90-program]]: was an einem Namen mit zwei Definitionen hängt, zeigt jede Reparatur, auch an einem, den zwei `use` bringen (`brought_by_one` in [[70-modules]])"
---
# TYPE-36 Kein zweiter Befund an einem ersten

> Gilt etwas wie ein Loch, weil sein Name oder sein Typ schon einen Befund hat, bekommt nichts, was davon abhängt, einen zweiten.

Satz N11 ([[ADR-0150]]). Er hält fest, was die Beispiele zu [[TYPE-20]], [[TYPE-23]], [[TYPE-30]], [[TYPE-31]] und [[TYPE-33]] zeigen: Dort ist der Fehler schon gemeldet, und was daneben noch falsch aussieht, kann von ihm kommen. An einem Loch `_` hat das Programm noch keinen Fehler; dort gilt [[TYPE-35]]. Hier wären beide Programme mit `_` an der Stelle von `b` und von `(filter 1 …)` ein `E-TYP-09` mehr:

```fuga finding=E-NAME-01@1
(let [a b
      b 1]
  (+ a true))
```

```fuga finding=E-TYP-07@1
(let [b (filter 1 (fn [x] true))]
  (if (not b)
    (+ b 1)
    2))
```

Auch ob die Zahl hier ein `Int` ist und damit zu groß, hängt daran, was `k` ist:

```fuga finding=E-KAUSAL-01@1
(let [k (+ k 3000000000)] k)
```

Welches `f` gemeint ist, zeigt erst die Reparatur:

```fuga finding=E-NAME-02@2
(defop f [(x Int)] -> Int 1)
(defop f [(x Int)] -> Float 1.0)
(+ (f 1) true)
```

Hier ist `k` für `not` ein `Bool` und für `*` eine Zahl. Ob `iterate` dann einen Wert oder ein Raster gibt, hängt daran, und dass es offen bleibt, ist kein `E-TYP-01`:

```fuga finding=E-TYP-09@2
(let [f (fn [k]
          (pair (not k)
                (iterate k 3 (fn [x i] (* x 0.5)))))]
  (f 1))
```

```fuga finding=E-TYP-09@2
(let [f (fn [k]
          (pair (not k)
                (iterate-all k 3 (fn [x i] (* x 0.5)))))]
  (f true))
```

Das gilt auch, wo ein weiterer Name dazwischen steht:

```fuga finding=E-TYP-09@2
(let [f (fn [k]
          (pair (not k)
                (iterate k 3 (fn [x i] (* x 0.5)))))
      g f]
  (g 1))
```

Was nicht davon abhängt, bekommt seinen Befund:

```fuga finding=E-TYP-07@1,E-TYP-09@2
(let [b (filter 1 (fn [x] true))]
  (not 1))
```

```fuga finding=E-NAME-07@1,E-NAME-02@2,E-TYP-09@3
(defop a [] -> Int (+ 1 (x/nix 1)))
(defop a [] -> Int 1)
(+ 1 true)
```

```fuga finding=E-MODUL-01@1,E-NAME-02@3
(use nirgends)
(defop a [] -> Int 1)
(defop a [] -> Int 2)
(a)
```

Auch wohin ein Argument geht, hängt daran, welches `f` gemeint ist. In nur einer der beiden Definitionen ist die `Seq` ein Fehler ([[COLL-65]]):

```fuga finding=E-NAME-02@2
(defop f [(xs (List Int))] -> (List Int) (append xs [1]))
(defop f [(xs (List Int))] -> Int (count xs))
(f (range 2))
```

```fuga finding=E-NAME-02@2
(defop f [(xs (List Int))] -> (List Int) (append xs [1]))
(defop f [(xs (List Int))] -> Int (count xs))
(let [g f] (g (range 2)))
```

Ebenso, wenn die andere Definition gar kein Argument nimmt; welche der beiden zuerst steht, ist gleich:

```fuga finding=E-NAME-02@2
(defop f [(xs (List Int))] -> (List Int) (append xs [1]))
(defop f [] -> Int 1)
(f (range 2))
```

Ob an einem Port ein `:init` steht ([[PORT-07]]), hängt daran, welche Island gemeint ist, auch wenn es hier beiden fehlt:

```fuga finding=E-NAME-02@2
(defisland welt :tick 60 :out [(z Float)] (send 1.0 -> z))
(defisland welt :tick 120 :out [(z Float)] (send 2.0 -> z))
(port welt z)
```

Ob `F` schon ein `Eq` hat ([[IFACE-05]]), hängt an `K`:

```fuga finding=E-NAME-02@2
(defrecord K (n Float))
(defrecord K (n Int))
(defenum F (A K) (B))
(derive Eq F)
```

Schreibt das Programm die Instanz zweimal, ist die zweite falsch, welches `K` auch bleibt:

```fuga finding=E-NAME-02@2,E-TYP-14@5
(defrecord K (n Int))
(defrecord K (n Int))
(defrecord F (a K))
(derive Eq F)
(derive Eq F)
```

Ein Befund, den die Reparatur wegnimmt, hängt am Namen. Hier gibt jedes der beiden `w` dem `fn` eine `Seq`, und neben ihr darf `(range 2)` stehen ([[GPU-41]]):

```fuga finding=E-NAME-02@2
(defop w [(f (Fn [(List Int)] (Volume Int)))] -> (Volume Int) (f (range 3)))
(defop w [(f (Fn [(List Int)] (Volume Int)))] -> (Volume Int) (f (range 2)))
(w (fn [xs] (generate (vox 2 1 1) (fn [p] (sum (if true xs (range 2)))))))
```

Ebenso bei drei Definitionen eines Namens. In zweien der drei `f` ist die `Seq` ein Fehler, im dritten nicht:

```fuga finding=E-NAME-02@2,E-NAME-02@3
(defop f [(xs (List Int))] -> (List Int) (append xs [1]))
(defop f [(xs (List Int))] -> (List Int) (append xs [2]))
(defop f [(xs (List Int))] -> Int (count xs))
(f (range 2))
```

Und bei drei Records eines Namens. Dass `F` schon ein `Eq` hat, sagt der Prüfer mit nur einem `K` nicht, mit zweien noch:

```fuga finding=E-NAME-02@2,E-NAME-02@3
(defrecord K (n Int))
(defrecord K (n Int))
(defrecord K (n Int))
(defenum F (A K) (B))
(derive Eq F)
```

Ebenso ein Name, den zwei `use` bringen ([[MOD-12]]). Welches der beiden `seil` hier gemeint ist, zeigt erst die Reparatur; was in seinem Argument steht, hängt nicht daran:

```fuga finding=E-NAME-06@3,E-TYP-09@4
(module haupt)
(use a b)
(sin (seil 1.0
           (+ 1 true)))
;; ---
(module a)
(defop seil [(x Float)] -> String "a")
;; ---
(module b)
(defop seil [(x Float)] -> Float x)
```

Und ein Typ. Nur das `K` aus `c` hat ein Feld `x`, das `sin` nimmt:

```fuga finding=E-NAME-06@3,E-NAME-06@5
(module haupt)
(use a b c)
(defop f [(p K)] -> Float
  (sin p.x))
(f (K :x 1.0))
;; ---
(module a)
(defrecord K (x String))
;; ---
(module b)
(defrecord K (x Bool))
;; ---
(module c)
(defrecord K (x Float))
```

Bleibt nur eines der drei `a`, gibt nur eine Island an `boxen` ([[PORT-46]]):

```fuga finding=E-NAME-02@3,E-NAME-02@4
(AudioOut boxen :channels 1)
(defisland a :tick 48000 :block 256 :out [(l Float :to boxen)] (send 0.0 -> l))
(defisland a :tick 48000 :block 256 :out [(l Float :to boxen)] (send 0.5 -> l))
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```
