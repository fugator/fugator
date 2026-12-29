---
type: rule
id: MOD-21
title: "x/name meint name aus dem Modul mit :as x"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`meaning` in [[70-modules]] schreibt `x/name` auf den Namen von `name` aus dem Modul unter `x` um, als `Prefixed` ([[10-reading]]), das nichts verdeckt, was eine Form bindet"
---
# MOD-21 x/name meint name aus dem Modul mit :as x

> Ein Name mit Vorsatz `x/name` meint `name` aus dem Modul, das ein `use` dieses Moduls mit `:as x` nennt.

N21 zu F6, Karte 6 ([[ADR-0073]]).

Das Beispiel aus T1 ([[ADR-0075]]): `glow` aus `fx` gibt 5.0, `l/glow` aus `licht` 1.5:

```fuga clean value=6.5
(module haupt)
(use fx)
(use licht :as l)
(+ (glow 1.0) (l/glow 1.0))
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Auch in dem Wert eines Felds, das `in` heißt wie die Eingänge einer Island; was dort in Klammern steht, ist ein Aufruf:

```fuga clean value=0.5
(module haupt)
(use pult :as p)
(defrecord Mischung (in (List Float)))
(let [m (with (Mischung :in [1.0]) :in [(control p/hell)])]
  (sum m.in))
;; ---
(module pult)
(Control hell :default 0.5)
```

Nennt `:as` ein Modul der Bibliothek ([[LIB-01]]), meint `c/max` den Namen `max` von `core` ([[LIB-02]]); welches Modul einen Namen hält, den kein Satz nennt, wie `glow`, sagt erst die Bibliothek, und dort hält das Modell an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(module haupt)
(use core :as c)
(c/glow 1.0)
```

Was im Programm `pi` oder `max` heißt, ändert daran nichts. Ein `let` und ein Parameter binden einen Namen ohne Vorsatz ([[MOD-24]]):

```fuga clean value=3.1415927410125732
(use core :as x)
(let [pi 5] x/pi)
```

```fuga clean value=9
(use core :as x)
(let [max (fn [a b] 7)] (+ (max 1 2) (x/max 1 2)))
```

```fuga clean value=4.141592979431152
(use core :as x)
(defop f [(pi Int)] -> Float (+ x/pi (float pi)))
(f 1)
```

Ebenso ein Name, den ein Muster oder ein `for-each` bindet:

```fuga clean value=[4.141592979431152|5.141592979431152]
(use core :as x)
(match (Some 3)
  ((Some pi) (for-each [pi [1.0 2.0]] (+ pi x/pi)))
  (_ [0.0]))
```

Ebenso ein Fall und ein Record, die ein Modul der Bibliothek gibt:

```fuga clean value=60
(use input :as in)
(let [NoteOn 3]
  (match (in/NoteOn (* 20 NoteOn) 1.0)
    ((in/NoteOn n s) n)
    ((in/NoteOff n) 0)))
```

```fuga clean value=4
(use input :as in)
(let [TouchPoint 4
      p (in/TouchPoint :id TouchPoint :pos (vec2 0.0 0.0))]
  p.id)
```

Und ein Name aus einem Modul des Programms:

```fuga clean value=2.0
(module haupt)
(use fx :as x)
(let [glow (fn [a] 5.0)] (x/glow 1.0))
;; ---
(module fx)
(defop glow [(a Float)] -> Float (+ a 1.0))
```

Auch ein `prev` über einen solchen Namen liest nicht die Zelle des eigenen:

```fuga clean open=time-values
(use core :as x)
(let [pi 5.0] (prev x/pi 1.0))
```

Steht nach einem Swap `x/pi`, wo vorher das eigene `pi` stand, ist der Text ein anderer. Ein `every-when`-Körper ist damit geändert ([[EVERY-20]]) und läuft in Tick 3, und was stand, wird neu gerechnet ([[INCR-09]]):

```fuga clean value=5.0,5.0,3.1415927410125732,3.1415927410125732
(use core :as x)
(let [t (+ (prev t 0) 1) pi 5.0]
  (every-when (= t 1) pi))
;; === swap 2
(use core :as x)
(let [t (+ (prev t 0) 1) pi 5.0]
  (every-when (= t 1) x/pi))
```

Ändert sich der Text nicht, läuft er nicht, auch wenn das eigene `pi` geht:

```fuga clean value=4.141592979431152,4.141592979431152,4.141592979431152,4.141592979431152
(use core :as x)
(let [t (+ (prev t 0) 1) pi 5.0]
  (every-when (= t 1) (+ (float t) x/pi)))
;; === swap 2
(use core :as x)
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (+ (float t) x/pi)))
```

Ebenso ist die Handlung eines Ablaufs eine neue, und er führt sie aus ([[STEP-55]]):

```fuga clean effects=5.0->p,3.1415927410125732->p,-,2.0->p,-
(use core :as x)
(let [pi 5.0]
  (sequence (send pi -> p) (wait 0.05) (send 2.0 -> p)))
;; === swap 1
(use core :as x)
(let [pi 5.0]
  (sequence (together (send x/pi -> p) (wait 0.05)) (send 2.0 -> p)))
```

