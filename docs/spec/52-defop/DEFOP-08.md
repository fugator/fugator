---
type: rule
id: DEFOP-08
title: "Ein defop verdeckt Eingebautes"
status: decided
decisions:
  - "[[ADR-0040]]"
implementation: "in `lookup_defop` ([[52-defop]]) und am Kopf jedes Aufrufs ([[20-expressions]]): Ein Name aus kern 1.3 oder der Bibliothek steht in keiner Bindung des Programms, also findet die Suche den `defop`"
---
# DEFOP-08 Ein `defop` verdeckt Eingebautes

> Heißt ein `defop` wie ein Name aus kern 1.3 oder der Bibliothek, meint dieser Name im ganzen Programm den `defop`.

Hier verdeckt der eigene `sum` das Aggregat aus kern 1.3:

```fuga clean value=3
(defop sum [(a Int) (b Int)] -> Int (+ a b))
(sum 1 2)
```

Im ganzen Programm heißt auch: über der Definition ([[DEFOP-07]]) und im Körper eines anderen `defop`.

```fuga clean value=3
(let [a (sum 1 2)]
  a)
(defop sum [(a Int) (b Int)] -> Int (+ a b))
```

Ebenso ein Name der Bibliothek, hier einer aus kern 4.4 Nr. 6, und ein Operator, den das Modell kennt:

```fuga clean value=true
(defop rising [(x Bool)] -> Bool x)
(rising true)
```

```fuga clean value=true
(defop not [(x Bool)] -> Bool x)
(not true)
```

```fuga clean value=true
(defop not [(x Bool)] -> Bool x)
(defop g [(x Bool)] -> Bool (not x))
(g true)
```

Ebenso ein Name aus kern 1.3, den das Modell als Form liest:

```fuga clean value=5
(defop entered? [] -> Int 5)
(entered?)
```

Auch wo ein benannter Parameter heißt wie der `defop`; im Körper meint der Name dann den Parameter ([[DEFOP-09]]). In einem Programm aus mehreren Modulen ist das nicht anders:

```fuga clean value=8
(defop max [(a Int)] -> Int (+ a 1))
(defop f [:max (max Int :default 3)] -> Int max)
(+ (f :max (max 4)) (f))
```

```fuga clean value=8
(module haupt)
(use fx)
(defop max [(a Int)] -> Int (+ a 1))
(defop f [:max (max Int :default 3)] -> Int max)
(+ (f :max (max 4)) (f))
;; ---
(module fx)
(defop glow [(a Float)] -> Float a)
```

Mit [[LET-11]] gilt das auch für die Köpfe der Umschreibungen, `try` und `frame`:

```fuga clean value=3
(defop every [(n Int) (k Int)] -> Int k)
(every 2 3)
```

Ohne den `defop` ist ein Name der Bibliothek für das Modell unbekannt (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(no-such-op true)
```

Ob die Bibliothek einen Namen hat, weiß der Prüfer erst, wenn es sie gibt.

Den Namen einer Kernform verdeckt ein `defop` nicht: Ihn zu binden ist ein Fehler ([[LET-10]]), und am Kopf eines Aufrufs meint er die Form. Hier fehlen dem `if` die Zweige ([[IF-01]]). Den `defop` ruft damit niemand auf, und das Modell hält zusätzlich dort an ([[DEFOP-02]]); ein Beispiel mit Befund und Halt zugleich kann deshalb nur so stehen:

```pycon
>>> facts = gather(read('(defop if [(x Int)] -> Int x)\n(if 1)'))
>>> [(f.code, f.line) for f in binds_core_form(facts)], [(f.code, f.line) for f in two_branches(facts)]
([('E-NAME-04', 1)], [('E-FORM-02', 2)])
```

Ein eigenes Rechenzeichen verdeckt das eingebaute nicht; es ist kein Name ([[SIGN-02]]).
