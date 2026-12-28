---
type: rule
id: PURE-22
title: "Eine Methode ist umgebungsfrei"
status: decided
decisions:
  - "[[ADR-0042]]"
diagnostic: E-FREI-01
implementation: "`not_free_of_environment` in [[59-interfaces]]: an jedem `prev`, `every-when` und `(entered?)` in der Methode, an allem, was nach [[PORT-22]] sonst liest, und an jedem Aufruf dort, der zu einer Zelle, zum Gelesenen oder zum Bit eines Elements führt, auch am bloßen Namen eines Operators; an einer Wirkung hält das Modell an (Kasten `effect-purity` in [[62-effects]])"
---
# PURE-22 Eine Methode ist umgebungsfrei

> Eine Methode ist umgebungsfrei: Liest sie etwas, auch über einen Aufruf, oder hat sie Zustand oder eine Wirkung, steht der Fehler in der Instanz und nennt den Weg.

Der erste Satz von Z11 ([[ADR-0042]]). `kern.md` 3 Nr. 3: „Methoden von Interfaces sind immer rein“, mit dem Nachtrag vom 03.12.2026: „Sie sind umgebungsfrei.“ Der Code ist E-FREI-01 ([[PURE-21]]); wo genau in der Instanz er steht, sagt [[PURE-24]]. Gebaut wird das mit den Interfaces des Pakets „Werte und Typen“, wie Z11 weiter sagt; das Modell rechnet es in [[59-interfaces]].

F28 aus der Probe ohne seine Kopfzeilen, mit der Deklaration des Controls, ohne die es `E-PORT-03` wäre ([[PORT-18]]): Die Methode liest ein Control, und der Satz verlangt E-FREI-01 in Zeile 6, in der Instanz. `Lerp` ist ein Interface der Bibliothek ([[REC-14]]). Statt der letzten zwei Zeilen von F28 steht hier nur der Aufruf; mit ihnen hält das Modell außerdem an, und ein Beispiel mit Befund und Halt zugleich steht als Python-Sitzung in [[59-interfaces]]:

```fuga finding=E-FREI-01@6
(Control traegheit :default 0.5)
(definterface Lerp [t]
  (lerp [(a t) (b t) (w Float)] -> t))

(instance Lerp Float
  (lerp [a b w] (+ a (* (- b a) (* w (control traegheit))))))

(lerp 0.0 1.0 0.5)
```

Über einen Aufruf: Die Methode ruft `frisch` aus [[DEFOP-17]] auf, das `(entered?)` liest. Der Satz verlangt E-FREI-01 am Aufruf `(frisch)` in Zeile 5, und der Satz der Meldung nennt `frisch` und `(entered?)`:

```fuga finding=E-FREI-01@5
(defop frisch [] -> Bool (entered?))
(definterface Pruef [t]
  (pruef [(x t)] -> Bool))
(instance Pruef Int
  (pruef [x] (frisch)))
(pruef 1)
```

Liest die Methode `tick-rate` ([[ISLAND-30]]), verlangt der Satz E-FREI-01 in Zeile 4:

```fuga finding=E-FREI-01@4
(definterface Pruef [t]
  (pruef [(x t)] -> t))
(instance Pruef Float
  (pruef [x] (+ x tick-rate)))
(pruef 1.0)
```

Der bloße Name eines Operators steht für den `fn`, der ihn dort aufruft ([[FN-05]]), und liest dort, wo er steht ([[FN-16]]). Die Methode, die `rate` weitergibt, liest also selbst, und der Satz verlangt E-FREI-01 in Zeile 8:

```fuga finding=E-FREI-01@8
(defop rate [(y Float)] -> Float (* y tick-rate))
(definterface Wende [t]
  (wende [(x t) (g (Fn [t] t))] -> t))
(instance Wende Float
  (wende [x g] (g x)))
(definterface Pruef [t] (pruef [(x t)] -> t))
(instance Pruef Float
  (pruef [x] (wende x rate)))
(pruef 1.0)
```

Heißt etwas im Programm nur so wie eine Form, die liest, liest es nichts: hier ein Parameter von `f` und eine eigene Methode `control`.

```fuga clean value=3
(defop f [(port Int)] -> Int port)
(definterface Pruef [t] (control [(x t)] -> Int))
(instance Pruef Int (control [x] (f x)))
(control 3)
```

Ohne den Aufruf liest die Methode nichts und ist umgebungsfrei; `(pruef 1)` ergibt true:

```fuga clean value=true
(definterface Pruef [t]
  (pruef [(x t)] -> Bool))
(instance Pruef Int
  (pruef [x] (< 0 x)))
(pruef 1)
```

Liest sie das Bit eines Elements ([[EACH-39]]), ist es ein Fehler und nicht zwei:

```fuga finding=E-FREI-01@2
(definterface M [t] (l [(x t)] -> Bool))
(instance M Float (l [x] (first! (for-each [k [1.0 2.0]] (entered?)))))
1
```
