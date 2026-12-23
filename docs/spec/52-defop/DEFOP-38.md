---
type: rule
id: DEFOP-38
title: "Ein Vorgabewert ist umgebungsfrei"
status: decided
diagnostic: E-FREI-01
implementation: "`default_free` in [[61-ports]], das kennt, was liest, Zustand hat und wirkt (`environment_places`, [[PORT-22]])"
decisions:
  - "[[ADR-0100]]"
---
# DEFOP-38 Ein Vorgabewert ist umgebungsfrei

> Ein Vorgabewert ist umgebungsfrei: Gelesenes, Zustand und Wirkung in ihm, in seinen Delegates und in dem, was er aufruft oder als Funktion nennt, sind `E-FREI-01`.

Der Satz S1a aus [[ADR-0100]]; mit [[DEFOP-39]] beantwortet er [[NR-87]] ohne Karte. Umgebungsfrei heißt nach `kern.md` 3 Nr. 1: „sein Ergebnis hängt nur an den Argumenten und am Programm“; ein Vorgabewert hat keine Argumente. Er ist eine Konstante: Wo er gilt ([[DEFOP-33]]), hat er an jedem Aufruf denselben Wert. Was nichts liest, keinen Zustand hat und nicht wirkt, darf dort stehen, auch der Fall eines Enums, ein Record und der Aufruf eines Operators, der nichts liest:

```fuga clean value=1.0
(defenum Stufe (Grob) (Fein))
(defop schritt [(x Float) :stufe (stufe Stufe :default (Fein))] -> Float
  (match stufe ((Grob) x) ((Fein) (* x 0.5))))
(schritt 2.0)
```

```fuga clean value=1.0
(defrecord Punkt (x Float) (y Float))
(defop schieb [(d Float) :p (p Punkt :default (Punkt :x 0.0 :y 0.0))] -> Float (+ p.x d))
(schieb 1.0)
```

```fuga clean value=2.5
(defop halb [(v Float)] -> Float (* v 0.5))
(defop g [(x Float) :k (k Float :default (halb 3.0))] -> Float (+ x k))
(g 1.0)
```

Ebenso der Name eines Operators, der nichts liest, als Funktionswert ([[FN-05]]):

```fuga clean value=2.0
(defop doppelt [(v Float)] -> Float (* v 2.0))
(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default doppelt)] -> Float (f x))
(anwenden 1.0)
```

Liest der Vorgabewert, ist das `E-FREI-01` am Vorgabewert, auch ohne einen Aufruf des Operators:

```fuga finding=E-FREI-01@1
(defop takt [(x Float) :r (r Float :default tick-rate)] -> Float (* x r))
(takt 1.0)
```

```fuga finding=E-FREI-01@1
(defop takt [(x Float) :r (r Float :default tick-rate)] -> Float (* x r))
1
```

Ebenso, wo ein `fn` als Vorgabewert liest. [[FN-02]] erlaubt einem `fn` sonst, im Tick feste Werte zu lesen; als Vorgabewert darf er es nicht:

```fuga finding=E-FREI-01@1
(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default (fn [v] (* v tick-rate)))] -> Float (f x))
(anwenden 1.0)
```

Über einen Aufruf und über den Namen eines Operators, der liest; der Befund steht am Vorgabewert, in Zeile 2:

```fuga finding=E-FREI-01@2
(defop rate [] -> Float tick-rate)
(defop takt [(x Float) :r (r Float :default (rate))] -> Float (* x r))
(takt 1.0)
```

```fuga finding=E-FREI-01@2
(defop skal [(v Float)] -> Float (* v tick-rate))
(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default skal)] -> Float (f x))
(anwenden 1.0)
```

Zustand, im Vorgabewert selbst und über den Aufruf eines Operators, der Zustand hat:

```fuga finding=E-FREI-01@1
(defop zaehl [(x Int) :n (n Int :default (let [c (+ (prev c 0) 1)] c))] -> Int (+ x n))
(zaehl 0)
```

```fuga finding=E-FREI-01@2
(defop zaehl [(x Int)] -> Int (let [c (+ (prev c 0) 1)] (+ c x)))
(defop f [(x Int) :k (k Int :default (zaehl 1))] -> Int (+ x k))
(f 1)
```

Eine Wirkung; das Ziel `p` gibt es für einen Operator nicht, und das ist dazu `E-PORT-04` ([[EFFECT-20]]):

```fuga finding=E-FREI-01@1,E-PORT-04@1
(defop f [(x Int) :k (k Int :default (do (send 1 -> p) 0))] -> Int (+ x k))
(f 1)
```

Eine Methode ist ohnehin umgebungsfrei ([[PURE-22]]). Ruft ein Vorgabewert eine Methode auf, die Zustand hat, steht der Befund deshalb dort, wo [[PURE-22]] ihn hinstellt, in der Instanz, und der Vorgabewert bekommt keinen zweiten; wie das `:init` einer Island ([[PORT-22]]) und das `:else` eines `Stored` ([[65-stored]]) folgt der Prüfer hier nur den Aufrufen von Operatoren:

```fuga finding=E-FREI-01@2
(definterface Z [t] (z [(x t)] -> Int))
(instance Z Int (z [x] (let [c (+ (prev c 0) 1)] (+ c x))))
(defop f [(x Int) :k (k Int :default (z 1))] -> Int (+ x k))
(f 1)
```

Seinen eigenen Operator darf ein Vorgabewert aufrufen, wenn der nichts liest; der Aufruf rechnet wie jeder andere:

```fuga clean value=4.0
(defop g [(x Float) :k (k Float :default (g 1.0 :k 2.0))] -> Float (+ x k))
(g 1.0)
```

Ruft er ihn so auf, dass wieder der Vorgabewert gilt, endet das nie, und der Aufruf erreicht die Grenze der Tiefe ([[PURE-59]]); das Modell hält vorher an (Kasten `depth` in [[53-purity]]):

```fuga clean open=depth
(defop g [(x Float) :k (k Float :default (g 1.0))] -> Float (+ x k))
(g 1.0)
```
