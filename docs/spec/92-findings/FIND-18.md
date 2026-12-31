---
type: rule
id: FIND-18
title: "Was kein Inhalt eines Lochs heilt"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "Dieselben Stellen wie in [[FIND-17]]; `acts_in_main` in [[62-effects]]"
---
# FIND-18 Was kein Inhalt eines Lochs heilt

> Ein Fehler, den kein Inhalt des Lochs heilt, steht sofort da.

Der erste Satz der Antwort zu Karte 2 ([[ADR-0150]]); für die Befunde der Typen sagt es [[TYPE-35]]. Zu den Programmen aus [[FIND-17]] steht hier je eines, an dem das Loch nichts mehr ändert.

Ein `send` in der ersten Zeile wäre ein Ausgang von `main`, nicht von `b`:

```fuga finding=E-PORT-03@2 unfinished=1
_
(defisland a :tick 60 :in [(p Int :from b :init 0)] :out [(m Int :init 0)] (send p -> m))
(port a m)
```

Auch im Körper eines `defop` macht ein `send` keinen Ausgang von `main` ([[PORT-32]]), ebenso wenig der Operator, der am Kopf eines Aufrufs fehlt, auch als ganzer Schritt einer Kette ([[HOLE-03]]), oder die Zahl, die hinter `:depth` im Text stehen muss ([[STATE-31]]):

```fuga finding=E-PORT-03@2 unfinished=1
(defop f [(x Int)] -> Unit _)
(port main p :init 0)
```

```fuga finding=E-PORT-03@3 unfinished=2
(let [a (+ 1
           (_ 2))] (send a -> q))
(port main p :init 0)
```

```fuga finding=E-PORT-03@2 unfinished=1
(_ 2)
(port main p :init 0)
```

```fuga finding=E-PORT-03@2 unfinished=1
(|> 1 _)
(port main p :init 0)
```

```fuga finding=E-PORT-03@3 unfinished=1,2
(defop f [(x Int)] -> Unit _)
(send (_ 2) -> q)
(port main p :init 0)
```

```fuga finding=E-PORT-03@2 unfinished=1
(let [xs (history 1 :depth _)] (send (count xs) -> q))
(port main p :init 0)
```

Am Kopf eines Aufrufs steht auch kein `prev`, das einen späteren Namen lesen dürfte, und kein `readback` ([[LET-03]], [[CYCLE-01]]):

```fuga finding=E-NAME-01@1 unfinished=1
(let [h (_ m 0.5)
      m (+ 0.25 0.25)]
  h)
```

```fuga finding=E-KAUSAL-01@1 unfinished=1
(let [a (_ a 0)] a)
```

Ein Ausgang für ein Bild entsteht nur in einer `Venue` oder mit einem `NdiOut` ([[NDI-09]]), und der, den das Loch dort noch bringt, macht aus `q` keinen:

```fuga finding=E-PORT-04@2 unfinished=1
(do (send 1 -> q) _)
(output wand 0.5)
```

```fuga finding=E-PORT-04@3 open=holes unfinished=1
(Venue Foyer _)
(OscOut q :address "10.0.0.5" :port 53000)
(output q 0.5)
```

Ein `OscOut` nimmt keinen Ton, wie er auch heißt, und einen Namen, den schon eine andere Deklaration hat, kann es nicht bekommen ([[PORT-49]]):

```fuga finding=E-PORT-04@2 open=holes unfinished=1
(OscOut _ :address "10.0.0.5" :port 53000)
(output ton 0.5)
```

```fuga finding=E-PORT-04@3 open=holes unfinished=1
(AudioOut _)
(OscOut ton :address "10.0.0.5" :port 53000)
(output ton 0.5)
```

Was hinter `:read` auch steht, es kommt ein `Int` heraus oder Ereignisse mit einem, nie ein `Bool`; und `bpm` ist mit jedem `:range` ein `Int` oder ein `Float`:

```fuga finding=E-TYP-09@2 unfinished=2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(not (port a n :read _))
```

```fuga finding=E-TYP-09@2 open=holes unfinished=1
(Control bpm :default 120 :range _)
(not (control bpm))
```

```fuga finding=E-TYP-12@4 unfinished=4
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell String (hell [x] 1.0))
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(hell (port a n :read _))
```

Der Typ von `n` steht da, und `:latest` gibt eine Zahl, kein Ereignis:

```fuga finding=E-PORT-02@2 unfinished=2
(OscIn s :port 9000 :out [(n Float)])
(+ (port s n) _)
```

```fuga finding=E-TYP-07@2 unfinished=2
(AudioIn mic)
(+ (count (port mic level :read :latest)) _)
```

