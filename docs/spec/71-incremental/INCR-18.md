---
type: rule
id: INCR-18
title: "Klein ist abgeleitet"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
---
# INCR-18 Klein ist abgeleitet

> "Klein" ist eine abgeleitete Eigenschaft.

Der letzte Satz von kern 7 Nr. 15, ohne die Klammer mit dem Verweis auf 9.4 am Ende, wie bei [[PREV-01]] ([[ADR-0085]], Z1). Niemand schreibt „klein“ an einen Ausdruck; das Modell leitet es aus dem Text ab. Ein Aufruf eines eigenen Operators ist nicht klein, wenn dessen Körper etwas rechnet, das nicht klein ist, und steht dann je Aufruf im Bericht, mit dem, was in seinem Körper nicht klein ist (P2, P9). Seine Argumente sind seine Eingänge ([[INCR-09]]):

```fuga clean value=3,3,6,6
(defop summe [(k Int)] -> Int
  (fold 0 (range k) (fn [a i] (+ a i))))
(let [n (+ (prev n 0) 1)]
  (summe (if (< n 3) 3 4)))
```

```pycon
>>> report('''(defop summe [(k Int)] -> Int
...   (fold 0 (range k) (fn [a i] (+ a i))))
... (let [n (+ (prev n 0) 1)]
...   (summe (if (< n 3) 3 4)))''')
L S L S  (fold 0 (range k) (fn [a i] (+ a i)))  (im Aufruf (summe (if (< n 3) 3 4)))
L S L S  (range k)  (im Aufruf (summe (if (< n 3) 3 4)))
L S L S  (summe (if (< n 3) 3 4))
```

Das Argument `(* 0 n)` liest `n`, das sich in jedem Tick ändert; sein Wert bleibt 0, und der Aufruf steht:

```pycon
>>> report('(defop summe [(k Int)] -> Int (count (range k)))\n(let [n (+ (prev n 0) 1)] (summe (* 0 n)))')
L S S S  (count (range k))  (im Aufruf (summe (* 0 n)))
L S S S  (range k)  (im Aufruf (summe (* 0 n)))
L S S S  (summe (* 0 n))
```

Wer eine Spur liest, deren `Clip` rechnet, rechnet dessen `fn` ([[LINE-40]]); ist etwas darin nicht klein, ist es der Aufruf auch nicht:

```pycon
>>> report('''(Timeline stueck (Track wert (Clip (fn [t] (count (range (round-int (seconds t))))) 0:00)))
... (defop wert [(k Duration)] -> Int (track stueck.wert k :else 0))
... (wert (seconds 3.0))''')
L S S S  (count (range (round-int (seconds t))))  (im Aufruf (wert (seconds 3.0)), im Aufruf (track stueck.wert k :else 0))
L S S S  (range (round-int (seconds t)))  (im Aufruf (wert (seconds 3.0)), im Aufruf (track stueck.wert k :else 0))
L S S S  (wert (seconds 3.0))
```

Ein Operator, dessen Körper klein ist, steht nicht im Bericht:

```pycon
>>> report('(defop doppelt [(k Int)] -> Int (* k 2))\n(let [n (+ (prev n 0) 1)] (doppelt n))')
```

Eine Methode eines Interface rechnet wie ein `defop` ([[59-interfaces]]) und steht ebenso im Bericht:

```pycon
>>> report('''(definterface T [t] (zahl [(n t)] -> t))
... (instance T Int (zahl [n] (count (range n))))
... (+ (zahl 2) (zahl 3))''')
L S S S  (count (range n))  (im Aufruf (zahl 2))
L S S S  (count (range n))  (im Aufruf (zahl 3))
L S S S  (range n)  (im Aufruf (zahl 2))
L S S S  (range n)  (im Aufruf (zahl 3))
L S S S  (zahl 2)
L S S S  (zahl 3)
```

Ein Zweig von `match` und `xfade` rechnet nur seinen Ausdruck, nicht sein Muster ([[MATCH-02]]), und ein Fall eines Enums und ein Record rechnen nichts als ihre Argumente; ein Operator, der nur so rechnet, ist klein, und `:key` ändert nichts:

```fuga finding=W-HINWEIS-01@3 value=[1|1]
(defenum E (A) (B))
(defop f [(e E)] -> Int (match e ((A) 1) (_ 2)))
(for-each [x [1 2] :key x] (f (A)))
```

```fuga finding=W-HINWEIS-01@3 value=[1.0|1.0]
(defenum E (A) (B))
(defop f [(e E)] -> Float (xfade e ((A) 1.0) ((B) 2.0)))
(for-each [x [1 2] :key x] (f (A)))
```

```fuga finding=W-HINWEIS-01@3
(defrecord P (x Int))
(defop f [(k Int)] -> P (P :x k))
(for-each [x [1 2] :key x] (f x))
```

