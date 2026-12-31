---
type: rule
id: FIND-17
title: "Was ein Loch noch heilen kann"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "Für die Typen `hole` und `settle` ([[TYPE-35]]), wo eine Angabe im Text stehen muss `unwritten` ([[HOLE-05]]). Sonst jede Regel für sich: `output_there`, `type_read`, `takes_any` und `venue_unfinished` in [[61-ports]], `healed_by_a_hole` in [[90-program]], `still_named` in [[LINE-28]], `still_states` in [[STATES-22]], `starts_empty` in [[PORT-07]], `pool_kinds` und `from_a_hole` in [[64-collections]], `bounded_lists`, `one_way`, `not_known`, `alternatives`, `may_put_there`, `only_holes` und `typed_from_beside` in [[66-gpu]], `taken_as_written` in [[54-types]], `audio_type` in [[86-devices]], `not_chosen`, `only_written` und `naming_holes` in [[52-defop]], `size_lacks` in [[67-rasters]], `size_shown`, `givens` und `failing` in [[88-failure]], `stands_in` in [[INCR-18]]"
---
# FIND-17 Was ein Loch noch heilen kann

> Was das Loch noch heilen kann, wird nicht gemeldet.

Der zweite Satz der Antwort zu Karte 2 („Die, die auf jeden Fall bleiben“, [[ADR-0150]]). [[TYPE-35]] sagt es für die Befunde der Typen; dieser Satz gilt für alle. In ein Loch passt jeder Ausdruck, der dort stehen darf, am Kopf eines Aufrufs jeder Operator, auch einer, den das Programm erst noch definiert, aber keine Form, also auch nicht `prev` und `readback` ([[HOLE-03]]). Was auch dann falsch bleibt, meldet der Prüfer ([[FIND-18]]).

In der ersten Zeile kann noch `(send 1 -> p)` stehen. Bis dahin gibt es den Ausgang nicht, und wer ihn liest, bekommt seinen Startwert:

```fuga clean value=0,0 unfinished=1
_
(port main p :init 0)
```

```fuga clean value=0,0 unfinished=1
_
(defisland a :tick 60 :in [(p Int :from main :init 0)] :out [(m Int :init 0)] (send p -> m))
(port a m)
```

```fuga clean value=0,0 unfinished=1
(let [a 1] _)
(port main p :init 0)
```

Steht dort `(send 0.5 -> p)`, ist `p` ein `Float`, und mit ihm die `1` am Leser. Das Modell hält an, statt sie für einen `Int` zu nehmen:

```fuga clean open=signatures unfinished=1
_
(* 0.5 (port main p :init 1))
```

Umgekehrt kann dort noch einer lesen, was ein `send` schickt, und damit sagen, wovon die Liste eine ist ([[PORT-34]]):

```fuga clean value=_ effects=[]->p unfinished=2
(send [] -> p)
(+ 1 _)
```

```fuga finding=E-TYP-01@1 unfinished=1
(+ (count []) _)
```

Was eine Zahl im Text ist, sagt aber kein Leser. Auch ein Halt bleibt stehen:

```fuga finding=E-TYP-12@1 unfinished=2
(send (mix 1 2 0.5) -> p)
(send _ -> q)
```

```fuga clean open=signatures unfinished=3
(send 1 -> p)
(send (+ 1.0 (port main p :init 1.0)) -> q)
(send _ -> r)
```

Wo nur eine Zahl im Text stehen darf und am Kopf eines Aufrufs liest niemand etwas ([[HOLE-03]]):

```fuga finding=E-TYP-01@1 unfinished=2
(send [] -> p)
(let [xs (history 1 :depth _)] 1)
```

```fuga finding=E-TYP-01@1 unfinished=2
(send [] -> p)
(_ 2)
```

Ein Eingang ohne `:from` liest, was die Show schickt ([[SRC-08]]); mit dem Loch in `main` hat er nichts zu tun:

```fuga clean value=0,0 unfinished=2
(defisland w :tick 60 :in [(p Int :init 0)] :out [(y Int :init 0)] (send p -> y))
_
(port w y)
```

