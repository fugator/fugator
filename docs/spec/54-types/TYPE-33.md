---
type: rule
id: TYPE-33
title: "Ein Name, den zwei Definitionen definieren"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`named_twice` in [[59-interfaces]], `like_a_hole` in [[54-types]], `written_twice` in [[56-records]], `loose_uses` in [[52-defop]]; zwei Islands lässt `read_heads` in [[60-islands]] aus"
---
# TYPE-33 Ein Name, den zwei Definitionen definieren

> Jeder Gebrauch eines Namens, den zwei Definitionen definieren, und eines Feldes, das zweimal in seinem Record steht, gilt für die Typen wie ein Loch.

Satz S2h aus dem Nachtrag des Pakets ([[ADR-0109]]). Er sagt für Definitionen und Felder, was [[TYPE-23]] für Bindungen sagt. Welches `f` gemeint ist, zeigt erst die Reparatur:

```fuga finding=E-NAME-02@2
(defop f [(x Int)] -> Int x)
(defop f [(x Bool)] -> Bool x)
(+ 1 (f true))
```

```fuga finding=E-NAME-02@1
(defrecord P (x Int) (x Bool))
(let [p (P :x 1)]
  (not p.x))
```

```fuga finding=E-NAME-02@2
(defrecord P (x Int))
(defrecord P (x Bool))
(defop f [(p P)] -> Int p.x)
(f (P :x 1))
```

Ebenso ein Fall, den zwei Enums haben ([[MOD-17]]), und eine Methode, die wie ein `defop` heißt ([[IFACE-10]]):

```fuga finding=E-NAME-02@2
(defenum E (A))
(defenum F (A) (B))
(match (A) ((A) 1) (_ 2))
```

```fuga finding=E-NAME-02@2
(definterface Halb [t] (halb [(a t)] -> t))
(defop halb [(x Int)] -> Int x)
(halb true)
```

Auch eine Methode, die zweimal in ihrem Interface steht. Welche der beiden eine Instanz schreibt, zeigt erst die Reparatur; ihren Körper prüft der Prüfer weiter:

```fuga finding=E-NAME-02@1
(definterface Halb [t] (halb [(a t)] -> Int) (halb [(a t) (b t)] -> t))
(instance Halb Float (halb [a] a))
(not (halb 1.0))
```

```fuga finding=E-NAME-02@1,E-TYP-09@2
(definterface Halb [t] (halb [(a t)] -> Int) (halb [(a t) (b t)] -> t))
(instance Halb Float (halb [a] (+ 1 true)))
1
```

Heißt eine Methode wie ihr eigenes Interface, beginnt einer der beiden Namen mit dem falschen Buchstaben, und das ist der Fehler. Zwei Definitionen desselben Namens sind sie nicht; der Prüfer prüft die Instanz und den Aufruf weiter:

```fuga finding=E-NAME-04@1,E-TYP-09@2,E-TYP-09@3
(definterface hell [t] (hell [(a t)] -> Float))
(instance hell Float (hell [a] true))
(not (hell 1.0))
```

Auch ein Fall ohne seine Klammern ist ein Gebrauch. Sein `E-AUFRUF-02` ([[ENUM-05]]) ist ein Befund der Typen ([[TYPE-21]]) und kommt, sobald nur noch ein `A` dasteht:

```fuga finding=E-NAME-02@2
(defenum E (A))
(defenum F (A) (B))
(let [x A] 1)
```

Ein `:where` mit einem Interface, das zwei Definitionen haben, verlangt am Aufruf nichts, und im Körper fehlt es nicht; fehlt das `:where` selbst, braucht es jede Reparatur ([[IFACE-03]]):

```fuga finding=E-NAME-02@2
(definterface N [t] (m [(x t)] -> Int))
(definterface N [t] (k [(x t)] -> Int))
(defop f [(x t)] -> Int :where [(N t)] (m x))
(f true)
```

```fuga finding=E-NAME-02@2,E-TYP-13@3
(definterface N [t] (m [(x t)] -> Int))
(definterface N [t] (k [(x t)] -> Int))
(defop f [(x t)] -> Int (m x))
1
```