Was ein `xfade` ansieht, rechnet dagegen; hier steht dort `(count [k])`, und je Element bleibt etwas stehen:

```fuga clean value=[2.0|2.0]
(defenum E (A) (B))
(defop f [(k Int)] -> Float (xfade (if (< (count [k]) 1) (A) (B)) ((A) 1.0) ((B) 2.0)))
(for-each [x [1 2] :key x] (f x))
```

Ob im Körper eines `for-each` etwas je Element stehen bleibt, braucht [[COLL-56]] schon beim Prüfen: wenn im Körper ein Ausdruck steht, der nicht klein ist, auch im Körper eines Operators, den er aufruft. Ob ein Operator der Bibliothek klein ist, weiß das Modell nicht; dort hält es an (Kasten `library`), wie bei `new-id` unter [[EACH-29]]. Eine Liste als Literal im Körper bleibt je Element stehen, und `:key` gibt keinen Hinweis; die eckigen Klammern eines `let` binden Namen und sind keine Liste:

```fuga clean value=[[1|1]|[2|2]]
(for-each [x [1 2] :key x] [x x])
```

```fuga finding=W-HINWEIS-01@1 value=[2|3]
(for-each [x [1 2] :key x] (let [y (+ x 1)] y))
```

Eine Funktion rechnet dort, wo sie aufgerufen wird ([[INCR-20]]). Ruft der Körper eine Funktion, die ein `let` außerhalb bindet, steht, was in ihrem Körper nicht klein ist, je Element; ebenso, wenn das `let` den Namen eines Operators bindet:

```fuga clean value=[0|1]
(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
  (for-each [x [1 2] :key x] (f x)))
```

```fuga finding=W-HINWEIS-01@2 value=[2|3]
(let [f (fn [k] (+ k 1))]
  (for-each [x [1 2] :key x] (f x)))
```

```fuga clean value=[0|1]
(defop summe [(k Int)] -> Int
  (fold 0 (range k) (fn [a i] (+ a i))))
(let [g summe]
  (for-each [x [1 2] :key x] (g x)))
```

Was im Körper eines `fn` steht, rechnet erst dort, wo er aufgerufen wird; ruft ihn im Element niemand auf, steht dort nichts:

```fuga finding=W-HINWEIS-01@1 value=[1|2]
(for-each [x [1 2] :key x] (let [f (fn [k] (count [k]))] x))
```

In den Durchläufen eines `fold` bleibt nichts stehen ([[INCR-21]]); ein `for-each` darin hat nichts, das je Element steht, auch im Körper eines Operators, den nur solche Durchläufe aufrufen:

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(fold 0 [1 2] (fn [a y] (+ a (count (for-each [x [1 2] :key x] [x y])))))
```

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(fold 0 [1 2] (fn [a y] (+ a (paare y))))
```

Ruft `main` den Operator auf, steht die Liste je Element, auch wenn er sich selbst aufruft: Der Aufruf von außen ist nicht rekursiv.

```fuga clean value=2,2,2,2
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(paare 3)
```

```fuga clean value=4,4,4,4
(defop r [(k Int)] -> Int (if (< k 1) 0 (+ (count (for-each [x [1 2] :key x] [x k])) (r (- k 1)))))
(r 2)
```

Klein ist je Ausprägung (kern 9.4): Welche Funktion ein Parameter nennt, weiß erst der Aufruf. Ruft der Körper einen Parameter auf, auch im Körper eines Operators, den er aufruft, hält das Modell an (Kasten `small-instances` in [[71-incremental]]):

```fuga clean open=small-instances
(defop je [(f (Fn [Int] Int))] -> Int
  (count (for-each [x [1 2] :key x] (f x))))
(je (fn [k] (fold 0 (range k) (fn [a i] (+ a i)))))
```

```fuga clean open=small-instances
(defop mit [(f (Fn [Int] Int)) (k Int)] -> Int
  (f k))
(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
  (for-each [x [1 2] :key x] (mit f x)))
```

Ein Aufruf einer Methode ist klein, wenn er es für die Instanz ist, die er nimmt ([[IFACE-11]]). Hier ist die für `Int` klein und die für `Float` nicht, und `x` ist ein `Int`; das gilt auch, wo ein `let` die Methode an einen Namen bindet:

```fuga finding=W-HINWEIS-01@4 value=[2|3]
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (+ n 1)))
(instance T Float (zahl [n] (float (count (range (int n))))))
(for-each [x [1 2] :key x] (zahl x))
```

```fuga finding=W-HINWEIS-01@4 value=[2|3]
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (+ n 1)))
(instance T Float (zahl [n] (float (count (range (int n))))))
(let [f zahl] (for-each [x [1 2] :key x] (f x)))
```