Und ein eigener `defop` verdeckt den Namen der Bibliothek, wie er ohne Vorsatz dasteht ([[DEFOP-08]]), nicht den mit Vorsatz, ob das Programm ein Modul hat oder mehrere:

```fuga clean value=9
(use core :as c)
(defop max [(a Int) (b Int)] -> Int 7)
(+ (max 1 2) (c/max 1 2))
```

```fuga clean value=9
(module haupt)
(use leer)
(use core :as c)
(defop max [(a Int) (b Int)] -> Int 7)
(+ (max 1 2) (c/max 1 2))
;; ---
(module leer)
(defop nichts [] -> Int 1)
```

Ebenso der Name eines Moduls des Programms neben einem `let`:

```fuga clean value=5.0
(use fx :as x)
(let [glow 2.5] (+ glow (x/glow)))
;; ---
(module fx)
(defop glow [] -> Float 2.5)
```

Der Prüfer hält einen eigenen Operator und den der Bibliothek auseinander, hier an ihren Parametern:

```fuga clean value=2
(use core :as c)
(defop max [(t String)] -> Int 0)
(+ (max "a") (c/max 1 2))
```

Ein eigenes Rechenzeichen ist kein Name ([[SIGN-02]]); welches ein Aufruf meint, sagen die Typen seiner Werte ([[SIGN-05]]), auch mit Vorsatz:

```fuga clean value=1.0
(use core :as c)
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert 1.0))
(let [m (Meter :wert 2.0) n (c/+ m m)] n.wert)
```

Das gilt auch, wo der bloße Name für eine Funktion steht ([[LIB-63]]):

```fuga clean value=3
(use core :as c)
(let [max (fn [a b] 7)] (fold 0 [1 3 2] c/max))
```

```fuga clean value=[0.0|3.0]
(use core :as c)
(defop sin [(a Float)] -> Float 3.0)
(let [f c/sin
      g sin]
  [(f 0.0) (g 0.0)])
```

Auch dort ist nach einem Swap `c/max` ein anderer Text als `max`, und der Körper läuft in Tick 3:

```fuga clean value=7,7,3,3
(use core :as c)
(let [t (+ (prev t 0) 1) max (fn [a b] 7)]
  (every-when (= t 1) (fold 0 [1 3 2] max)))
;; === swap 2
(use core :as c)
(let [t (+ (prev t 0) 1) max (fn [a b] 7)]
  (every-when (= t 1) (fold 0 [1 3 2] c/max)))
```

Eine eigene Methode verdeckt ihn so wenig wie ein `defop`:

```fuga clean value=[7.0|2.0]
(use core :as c)
(definterface Glatt [t] (smooth [(x t) (d Float)] -> t))
(instance Glatt Float (smooth [x d] 7.0))
[(smooth 2.0 0.5) (c/smooth 2.0 0.5)]
```

Auch eine Island, nach `port` und nach `:from` ([[MOD-14]]):

```fuga clean value=0,1,1,1
(module haupt)
(use takt :as t)
(port t/zaehl n)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Ein Eingang, der die Island über ihren Vorsatz liest; vor der ersten Nachricht gilt sein `:init` ([[PORT-20]]):

```fuga clean value=5,5,1,1
(module haupt)
(use takt :as t)
(defisland w :tick 60 :in [(n Int :from t/zaehl :init 5)] :out [(y Int :init 5)] (send n -> y))
(port w y)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Ebenso eine Deklaration: ein Control, ein Trigger, ein Gerät, ein `Stored`:

```fuga clean value=1.5,1.5
(module haupt)
(use pult :as p)
(if (fired? p/los) 0.0 (+ (control p/hell) (stored p/start)))
;; ---
(module pult)
(Control hell :default 1.0)
(Trigger los)
(Stored start :type Float :else 0.5)
```

Heißt ein Control wie eine Form, meint sein Name mit Vorsatz trotzdem das Control. Hier steht also nicht die Form `control`, und an einem solchen Aufruf hält das Modell an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(module haupt)
(use pult :as p)
(p/control hell)
;; ---
(module pult)
(Control control :default 1.0)
(Control hell :default 0.5)
```

`(port show p/hell)` liest dasselbe Control ([[PORT-04]]):

```fuga clean value=2.0,2.0
(module haupt)
(use pult :as p)
(+ (port show p/hell) 1.0)
;; ---
(module pult)
(Control hell :default 1.0)
```

```fuga clean value=0,1,2
(module haupt)
(use pult :as p)
(let [v (+ (stored p/n) 1)]
  (Save p/n v)
  (stored p/n))
;; ---
(module pult)
(Stored n :type Int :else 0)
```

Ohne den Vorsatz sieht das Modul sie nicht ([[MOD-19]], [[MOD-13]]):

```fuga finding=E-NAME-07@3
(module haupt)
(use pult :as p)
(+ (control hell) (control p/hell))
;; ---
(module pult)
(Control hell :default 1.0)
```