Ebenso kann dort ein `(output main a)` stehen. Wo niemand eine Größe nennt, hat `main` damit die seines Geräts, und ein `(rel 1.0)` ist richtig ([[RASTER-16]]); das zeigt [[67-rasters]].

Ein Loch in einer Deklaration kann der Typ `(Events Int)` werden, und dann braucht `n` keinen Startwert ([[PORT-07]]):

```fuga clean open=holes unfinished=1
(OscIn s :port 9000 :out [(n _)])
(count (port s n))
```

In einer `Venue` kann das Loch noch der Ausgang `wand` werden ([[PORT-49]], [[DEVICE-49]]):

```fuga clean open=holes unfinished=1
(Venue Foyer _)
(output wand 0.5)
```

```fuga clean open=holes unfinished=1
(Venue Foyer _)
(ok? wand)
```

Hinter `:read` kann `:all` stehen, und dann kommen Ereignisse heraus, keine Zahl; ebenso `:latest`, und dann ist es eine:

```fuga clean value=_,_ unfinished=2
(AudioIn mic)
(count (port mic level :read _))
```

```fuga clean value=_,_ unfinished=2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(+ (port a n :read _) 1)
```

Ebenso, wo der Ausgang noch keinen Namen hat:

```fuga clean open=holes unfinished=1
(Venue Foyer (Output _ :display 1))
(output wand 0.5)
```

So kann auch jedes Gerät, jede Quelle und jedes `Control` ohne Namen noch heißen, wie das Programm eines nennt ([[PORT-49]], [[PORT-19]], [[DEVICE-49]], [[SRC-23]]):

```fuga clean open=holes unfinished=1
(AudioOut _)
(defisland quelle :tick 48000 :block 256 (output ton 0.5))
```

```fuga clean open=holes unfinished=1
(DmxOut _ :universe 1 :in [(wand Color :at 1)])
(output licht.wand (rgb 1.0 0.5 0.2))
```

```fuga clean open=holes unfinished=1
(OscIn _ :port 9000 :out [(x Float :init 0.0)])
[(port s x) (if (ok? s) 1.0 0.0)]
```

```fuga clean open=holes unfinished=1
(Control _ :default 1)
(Control breit :default 2)
(+ (control breit) (control hoch))
```

In einer `Timeline` kann das Loch noch die Spur `licht` oder der `Marker` `sturm` werden, und ein `Track` ohne Namen noch `licht` heißen ([[LINE-28]]). Hinter dem `Clip` kann noch einer stehen, und dann hat der erste ein Ende ([[LINE-20]]):

```fuga clean open=holes unfinished=1
(Timeline stueck _)
[(track stueck.licht (seconds 0.0)) (if (passed? stueck.sturm (seconds 0.0)) 1.0 0.0)]
```

```fuga clean open=holes unfinished=1
(Timeline stueck (Track _ (Key 0:00 0.0)))
(track stueck.licht (seconds 0.0))
```

```fuga clean open=holes unfinished=2
(Video a :file "a.mp4")
(Timeline stueck (Track v (Clip a 0:01 :fade-out 1.0) _))
1
```

Zwei, die noch keinen Namen haben, können verschieden heißen ([[LINE-02]]):

```fuga clean open=holes unfinished=2,3
(Timeline stueck
  (Track _ (Key 0:00 0.0))
  (Marker _ 0:01))
1
```

Hinter `:font` kann noch der Name einer `Font` stehen ([[LETTER-06]]):

```fuga clean open=library unfinished=1
(layout "a" :font _)
```

Statt des Lochs kann `z` stehen, und im `let` noch ein `states` ([[STATES-22]]):

```fuga clean value=_ unfinished=3
(defenum Z (A) (B))
(let [z (states (A) ((A) (to (B) :after 1.0)))]
  (state-time _))
```

```fuga clean value=_ unfinished=1
(let [z _]
  (state-time z))
```

Mit einem Kanal kommt aus `mic` ein `Float`, mit zweien ein `Stereo` ([[DEVICE-20]]):

```fuga clean open=signatures unfinished=1
(AudioIn mic :channels _)
(defisland k :tick 48000 :block 256 :out [(l Float :init 0.0)]
  (send (port mic audio) -> l))
(port k l)
```