```fuga clean value=[1|2]
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (count (range n))))
(instance T Float (zahl [n] n))
(for-each [x [1 2] :key x] (zahl x))
```

Ob eine Methode rekursiv ist, hängt ebenso an der Instanz: Hier ruft die für `Float` über `f` die für `Int` auf und keine sich selbst:

```fuga finding=W-HINWEIS-01@5 value=[2|3]
(definterface T [t] (zahl [(x t)] -> t))
(instance T Int (zahl [x] (+ x 1)))
(instance T Float (zahl [x] (float (f (int x)))))
(defop f [(n Int)] -> Int (zahl n))
(for-each [x [1 2] :key x] (f x))
```

Im Körper eines generischen `defop` nimmt der Aufruf eine der Instanzen, die die Aufrufe des `defop` festlegen. Ist es nur eine oder sagen alle dasselbe, gilt es; sonst hängt es an der Ausprägung, und das Modell hält am selben Kasten an:

```fuga finding=W-HINWEIS-01@5 value=[2|3]
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (+ n 1)))
(instance T Float (zahl [n] (float (count (range (int n))))))
(defop je [(x s)] -> s :where [(T s)] (zahl x))
(for-each [x [1 2] :key x] (je x))
```

```fuga finding=W-HINWEIS-01@5 value=[3|4]
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (+ n 1)))
(instance T Float (zahl [n] n))
(defop je [(x s)] -> s :where [(T s)] (zahl x))
(for-each [x [1 2] :key x] (+ (je x) (int (je 1.5))))
```

```fuga clean open=small-instances
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (+ n 1)))
(instance T Float (zahl [n] (float (count (range (int n))))))
(defop je [(x s)] -> s :where [(T s)] (zahl x))
(for-each [x [1 2] :key x] (+ (je x) (int (je 1.5))))
```

```fuga clean open=small-instances
(definterface T [t] (zahl [(n t)] -> t))
(instance T Int (zahl [n] (+ n 1)))
(instance T Float (zahl [n] (float (count (range (int n))))))
(defop je [(x s)] -> s :where [(T s)] (let [f zahl] (f x)))
(for-each [x [1 2] :key x] (+ (je x) (int (je 1.5))))
```

Führt nur eine der Instanzen, die in Frage kommen, zurück, weiß es auch nicht, ob der `defop` rekursiv ist:

```fuga clean open=small-instances
(definterface T [t] (zahl [(n t)] -> Int))
(instance T Int (zahl [n] n))
(instance T (List Int) (zahl [n] (je (count n))))
(defop je [(x s)] -> Int :where [(T s)] (zahl x))
(for-each [y [1 2] :key y] (+ (je y) (je [1 2])))
```

```fuga clean open=small-instances
(definterface T [t] (zahl [(n t)] -> Int))
(instance T Int (zahl [n] n))
(instance T (List Int) (zahl [n] (weiter (count n))))
(defop je [(x s)] -> Int :where [(T s)] (zahl x))
(defop weiter [(n Int)] -> Int (+ n (je n)))
(for-each [y [1 2] :key y] (+ (weiter y) (je [1 2])))
```

Auch was in der Bibliothek mischt, wie `mix`, ist nicht klein, wenn eine Instanz von `Lerp`, die es dort aufruft ([[IFACE-28]]), es nicht ist. Die für `Stufe` baut eine Liste, also bleibt der erste `mix` stehen; für `Float` mischt die Bibliothek selbst, und der zweite ist klein:

```fuga clean value=[3.0|3.0]
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (sum [a.n b.n]))))
(for-each [i [1 2] :key i] (let [s (mix (Stufe :n 1.0) (Stufe :n 2.0) 0.5)] s.n))
```

```fuga finding=W-HINWEIS-01@3 value=[1.0|1.5]
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (sum [a.n b.n]))))
(for-each [x [1 2] :key x] (mix (float x) 1.0 0.5))
```

```fuga clean open=small-instances
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (sum [a.n b.n]))))
(defop halb [(a t) (b t)] -> t :where [(Lerp t)] (mix a b 0.5))
(for-each [x [1 2] :key x]
  (let [s (halb (Stufe :n (float x)) (Stufe :n 1.0))] (halb s.n 1.0)))
```

Ruft den generischen Operator niemand auf, kommen alle in Frage, auch die Bibliothek:

```fuga clean open=small-instances
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (sum [a.n b.n]))))
(defop halb [(a t) (b t)] -> (List t) :where [(Lerp t)] (for-each [x [1 2] :key x] (mix a b 0.5)))
1
```

Der Bericht nimmt die Methode, die rechnet. Ruft sie die einer anderen Instanz auf, ist das keine Rekursion:

