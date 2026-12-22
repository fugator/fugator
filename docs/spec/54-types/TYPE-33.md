---
type: rule
id: TYPE-33
title: "Ein Name, den zwei Definitionen definieren"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`named_twice` in [[59-interfaces]], `like_a_hole` in [[54-types]], `written_twice` in [[56-records]]"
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

Stehen beide Fälle in einem Enum, ist es eine Definition, und der Typ von `(A)` steht fest, wie [[TYPE-23]] zeigt. Der Körper jeder Definition wird geprüft:

```fuga finding=E-NAME-02@2,E-TYP-09@3
(defop f [(x Int)] -> Int x)
(defop f [(x Bool)] -> Bool
  (+ 1 true))
1
```
