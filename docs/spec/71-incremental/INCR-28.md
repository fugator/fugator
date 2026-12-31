---
type: rule
id: INCR-28
title: "Hinweis, wenn etwas in jedem Tick läuft"
status: decided
decisions:
  - "[[ADR-0085]]"
diagnostic: W-KOSTEN-02
---
# INCR-28 Hinweis, wenn etwas in jedem Tick läuft

> Hat etwas, das nicht klein ist, nach den Raten die Rate "in jedem Tick", gibt `check` den Hinweis `W-KOSTEN-02`.

Neuer Wortlaut N1 nach `nf-abschluss.md` Abschnitt 5, Punkt 11 ([[ADR-0085]], F3). Die Raten und dass jeder Teilausdruck das Maximum der Raten seiner Eingänge bekommt, sind dort entschieden: `now`, `random`, `new-id` und nativer Code, der außerhalb seiner Argumente liest, haben die Rate „in jedem Tick“ ([[INCR-13]]), und die Rate geht durch jede Rechnung hindurch, auch durch einen Operator. Von Hand: In 01-julia, Zeile 55, und in `projekt/lib/pinsel` läuft etwas, das nicht klein ist, „in jedem Tick, wegen `now`“, und `check` gibt dort `W-KOSTEN-02`; ebenso `(grow tiefe (floor (/ (seconds now) 5.0)))`, obwohl der Baum nur alle fünf Sekunden neu gebaut wird, denn Raten sagen, wie oft sich etwas höchstens ändern kann.

Das Modell leitet die Raten so ab: `now`, `random`, `random2`, `random3` und `new-id` haben die Rate „in jedem Tick“ ([[INCR-13]]). Ein Ausdruck hat die Raten dessen, was er selbst liest, und die der Namen, die er liest: ein Name des `let` die seines Ausdrucks, ein Binder die seiner Sammlung, ein Parameter die der Argumente, mit denen seine Funktion aufgerufen wird, ein Operator die seines Körpers, ein Name aus einem Muster eines `states` die des ganzen `states` ([[STATES-09]]). Von den Raten, die diese Gleichungen zulassen, nimmt das Modell die kleinsten; so zählt eine Zelle ihren eigenen vorigen Wert nicht ([[INCR-29]]). Ein Control, ein Gerät, ein Trigger und die Show geben keine eigene Rate: Nach Punkt 11 zeigt `explain` „bei Änderung von `(control tiefe)`“, und 36-bedienung bekommt keinen Hinweis (F3a in [[ADR-0085]]). Der Startwert eines `prev` gibt auch keine ([[INCR-29]]). Nicht klein sind eine Liste, eine Form über eine Sammlung und ein Aufruf eines Operators, der nicht klein ist ([[INCR-17]], [[INCR-18]]); eine Liste, die direkt in einer anderen steht, zählt mit ihr ([[INCR-06]]). Für jeden solchen Ausdruck gibt `check` einen Hinweis:

```fuga finding=W-KOSTEN-02@1
(fold 0.0 [1.0 2.0] (fn [a x] (+ a (* x (seconds now)))))
```

Eine Liste fester Zahlen hat keine Rate, auch wenn das Programm `now` liest:

```fuga clean value=3.0,3.0166666507720947
(+ (seconds now) (fold 0.0 [1.0 2.0] (fn [a x] (+ a x))))
```

Die Rate kommt über einen Namen, hier `t`; die Liste unter `xs` hat keine:

```fuga finding=W-KOSTEN-02@2
(let [t (seconds now) xs [1.0 2.0]]
  (for-each [x xs] (* x t)))
```

Auch die Formen der Bibliothek, die über eine Liste laufen, sind nicht klein ([[INCR-17]]), und das Zeichnen; das zweite Programm ist 01-julia, Zeile 55, auf das Nötige gekürzt:

```fuga finding=W-KOSTEN-02@1 value=[0]
(let [n (+ 1 (round-int (seconds now)))] (take (range 5) n))
```

```fuga finding=W-KOSTEN-02@2 value=1.0 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defop bild [(xs (List Spur))] -> Float (let [t (seconds now) b (draw-strokes xs :grow (fn [s] t))] 1.0))
1.0
```

Ein eigener Operator, der wie eine solche Form heißt, ist keine:

```fuga clean value=0.0,0.01666666753590107
(defop sum [(x Float)] -> Float x)
(sum (seconds now))
```

Eine Liste, die direkt in einer Liste steht, zählt mit ihr ([[INCR-06]]) und bekommt keinen eigenen Hinweis:

```fuga finding=W-KOSTEN-02@1
[[(seconds now)] [1.0]]
```

Der Text des Hinweises nennt, was die Rate gibt; liest der Ausdruck daneben etwas, dessen Rate offen ist, ändert das nichts:

```pycon
>>> [f.text for f in every_tick(gather(read('[(+ (seconds now) (seconds tick-dt))]')))]
['[(+ (seconds now) (seconds tick-dt))] läuft nach den Raten in jedem Tick, wegen now']
```

Über ein Control kommt keine:

```fuga clean
(Control tiefe :default 3 :range [1 8])
(+ (seconds now) (fold 0.0 (range (control tiefe)) (fn [a i] (+ a 1.0))))
```

Die Rate geht durch einen Operator hindurch. Der Aufruf mit `now` ist nicht klein und hat sie; im Körper haben sie `(fold …)` und `(range n)`, denn eine Funktion wird dort gerechnet, wo sie aufgerufen wird ([[INCR-20]]), und in diesem Aufruf hat `n` sie. Der Aufruf mit `3` hat sie nicht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@3
(defop summe [(n Int)] -> Int (fold 0 (range n) (fn [a i] (+ a i))))
(+ (summe 3)
   (summe (round-int (seconds now))))
```

Ein Schlüsselwort nennt den Parameter, zu dem sein Argument gehört ([[DEFOP-25]]). Hier hat `by` die Rate und `n` nicht; der `fold` und `(range n)` laufen nicht in jedem Tick, nur der Aufruf:

```fuga finding=W-KOSTEN-02@4 value=0.0,0.06666667014360428
(defop total [(n Int) :by (by Float :default 1.0)] -> Float
  (let [s (fold 0.0 (range n) (fn [a i] (+ a 1.0)))]
    (* by s)))
(total 4 :by (seconds now))
```

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2,W-KOSTEN-02@4 value=0.0
(defop total [(n Int) :by (by Float :default 1.0)] -> Float
  (let [s (fold 0.0 (range n) (fn [a i] (+ a 1.0)))]
    (* by s)))
(total (round-int (seconds now)) :by 2.0)
```

In welcher Reihenfolge die Schlüsselwörter stehen, ändert daran nichts; ein Parameter ohne Argument hat die Rate seines Vorgabewerts, und der liest nichts ([[DEFOP-38]]):

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@3,W-KOSTEN-02@4
(defop f [(x Int) :a (a Int :default 1) :b (b Int :default 1)] -> Int (+
  (count [x a])
  (count [b])))
(f 4 :b (round-int (seconds now)) :a 2)
```

```fuga finding=W-KOSTEN-02@2 value=1
(defop f [(y Float) (x Int) :k (k Int :default 1)] -> Int (count [(+ x k)]))
(f (seconds now) 1)
```

Einem `fn` gibt der Aufruf seine Argumente nach dem Platz; `b` hat hier die Rate, `a` nicht:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2 value=2
(let [f (fn [a b] (+ (count [a])
  (count [b])))]
  (f 2 (round-int (seconds now))))
```

Wie jeden Befund gibt `check` den Hinweis auch dort, wo nichts den Operator aufruft ([[ADR-0019]]); sein Körper zählt dann, wie er dasteht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1 value=1
(defop nie [] -> Int (count [(round-int (seconds now))]))
1
```

Ein Binder von `match` und von `xfade` hat die Rate des Werts, den die Form ansieht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1
(match (seconds now) (x (fold 0.0 [x] (fn [a y] (+ a y)))))
```

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2
(defenum Licht (An (s Float)) (Aus))
(xfade (An (seconds now)) ((An s) (fold 0.0 [s] (fn [a x] (+ a x)))) ((Aus) 0.0))
```

Ein Schritt eines `|>` liest den Wert der Schritte vor ihm, denn er bekommt ihn als erstes Argument ([[INCR-09]]); hier läuft der `for-each` über eine Liste, die `now` liest, und sein Binder hat ihre Rate:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@1
(|> [1.0 (seconds now)] (for-each [t] [t]))
```

Ebenso bekommt ein Operator dort den Wert als ersten Parameter, hier `j`; der zweite, `k`, hat keine Rate:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@3 value=2
(defop g [(j Int) (k Int)] -> Int (+ (count [j])
  (count [k])))
(|> (round-int (seconds now)) (g 2))
```

Steht `now` im anderen Argument, ist es umgekehrt:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2,W-KOSTEN-02@3 value=2
(defop g [(j Int) (k Int)] -> Int (+ (count [j])
  (count [k])))
(|> 2 (g (round-int (seconds now))))
```

Läuft ein `for-each` über mehrere Sammlungen, hat jeder Binder die Rate der seinen; hier hat `t` sie, `x` nicht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@2,W-KOSTEN-02@4,W-KOSTEN-02@4 value=[2|2]
(for-each [x [1.0 2.0]
           t [(seconds now) 1.0]]
  (+ (count [x])
     (count [t])))