```pycon
>>> report('''(definterface T [t] (zahl [(x t)] -> Int))
... (instance T Int (zahl [x] (+ x 1)))
... (instance T (List Int) (zahl [x] (sum (for-each [y x] (zahl y)))))
... (zahl [1 2])''')
L S S S  (sum (for-each [y x] (zahl y)))  (im Aufruf (zahl [1 2]))
L S S S  (for-each [y x] (zahl y))  (im Aufruf (zahl [1 2]))
L S S S  (zahl [1 2])
L S S S  [1 2]
```

Auch ein `mix`, der nicht klein ist, steht als ein Ausdruck im Bericht, mit der Instanz, die darin rechnet. Mischt er einen Record mit zwei solchen Feldern, ist es trotzdem einer; ändert ein Swap die Instanz, rechnet er neu:

```pycon
>>> report('''(defrecord S (n Float))
... (defrecord H (h Float))
... (defrecord B (s S) (h H))
... (instance Lerp S (lerp [a b w] (S :n (sum [a.n b.n]))))
... (instance Lerp H (lerp [a b w] (H :h (+ a.h (sum [b.h])))))
... (derive Lerp B)
... (let [x (B :s (S :n 1.0) :h (H :h 1.0)) m (mix x x 0.5)] m.s.n)''')
L S S S  (sum [a.n b.n])  (im Aufruf (mix x x 0.5))
L S S S  [a.n b.n]  (im Aufruf (mix x x 0.5))
L S S S  (sum [b.h])  (im Aufruf (mix x x 0.5))
L S S S  [b.h]  (im Aufruf (mix x x 0.5))
L S S S  (mix x x 0.5)
```

```pycon
>>> report('''(defrecord S (n Float))
... (instance Lerp S (lerp [a b w] (S :n (sum [a.n b.n]))))
... (let [s (mix (S :n 1.0) (S :n 2.0) 0.5)] s.n)
... ;; === swap 2
... (defrecord S (n Float))
... (instance Lerp S (lerp [a b w] (S :n (sum [b.n b.n]))))
... (let [s (mix (S :n 1.0) (S :n 2.0) 0.5)] s.n)''')
L S L S  (sum [b.n b.n])  (im Aufruf (mix (S :n 1.0) (S :n 2.0) 0.5))
L S L S  [b.n b.n]  (im Aufruf (mix (S :n 1.0) (S :n 2.0) 0.5))
L S L S  (mix (S :n 1.0) (S :n 2.0) 0.5)
```

Zu dem, was ein solcher Ausdruck liest, gehört, was er mischt, und wie viel davon. Beim `mix` ändert sich hier nur der Anteil, beim `xfade` im dritten Tick auch; im vierten ist der Übergang fertig:

```pycon
>>> report('''(defrecord S (n Float))
... (instance Lerp S (lerp [a b w] (S :n (+ a.n (* w (sum [b.n]))))))
... (let [n (+ (prev n 0) 1) s (mix (S :n 1.0) (S :n 2.0) (float n))] s.n)''')
L S S S  (sum [b.n])  (im Aufruf (mix (S :n 1.0) (S :n 2.0) (float n)))
L S S S  [b.n]  (im Aufruf (mix (S :n 1.0) (S :n 2.0) (float n)))
L L L L  (mix (S :n 1.0) (S :n 2.0) (float n))
```

```pycon
>>> report('''(defenum E (A) (B))
... (defrecord S (n Float))
... (instance Lerp S (lerp [a b w] (S :n (+ a.n (* w (sum [b.n]))))))
... (let [n (+ (prev n 0) 1)
...       s (xfade (if (< n 2) (A) (B)) :time 0.04 ((A) (S :n 1.0)) ((B) (S :n 2.0)))] s.n)''')
- L S -  (sum [b.n])  (im Aufruf (xfade (if (< n 2) (A) (B)) :time 0.04 ((A) (S :n 1.0)) ((B) (S :n 2.0))))
- L S -  [b.n]  (im Aufruf (xfade (if (< n 2) (A) (B)) :time 0.04 ((A) (S :n 1.0)) ((B) (S :n 2.0))))
L L L L  (xfade (if (< n 2) (A) (B)) :time 0.04 ((A) (S :n 1.0)) ((B) (S :n 2.0)))
```

Ein `smooth` rechnet in jedem Tick, auch im ersten, in dem es noch nichts mischt ([[STATE-25]]):

```pycon
>>> report('''(defrecord S (n Float))
... (instance Lerp S (lerp [a b w] (S :n (+ a.n (* w (sum [b.n]))))))
... (let [s (smooth (S :n 1.0) 0.05)] s.n)''')
L L L L  (smooth (S :n 1.0) 0.05)
```

Ist die Instanz klein, steht auch der `mix` nicht da:

```pycon
>>> report('''(defrecord S (n Float))
... (instance Lerp S (lerp [a b w] (S :n (+ a.n b.n))))
... (let [s (mix (S :n 1.0) (S :n 2.0) 0.5)] s.n)''')
```

