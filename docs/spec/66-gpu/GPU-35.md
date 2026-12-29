---
type: rule
id: GPU-35
title: "Nativer Operator pro Element"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
diagnostic: E-GPU-07
---
# GPU-35 Nativer Operator pro Element

> Ein nativer Operator pro Element einer GPU-Sammlung ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „nativer Operator pro Element“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 10 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-07`; der Ausweg ist ein Operator über die ganze Sammlung (F39). `(Teilchen :pos (schubse t.pos))` im Körper eines `for-each` über einen GPU-Pool. Kennt das Modell `schubse` nicht, hält es an:

```fuga clean open=library
(let [ps (pool Float :capacity 2)]
  (for-each [t ps] (schubse t)))
```

Erklärt ihn ein `defnative` ([[NATIVE-22]]), ist es der Fehler, in der Zeile des Aufrufs:

```fuga finding=E-GPU-07@4 open=native-code
(defnative schubse [(x Float)] -> Float
  :crate "fugator-test" :symbol "schubse" :pure :deterministic)
(let [ps (pool Float :capacity 2)]
  (for-each [t ps] (schubse t)))
```

Ebenso je Texel, auch durch einen Operator hindurch, und wenn der Aufruf über ein Raster gehoben ist ([[RASTER-30]]):

```fuga finding=E-GPU-07@4,E-GPU-07@5 open=native-code size=2x1
(defnative schubse [(x Float)] -> Float
  :crate "fugator-test" :symbol "schubse")
(defop weiter [(x Float)] -> Float (schubse x))
(let [a (generate (rel 1.0) (fn [p] (weiter 1.0)))
      b (schubse a)]
  b)
```

Dass er auf der GPU rechnet, ändert nichts:

```fuga finding=E-GPU-07@3 open=native-code size=2x1
(defnative schubse [(x Float)] -> (GpuValue Float)
  :crate "fugator-test" :symbol "schubse" :domain :gpu)
(generate (rel 1.0) (fn [p] (schubse 1.0)))
```

Der Delegate von `filter` ist kein GPU-Körper ([[GPU-05]]), aber er rechnet je Element des Pools; auch dort ist es der Fehler, und über einen Pool mit `:domain :cpu` nicht:

```fuga finding=E-GPU-07@5,E-GPU-07@6 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(let [ps (pool Float :capacity 2)
      cs (pool Float :capacity 2 :domain :cpu)
      a (filter ps (fn [x] (hell x)))
      b (filter ps hell)
      c (filter cs hell)]
  1)
```

```fuga finding=E-GPU-07@3 open=native-code
(defnative hell [(x Int)] -> Bool
  :crate "fugator-test" :symbol "hell")
(filter (do (pool Int :capacity 2)) hell)
```

Für den Delegate hinter `:init` gilt dasselbe ([[GPU-88]]).

Auch wo die Funktion von woanders kommt, ist es der Fehler, ob als Argument oder als das, was ein Aufruf zurückgibt. Er steht, wo dort ihr Name steht, und, wo dort ein `fn` steht, in dessen Körper:

```fuga finding=E-GPU-07@6 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(f (Fn [Float] Bool))] -> Float
  (let [ps (filter (pool Float :capacity 2) f)] 1.0))
(sieb
  hell)
```

```fuga finding=E-GPU-07@4 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop pruefe [] -> (Fn [Float] Bool)
  (fn [x] (hell x)))
(let [f (pruefe) ps (filter (pool Float :capacity 2) f)]
  1)
```

Ebenso als `:default` eines Parameters, wo ein Aufruf nichts anderes gibt oder keiner da ist:

```fuga finding=E-GPU-07@3 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)] n))
(+ (sieb 1) (sieb 2 :f (fn [x] true)))
```

```fuga clean open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)] n))
(sieb 2 :f (fn [x] true))
```

```fuga finding=E-GPU-07@3 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)] n))
1
```

Ruft vielleicht erst ein Loch den Operator, kann dort ein anderer Delegate stehen ([[FIND-17]]); ein Loch, in dem eine Zahl im Text stehen muss, und eines im Operator selbst rufen ihn nicht:

```fuga clean open=native-code unfinished=5
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)] n))
(+ 1 _)
```

```fuga finding=E-GPU-07@3 open=native-code unfinished=5
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)] n))
(history 1 :depth _)
```

```fuga finding=E-GPU-07@3 open=native-code unfinished=4
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)] (+ n _)))
1
```

```fuga finding=E-GPU-07@5 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(f (Fn [Float] Bool))] -> Float
  (let [ps (filter (pool Float :capacity 2) f)] 1.0))