```fuga finding=E-TYP-09@3 unfinished=4
(AudioIn mic :channels 1)
(defisland k :tick 48000 :block 256 :out [(l Vec2 :init (vec2 0.0 0.0))]
  (send (port mic audio) -> l))
(+ _ (port k l))
```

Aus `mic` kommt mit einem Kanal ein `Float` und mit zweien ein `Stereo`, nie ein `Vec2`:

```fuga finding=E-TYP-09@3 open=signatures unfinished=1
(AudioIn mic :channels _)
(defisland k :tick 48000 :block 256 :out [(l Vec2 :init (vec2 0.0 0.0))]
  (send (port mic audio) -> l))
(port k l)
```

```fuga finding=E-DATEI-01@2 unfinished=3
(defrecord Gast (time Float) (nr Int))
(CsvLog log :file "gast.csv" :type Gast)
_
```

Welchen Namen der `Track` auch bekommt, er besteht aus einem `Clip`, und `track` liest keinen ([[LINE-28]]); in `stuck` kommt kein Teil dazu, und vor dem `Clip` macht einer ihm kein Ende ([[LINE-20]]):

```fuga finding=E-TIMELINE-02@3 open=holes unfinished=2
(Video a :file "a.mp4")
(Timeline stueck (Track _ (Clip a 0:00)))
(track stueck.licht (seconds 0.0))
```

```fuga finding=E-TIMELINE-02@2 open=holes unfinished=1
(Timeline stueck _)
(playhead stuck)
```

```fuga finding=E-TIMELINE-01@3 open=holes unfinished=2
(Video a :file "a.mp4")
(Timeline stueck (Track v _
  (Clip a 0:01 :fade-out 1.0)))
1
```

Ein `states`, das nicht allein im `let` steht, hat dort keinen Namen ([[STATES-22]]), und `state-time` nimmt nur einen:

```fuga finding=E-AUTOMAT-01@2 unfinished=1
(let [z (+ 1 _)]
  (state-time z))
```

```fuga finding=E-AUTOMAT-01@1 unfinished=1,1
(state-time _ _)
```

Auf der GPU:

```fuga finding=E-GPU-12@2 unfinished=1
(let [q (pool Float :capacity _ :domain :gpu)]
  (for-each [x q] (send x -> p)))
```

```fuga finding=E-ZUFALL-01@1 unfinished=1 size=2x1
(generate (rel 1.0) (fn [p] (+ (random) _)))
```

```fuga finding=E-FORM-03@2 unfinished=3
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 60 :in [(n Int :from a :farbe 3)] :out [(m Int :init 0)] (send 1 -> m))
_
```

```fuga finding=E-PORT-02@1 unfinished=2
(defisland w :tick 60 :out [(y Int :init 0)] (send (port main p) -> y))
_
(port w y)
```

```fuga finding=E-GPU-04@2 unfinished=2 size=2x1
(defop f [(p a)] -> (List Int) [1])
(generate _ f)
```

```fuga finding=E-GPU-04@3 unfinished=3 size=2x1
(definterface Hell [t] (hell [(x t)] -> Int))
(instance Hell Float (hell [x] (count [x])))
(generate (rel 1.0) (fn [p] (hell _)))
```

```fuga finding=E-GPU-04@2 unfinished=2 size=2x1
(let [xs (filter [0.5 1.0] (fn [x] (< 0.7 x)))]
  (generate (rel 1.0) (fn [p] (sum (for-each [x xs] _)))))
```

```fuga finding=E-SCHLEIFE-02@2 unfinished=2 size=2x1
(let [n 4]
  (generate (rel 1.0) (fn [p] (sum (for-each [k (range n)] _)))))
```

```fuga finding=E-SCHLEIFE-02@2 unfinished=2 size=2x1
(let [n 4]
  (generate (rel 1.0) (fn [p] (iterate 0.0 n (fn [x i] _)))))
```

```fuga finding=E-GROESSE-03@1 unfinished=1 size=2x1
(let [z (prev z (generate (rel 1.0) (fn [p] _)) :resize :halb)]
  z)
```

Ob der Wert, den ein GPU-Körper einer Funktion gibt, für sie auf der GPU liegt oder auf der CPU, lässt das Loch offen ([[GPU-79]]). Ein Raster ist er auf keiner von beiden, eine Sammlung auch nicht, und eine Zahl hat auf keiner ein Feld:

```fuga finding=E-TYP-09@2 unfinished=1 size=2x1
(let [z (fn [q] (sample q (vec2 0.5 0.5))) w _]
  (generate (rel 1.0) (fn [p] (z p.uv))))
```