```fuga clean open=signatures unfinished=1
(AudioIn mic :channels _)
(defisland k :tick 48000 :block 256 :out [(l Stereo :init (stereo 0.0 0.0))]
  (send (port mic audio) -> l))
(port k l)
```

In `main` legt `pan` einen Ton, und auch ein `raise` ist dort einer ([[STEREO-47]], [[FAIL-16]]). Im Sample-Takt ist es ein Sample:

```fuga clean value=_ unfinished=1
(pan _ 0.5)
```

```fuga clean value=_
(pan (raise "x") 0.5)
```

```fuga finding=W-HINWEIS-30@2 value=0.0
(defisland k :tick 48000 :block 256 :out [(l Float :init 0.0)]
  (let [x (pan (raise "x") 0.5)] (send x.left -> l)))
(port k l)
```

Mit `[60.0 180.0]` hinter `:range` ist `bpm` ein `Float` ([[SRC-10]]):

```fuga clean open=holes unfinished=1
(Control bpm :default 120 :range _)
(* (control bpm) 0.5)
```

```fuga clean open=holes unfinished=3
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] 1.0))
(Control bpm :default 120 :range _)
(hell (control bpm))
```

Steht hinter `:time` ein `false`, ist ein Record mit einem Feld `time` richtig ([[FILE-80]]):

```fuga clean open=holes unfinished=2
(defrecord Gast (time Float) (nr Int))
(CsvLog log :file "gast.csv" :type Gast :time _)
1
```

Hinter `:domain` kann `:cpu` stehen, und dort darf ein `for-each` senden:

```fuga clean value=_,_ unfinished=1
(let [q (pool Float :capacity 2 :domain _)]
  (for-each [x q] (send x -> p)))
```

Ebenso `:gpu`, und dann gibt `sum` einen Wert der GPU, den `readback` holt, auch wo ein `fn` den Pool bekommt:

```fuga clean value=0.0,0.0 unfinished=2
(let [f (fn [q] (sum q))]
  (readback (f (pool Float :capacity 2 :domain _)) 0.0))
```

Auf der GPU ebenso: Das erste Loch kann `p.px` werden, das zweite `(range 4)`, die beiden nächsten `4` und das letzte `:nearest`:

```fuga clean value=_ unfinished=1 size=2x1
(generate (rel 1.0) (fn [p] (random _)))
```

```fuga clean value=_ unfinished=1 size=2x1
(generate (rel 1.0) (fn [p] (sum (for-each [x _] 1.0))))
```

```fuga clean value=_ unfinished=1 size=2x1
(generate (rel 1.0) (fn [p] (sum (for-each [k (range _)] 0.5))))
```

```fuga clean value=_ unfinished=1 size=2x1
(generate (rel 1.0) (fn [p] (iterate 0.0 _ (fn [x i] (+ x 1.0)))))
```

```fuga clean value=_ unfinished=1 size=2x1
(let [z (prev z (generate (rel 1.0) (fn [p] p.uv.x)) :resize _)]
  z)
```

In der Liste kann noch ein Raster liegen ([[RASTER-73]]), und statt des Lochs kann `:replace` stehen ([[LAYER-04]]):

```fuga clean value=_ unfinished=1 size=2x1
(let [s (prev s (list _) :resize :nearest)]
  s)
```

```fuga clean value=_ unfinished=1 size=2x1
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend (if (= 1 1) _ :replace) :fragment (fn [f i] 3))
```

Was `p` ist, sagt die Größe, und mit ihr liegt fest, was `eins` und `+` bekommen:

```fuga clean value=_ unfinished=2 size=2x1
(defop eins [(x t)] -> Float 1.0)
(generate _ (fn [p] (+ (eins p.px) p.uv.x)))
```

Wer `summe` einmal ruft, kann ihr eine `Seq` geben, etwa `(summe (bounded [1.0 2.0] 2))` ([[GPU-41]]):

```fuga clean value=_ unfinished=3 size=2x1
(defop summe [(xs (List Float))] -> (GpuValue Float)
  (mean (generate (rel 1.0) (fn [p] (sum xs))) :else 0.0))
_
```