(defop hellste [:f (f (Fn [Float] Bool) :default hell)] -> Float
  (sieb f))
1
```

Ruft ihn auch das Programm selbst, ändert das Loch daran nichts, auch wo der Name zwei Definitionen hat ([[TYPE-36]]):

```fuga finding=E-GPU-07@3,E-NAME-02@5 open=native-code unfinished=6
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)] n))
(defop sieb [(n Int) (k Int)] -> Int k)
(+ (sieb 2) _)
```

Dasselbe gilt in einem Körper auf der GPU. Hier läuft `hell` nie, denn der Aufruf gibt etwas anderes:

```fuga clean open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop pruef [(x Float) :f (f (Fn [Float] Bool) :default hell)] -> Bool (f x))
(let [ps (filter (pool Float :capacity 2) (fn [x] (pruef x :f (fn [y] true))))]
  1)
```

Rechnet der `:default` selbst mit fremdem Code, zählt das, wo er gilt, wie ein Argument an seiner Stelle, in der Zeile des Aufrufs:

```fuga finding=E-GPU-07@6 open=native-code
(defnative roh [(x Float)] -> Float
  :crate "fugator-test" :symbol "roh")
(defop dazu [(x Float) :k (k Float :default (roh 1.0))] -> Float (+ x k))
(let [ps (pool Float :capacity 2) a (for-each [x ps] (dazu x :k 2.0))]
  (for-each [x ps]
    (dazu x)))
```

Ruft der Körper einen Parameter, steht der Fehler an diesem Aufruf:

```fuga finding=E-GPU-07@4 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop zaehle [(f (Fn [Float] Bool))] -> Float
  (let [ps (for-each [x (pool Float :capacity 2)] (if (f x) 1 0))] 1.0))
(zaehle hell)
```

Welcher Aufruf die Funktion gibt, hält der Prüfer auseinander. `zu` macht aus einer Funktion eine andere; über dem Pool läuft hier nur die aus `klein`, und `hell` läuft über die Liste auf der CPU:

```fuga clean open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop klein [(x Float)] -> Bool (< x 1.0))
(defop zu [(f (Fn [Float] Bool))] -> (Fn [Float] Bool)
  (fn [x] (f x)))
(let [ps (filter (pool Float :capacity 2) (zu klein))]
  (count (filter [1.0] (zu hell))))
```

```fuga finding=E-GPU-07@5 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop klein [(x Float)] -> Bool (< x 1.0))
(defop zu [(f (Fn [Float] Bool))] -> (Fn [Float] Bool)
  (fn [x] (f x)))
(let [ps (filter (pool Float :capacity 2) (zu hell))]
  (count (filter [1.0] (zu klein))))
```

Das gilt auch, wo ein solcher Aufruf in einem anderen steht. `und` ruft beide Funktionen, `nur` ruft die zweite nie:

```fuga finding=E-GPU-07@5 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop klein [(x Float)] -> Bool (< x 1.0))
(defop und [(f (Fn [Float] Bool)) (g (Fn [Float] Bool))] -> (Fn [Float] Bool)
  (fn [x] (if (f x) (g x) false)))
(let [ps (filter (pool Float :capacity 2) (und (und klein klein) hell))]
  1)
```

```fuga clean open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop klein [(x Float)] -> Bool (< x 1.0))
(defop nur [(f (Fn [Float] Bool)) (g (Fn [Float] Bool))] -> (Fn [Float] Bool)
  (fn [x] (f x)))
(let [ps (filter (pool Float :capacity 2) (nur klein (nur hell klein)))]
  1)
```

Auch ein zweiter Name für `zu` ändert daran nichts:

```fuga finding=E-GPU-07@4 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop zu [(f (Fn [Float] Bool))] -> (Fn [Float] Bool)
  (fn [x] (f x)))