```

In der Funktion eines `fold` hat das Element die Rate der Sammlung, der Wert bis dahin die aller Argumente, denn er kommt aus dem Startwert und aus dem, was die Funktion vorher gerechnet hat. Hier hat `a` die Rate und mit ihm `[a]` und `(sum [a])`, `x` nicht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@2,W-KOSTEN-02@2 value=3.0
(fold (seconds now) [1.0 2.0] (fn [a x] (+ (sum [x])
  (sum [a]))))
```

Liegt `now` in der Sammlung, haben beide die Rate. Liest die Funktion selbst `now`, hat sie nur `a`, denn dorthin geht ihr Wert:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@2,W-KOSTEN-02@2,W-KOSTEN-02@3,W-KOSTEN-02@3
(fold 0.0 [(seconds now)] (fn [a x] (+
  (sum [x])
  (sum [a]))))
```

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@3,W-KOSTEN-02@3
(fold 0.0 [1.0] (fn [a x] (+ (seconds now) (+
  (sum [x])
  (sum [a])))))
```

`iterate`, `iterate-all` und `iterate-until` rufen ihre Funktion mit dem Wert bis dahin und der Nummer des Schritts auf. Der Wert kommt aus dem Startwert und aus dem, was die Funktion vorher gerechnet hat, die Nummer aus nichts mit einer Rate. Hier haben `x` und mit ihm `[x]` und `(sum [x])` die Rate, `i` nicht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@2,W-KOSTEN-02@2
(iterate (seconds now) 3 (fn [x i] (+
  (sum [x])
  (float (count [i])))))
```

Ebenso, wenn die Funktion selbst `now` liest, und bei allen drei Formen; bei `iterate-until` auch in der Funktion, die sagt, wann Schluss ist. Eine 1 ist die Form selbst, eine 2 `(sum [x])` oder `[x]`, eine 3 wäre `[i]`:

```pycon
>>> def lines(text):
...     return [f.line for f in every_tick(gather(read(text)))]
>>> for start, own in ('(seconds now)', '1.0'), ('1.0', '(seconds now)'):
...     step = f'(fn [x i] (+ {own} (+\n (sum [x])\n (float (count [i])))))'
...     print(lines(f'(iterate {start} 3 {step})'), lines(f'(iterate-all {start} 3 {step})'),
...           lines(f'(iterate-until {start} (fn [x i] (+ x {own})) (fn [x] (< 9.0\n (sum [x]))) :max 3)'))
[1, 2, 2] [1, 2, 2] [1, 2, 2]
[1, 2, 2] [1, 2, 2] [1, 2, 2]
```

Wie viele Schritte es sind, sagt nur, wie oft die Funktion läuft, und das gibt keine Rate, so wenig wie die Bedingung eines `if` seinen Zweigen:

```fuga finding=W-KOSTEN-02@1
(iterate 1.0 (round-int (seconds now)) (fn [x i] (+ (sum [x]) (float (count [i])))) :max 9)
```

```fuga clean
(if (< (seconds now) 1.0) (count [1]) 0)
```

In der Funktion von `filter`, `find`, `find-last`, `remove-where` und `update-where` hat das Element die Rate der Sammlung. Liest die Sammlung `now`, stehen Hinweise in Zeile 1 an der Form und an der Liste, in Zeile 2 an `(sum [x])` und `[x]`; liest es nur die Funktion, steht einer an der Form:

```pycon
>>> def lines(text):
...     return [f.line for f in every_tick(gather(read(text)))]
>>> for form, more in ('filter', ''), ('find', ''), ('find-last', ''), ('remove-where', ''), ('update-where', ' (fn [x] x)'):
...     print(form, lines(f'({form} [1.0 (seconds now)] (fn [x] (< 0.0\n (sum [x]))){more})'),
...           lines(f'({form} [1.0 2.0] (fn [x] (< (seconds now)\n (sum [x]))){more})'))
filter [1, 1, 2, 2] [1]
find [1, 1, 2, 2] [1]
find-last [1, 1, 2, 2] [1]
remove-where [1, 1, 2, 2] [1]
update-where [1, 1, 2, 2] [1]
```

Bekommt ein `fold` nichts, was eine Rate hat, haben auch die Parameter seiner Funktion keine:

```fuga clean
(+ (seconds now) (fold 0.0 [1.0] (fn [a x] (+ a (fold 0.0 [x] (fn [b y] (+ b y)))))))
```

Bindet das Programm `every` selbst, ist der Aufruf keine Umschreibung ([[LET-11]]), und was er bekommt, rechnet in jedem Tick:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1
(let [every (fn [a b] b)] (every 2 (count [(random)])))
```

Auf der GPU ist feste Arbeit je Texel und je Element klein ([[INCR-15]], F2 in [[ADR-0085]]). Das `generate` und das `iterate` in seinem Delegate bekommen deshalb keinen Hinweis, der `for-each` über einen Pool auf der GPU auch nicht:

```fuga clean size=2x1
(let [t (seconds now)]
  (generate (rel 1.0) (fn [p] (+ t (iterate p.uv.x 3 (fn [x i] (* x 0.5)))))))
```

```fuga clean
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (for-each [p ps] (* p (seconds now))))
```

Ein Aggregat über denselben Pool ist keine Arbeit je Element, und ein Pool auf der CPU liegt nicht auf der GPU:

```fuga finding=W-KOSTEN-02@2
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (count (for-each [p ps] (* p (seconds now)))))
```

```fuga finding=W-KOSTEN-02@2
(let [ps (pool Float :capacity 2 :domain :cpu)]
  (for-each [p ps] (* p (seconds now))))
```

Ob ein Aufruf eines Operators klein ist, kann an einem Operator der Bibliothek hängen, den das Modell nicht kennt; hat der Aufruf eine Rate, hält es dort an (Kasten `library` in [[20-expressions]]):

```pycon
>>> facts = gather(read('(defop f [(x Float)] -> Float (wackeln x))\n(f (seconds now))'))
>>> list(every_tick(facts)), facts.undetermined
([], ['library: Operator wackeln in Zeile 1', 'library: ob wackeln in Zeile 1 klein ist'])
```

Wo nur der Körper eines `every-when` etwas rechnet, gibt es keinen Hinweis ([[INCR-30]]). `tick-dt` und `tick-rate` geben keine Rate ([[INCR-35]]). Durch einen Port, ein `Stored`, `(entered?)` und einen Reset geht die Rate hindurch ([[INCR-36]] bis [[INCR-39]]). Wo das Modell die Rate je Ausprägung bräuchte, hält es am Kasten `rates` in [[71-incremental]] an.

Ruft ein Programm einen Operator auf der CPU und in einem GPU-Körper auf, zählt für die Schleife in ihm auf jeder Seite nur, was dort steht: welche Argumente er bekommt, in welchem Kontext er läuft, und ob ein `every-when` um ihn liegt. Auf der GPU ist die Schleife klein ([[INCR-43]]), und auf der CPU läuft sie hier nur im `every-when`:

```fuga clean size=2x1 value=2x1[0.15625;0.21875]
(defop kette [(x Float) (t Float)] -> Float
  (iterate x 3 (fn [y i] (* y (+ t 0.5)))))
(let [a (every-when true (kette 1.0 (seconds now)))]
  (generate (rel 1.0) (fn [p] (+ a (kette p.uv.x (seconds now))))))
```

Ein Aufruf, der über ein Raster geliftet ist, rechnet je Texel:

```fuga clean size=2x1 value=2x1[0.0;0.0]
(defop kette [(x Float)] -> Float
  (iterate (seconds now) 2 (fn [y i] (* y x))))
(let [r (generate (rel 1.0) (fn [p] p.uv.x))
      a (every-when true (kette 1.0))]
  (+ a (kette r)))
```

Ein Operator, den nur er selbst aufruft, rechnet so, wie er dasteht, also außerhalb jedes `every-when`:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@1 value=1
(defop g [(n Int)] -> Int (if (< n 1) (count [(floor-int (seconds now))]) (g (- n 1))))
1
```

Auch was er aufruft, rechnet dann dort, hier `kette` auf beiden Seiten:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@2,W-KOSTEN-02@2 size=2x1 value=2x1[0.0;0.0]
(defop kette [(x Float)] -> Float (iterate x 3 (fn [y i] (* y (seconds now)))))
(defop g [(n Int)] -> Float (if (< n 1) (kette 1.0) (g (- n 1))))
(generate (rel 1.0) (fn [p] (kette p.uv.x)))
```

Liest die GPU, was nur die CPU schreibt, gelten die Raten, die der Operator dort bekommt:

```fuga finding=E-GPU-06@5,W-KOSTEN-02@5,W-KOSTEN-02@5
(Stored a :type Float :else 0.0)
(defop merke [(x Float)] -> Unit (Save a x))
(defop tief [(x Float)] -> Float (if (> x 1.0) x (tief 2.0)))
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (do (merke (seconds now)) (for-each [q ps] (+ q (tief (stored a))))))
```

Was auf beiden Seiten nicht klein ist und auf der CPU in jedem Tick läuft, wird einmal genannt, hier in Zeile 1 die Liste und ihre Summe; auf der GPU ist die Liste ohnehin ein Fehler ([[GPU-29]]):

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,E-GPU-04@3,W-KOSTEN-02@3 size=2x1
(let [k (fn [x] (sum [x (seconds now)]))
      a (k 1.0)]
  (generate (rel 1.0) (fn [p] (+ a (k p.uv.x)))))