Ebenso eine Funktion, die ein Operator als Parameter bekommt; im Loch kann `(f xs)` stehen, auch wo er sie weitergibt:

```fuga clean value=_ unfinished=1
(defop aussen [(f (Fn [(List Int)] Int)) (xs (List Int))] -> Int _)
(let [w (range 2)]
  (generate (vox 2 1 1) (fn [p] (aussen (fn [q] (sum q)) w))))
```

```fuga clean value=_ unfinished=1
(defop innen [(f (Fn [(List Int)] Int)) (xs (List Int))] -> Int _)
(defop aussen [(f (Fn [(List Int)] Int)) (xs (List Int))] -> Int (innen f xs))
(let [w (range 2)]
  (generate (vox 2 1 1) (fn [p] (aussen (fn [q] (sum q)) w))))
```

```fuga finding=E-GPU-04@3 unfinished=4
(defop aussen [(f (Fn [(List Int)] Int)) (xs (List Int))] -> Int 1)
(let [w (range 2)]
  (generate (vox 2 1 1) (fn [p] (+ (aussen (fn [q] (sum q)) w)
                                   _))))
```

Hat die Funktion dort einen Namen, kann das Loch sie selbst rufen, etwa mit `(h (range 2))`:

```fuga clean value=_ unfinished=3
(defop aussen [(f (Fn [(List Int)] Int)) (n Int)] -> Int n)
(generate (vox 2 1 1) (fn [p] (let [h (fn [q] (sum q))] (+ (aussen h 1)
                                                           _))))
```

```fuga clean value=2x1x1[2;2]
(defop aussen [(f (Fn [(List Int)] Int)) (n Int)] -> Int n)
(generate (vox 2 1 1) (fn [p] (let [h (fn [q] (sum q))] (+ (aussen h 1)
                                                           (h (range 2))))))
```

Um das `fn` für `generate` kann ein `let` stehen, auch in einer Funktion, die es gibt. Was der `let` bindet, rechnet die CPU, wenn im Loch ein `fn` steht:

```fuga clean value=_ unfinished=2
(generate (pixels 2 1) (let [xs (append [1.0] [2.0]) k (sum xs)]
  _))
```

```fuga clean value=2x1[3.0;3.0]
(generate (pixels 2 1) (let [xs (append [1.0] [2.0]) k (sum xs)]
  (fn [p] k)))
```

```fuga clean value=_ unfinished=2
(generate (pixels 2 1) (let [xs (append [1.0] [2.0]) k (sum xs)
                             f _]
  (f k)))
```

```fuga clean value=_ unfinished=2
(let [mk (fn [n] (let [xs (append [1.0] [2.0]) k (sum xs)]
    _))]
  (generate (pixels 2 1) (mk 1)))
```

Am Kopf eines Aufrufs kann `bounded` stehen, und dann ist die Liste im GPU-Körper richtig ([[GPU-42]]):

```fuga clean value=_ unfinished=2 size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))]
  (generate (rel 1.0) (fn [p] (fold 0.0 (_ quellen 8) (fn [a q] (+ a q))))))
```

Oder `generate`, und dann rechnet der `fn` je Texel ([[GPU-79]]):

```fuga clean value=_ unfinished=2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (_ (rel 1.0) (fn [p] (if (< (texel a p.px) 0.5) 1.0 2.0))))
```

```fuga clean value=0.5 unfinished=2 size=2x1
(let [f (fn [m r]
          (let [a (_ (rel 1.0) (fn [p] (if true m (texel r p.px))))] m))]
  (f 0.5 (fill (rel 1.0) 0.5)))
```

Oder ein Operator des Programms, der seine Funktion im GPU-Körper ruft, wie `zeichne` in [[GPU-80]]; dort ist `(count ps)` ein `Int` wie die 0:

```fuga clean value=_ unfinished=2
(let [ps (pool Int :capacity 2)]
  (_ (fn [x] (if x (count ps) 0))))
```

Ebenso, was ein Aufruf mit einem Loch vorn gibt; hier kann `z` ein solcher Operator sein:

```fuga clean value=_ unfinished=1
(let [z  (_ true)
      ps (pool Int :capacity 2)]
  (z (fn [x] (if x (count ps) 0))))
```

Oder ein Name, der einen Typ oder einen Fall ohne Klammern nimmt, wie `list`, `is` und `became?`:

```fuga clean value=_ unfinished=2
(defrecord Punkt (x Float))
(count (_ Punkt))
```

```fuga clean value=_,_ unfinished=2
(let [t (+ (prev t 0) 1)]
  (_ (if (< t 3) (Some 1) (None)) None))
```

Welche Instanz `je` im GPU-Körper nimmt, hängt am Typ von `p`, und den sagt erst die Größe. Mit `(rel 1.0)` ist es die für `Float`:

```fuga clean value=_ unfinished=5 size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell String (hell [x] (if (= x "a") 1.0 0.0)))
(instance Hell Float (hell [x] x))
(defop je [(x s)] -> Float :where [(Hell s)] (hell x))
(let [a (je "a")] (generate _ (fn [p] (+ a (je p.uv.x)))))
```

Ebenso ein Hinweis. Im Loch kann noch derselbe Startwert stehen ([[PREV-04]]), auch in einem Teil davon, etwas mit Zustand, zu dem ein `:key` gehört ([[COLL-56]]), oder ein Pool, bei dem der Platz gilt und nicht der Index ([[COLL-57]]):

```fuga clean value=_,1 unfinished=2
(let [n (+ (prev n 0) 1)]
  (prev n _))
```

```fuga clean value=3,3 unfinished=1
(let [n (+ (prev n (+ _ 1)) 1)]
  (prev n (+ 2 1)))
```

```fuga clean value=_ unfinished=2
(for-each [x [1 2] :key x]
  _)
```

```fuga clean value=_,_ unfinished=1
(let [ps (append _ [1])]
  (for-each [p ps] (entered?)))
```

Zustand kann auch in einem Körper liegen, den der `for-each` ruft, und wo ein Loch `paare` rufen kann, kann je Element etwas stehen bleiben ([[INCR-21]]):

```fuga clean value=_ unfinished=1
(defop g [(x Int)] -> Int _)
(for-each [x [1 2] :key x] (g x))
```

```fuga clean value=_ unfinished=1
(defop g [(x Int)] -> Int _)
(let [h g]
  (for-each [x [1 2] :key x] (h x)))
```

```fuga clean value=4 unfinished=2
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(defop auch [] -> Int _)
(fold 0 [1 2] (fn [a y] (+ a (paare y))))
```

```fuga clean value=_ unfinished=1
(let [f (fn [k] _)]
  (for-each [x [1 2] :key x] (f x)))
```

```fuga clean value=_ unfinished=1
(let [f (fn [k] _)
      g f]
  (for-each [x [1 2] :key x] (g x)))
```

```fuga clean value=_ unfinished=2
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(+ _ (fold 0 [1 2] (fn [a x] (+ a (paare x)))))
```

```fuga clean value=_ unfinished=2
(let [paare (fn [k] (count (for-each [x [1 2] :key x] [x k])))]
  (+ _ (fold 0 [1 2] (fn [a x] (+ a (paare x))))))
```

```fuga clean value=_ unfinished=2
(let [f (fn [a k] (+ a (count (for-each [x [1 2] :key x] [x k]))))]
  (fold _ [1 2] f))
```

Ruft noch niemand `je`, weiß man nicht, ob dort etwas stehen bleibt, auch wenn das Loch selbst in einer Schleife rechnet:

```fuga clean value=_ unfinished=5
(definterface T [t] (paare [(x t)] -> Int))
(instance T Int (paare [n] (count (for-each [y [1 2] :key y] [y n]))))
(instance T Float (paare [x] 1))
(defop je [(x s)] -> Int :where [(T s)] (paare x))
(fold 0 [1 2] (fn [a x] (+ a _)))
```

Eine Länge, die im Loch steht, kann passen: `(list Int)` hat kein Element, `(list 1)` eines, und `(range 8)` hat eine feste Zahl davon ([[COLL-54]], [[COLL-57]]):