```fuga finding=E-TYP-07@2 unfinished=1 size=2x1
(let [z (fn [q] (mean q :else 0.0)) w _]
  (generate (rel 1.0) (fn [p] (z p.uv.x))))
```

```fuga finding=E-TYP-11@1 unfinished=1 size=2x1
(let [z (fn [q] q.x) w _]
  (generate (rel 1.0) (fn [p] (z p.uv.x))))
```

Dass `str` keinen Wert der GPU nimmt, steht hier nicht da, denn auf der CPU nimmt es ihn; ein Text kommt so oder so in keinen GPU-Körper ([[GPU-41]]):

```fuga finding=E-GPU-04@3,E-TYP-07@3 unfinished=2 size=2x1
(let [z (fn [q] (let [a (mean q :else 0.0) b (str q)] 1.0))
      w _]
  (generate (rel 1.0) (fn [p] (z p.uv.x))))
```

Ruft niemand den `fn`, weiß der Prüfer auch ohne ein Loch nicht, welche Felder sein Parameter hat, und meldet nichts ([[GPU-28]]); ein Loch, das nichts damit zu tun hat, ändert das nicht:

```fuga clean value=1.0 unfinished=2 size=2x1
(let [z (fn [q] (let [a (generate (rel 1.0) (fn [p] (if true q p.uv.x)))] q.x))
      w _]
  1.0)
```

Was darin ein GPU-Körper einer Funktion gibt, ist trotzdem ein Wert:

```fuga finding=E-TYP-09@2 unfinished=3 size=2x1
(let [z (fn [q] (sample q (vec2 0.5 0.5)))
      y (fn [u] (generate (rel 1.0) (fn [p] (z p.uv))))
      w _]
  1.0)
```

Was im selben GPU-Körper steht, ruft `summe` nicht, denn dort gibt es kein `generate`:

```fuga finding=E-GPU-04@2 unfinished=2 size=2x1
(defop summe [(xs (List Float))] -> (GpuValue Float)
  (mean (generate (rel 1.0) (fn [p] (+ (sum xs) _))) :else 0.0))
1
```

Mit einem Argument kann `(_ quellen)` nicht `bounded` werden, denn das braucht zwei:

```fuga finding=E-GPU-04@2 unfinished=2 size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (fold 0.0 (_ quellen) (fn [a q] (+ a q))))))
```

`+` nimmt nie den Namen eines Typs, und tiefer im Argument eines Lochs am Kopf hilft es auch nicht:

```fuga finding=E-AUFRUF-02@2 unfinished=2
(defrecord Punkt (x Float))
(+ _ Punkt)
```

```fuga finding=E-AUFRUF-02@1 unfinished=1
(_ (+ 1 None))
```

Auch ein Feld eines Felds hat nur einen Typ, was `h` auch ist: Eine Bedingung ist keine Zahl.

```fuga finding=E-TYP-09@2 unfinished=1
(let [h _]
  (+ (if h.a.b 1 2) h.a.b))
```

Hier nennt der GPU-Körper den Text selbst, und dafür ist die Instanz die für `String`:

```fuga finding=E-GPU-04@5 unfinished=5
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell String (hell [x] (if (= x "a") 1.0 0.0)))
(instance Hell Float (hell [x] x))
(defop je [(x s)] -> Float :where [(Hell s)] (hell x))
(generate _ (fn [p] (je "a")))
```

Ein Hinweis, den es auch mit dem gefüllten Loch gäbe, steht ebenso da:

```fuga finding=W-HINWEIS-02@3 unfinished=1
(let [n (+ (prev n _) 1)]
  (+ (prev n 0)
     (prev n 1)))
```

```fuga finding=W-HINWEIS-02@2 unfinished=1
(let [n (+ (prev n (+ _ 1)) 1)]
  (prev n (+ 2 3)))
```

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@3 unfinished=1,2
(let [n (+ (prev n (+ _ 1)) 1)]
  (+ (prev n (- _ 1))
     (prev n 2)))
```

```fuga finding=W-HINWEIS-02@2 unfinished=1,2
(let [n (+ (prev n (+ _ 1)) 1)]
  (prev n (- _ 1)))
```

```fuga finding=W-HINWEIS-01@1 unfinished=1
(for-each [x [1 _] :key x]
  (+ x 1))
```

```fuga finding=W-ZUSTAND-02@2 unfinished=1
(let [ps (append (filter [1] (fn [x] _)) [1])]
  (for-each [p ps] (entered?)))