Eine Methode, die wie eine Form der Bibliothek heißt, ist keine:

```pycon
>>> report('''(definterface S [t] (sum [(x t)] -> t))
... (instance S Int (sum [n] (count (range n))))
... (sum 3)''')
L S S S  (count (range n))  (im Aufruf (sum 3))
L S S S  (range n)  (im Aufruf (sum 3))
L S S S  (sum 3)
```

Ein `fn`, der über einen Pool auf der GPU läuft und in seinem Körper wieder bei demselben Aufruf ankommt, ist rekursiv wie ein Operator ([[INCR-07]]) und nicht klein; er ist auch ein Kreis ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@2,W-KOSTEN-02@2,W-KOSTEN-02@2,W-KOSTEN-02@3
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))
      f (fn [p] (< (count (filter ps f)) (floor-int (seconds now))))]
  (filter ps f))
```

Bindet ein `let` den `fn` an einen Namen, rechnet er dort, wo der Name aufgerufen wird ([[INCR-20]]): Ruft ihn `main` auf, bleibt die Liste je Element stehen; bekommt ihn ein `fold`, bleibt nichts stehen ([[INCR-21]]), ebenso, wenn ein `fold` den Namen eines Operators bekommt:

```fuga clean value=2,2,2,2
(let [f (fn [k] (count (for-each [x [1 2] :key x] [x k])))]
  (f 1))
```

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(let [f (fn [a k] (+ a (count (for-each [x [1 2] :key x] [x k]))))]
  (fold 0 [1 2] f))
```

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(defop schritt [(a Int) (k Int)] -> Int (+ a (count (for-each [x [1 2] :key x] [x k]))))
(fold 0 [1 2] schritt)
```

Einen Operator, den niemand aufruft, prüft [[COLL-56]], wie er geschrieben steht; dort bleibt die Liste je Element stehen, auch wenn ihn nur ein Operator aufruft, den niemand aufruft:

```fuga clean value=1,1,1,1
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(defop zwei [] -> Int (paare 2))
1
```

Einer genügt auch hinter einem zweiten Operator:

```fuga clean value=6
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(defop zwei [(k Int)] -> Int (paare k))
(+ (zwei 1) (fold 0 [1 2] (fn [a x] (+ a (zwei x)))))
```

Steht der `for-each` in einer Methode, gilt dasselbe für die Aufrufe, die zu ihrer Instanz führen. Kommen sie aus einem generischen Operator und lässt nur ein Teil seiner Aufrufe etwas stehen, hängt es an der Ausprägung, und das Modell hält am selben Kasten an, es sei denn, ein anderer Aufruf lässt es sicher stehen:

```fuga clean open=small-instances
(definterface T [t] (paare [(x t)] -> Int))
(instance T Int (paare [n] (count (for-each [y [1 2] :key y] [y n]))))
(instance T Float (paare [x] 1))
(defop je [(x s)] -> Int :where [(T s)] (paare x))
(+ (je 1.5) (fold 0 [1 2] (fn [a x] (+ a (je x)))))
```

```fuga clean value=7
(definterface T [t] (paare [(x t)] -> Int))
(instance T Int (paare [n] (count (for-each [y [1 2] :key y] [y n]))))
(instance T Float (paare [x] 1))
(defop je [(x s)] -> Int :where [(T s)] (paare x))
(+ (paare 1) (+ (je 1.5) (fold 0 [1 2] (fn [a x] (+ a (je x))))))
```

```fuga clean value=3
(definterface T [t] (paare [(x t)] -> Int))
(instance T Int (paare [n] (count (for-each [y [1 2] :key y] [y n]))))
(instance T Float (paare [x] 1))
(defop je [(x s)] -> Int :where [(T s)] (paare x))
(+ (je 1.5) (je 2))
```

```fuga finding=W-HINWEIS-01@2 value=6
(definterface T [t] (paare [(x t)] -> Int))
(instance T Int (paare [n] (count (for-each [y [1 2] :key y] [y n]))))
(instance T Float (paare [x] 1))
(defop je [(x s)] -> Int :where [(T s)] (paare x))
(fold 0 [1 2] (fn [a x] (+ a (+ (je 0.5) (je x)))))
```

Rechnet der `for-each` auf beiden Seiten, zählt nur die CPU: In GPU-Körpern bleibt nichts stehen ([[INCR-21]]), und hier läuft er auf der CPU nur in den Durchläufen eines `fold`:

```fuga finding=W-HINWEIS-01@3 value=gpu<35.0|35.0>
(let [xs [1 2]
      ps (pool Float :capacity 2 :init (fn [i] 1.5))
      f (fn [k] (sum (for-each [x xs :key x] (iterate (+ x k) 3 (fn [a i] (+ a i))))))
      a (fold 0 xs (fn [s x] (+ s (f x))))]
  (for-each [q ps] (float (+ a (f 1)))))
