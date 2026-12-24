---
type: rule
id: HOLE-01
title: "Ein Loch hat nie einen Wert"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`value_at` und `behind` in [[20-expressions]]"
---
# HOLE-01 Ein Loch hat nie einen Wert

> Ein Loch hat nie einen Wert und folgt damit den Regeln für fehlende Werte.

Satz S4a, wörtlich aus kern 2 Nr. 13. Das Loch heißt dort „fehlt noch“. Was seinen Wert braucht, hat auch keinen; was ihn nicht braucht, läuft:

```fuga clean value=2,2,2 unfinished=1
(let [a 1 b (+ a _) c (* a 2)] c)
```

```fuga clean value=_,_,_ unfinished=1
(let [a 1 b (+ a _)] b)
```

In dem Zweig, der nicht läuft, stört es nichts, und gefangen wird es wie jeder fehlende Wert ([[FAIL-21]]):

```fuga clean value=1,1,1 unfinished=1
(if (< 1 2) 1 _)
```

```fuga clean value=5,5,5 unfinished=1
(try _ :else 5)
```

In einem Muster heißt `_` „egal“ (kern 2 Nr. 5) und ist kein Loch ([[MATCH-02]]), ebenso links in einer Bindung ([[LET-09]]) und als Parameter ([[DEFOP-36]]):

```fuga clean value=7
(defenum Farbe (Rot) (Blau))
(let [_ 1]
  (match (Blau) ((Rot) 1) (_ 7)))
```

Im Kopf einer Definition oder einer Island steht weder ein Ausdruck noch das Feld einer Deklaration (`kern.md` 1.4). Dort ist `_` kein Loch, sondern der Fehler, der es an dieser Stelle immer war:

```fuga finding=E-TYP-03@1
(defop f [(x _)] -> Int 1)
1
```

```fuga finding=E-FORM-03@1
(defisland a :tick _ :out [(m Int :init 0)] (send 1 -> m))
(port a m)
```

Welche Instanz einer Methode gilt, sagt der Typ ihres Arguments ([[IFACE-11]]). Lässt ein Loch ihn offen, gilt noch keine, und der Aufruf hat keinen Wert. Dass eine fehlt, meldet der Prüfer nicht ([[TYPE-07]]):

```fuga clean value=_ unfinished=3
(definterface Mass [t] (groesse [(a t)] -> Int))
(instance Mass Int (groesse [a] a))
(groesse _)
```

```fuga clean value=_ unfinished=3
(definterface Neutral [t] (leer [] -> t))
(instance Neutral Int (leer [] 0))
(+ (leer) _)
```

```fuga clean value=_ unfinished=3
(definterface Wachsen [t] (wachsen [(x t)] -> t))
(instance Wachsen (List Int) (wachsen [x] (append x [1])))
(append (wachsen [1]) _)
```
