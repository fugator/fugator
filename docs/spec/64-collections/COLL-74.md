---
type: rule
id: COLL-74
title: "Listenoperatoren nehmen Events"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`listed` in [[54-types]]; dort nimmt ein Operator der Bibliothek an der Stelle einer Liste auch Events. Gerechnet wird mit `elements` in [[64-collections]], das ihre Werte in der Folge des Ticks gibt"
---
# COLL-74 Listenoperatoren nehmen Events

> Ein reiner Operator der Bibliothek, der eine Liste nimmt, nimmt auch Events, als Liste ihrer Werte in der Folge der Tick-Ordnung.

Satz N7 ([[ADR-0150]]), Karte 1: „Ja, alle Listenfunktionen“. `a` sendet in jedem seiner Ticks zwei Schläge. `main` liest in Tick 0 noch keinen:

```fuga clean value=0.0,0.5,0.5
(defisland a :tick 60 :out [(schlag (Events Float))]
  (send 0.5 -> schlag)
  (send 1.0 -> schlag))
(or-else (first (port a schlag)) 0.0)
```

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(schlag (Events Float))]
  (send 0.5 -> schlag)
  (send 1.0 -> schlag))
(or-else (last (port a schlag)) 0.0)
```

Was herauskommt, ist eine Liste wie über einer Liste, und in einem `prev` darf sie stehen, wo Events ein Fehler sind ([[PREV-13]]):

```fuga clean value=[],[5|3],[5|3]
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e) (send 3 -> e))
(take (port a e) 2)
```

```fuga clean value=[],[3|5],[3|5]
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e) (send 3 -> e))
(sort (port a e))
```

```fuga clean value=[],[],[3|5]
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e) (send 3 -> e))
(let [xs (reverse (port a e))]
  (prev xs (list Int)))
```

Ebenso `append`, wenn die Events vorn stehen, und `bounded`:

```fuga clean value=[7],[5|3|7],[5|3|7]
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e) (send 3 -> e))
(append (port a e) [7])
```

```fuga clean value=[],[5],[5]
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e) (send 3 -> e))
(bounded (port a e) 1)
```

Auch die Operatoren über Zeichenketten, Maps und Formen, wenn sie eine Liste nehmen:

```fuga clean value="","a-b"
(defisland a :tick 60 :out [(e (Events String))] (send "a" -> e) (send "b" -> e))
(join (port a e) "-")
```

```fuga clean value=true,false
(defisland a :tick 60 :out [(e (Events (Pair String Int)))] (send (pair "a" 1) -> e))
(is-none (get (from-entries (port a e)) "a"))
```

```fuga clean value=0,2
(defisland a :tick 60 :out [(e (Events Vec2))] (send (vec2 0.0 0.0) -> e) (send (vec2 1.0 0.0) -> e))
(count (points (curve (port a e))))
```

Ebenso, wenn einer scheitern kann ([[FAIL-33]]), und `oks` ([[FAIL-30]]). In Tick 0 gibt es noch keinen Schlag, also hat `last!` keinen Wert:

```fuga clean value=_,3,3
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e) (send 3 -> e))
(last! (port a e))
```

```fuga clean value=[],[5],[5]
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e) (send 3 -> e))
(oks (for-each [x (port a e)] (catch (if (< x 4) (raise "klein") x))))
```

Ein Operator mit Zustand ist nicht rein und nimmt keine: Events leben einen Tick, und zwischen zweien gibt es kein Element, das bliebe ([[EACH-31]]):

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(count (added (port a e) :key (fn [x] x)))
```

Gemeint ist die Liste, die der Operator nimmt, nicht eine Liste darin; `flatten` nimmt eine Liste aus Listen, und hier stehen Events in ihr:

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(flatten [(port a e)])
```

```fuga clean value=[],[1|2|1|2]
(defisland a :tick 60 :out [(e (Events (List Int)))] (send [1 2] -> e) (send [1 2] -> e))
(flatten (port a e))
```

Ein `fn` nennt keinen Typ für seinen Parameter. Steht er nur an solchen Operatoren, sagt erst der Aufruf, ob es Events oder eine Liste sind; sagt es nichts, ist es eine Liste:

```fuga clean value=0,5
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(let [f (fn [xs] (or-else (first xs) 0))]
  (f (port a e)))
```

```fuga clean value=5
(let [f (fn [xs] (or-else (first xs) 0))]
  (f [5]))
```

Beides zugleich ist er nicht ([[FN-10]]):

```fuga finding=E-TYP-10@4
(defisland a :tick 60 :out [(e (Events Int))] (send 5 -> e))
(let [f (fn [xs] (or-else (first xs) 0))]
  (+ (f [5])
     (f (port a e))))
```