```

Eine Instanz von `Lerp` läuft, wo gemischt wird. Ruft `main` das `mix` auf, bleibt die Liste je Element stehen, in den Durchläufen eines `fold` nicht:

```fuga clean value=2
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (count (for-each [x [1 2] :key x] [x a.n])))))
(let [s (mix (Stufe :n 1) (Stufe :n 2) 0.5)] s.n)
```

```fuga finding=W-HINWEIS-01@2 value=2
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (count (for-each [x [1 2] :key x] [x a.n])))))
(fold 0 [1 2] (fn [k x] (let [s (mix (Stufe :n k) (Stufe :n x) 0.5)] s.n)))
```

Geht der `fn` als Wert weiter, an einen Parameter oder an einen anderen Namen, weiß erst die Ausprägung, die ihn aufruft, ob dort etwas stehen bleibt:

```fuga clean open=small-instances
(defop mit [(f (Fn [Int] Int))] -> Int (f 1))
(mit (fn [k] (count (for-each [x [1 2] :key x] [x k]))))
```

```fuga clean open=small-instances
(let [f (fn [k] (count (for-each [x [1 2] :key x] [x k])))
      g f]
  (g 1))
```

Lässt schon ein anderer Aufruf dort etwas stehen, fragt das nicht mehr; lässt der andere nichts stehen, bleibt es offen:

```fuga clean value=4
(defop mit [(f (Fn [Int] Int))] -> Int (f 1))
(let [f (fn [k] (count (for-each [x [1 2] :key x] [x k])))]
  (+ (mit f) (f 1)))
```

```fuga clean open=small-instances
(defop mit [(f (Fn [Int] Int))] -> Int (f 1))
(let [f (fn [k] (count (for-each [x [1 2] :key x] [x k])))]
  (+ (mit f) (fold 0 [1 2] (fn [a x] (+ a (f x))))))
```

Ob ein Aufruf klein ist, sagt der Körper des `fn`, auch wo ihn ein zweiter Name desselben `let` nennt:

```fuga finding=W-HINWEIS-01@3 value=[2|3]
(let [f (fn [x] (+ x 1))
      g f]
  (for-each [x [1 2] :key x] (g x)))
```

```fuga clean value=[2|3]
(let [f (fn [x] (sum [x 1]))
      g f]
  (for-each [x [1 2] :key x] (g x)))
```

Ob ein Operator der Bibliothek klein ist, den das Modell nicht kennt, weiß es nicht; dort hält es an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(for-each [x [1 2] :key x] (no-such-op x))
```

Ebenso hält es an, wo es den Körper eines `defop` nicht liest (Kasten `options` in [[52-defop]]). Hier ist der Aufruf nicht klein, und `W-HINWEIS-01` wäre falsch:

```fuga clean open=options
(defop summe [(k Int)] -> Int :gpu (iterate k 3 (fn [a i] (+ a i))))
(for-each [x [1 2] :key x] (summe x))
```

Die Liste um einen solchen Aufruf ist nicht klein, gleich was `k` rechnet, und der Prüfer meldet sie:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2 open=options
(defop k [(x Int)] -> Int :gpu (* x 2))
(count [(k (round-int (seconds now)))])
```

Auch in einer Form, die nicht richtig geschrieben ist, zählt, was dasteht ([[FIND-09]]). Die Liste in dieser Kette ist nicht klein, und der Aufruf von `p` darum auch nicht; ohne sie wäre er es:

```fuga finding=E-FORM-03@1,W-KOSTEN-02@2
(defop p [] -> Int (+ 1 (|> (random) [1])))
(let [x (p)] 1)
```

```fuga finding=E-FORM-03@1
(defop p [] -> Int (+ 1 (|> 1 2)))
(let [x (p)] 1)
```

## Modell

Was ein Ausdruck rechnet, reicht nicht in den Körper eines `fn`; der rechnet, wo er aufgerufen wird ([[INCR-20]]). Ob im Körper eines `for-each` etwas je Element stehen bleibt, fragt zuerst, ob dort etwas rechnet, das nicht klein ist, dann, ob dort, wo der `for-each` läuft, etwas stehen bleiben kann ([[INCR-21]]). Rechnet im Körper oder in dem, was er aufruft, etwas, das wie ein Loch ist ([[FIND-12]]), nimmt das Modell an, dass dort etwas stehen bleibt; so gibt es keinen Hinweis ([[COLL-56]]). Wo er im Körper eines Operators, einer Methode oder eines `fn` steht, folgt das Modell dem Namen, unter dem er aufgerufen wird: dem Namen des Operators oder der Methode, dem Namen, an den ein `let` den `fn` bindet, und bei einer Instanz von `Lerp` auch dem Kopf dessen, was in der Bibliothek mischt ([[INCR-20]]); ein `fn`, den kein `let` bindet, läuft, wo er geschrieben steht.

```python
def uses_leading_to(form, facts):
    """The uses of a name that may lead to this defop or method (leads in 66-gpu)."""
    return [u for u in facts.uses + mixes(facts) if any(f.path == form.path for f in leads(u, facts))]