```fuga clean value=_ unfinished=1
(for-each [x (list _) y [1]]
  (+ x y))
```

```fuga clean value=_ unfinished=1
(for-each [x (list _) y (list Int)]
  (+ x y))
```

```fuga clean value=_ unfinished=1
(for-each [x [_] y [1]]
  (+ x y))
```

```fuga clean value=_ unfinished=1
(for-each [i (range _)]
  (prev i 0))
```

Ein `prev` über einem Loch macht keine Zelle ([[HOLE-04]]), auch nicht je Event:

```fuga clean value=[],[0] unfinished=2
(defisland takt :tick 60 :out [(e (Events Int))] (send 7 -> e))
(for-each [x (port takt e)] (prev _ 0))
```

Statt des Lochs kann `c` stehen, und dann ist es keine Kante von Hand ([[STATE-17]]):

```fuga clean value=_,false unfinished=2
(let [c (< 0 1)]
  (and c (not (prev c _))))
```

Ein Pool auf der GPU rechnet je Element, was klein ist ([[INCR-15]]), und im Körper eines `every-when` gibt es den Hinweis zu den Kosten nicht ([[INCR-30]]):

```fuga clean value=_ unfinished=1
(for-each [p _]
  (+ (prev p 0.0) (seconds now)))
```

```fuga clean value=_ unfinished=2
(defop teuer [] -> Float (sum [1.0 (seconds now)]))
(every-when true (_))
```

```fuga clean value=_ unfinished=2
(defop teuer [(n Int)] -> Float (if (< n 1) (sum [1.0 (seconds now)]) (teuer (- n 1))))
(every-when true (_ 2))
```

Welche Instanz `(hell _)` nimmt, sagt erst der Inhalt des Lochs. Rechnet sie auf der GPU, sind drei Schritte klein ([[INCR-15]]):

```fuga clean value=_ unfinished=3 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (iterate x 3 (fn [y i] (* y 0.5)))))
(generate (rel 1.0) (fn [p] (+ (* 0.0 (seconds now)) (hell _))))
```

Ob im GPU-Körper eine Rekursion liegt ([[GPU-37]]), sagt auch erst er, denn die Instanz für `Int` ruft nichts. Dass der Aufruf auf der CPU die andere nimmt, entscheidet es nicht:

```fuga clean value=_ unfinished=5 size=2x1
(definterface Hell [t] (hell [(a t)] -> Float))
(instance Hell Bool (hell [a] (heller a)))
(instance Hell Int (hell [a] 1.0))
(defop heller [(a t)] -> Float :where [(Hell t)] (hell a))
(let [x (heller true)] (generate (rel 1.0) (fn [p] (heller _))))
```

```fuga finding=E-GPU-06@5 size=2x1
(definterface Hell [t] (hell [(a t)] -> Float))
(instance Hell Bool (hell [a] (heller a)))
(instance Hell Int (hell [a] 1.0))
(defop heller [(a t)] -> Float :where [(Hell t)] (hell a))
(generate (rel 1.0) (fn [p] (heller true)))
```

Steht die Instanz fest und ruft kein GPU-Körper sie auf, sind sie es nicht, und der Aufruf bekommt den Hinweis. Ob das `iterate` selbst in jedem Tick neu rechnet, weiß das Modell nicht:

```fuga finding=W-KOSTEN-02@3 open=rates
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (iterate x 3 (fn [y i] (* y 0.5)))))
(hell (seconds now))
```

```fuga clean value=_ unfinished=3 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (iterate x 3 (fn [y i] (* y 0.5)))))
(generate (_ 1.0) (fn [p] (+ (* 0.0 (seconds now)) (hell p.uv.x))))
```

Zwei Raster können gleich groß werden ([[FAIL-37]]), und ein Operator, der noch fehlt, kann einen Wert nicht brauchen, wenn er seinen Parameter `_` nennt:

```fuga clean value=_ unfinished=1 size=2x1
(output main (+ (fill (rel 1.0) 0.5) (fill (_ 1.0) 1.0)))
```

```fuga clean value=_ unfinished=1 size=2x1
(output main (+ (fill (pixels 2 1) 0.5) (fill (pixels _ 1) 1.0)))
```