```

```fuga finding=W-HINWEIS-13@3 unfinished=3
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (every-when (= (mod (let [s (+ (prev s 0) _)] s) 2) 0) t)))
```

```fuga finding=W-HINWEIS-03@3 unfinished=2
(defop weiter [(h (Fn [] Bool))] -> Int
  (if true (if (h) _ 1) 0))
(weiter (fn [] (entered?)))
```

```fuga finding=W-HINWEIS-01@2 unfinished=1
(defop g [(x Int)] -> Int _)
(for-each [x [1 2] :key x] (+ x 1))
```

`paare` gilt nur in seinem `let`, und das Loch in seinem eigenen Körper ruft es von keiner anderen Stelle aus:

```fuga finding=W-HINWEIS-01@1 unfinished=1
(+ _ (let [paare (fn [k] (count (for-each [x [1 2] :key x] [x k])))]
       (fold 0 [1 2] (fn [a x] (+ a (paare x))))))
```

```fuga finding=W-HINWEIS-01@1 value=_ unfinished=3
(+ (let [f (fn [a k] (+ a (count (for-each [x [1 2] :key x] [x k]))))]
     (fold 0 [1 2] f))
   _)
```

```fuga finding=W-HINWEIS-01@1 unfinished=1
(defop paare [(k Int)] -> Int (+ _ (count (for-each [x [1 2] :key x] [x k]))))
(fold 0 [1 2] (fn [a x] (+ a (paare x))))
```

Auch über einen anderen Operator oder eine Methode führt kein Weg aus dem Körper, in dem das Loch steht, zu seinem ersten Aufruf:

```fuga finding=W-HINWEIS-01@2 unfinished=2
(definterface T [t] (paare [(x t)] -> Int))
(instance T Int (paare [n] (count (for-each [y [_ 2] :key y] [y n]))))
(instance T Float (paare [x] 1))
(defop je [(x s)] -> Int :where [(T s)] (paare x))
(fold 0 [1 2] (fn [a x] (+ a (+ (je 0.5) (je x)))))
```

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1 value=1.0 unfinished=1
(defop f [(x Float)] -> Float (+ _ (sum [x (seconds now)])))
(defop g [(x Float)] -> Float (f x))
1.0
```

Wo der Inhalt des Lochs selbst nur in einer Schleife rechnet, bleibt auch nach seinem Aufruf nichts stehen ([[INCR-21]]):

```fuga finding=W-HINWEIS-01@1 unfinished=2
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(fold 0 [1 2] (fn [a y] (+ a (paare _))))
```

```fuga finding=W-HINWEIS-01@1 unfinished=2
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(defop auch [] -> Int _)
(fold 0 [1 2] (fn [a y] (+ (auch) (paare y))))
```

```fuga finding=W-HINWEIS-05@1 unfinished=1
(for-each [x (list 7 _) y [1 2 3]]
  (+ x y))
```

```fuga finding=W-HINWEIS-05@1 unfinished=1
(for-each [x (list _) y [1 2]]
  (+ x y))
```

```fuga finding=W-HINWEIS-05@1 unfinished=1
(for-each [x [_] y [1 2]]
  (+ x y))
```

Zwei der drei Zweige sind schon verschieden groß, und `+` braucht jedes Argument:

```fuga finding=W-HINWEIS-30@2 unfinished=6 size=2x1 effects=2x1[1.5;1.5]->main
(defenum W (A) (B) (C))
(output main (+ (fill (rel 1.0) 0.5)
                (match (A)
                  ((A) (fill (pixels 2 1) 1.0))
                  ((B) (fill (rel 1.0) 1.0))
                  ((C) (fill _ 1.0)))))
```

Eine Größe in Pixeln und `(rel 1.0)` sind nie dieselbe, was `n` auch ist ([[FAIL-37]]):

```fuga finding=W-HINWEIS-30@2 unfinished=1 size=2x1
(let [n (+ _ 1)]
  (output main (+ (fill (rel 1.0) 0.5) (fill (pixels n 1) 1.0))))
```

```fuga finding=W-HINWEIS-30@2 unfinished=1 size=2x1
(let [b (prev b (fill (pixels _ 1) 1.0))]
  (output main (+ (fill (rel 1.0) 0.5) b)))
```

```fuga finding=W-HINWEIS-30@1 unfinished=1 size=2x1
(output main (+ (fill (rel 1.0) _)
                (if (< 1 2) (fill (pixels 2 1) 1.0) (fill (pixels 2 1) 2.0))))
```

```fuga finding=W-HINWEIS-30@1 unfinished=1
(let [y (+ (at! [1] 1) _)]
  (prev y 0))
```