def certain(use, facts):
    """What the name at this use leads to (all_ways in 66-gpu), nothing where the type does not say which way."""
    ways = all_ways(use, facts)
    return ways[0] if len(ways) == 1 else []


def comes_back(form, to, facts):
    """Does a call of this defop or method lead to a call of the other, also through others? Where only a method may lead
    there of which the type does not say the instance, the model stops."""
    for leading in (certain, leads):
        for u in facts.uses + mixes(facts):
            if lies_in(u.path, form.path) and any(to.path in reach(f.path, facts, leading) for f in leading(u, facts)):
                return leading is certain or not_modelled('small-instances', f'welche Instanz {u.name} in Zeile {u.line} nimmt')
    return False


def written_body(form):
    """What a defop, which lies on the top level, or a method, which lies in its instance, computes."""
    if len(form.path) > 1:
        return form.items[2:]
    body = split_options(defop_parts(form)[3])
    return body[1] if body else not_modelled('options', f'ob ein Aufruf des defop in Zeile {form.line} klein ist')


def large(form, facts, gpu):
    """Is a call of this defop or method not small on this side: is it recursive, or does its body compute something that is not small?"""
    return comes_back(form, form, facts) or any(computes_not_small(computing(b), facts, gpu) for b in written_body(form))


def agreed(answers, use):
    """What holds of every instance the name of a method may lead to; where they differ, only the type at the call says it."""
    if len(set(answers)) > 1:
        not_modelled('small-instances', f'welche Instanz {use.name} in Zeile {use.line} nimmt')
    return any(answers)


def not_small(node, facts, gpu, seen=()):
    """Is this expression not small: a list or a map written out, a form that runs over a collection, or a call of a defop or a method that is
    recursive or computes something in its body that is not small? gpu: does it compute in a GPU body, where fixed work is small?
    seen holds the forms on the way to it: one that comes back to itself is recursive too."""
    if any(v is node for v in facts.notes.get('vectors', []) + facts.notes.get('maps', [])):
        return True
    if not is_call(node):
        return False
    head = node.items[0]
    if built_in(node, facts) in LOOPS:
        return node.path in seen or not fixed_work(node, facts, gpu, seen + (node.path,))
    if head.text not in {*FORMS, *SCANNERS, *OPERATORS} and not any(u.path == head.path for u in facts.uses):
        not_modelled('library', f'ob {head.text} in Zeile {node.line} klein ist')
    return any(agreed([any(large(form, facts, gpu) for form in way) for way in all_ways(u, facts)], u)
               for u in facts.uses + mixes(facts) if u.path == head.path)


def computing(node):
    """The node and what computes where it computes, but not the body of a fn, which computes where it is called, and
    not a branch of a match or an xfade as such, nor its pattern, which computes nothing (MATCH-02, FADE-22)."""
    yield node
    if is_call(node) and node.items[0].text == 'fn':
        return
    kids = list(getattr(node, 'items', ()))
    if is_call(node) and node.items[0].text == 'match' and match_parts(node) is not None:
        kids = node.items[:2] + tuple(e for p, e in match_parts(node)[1])
    elif is_call(node) and node.items[0].text == 'xfade' and xfade_parts(node) is not None:
        weights, options, branches = xfade_parts(node)
        kids = [weights, *options.values()] + [b.items[1] for b in branches]
    kids = [*kids] + [e for word, fn in zip(kids, kids[1:]) if isinstance(word, Beside) and fn_parts(fn) for e in fn_parts(fn)[1]]      # the form that reads a Track runs the fn of its Clip (chapter 95)
    for kid in kids:
        yield from computing(kid)


def body_called(use, facts, gpu, seen):
    """The body that a call computes where it stands (INCR-20), by the name at its head: of a defop, of a method, or of the fn that
    a let binds to the name, also through a name that a let binds to another; a record or a case of an enum has none.
    Which function a parameter or another value names, only an instance knows (kern 9.4)."""
    forms = leads(use, facts)
    if forms:
        if len(forms) > 1:
            agreed([large(form, facts, gpu) for form in forms], use)
        return written_body(forms[0])
    form = node_at(facts.top, use.binding.place)
    if is_call(form) and form.items[0].text in ('defrecord', 'defenum'):
        return []
    if is_call(form) and form.items[0].text == 'let' and id(use.binding) not in seen:
        value = let_parts(form)[1][use.binding.index]
        if is_call(value) and value.items[0].text == 'fn' and fn_parts(value):
            return fn_parts(value)[1]
        named = next((u for u in facts.uses if u.path == value.path and u.binding is not None), None)
        if named is not None:
            return body_called(named, facts, gpu, seen + (id(use.binding),))
    not_modelled('small-instances', f'welche Funktion {use.name} in Zeile {use.line} nennt')