```fuga clean value=_ unfinished=2 size=2x1
(defop t [(r (Texture Float))] -> (Texture Float) r)
(output main (+ (fill (pixels 2 1) 0.5) (t (fill (_ 1.0) 1.0))))
```

```fuga clean value=(),() effects=2x1[1.5;1.5]->main,2x1[1.5;1.5]->main unfinished=2 size=2x1
(output main (+ (fill (rel 1.0) 0.5)
                (if (< 1 2) (fill (rel 1.0) 1.0) (fill _ 1.0))))
```

```fuga clean value=0,0 unfinished=1
(let [y (_ (at! [1] 1) 2)]
  (prev y 0))
```

`t` steht außerhalb des Körpers und beginnt mit einem Cue nicht neu ([[RESET-05]]), und ein Operator, der am Kopf noch fehlt, ruft `h` vielleicht nie auf ([[FN-24]]):

```fuga clean value=1,2,3 unfinished=3
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (every-when (= (mod (prev _ 0) 2) 0) t)))
```

```fuga clean value=_ unfinished=2
(defop weiter [(h (Fn [] Bool))] -> Int
  (if true (_ h) 0))
(weiter (fn [] (entered?)))
```

```fuga clean value=1 unfinished=2
(defop reicht [(g (Fn [] Bool))] -> (Fn [] Bool)
  (let [k _] (k g)))
(let [f (fn [] (entered?))]
  (if true (let [h (reicht f)] 1) 0))
```

Was ein Operator bekommt, der noch nicht dasteht, muss nicht in den GPU-Körper kommen, der aus seinem Ergebnis wird:

```fuga clean value=_ unfinished=1 size=2x1
(generate (rel 1.0) (_ [1 2]))
```

Umgekehrt kann hier mit einer `Int` im Loch die Instanz gemeint sein, die `g` in ihrem GPU-Körper ruft. Dann ist `(count ps)` dort eine `Int` wie die 0 ([[GPU-79]]):

```fuga clean value=_ unfinished=3
(definterface Malt [t] (mal [(x t) (g (Fn [Bool] Int))] -> (Volume Int)))
(instance Malt Int (mal [x g] (generate (vox 2 1 1) (fn [p] (g true)))))
(let [ps (pool Int :capacity 2)] (mal _ (fn [x] (if x (count ps) 0))))
```

```fuga clean value=_ unfinished=4
(definterface Malt [t] (mal [(x t) (g (Fn [Bool] Int))] -> (Volume Int)))
(instance Malt Int (mal [x g] (generate (vox 2 1 1) (fn [p] (g true)))))
(let [ps (pool Int :capacity 2) z mal]
  (z _ (fn [x] (if x (count ps) 0))))
```

Ruft sie keine Instanz dort, bleibt `(count ps)` ein Wert der GPU:

```fuga finding=E-TYP-09@4 unfinished=4
(definterface Malt [t] (mal [(x t) (g (Fn [Bool] Int))] -> Int))
(instance Malt Int (mal [x g] (g true)))
(instance Malt Float (mal [x g] (g false)))
(let [ps (pool Int :capacity 2)] (mal _ (fn [x] (if x (count ps) 0))))
```

```fuga finding=E-TYP-09@4 unfinished=4
(definterface Malt [t] (mal [(x t) (f (Fn [Bool] Int)) (g (Fn [Bool] Int))] -> (Volume Int)))
(instance Malt Int (mal [x f g] (let [n (g true)] (generate (vox 2 1 1) (fn [p] (f true))))))
(let [ps (pool Int :capacity 2)]
  (mal _ (fn [x] 1) (fn [x] (if x (count ps) 0))))
```

```fuga clean value=_ unfinished=4
(definterface Malt [t] (mal [(x t) (g (Fn [Bool] Int))] -> (Volume Int)))
(instance Malt Int (mal [x g] (malt g)))
(defop malt [(g (Fn [Bool] Int))] -> (Volume Int) (generate (vox 2 1 1) (fn [p] (g true))))
(let [ps (pool Int :capacity 2)] (mal _ (fn [x] (if x (count ps) 0))))
```