Eine Bindung verdeckt beide Definitionen ([[LET-08]]), und ihr Typ steht fest:

```fuga finding=E-NAME-02@2,E-TYP-09@4
(defop f [(x Int)] -> Int x)
(defop f [(x Bool)] -> Bool x)
(let [f 1]
  (not f))
```

Stehen beide Fälle in einem Enum, ist es eine Definition, und der Typ von `(A)` steht fest, wie [[TYPE-23]] zeigt. Der Körper jeder Definition wird geprüft:

```fuga finding=E-NAME-02@2,E-TYP-09@3
(defop f [(x Int)] -> Int x)
(defop f [(x Bool)] -> Bool
  (+ 1 true))
1
```

Auch wenn eine der beiden eine Angabe hat, die das Modell nicht kennt (Kasten `options` in [[52-defop]]):

```fuga finding=E-NAME-02@2 open=options
(defop d [(x Int)] -> Int :gpu (* x 2))
(defop d [(x Int)] -> Int (* x 2))
(+ (d 3) true)
```

Auch die Felder jedes Records und die Payloads jedes Enums prüft der Prüfer:

```fuga finding=E-NAME-02@2,E-TYP-03@3
(defrecord P (x Int))
(defrecord P
  (x 1))
1
```

```fuga finding=E-NAME-02@2,E-TYP-03@3
(defenum E (A Int))
(defenum E
  (B 1))
1
```

Haben zwei Enums einen Namen, gilt auch ein Fall des einen wie ein Loch, denn sein Enum ist eines der beiden. Welches oben steht, ändert nichts:

```fuga finding=E-NAME-02@2
(defenum E (A) (B))
(defenum E (C) (D))
(is (A) A)
```

```fuga finding=E-NAME-02@2
(defenum E (C) (D))
(defenum E (A) (B))
(is (A) A)
```

```fuga finding=E-NAME-02@2
(defenum E (A) (B))
(defenum E (C) (D))
(lerp (A) (B) 0.5)
```

```fuga finding=E-NAME-02@2 size=2x2
(defrecord Look (xs (List Int)))
(defenum Look (Hell) (Dunkel))
(generate (rel 1.0) (fn [p] (Hell)))
```

Ebenso der Fall, den zwei Enums haben, neben dem Fall eines der beiden:

```fuga finding=E-NAME-02@2
(defenum E (N) (C))
(defenum F (N) (D))
(match (D) ((N) 1) (_ 2))
```

Wie ein Loch gilt der Name für die Typen auch, wenn beide Definitionen dasselbe sagen:

```fuga finding=E-NAME-02@2
(defenum E (A Int) (B))
(defenum F (A Int) (C))
(match (B) ((A x) (+ x true)) (_ 2))
```

Ein solcher Name kann auch dort stehen, wo ein Typ steht, am Kopf eines Pools oder hinter `:type`:

```fuga finding=E-NAME-04@2
(defrecord Teil (x Int))
(defop Teil [] -> Int 1)
(let [ps (pool Teil :capacity 4 :domain :cpu)] 1)
```

```fuga finding=E-NAME-02@2
(defop teil [] -> Int 1)
(defop teil [] -> Int 1)
(count (pool teil :capacity 4 :domain :cpu))
```

```fuga finding=E-NAME-02@2
(defenum Ort (Hier) (Dort))
(defrecord Ort (pos Vec2))
(CsvLog log :file "orte.csv" :type Ort)
(ok? log)
```

Auch eine Island ist eine Definition ([[TICK-03]]). Was ein Ausgang von zwei Islands desselben Namens gibt ([[ISLAND-16]]), zeigt erst die Reparatur:

```fuga finding=E-NAME-02@2
(defisland a :tick 60 :out [(n Bool :init true)] (send true -> n))
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(+ 1 (port a n))
```

```fuga finding=E-NAME-02@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland a :tick 60 :out [(n Bool :init true)] (send true -> n))
(+ 1 (port a n))
```