def computes_not_small(nodes, facts, gpu, seen=()):
    """Does something that is not small compute where these nodes compute, also in the bodies they call?"""
    for n in nodes:
        there = gpu or written_on_the_gpu(n.path, facts)
        if not_small(n, facts, there, seen):
            return True
        use = next((u for u in facts.uses if is_call(n) and u.path == n.items[0].path and u.binding is not None), None)
        if use is not None and not leads(use, facts) and id(use.binding) not in seen and any(          # not_small asked what it leads to
                computes_not_small(computing(b), facts, there, seen + (id(use.binding),)) for b in body_called(use, facts, there, ())):
            return True
    return False


def stands_where(path, facts, seen=()):
    """Can something stand where the part at this path computes on the CPU? The answers of the ways the program comes there: True, False,
    or what the model would have to know. In the body of a defop, a method or a fn, where they are called (INCR-20); not where
    a form over a collection runs them (INCR-21); as written, where nothing names them."""
    for i in reversed(range(1, len(path))):
        around = node_at(facts.top, path[:i])
        if is_call(around) and around.items[0].text in ('fn', 'defop') or any(around is m for node in facts.notes.get('instance-forms', []) for m in node.items[3:]):
            if around.path in seen:
                return set()
            there = [stands_where(hole.path, facts, seen + (around.path,)) - {False} for hole in calling_holes(around, facts, seen)]      # a call that comes into it may stand there (FIND-17)
            return calls_stand(named_on(around, facts, 'CPU'), facts, seen + (around.path,)).union(*there)
    return {True}


def named_at(function, facts):
    """Where a function is named: a defop or a method by its name, a fn that is the value of a let binding by the bound name, any
    other fn where it is written."""
    if function.items[0].text != 'fn':
        return [u.path for u in uses_leading_to(function, facts)]
    form = node_at(facts.top, function.path[:-2]) if len(function.path) > 2 else None
    if is_call(form) and form.items[0].text == 'let' and function.path[-2] == 1:
        return [u.path for u in facts.uses if u.binding is not None and u.binding.place == form.path
                and let_parts(form)[1][u.binding.index] is function]
    return [function.path]


def calls_stand(places, facts, seen):
    """Can something stand where the function named at these places runs (stands_where)? At the head of a call, where that call can
    stand; as the function of a form over a collection, not. Which function a parameter or another value names, only
    an instance knows (kern 9.4), and which calls of a generic defop come to a method, only their types."""
    answers = set()
    for p in places:
        holder = node_at(facts.top, p[:-1]) if len(p) > 1 else None
        there = stands_where(p, facts, seen) if p[-1] == 0 or built_in(holder, facts) in ONCE else {False}
        if not is_call(holder) or p[-1] != 0 and built_in(holder, facts) not in OVER_COLLECTION + ONCE:
            there = {f'wo die Funktion in Zeile {node_at(facts.top, p).line} läuft'}
        elif len(there) > 1:
            there = {f'welche Instanz {u.name} in Zeile {u.line} nimmt' for u in facts.uses + mixes(facts) if u.path == p and len(all_ways(u, facts)) > 1} or there
        answers |= there
    return answers if places else {True}


def called_bodies(use, facts):
    """The defops, the methods or the fn whose bodies compute where this name is called."""
    return [form for u in uses_behind(use, facts) for form in leads(u, facts)] + [form for form in [meant_by(use, facts)] if form is not None]


def stands_in(node, facts):
    """Does something stand per element in the body of this for-each? In a GPU body nothing does (INCR-21). Where a part that is like a hole computes in it,
    also in what it calls, nothing says that nothing does; what comes into a hole there may still bring something that does (FIND-17)."""
    bodies, holes = [b.path for b in each_parts(node)[2]], [hole.path for hole in facts.notes.get('holes', [])]
    if (incomplete(node, facts, [e.path for e in node.items if e.path not in bodies])
            or any(incomplete(node_at(facts.top, p), facts) for b in bodies for p in reach(b, facts, called_bodies))
            or holes and any(lies_in(hole, part) for b in bodies for part in reach(b, facts, called_bodies) for hole in holes)):
        return True
    if 'CPU' not in computes_on(node.path, facts) or not any(computes_not_small(computing(b), facts, False) for b in each_parts(node)[2]):
        return False
    answers = stands_where(node.path, facts)
    unknown = [a for a in answers if isinstance(a, str)]
    if unknown and True not in answers:
        not_modelled('small-instances', min(unknown))
    return True in answers


STANDING.append(stands_in)
```
