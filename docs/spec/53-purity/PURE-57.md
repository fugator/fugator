---
type: rule
id: PURE-57
title: "Ein Befund je Aufruf und Stelle"
status: interpretation
source: "Auslegung von PURE-10 (ADR-0042, P2), das den Befund an den Aufruf setzt und „den Weg“ nennen lässt, aber nicht sagt, wie viele Befunde ein Aufruf bekommt, der auf mehr als einem Weg zu Zustand führt"
implementation: "kein eigener Code: `sites_of_state` ([[PURE-10]]) nimmt im Körper eines Operators jeden Aufruf einmal, mit dem Weg, den `way_to_cell` ([[DEFOP-19]]) zuerst findet, sonst mit dem Bit eines eigenen Zweigs ([[DEFOP-18]]); im `fn` und im Startwert ebenso [[FN-12]], [[FN-13]] und [[PREV-09]]"
---
# PURE-57 Ein Befund je Aufruf und Stelle

> Ein Aufruf bekommt an einer Stelle nur einen Befund, auch wenn er auf mehr als einem Weg zu Zustand führt.

Eine Auslegung. Kommt der Zustand über einen Aufruf, steht der Befund am Aufruf und nennt den Weg ([[PURE-10]]). Wie viele Befunde ein Aufruf bekommt, der auf mehr als einem Weg zu Zustand führt, sagt kein Satz; die andere Lesart wäre ein Befund je Weg. Ist ein Körper zwei Stellen zugleich, bekommt der Aufruf an jeder der beiden seinen Befund ([[PURE-56]]).

`beide` hat eine eigene Zelle und ruft `zaehler` auf, der Zustand hat. Der Aufruf `(beide)` im `fn` bekommt E-REIN-01 einmal, in Zeile 3:

```fuga finding=E-REIN-01@3
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop beide [] -> Int (let [m (+ (prev m 0) (zaehler))] m))
(let [f (fn [] (beide))]
  (f))
```

`fz` hat eine Zelle und liest `(entered?)` an seinem Aufruf, und der Aufruf steht in einem eigenen Zweig von `g`. `g` sagt `:pure` zu ([[PURE-19]]), und E-REIN-06 steht einmal am Aufruf in Zeile 2:

```fuga finding=E-REIN-06@2
(defop fz [(x Int)] -> Bool (< (prev x 0) (if (entered?) 1 0)))
(defop g [(c Bool)] -> Bool :pure (if c (fz 1) false))
(g true)
```

Ebenso bei Rekursion ([[PURE-27]]): Ruft `g` sich selbst auf, steht E-REKURSION-01 einmal am Aufruf von `fz` in Zeile 2. Weil der rekursive Aufruf in einem Zweig steht, hält das Modell an `g` auch an (Kasten `instances` in [[52-defop]], [[DEFOP-04]]); das Beispiel steht deshalb als Python-Sitzung:

```pycon
>>> facts = gather(read('''(defop fz [(x Int)] -> Bool (< (prev x 0) (if (entered?) 1 0)))
... (defop g [(c Bool)] -> Bool (if c (fz 1) (g c)))
... (g true)'''))
>>> [(f.code, f.line) for f in state_in_recursion(facts)]
[('E-REKURSION-01', 2)]
```