```

Ein Zweig eines `match` ist kein Aufruf, womit er auch beginnt. Hier bindet das Muster `count` den Wert ([[MATCH-02]]); die Hinweise stehen am `match`-Wert, an seinem `range` und an der Liste:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@2 ticks=1
(match (count (range (floor-int (seconds now))))
  (count [now]))
```

Der Aufruf einer Methode zählt wie der eines `defop`, und was mit einer Instanz von `Lerp` mischt, zählt mit deren Körper ([[INCR-18]]). Alle drei Programme zählen in jedem Tick drei Elemente:

```fuga finding=W-KOSTEN-02@2 ticks=1
(defop hell [(a Float)] -> Float (+ a (float (count (range 3)))))
(hell (seconds now))
```

```fuga finding=W-KOSTEN-02@3 ticks=1
(definterface Hell [t] (hell [(a t)] -> Float))
(instance Hell Float (hell [a] (+ a (float (count (range 3))))))
(hell (seconds now))
```

```fuga finding=W-KOSTEN-02@3 ticks=1
(defrecord S (n Float))
(instance Lerp S (lerp [a b w] (S :n (+ a.n (float (count (range 3)))))))
(let [s (mix (S :n (seconds now)) (S :n 1.0) 0.5)] s.n)
```

Ist der Körper klein, gibt es keinen Hinweis, auch wenn eine andere Instanz derselben Methode es nicht ist:

```fuga clean ticks=1
(definterface Hell [t] (hell [(a t)] -> Float))
(instance Hell Int (hell [a] (float (count (range 3)))))
(instance Hell Float (hell [a] a))
(+ (hell (seconds now)) (hell 3))
```

Eine Methode ist auch dann eine, wenn sie heißt wie eine Form; hier ist nur sie falsch, weil ihr Interface keine solche hat ([[IFACE-09]]):

```fuga finding=E-TYP-16@2 ticks=1
(definterface Hell [t] (hell [(a t)] -> Float))
(instance Hell Float (let [a] (+ a 1.0)))
1
```

Welche Rate ein Name hat, den zwei Definitionen definieren, zeigt erst die Reparatur ([[TYPE-33]]); nur in einer der beiden steht `now`:

```fuga finding=E-NAME-02@2
(defop f [] -> Float (seconds now))
(defop f [] -> Float 1.0)
(count [(f)])
```

```fuga finding=E-NAME-02@2,E-NAME-02@3
(defop f [] -> Float (seconds now))
(defop f [] -> Float (seconds now))
(defop f [] -> Float 1.0)
(count [(f)])
```

```fuga finding=E-NAME-02@2
(defisland a :tick 60 :out [(n Float :init 0.0)] (send (seconds now) -> n))
(defisland a :tick 60 :out [(n Float :init 0.0)] (send 1.0 -> n))
(count [(port a n)])
```

Ein Name mit zwei Definitionen ist wie ein Loch ([[TYPE-33]]): Welche gilt, sagt nichts, also auch nicht, ob ein Aufruf liest. Er gibt keine Rate, gleich welche der beiden vorn steht:

```fuga finding=E-NAME-02@2
(defop takt [] -> Int (floor-int (seconds now)))
(defop takt [(x Float)] -> Float x)
(count [(takt)])
```

```fuga finding=E-NAME-02@2
(defop takt [(x Float)] -> Float x)
(defop takt [] -> Int (floor-int (seconds now)))
(count [(takt)])
```

Was sonst dort steht, hat seine:

```fuga finding=E-NAME-02@2,W-KOSTEN-02@3,W-KOSTEN-02@3
(defop takt [] -> Int (floor-int (seconds now)))
(defop takt [(x Float)] -> Float x)
(count [(takt) (floor-int (seconds now))])
```

## Modell

