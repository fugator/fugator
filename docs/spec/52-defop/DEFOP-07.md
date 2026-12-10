---
type: rule
id: DEFOP-07
title: "Der Name gilt im ganzen Programm"
status: proposed
decisions:
  - "[[ADR-0040]]"
implementation: "in `top_level` und `lookup_defop` ([[52-defop]]): Die Namen der `defop` liegen um jede Form der obersten Ebene, und `define_operators` ([[DEFOP-02]]) gibt ihnen ihren Wert, bevor der Tick rechnet"
---
# DEFOP-07 Der Name gilt im ganzen Programm

> E1 meint Namen im Graph: Der Name eines `defop` gilt im ganzen Programm, auch vor seiner Definition.

E1 ist der Satz "Ein Name darf nur innerhalb von `prev` vor seiner Definition stehen." (`korpus/befunde.md`); für das `let` trägt ihn [[LET-03]]. Der Name eines `defop` ist kein Knoten im Graph, und eine Definition gehört nicht zu `main` ([[TICK-03]]). Ein Aufruf über der Definition ist deshalb kein Vorwärtsverweis:

```fuga clean value=1
(f 1)
(defop f [(x Int)] -> Int x)
```

Auch tiefer in einem Ausdruck:

```fuga clean value=2
(let [a 1]
  (+ a (f a)))
(defop f [(x Int)] -> Int x)
```

Im ganzen Programm heißt auch: im Körper eines anderen `defop`, eines früheren wie eines späteren. Die Reihenfolge der Definitionen bedeutet nichts:

```fuga clean value=2
(defop zwei [] -> Int (+ (eins) 1))
(defop eins [] -> Int 1)
(zwei)
```

```fuga clean value=2
(defop eins [] -> Int 1)
(defop zwei [] -> Int (+ (eins) 1))
(zwei)
```

Für die Namen eines `let` bleibt [[LET-03]], wie es ist, auch wenn ihr Wert ein `fn` ist:

```fuga finding=E-NAME-01@1
(let [a (g 1)
      g (fn [x] x)]
  a)
```

Im ganzen Programm heißt auch: in jeder Island. Wie man eine Island schreibt, kennt das Modell noch nicht (Kasten `island-syntax` in [[60-islands]]); an `defisland` hält es beim Kasten `library` an ([[20-expressions]]).

Zwei `defop`, die einander aufrufen, sind Rekursion nach kern 3 Nr. 6, also nur reinen Operatoren auf der CPU erlaubt; das Modell hält dort an (Kasten `recursion` in [[52-defop]]). Was andere Module sehen, bleibt bei NH (kern 10.3).
