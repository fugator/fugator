---
type: rule
id: PORT-43
title: "Wo der Typ des Ports erwartet wird"
status: proposed
decisions:
  - "[[ADR-0122]]"
implementation: "`own_port_type` und `init_type` in [[PORT-17]]: Beide erwarten mit `expect` den Typ des Ports ([[54-types]]); `type_read` in [[61-ports]] ruft `init_type` am `:init` eines Lesers"
---
# PORT-43 Wo der Typ des Ports erwartet wird

> Am Wert eines `send` an einen Ausgang einer Island und an jedem `:init` eines Ausgangs, eines Eingangs und eines Lesers wird der Typ des Ports erwartet.

Die Antwort auf [[NR-136]] ([[ADR-0122]]). Der Satz ergänzt die Liste in [[TYPE-05]]: Ein Port nennt seinen Typ wie ein Parameter, und wie dort ist ein Zahlliteral ohne Punkt ein `Float`, wo der Port einer ist ([[NUM-08]]). Das ersetzt das Beispiel zu Z10 in [[ADR-0056]], das `(send 1 -> n)` einen Typfehler nennt.

Am Wert eines `send` und am `:init` des Ausgangs:

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init 0)]
  (send 1 -> n))
(port a n)
```

Am `:init` des Ausgangs, den die Deklaration eines Geräts nennt ([[86-devices]]):

```fuga clean value=1.0,1.0
(OscIn sensor :port 9000 :out [(abstand Float :init 1)])
(port sensor abstand)
```

Am `:init` eines Lesers, auch an einem Control, dessen Typ sein `:default` nennt ([[SRC-25]]), und am `:init` eines Eingangs:

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(n Float)]
  (send 1.0 -> n))
(port a n :init 0)
```

```fuga clean value=1.0,0.5,0.5
(Control helligkeit :default 0.5)
(control helligkeit :init 1)
```

```fuga clean value=0.5,0.0,0.0
(defisland a :tick 60 :out [(n Float)]
  (nothing))
(defisland b :tick 60 :in [(n Float :from a :init 0)] :out [(m Float :init 0.5)]
  (send n -> m))
(port b m)
```

An einem Event-Port ist es der Typ eines Events, und in einer Liste der ihrer Elemente:

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(e (Events Float))]
  (send 1 -> e))
(sum (port a e))
```

```fuga clean value=[0.5],[1.0|2.0],[1.0|2.0]
(defisland a :tick 60 :out [(xs (List Float) :init [0.5])]
  (send [1 2] -> xs))
(port a xs)
```

Die Erwartung geht durch einen Namen ([[TYPE-01]]), auch durch den eines Musters. Sendet die Island denselben Namen an einen Port vom Typ `Int`, braucht sie ihn mit zwei Typen ([[TYPE-03]]):

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [x 1]
    (send x -> n)))
(port a n)
```

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send (match (Some 1) ((Some x) x) ((None) 0)) -> n))
(port a n)
```

```fuga finding=E-TYP-10@4
(defisland a :tick 60 :out [(n Float :init 0.0) (k Int :init 0)]
  (let [x 1]
    (send x -> n)
    (send x -> k)))
```

Was schon einen anderen Typ hat, passt nicht: eine Zahl mit Punkt an einem `Int`, und an einem `Float` ein Zähler, dessen Zelle ihr Startwert `0` zu einem `Int` macht ([[PREV-08]]):

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(n Int :init 0)]
  (send 1.5 -> n))
```

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
```

```fuga clean value=0.0,1.0,2.0
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [k (+ (prev k 0.0) 1)]
    (send k -> n)))
(port a n)
```

Ein Ausgang von `main` nennt keinen Typ; er hat den, den die `send` an ihn liefern ([[PORT-34]]), und eine `1` bleibt dort ein `Int`:

```fuga clean value=0,1,1 effects=1->p,1->p,1->p
(send 1 -> p)
(port main p :init 0)
```

Ein Leser `(port main p)` nennt ihn auch nicht. Dort erwartet der Prüfer nichts: Ein Name im `:init` behält den Typ aus seinen anderen Gebräuchen, und passt der Wert nicht zu dem, was `main` sendet, hält erst der Lauf an (Kasten `signatures` in [[20-expressions]]):

```fuga clean value=[0.0|0.5],[0.0|0.5]
(send 1.5 -> p)
(let [x 0
      y (port main p :init x)]
  [x 0.5])
```

```fuga clean open=signatures
(send 1.5 -> p)
(port main p :init 0)
```

Ebenso hält das Modell an, wo ein Befund daran hängt: Mit dem `Int` des `:init` wäre das `not` falsch, mit dem `Bool`, den `main` an `q` sendet, ist es richtig:

```fuga clean open=signatures unfinished=1
(do _
    (send (= 1 (port main p :init 0)) -> q)
    (not (port main q :init 1)))
```