```python
RATED = ('random', 'random2', 'random3', 'new-id')      # forms whose value changes in every tick (INCR-13, RAND-07)
TICKING = ('now',) + RATED                               # the rate "in jedem Tick" (INCR-13)
HANDED = {'fold': ((0, 1, 2), (1,)), 'filter': ((0,),), 'find': ((0,),), 'find-last': ((0,),), 'remove-where': ((0,),),
          'update-where': ((0,),), 'iterate': ((0, 2), ()), 'iterate-all': ((0, 2), ()), 'iterate-until': ((0, 1), ())}      # for each parameter of the delegate, the arguments of the call it gets its value from


@rule('INCR-28')
def every_tick(facts):
    """W-KOSTEN-02 where something that is not small has the rate "in jedem Tick" and computes outside the body of an
    every-when (INCR-30) and the start value of a prev: in each instance, by what it reads itself, or in some
    instance, where all run outside. A program that reads nothing with a rate of its own has no rate."""
    if not parts_of(facts.top, facts)[0]:
        return
    alone, joined, found = rates_of(facts, None), {side: rates_of(facts, side) for side in ('CPU', 'GPU')}, []
    for node, side in [(node, side) for node in costly(facts) for side in sorted(computes_on(node.path, facts))]:
        rate = rate_now(rate_parts(node, facts), joined[side]) if node.path not in found else ()
        runs = runs_where(node.path, facts, side)
        if not rate or runs == {'in'} or any(read(node, facts) for read in READ_ELSEWHERE):
            continue
        what = f'{text_of(node)} in Zeile {node.line}'
        try:
            if not not_small(node, facts, side == 'GPU'):
                continue
        except Unspecified as stop:
            facts.undetermined.append(str(stop))
            continue
        exact = runs == {'out'} and not {'instance', 'over'} & rate
        alone_rate = rate_now(rate_parts(node, facts), alone)
        sure = [r for r in TICKING if r in alone_rate and 'out' in runs or r in rate and exact]
        if sure:
            found.append(node.path)
            yield Finding('W-KOSTEN-02', node.line, f'{text_of(node)} läuft nach den Raten in jedem Tick, wegen '
                          + ', '.join(sure))
        else:
            leave_open(facts, 'rates', f'ob {what} in jedem Tick läuft')


def costly(facts):
    """What may not be small: a list or a map written out, but not one written directly in another (INCR-06), a form that
    runs over a collection (INCR-17), a call of a defop or a method, and what mixes with an instance (INCR-18)."""
    vectors = facts.notes.get('vectors', []) + facts.notes.get('maps', [])
    called = {u.path for u in facts.uses + mixes(facts) if leads(u, facts)}
    for tree in facts.top:
        for n in nodes_in(tree):
            if any(v is n for v in vectors):
                outer = node_at(facts.top, n.path[:-1]) if len(n.path) > 1 else None
                if not any(v is outer for v in vectors):
                    yield n
            elif is_call(n) and (built_in(n, facts) in LOOPS or n.items[0].path in called):
                yield n


def rate_parts(node, facts):
    """What the rate of an expression comes from: what it reads that has a rate of its own, and the names, ports,
    Stored, bits of contexts and state whose rate it gets (INCR-36 to INCR-39). The start value
    of a prev gives none, since it runs in one tick only (PREV-06); neither does a control, a device, a trigger or
    the show (nf-abschluss.md Abschnitt 5, Punkt 11; F3a in ADR-0085), nor tick-dt, tick-rate and what computes with
    them (INCR-35)."""
    starts, islands = start_values(facts), written_islands(facts.top) + ['main']
    own, names = set(), set()
    for u in facts.uses:
        if lies_in(u.path, node.path) and not any(lies_in(u.path, s) for s in starts):
            if u.binding is None and u.name in TICKING:
                own.add(u.name)
            elif u.binding is not None and not lies_in(u.binding.place, node.path):
                names.add(name_key(u.binding))
    for n in nodes_in(node):
        head = None if any(lies_in(n.path, s) for s in starts) else built_in(n, facts)
        if head in RATED:
            own.add(head)
        elif head == 'port' and len(n.items) > 2 and text_of(n.items[1]) in islands:
            names.add(('port', text_of(n.items[1]), text_of(n.items[2])))
        elif head == 'stored' and len(n.items) > 1:
            names.add(('stored', text_of(n.items[1])))
    if node.path != defop_around(node.path, facts):      # what the text of a defop reads by its contexts, each call of it reads
        names |= {(word, s) for word, sites in (('entered?', entry_sites), ('state', state_sites)) for s in sites(facts)
                  if lies_in(s, node.path) and not any(lies_in(s, p) for p in starts)}
    return own, names


def entry_sites(facts):
    """The places whose value hangs on whether the contexts around them run: each (entered?), and each place that names
    a defop with one in its body (ENTER-02)."""
    sites, new = set(), {n.path for tree in facts.top for n in nodes_in(tree) if built_in(n, facts) == 'entered?'}
    while new:
        sites |= new
        new = {p for s in new if defop_around(s, facts) for p in named_at(node_at(facts.top, s[:1]), facts)} - sites
    return sites


def start_values(facts):
    """The places of the start values: what computes only where a reader finds no previous value (PREV-06)."""
    return [p.start.path for p in facts.notes.get('prevs', []) if p.start is not None]


def forms_around(path, facts):
    """The calls around the part at this place, from the inside out, each with the number of its part that holds it."""
    for i in reversed(range(1, len(path))):
        form = node_at(facts.top, path[:i])
        if is_call(form):
            yield form, path[i]


def forms_through(path, facts, joined, seen=()):
    """The forms around this place, also around the fn it stands in; joined, in a defop also those around each place
    on that side that names it (ENTER-02)."""
    yield from forms_around(path, facts)
    operator = defop_around(path, facts)
    if joined and operator and operator not in seen:
        for place in named_on(node_at(facts.top, operator), facts, joined):
            yield from forms_through(place, facts, joined, seen + (operator,))


def defop_around(path, facts):
    """The place of the defop this place stands in (DEFOP-06), and nothing elsewhere."""
    top = node_at(facts.top, path[:1])
    return top.path if is_call(top) and top.items[0].text == 'defop' else ()


def resetting(path, facts, joined):
    """What decides whether the state at this place begins anew: the condition of each reset-when around it, and for
    the branch k of an xfade with :inactive :reset, which stands for (reset-when (entered?) k), what decides whether
    that branch runs (FADE-25); for a line of a states, all of the states (STATES-18)."""
    out = []
    for form, k in forms_through(path, facts, joined):
        if form.items[0].text == 'reset-when' and k >= 2:
            out.append(form.items[1])
        elif form.items[0].text == 'states' and text_of(form.items[k - 1]) != ':events':
            out.append(form)
        elif form.items[0].text == 'xfade' and xfade_parts(form) is not None and resets(form) and form.items[k] in xfade_parts(form)[2]:
            out += deciding(form.items[k].path, facts, joined)
    return out


def state_sites(facts):
    """The places where state arises: a cell, an every-when, a form with state, a call of a defop that has state
    (ADR-0042 Z1). The bit of a context has sites of its own."""
    return {p.place for p in facts.notes.get('prevs', [])} | {n.path for n in facts.notes.get('every-whens', [])} | {
        n.path for n, what in library_cells(facts)} | {c.path for c, cell, read in derived(facts) if cell is not None}


def name_key(b):
    return b.place, b.index, b.name


def rate_now(parts, rates):
    """The rate of an expression, with the rates of names, ports and Stored as far as they are known."""
    own, names = parts
    return frozenset(own).union(*(rates.get(k, frozenset()) for k in names))


def rates_of(facts, joined):
    """The rate of each name, each port, each Stored, the bit of each context and all state: the least rates the
    equations allow, so that the rate of a cell does not count its own previous value (INCR-29). joined: the side on
    which something computes ('CPU' or 'GPU'); then a parameter has the rates its arguments have in any instance there;
    or None, and it has none. Each comes from groups of expressions; beside one
    where the model joins more than it must stands the word 'over', and it goes into the rate."""
    equations = {name_key(u.binding): name_parts(u.binding, facts, joined) for u in facts.uses if u.binding is not None}
    for n in (n for tree in facts.top for n in nodes_in(tree) if is_call(n)):
        head = built_in(n, facts)
        if head == 'port' and len(n.items) > 2:
            island, port = text_of(n.items[1]), text_of(n.items[2])
            equations[('port', island, port)] = [(sent(island, port, facts, joined), None)]
        elif head == 'Save' and len(n.items) > 2:
            equations.setdefault(('stored', text_of(n.items[1])), []).append(([n.items[2]] + deciding(n.path, facts, joined), None))
    equations |= {('entered?', s): [(deciding(s, facts, joined, bit=True), None)] for s in entry_sites(facts)}
    equations |= {('state', s): [(resetting(s, facts, joined), None)] for s in state_sites(facts)}
    equations = {k: [(parts_of(nodes, facts), word) for nodes, word in groups] for k, groups in equations.items()}
    rates, changed = {}, True
    while changed:
        changed = False
        for k, groups in equations.items():
            found = [(rate_now(parts, rates), word) for parts, word in groups]
            rate = frozenset().union(*(r | {word} if r and word else r for r, word in found))
            if rate != rates.get(k, frozenset()):
                rates[k], changed = rate, True
    return rates


def parts_of(nodes, facts):
    """What the rate of these expressions together comes from; the word 'instance' stands for a value only an instance
    knows."""
    parts = [({n}, set()) if isinstance(n, str) else rate_parts(n, facts) for n in nodes]
    return set().union(*(p[0] for p in parts)), set().union(*(p[1] for p in parts))


def sent(island, port, facts, joined):
    """What gives a port of an island of the program its value: what each send to it in the island sends, and what
    decides whether it runs. A defop sends to no port of an island (EFFECT-20)."""
    trees = expressions(facts.top) if island == 'main' else [
        t for t in facts.notes.get('islands', []) if island_head(t).name.text == island]
    return [part for n, target in facts.notes.get('sends', []) if target == port and any(lies_in(n.path, t.path) for t in trees)
            for part in [n.items[1]] + deciding(n.path, facts, joined)]


def deciding(path, facts, joined, bit=False):
    """What decides whether the contexts around this place run or begin anew (ENTER-01): the condition, the value, the
    weights or the collection of each form that makes one; joined, in a defop also of those around each place that
    names it. For the bit that an (entered?) in a condition of a cond reads, the conditions before it decide nothing: its
    context is the one around the cond (COND-03)."""
    out = []
    for form, k in forms_through(path, facts, joined):
        if context_at(form, k, facts) and not any(form is s for s in facts.notes.get('sequences', [])) and not (bit and not out and goes_on(form.items[k])):
            out.append(form.items[1])
    return out


def name_parts(b, facts, joined):
    """What gives a name its value, as groups of expressions, each with the word for how its rate comes: the value of a
    let, a collection of a for-each, what a match or an xfade looks at, the start value and the source of an input of
    an island, a defop by its text, a record or an enum by nothing, a method too, which reads nothing but its parameters
    (E-FREI-01), a parameter by its arguments. Any other name has a rate only an instance knows (kern 9.4)."""
    form = node_at(facts.top, b.place)
    around = node_at(facts.top, b.place[:-1]) if len(b.place) > 1 else None
    head = form.items[0].text if is_call(form) and not (is_call(around) and around.items[0].text == 'instance') else None      # a method, whatever its name
    if head == 'let':
        return [([let_parts(form)[1][b.index]], None)]
    if head == 'for-each':
        pairs = each_parts(form)[0]
        return [([c for i, (n, c) in enumerate(pairs) if b.index in (i, len(pairs))], None)]
    if is_call(around) and around.items[0].text in ('match', 'xfade'):
        return [([around.items[1]], None)]
    if says_nothing(b, facts):                           # like a hole (TYPE-33)
        return []
    if head == 'defop' and b.index is None:
        return [([form], None)]
    if head in ('defrecord', 'defenum', 'definterface'):
        return []
    if head == 'defisland':
        entry = next(e for i, e in facts.notes.get('inputs', []) if i is b)
        source = text_of(entry.get(':from')) if entry.get(':from') is not None else None
        return [([entry.get(':init')] if entry.get(':init') is not None else [], None),
                (sent(source, entry.name.text, facts, joined), None)]
    if head in ('fn', 'defop') and not joined:
        return []
    if head in ('fn', 'defop'):
        return [arguments_at(p, form, b.index, facts) for p in named_on(form, facts, joined)]
    holding = next((f for f, k in forms_around(b.place, facts) if f.items[0].text == 'states' and len(b.place) - len(f.path) in (1, 2)), None)
    if holding is not None:                              # a name of a group or behind :on (STATES-09): all of the states gives it
        return [([holding], None)]
    return [(['instance'], None)] if joined else []


def calling(place, facts):
    """The call that runs the function named at this place: a call with it at its head, or a form over a collection
    that gets it; None where it goes on as a value."""
    holder = node_at(facts.top, place[:-1]) if len(place) > 1 else None
    return holder if is_call(holder) and (place[-1] == 0 or built_in(holder, facts) in OVER_COLLECTION + ONCE) else None


def arguments_at(place, function, index, facts):
    """What the call that runs the function named at this place gives its parameter with this number: its argument or
    its default; where a form over a collection calls it, what HANDED names, and where that does not say it, all
    arguments, more than it must."""
    holder = calling(place, facts)
    if holder is None:
        return ['instance'], None
    arguments = list(holder.items[1:])
    given = HANDED.get(built_in(holder, facts), ())
    if index < len(given):
        return [arguments[i] for i in given[index] if i < len(arguments)], None
    if place[-1] != 0:
        return arguments, 'over'
    if function.items[0].text == 'fn':
        return arguments[index:index + 1], None
    return [e for b, e in params_given(holder, function, facts) if b.index == index], None


def runs_where(path, facts, side):
    """Where the part at this path computes on this side: in the body of an every-when or a start value ('in'), outside ('out'), or
    in a function that goes on as a value ('value'), as a method of an interface does. A function computes where it is
    called (INCR-20), also by a form over a collection; one that nothing calls, as it is written, but as in an every-when
    where a hole may still call it there (FIND-17)."""
    return called_where(path, facts, side, ()) or {'in' if any(calling_holes(form, facts) for form in functions_around(path, facts)) else 'out'}


def called_where(path, facts, side, seen):
    for form, k in forms_around(path, facts):
        head = form.items[0].text
        if built_in(form, facts) in ('every-when', 'every') and k >= 2 or form.items[k].path in start_values(facts):
            return {'in'}
        if head == 'instance':
            return {'value'}
        if head in ('fn', 'defop'):
            if form.path in seen:
                return set()
            places = named_on(form, facts, side)
            return set().union(*(called_where(calling(p, facts).path, facts, side, seen + (form.path,))
                                 if calling(p, facts) is not None else {'value'} for p in places)) if places or calling_holes(form, facts, seen) else {'out'}
    return {'out'}
```