(let [macht zu
      ps (filter (pool Float :capacity 2) (macht hell))]
  1)
```

Nimmt eine Methode die Funktion, zählt die Instanz, die der Aufruf nimmt, auch durch einen generischen Operator hindurch. Über einen Pool läuft hier `klein`, und `hell` läuft über eine Liste:

```fuga clean open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop klein [(x Float)] -> Bool (< x 1.0))
(definterface Sieb [t] (sieb [(x t) (f (Fn [Float] Bool))] -> Float))
(instance Sieb Float (sieb [x f] (let [a (filter (pool Float :capacity 2) f)] 1.0)))
(instance Sieb Int (sieb [x f] (let [a (filter [1.0] f)] 1.0)))
(defop um [(x t) (f (Fn [Float] Bool))] -> Float :where [(Sieb t)] (sieb x f))
(+ (um 1.0 klein) (um 1 hell))
```

```fuga finding=E-GPU-07@8 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop klein [(x Float)] -> Bool (< x 1.0))
(definterface Sieb [t] (sieb [(x t) (f (Fn [Float] Bool))] -> Float))
(instance Sieb Float (sieb [x f] (let [a (filter (pool Float :capacity 2) f)] 1.0)))
(instance Sieb Int (sieb [x f] (let [a (filter [1.0] f)] 1.0)))
(defop um [(x t) (f (Fn [Float] Bool))] -> Float :where [(Sieb t)] (sieb x f))
(+ (um 1.0 hell) (um 1 klein))
```

Auch ein `fn`, das ein solcher Operator zurückgibt, behält den Typ des Aufrufs:

```fuga finding=E-GPU-07@8 open=native-code
(defnative roh [(x Float)] -> Float
  :crate "fugator-test" :symbol "roh")
(definterface Mass [t] (mass [(a t)] -> Float))
(instance Mass Float (mass [a] (roh a)))
(instance Mass Int (mass [a] 1.0))
(defop ab [(k t)] -> (Fn [Float] Float) :where [(Mass t)] (fn [x] (+ x (mass k))))
(let [ps (pool Float :capacity 2) f (ab 1) a (for-each [x ps] (f x)) g (ab 1.0)]
  (for-each [x ps] (g x)))
```

Ein Operator, der sich selbst ruft, darf dabei eine Funktion um die andere legen:

```fuga finding=E-GPU-07@5,E-GPU-07@6 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop oft [(f (Fn [Float] Bool)) (n Int)] -> Int
  (if (< n 1) (let [ps (filter (pool Float :capacity 2) f)] n)
      (oft (fn [x] (if (hell (* x 2.0)) (f x) false)) (- n 1))))
(oft hell 2)
```

Läuft davon nur ein Teil über dem Pool, zählt auch nur der; hier läuft `hell` allein über die Liste:

```fuga clean open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop klein [(x Float)] -> Bool (< x 1.0))
(defop oft [(f (Fn [Float] Bool)) (g (Fn [Float] Bool)) (n Int)] -> Int
  (let [ps (filter (pool Float :capacity 2) f) k (count (filter [1.0] g))]
    (if (< n 1) k (oft (fn [x] (f x)) g (- n 1)))))
(oft klein hell 2)
```

Reicht er eine nur weiter, bleibt sie, was sie ist:

```fuga finding=E-GPU-07@4 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop zu [(f (Fn [Float] Bool))] -> (Fn [Float] Bool)
  (fn [x] (f x)))
(defop mal [(f (Fn [Float] Bool)) (n Int)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)] (if (< n 1) n (mal f (- n 1)))))
(mal (zu hell) 2)
```

Auch ein Typ darf dabei um den anderen kommen; jedem Aufruf folgt der Prüfer einmal:

```fuga clean open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop tief [(x t) (n Int)] -> Int
  (if (< n 1) 0 (tief [x] (- n 1))))
(if (hell 1.0) (tief 1.0 2) 0)
```

Was neben der Funktion steht, rechnet einmal und nicht je Element. Hier läuft `schwelle` einmal auf der CPU:

```fuga clean open=native-code
(defnative schwelle [(n Int)] -> Float
  :crate "fugator-test" :symbol "schwelle")
(let [ps (pool Float :capacity 2)
      a (filter ps (let [k (schwelle 3)] (fn [x] (< x k))))]
  1)
```

Über die ganze Sammlung und über ein ganzes Raster darf er rechnen, und in einem `for-each` über eine Liste läuft er auf der CPU:

```fuga clean open=native-code size=2x1
(defnative glaette [(t (Texture Float))] -> (Texture Float)
  :crate "fugator-test" :symbol "glaette" :domain :gpu)
(glaette (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=native-code
(defnative schubse [(x Float)] -> Float
  :crate "fugator-test" :symbol "schubse")
(for-each [t [1.0 2.0]] (schubse t))
```

`delay` ist auch nativ ([[NATIVE-01]]); je Element ist es derselbe Fehler, um die ganze Sammlung darf es stehen:

```fuga finding=E-GPU-07@2
(let [ps (pool Float :capacity 2)]
  (for-each [t ps] (delay t 0.05)))
```

```fuga clean value=gpu<1.0|1.0>,gpu<1.0|1.0>
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (delay ps 0.05))
```

Welches `wuerfle` gemeint ist, zeigt erst die Reparatur ([[TYPE-33]]):

```fuga finding=E-NAME-02@3 open=native-code
(defnative wuerfle [(i Int)] -> Float
  :crate "fugator-test" :symbol "wuerfle")
(defop wuerfle
  [(i Int)] -> Float 0.5)
(pool Float :capacity 2 :init wuerfle)
```

Welches `nur` gemeint ist, zeigt erst die Reparatur ([[TYPE-33]]); keines der beiden gibt hier `hell` zurück:

```fuga finding=E-NAME-02@5 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop klein [(x Float)] -> Bool (< x 1.0))
(defop nur [(f (Fn [Float] Bool)) (g (Fn [Float] Bool))] -> (Fn [Float] Bool) f)
(defop nur [(f (Fn [Float] Bool)) (g (Fn [Float] Bool))] -> (Fn [Float] Bool) (fn [x] (f x)))
(let [ps (filter (pool Float :capacity 2) (nur klein hell))] 1)
```

Ebenso, ob der Aufruf in Zeile 7 die Vorgabe von `f` ersetzt:

```fuga finding=E-NAME-02@6 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)]
    n))
(defop sieb [(n Int) (k Int)] -> Int k)
(sieb 2 :f (fn [x] true))
```

Nennt der Aufruf `:f` nicht, bleibt die Vorgabe bei jeder Reparatur, die diesen Operator behält:

```fuga finding=E-GPU-07@3,E-NAME-02@6 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)]
    n))
(defop sieb [(n Int) (k Int)] -> Int k)
(sieb 2)
```

```fuga finding=E-GPU-07@3,E-NAME-02@6 open=native-code
(defnative hell [(x Float)] -> Bool
  :crate "fugator-test" :symbol "hell")
(defop sieb [(n Int) :f (f (Fn [Float] Bool) :default hell)] -> Int
  (let [ps (filter (pool Float :capacity 2) f)]
    n))
(defop sieb [(n Int) (k Int)] -> Int k)
(+ (sieb 2) (sieb 2 :f (fn [x] true)))
```

## Modell

```python
NATIVE = []           # functions(facts) -> the places where native code computes; chapter 89 adds its own


def filtering(facts):
    """The delegates of a filter over a pool on the GPU: no GPU bodies (GPU-05), but they compute per element of it."""
    return [node.items[2] for node in calls_of(facts, lambda head: head == 'filter') if shown(node, facts) == 'pool']


@rule('GPU-35')
def native_per_element(facts):
    natives = [node for places in NATIVE for node in places(facts)]
    bodies = gpu_bodies(facts) + [(place, line) for place, worth, line in computed_per_element(filtering(facts), facts)] if natives else []
    for line in sorted({line for node in natives for line in reported(node, bodies)}):
        yield Finding('E-GPU-07', line, 'ein nativer Operator je Element auf der GPU; nimm einen über die ganze Sammlung')
```
