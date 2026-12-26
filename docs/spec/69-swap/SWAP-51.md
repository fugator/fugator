---
type: rule
id: SWAP-51
title: "Zellen mit dem Wert des Genannten"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`holding` ([[69-swap]]) findet die Zellen einer Fassung mit dem Wert des Genannten, `takers` ordnet sie zu, und `swap` gibt jeder den Wert"
---
# SWAP-51 Zellen mit dem Wert des Genannten

> Von den Zellen, die genau den Wert des Genannten halten, geht keine der alten Fassung verloren, in deren Ausdruck es steht, und keine der neuen beginnt von vorn, in deren Ausdruck es steht.

Satz 17 ([[ADR-0144]]). Beim Gruppieren wird aus einer Zelle oft zwei. `ort` läuft in jedem Tick weiter, und `tempo` sieht mit `prev` nach, wie weit. Der Editor zieht `ort` in den Operator `fahrt`: Darin steht jetzt die Zelle, und außen hält der Draht `ort` denselben Wert noch einmal, weil `tempo` ihn liest. Beide gehen mit dem alten Stand weiter; begänne die äußere von vorn, spränge `tempo` in Tick 3 auf 17:

```fuga clean value=[5|5],[10|5],[17|7],[24|7]
(let [ort (+ (prev ort 0) 5)
      tempo (- ort (prev ort 0))]
  [ort tempo])
;; === swap 2
(Moved [main ort] [main ort fahrt ort])
(defop fahrt [(v Int)] -> Int
  (let [ort (+ (prev ort 0) v)] ort))
(let [ort (fahrt 7)
      tempo (- ort (prev ort 0))]
  [ort tempo])
```

Das gilt neben jedem anderen Zuordnungshinweis, auch wenn der etwas mit demselben Wert nennt. `k` ist `ort` und heißt jetzt `l`:

```fuga clean value=[5|5],[5|10],[7|17],[7|24]
(let [ort (+ (prev ort 0) 5)
      k ort]
  [(- ort (prev ort 0)) k])
;; === swap 2
(Moved [main k] [main l])
(Moved [main ort] [main ort fahrt x])
(defop fahrt [] -> Int (let [x (+ (prev x 0) 7)] x))
(let [ort (fahrt)
      l ort]
  [(- ort (prev ort 0)) l])
```

```fuga clean value=[5|5|0],[10|10|5],[115|15|10],[120|20|15]
(let [a (let [n (+ (prev n 0) 5)] n)
      b a]
  [a b (prev a 0)])
;; === swap 2
(Moved [main b] [main b h y])
(Moved [main a] [main a g x])
(defop g [] -> Int (let [x (let [n (+ (prev n 0) 5)] n)] x))
(defop h [(v Int)] -> Int (let [y v] y))
(let [a (g)
      b (h a)]
  [(+ 100 a) b (prev a 0)])
```

Beim Auflösen werden aus den zweien wieder eine, und verloren geht nichts:

```fuga clean value=1,3,5,1007,1009
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [a (zaehler 1)] (+ a (prev a 0)))
;; === swap 3
(Moved [main a zaehler n] [main a])
(let [a (+ (prev a 0) 1)] (+ a (prev a 0) 1000))
```

Ein Operator in einem Element, der mit dem Genannten nichts zu tun hat, findet seine Zellen wie sonst. Hier gruppiert der Editor `t`, und `zaehle` läuft in jedem Element weiter:

```fuga clean value=[12|22],[14|24],[116|126],[118|128]
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (+ (prev t 0) 1)]
  (for-each [x [10 20]] (+ x (+ t (zaehle)))))
;; === swap 2
(Moved [main t] [main t takt t])
(defop takt [] -> Int (let [t (+ (prev t 0) 1)] t))
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [t (takt)]
  (for-each [x [10 20]] (+ x (+ 100 (+ t (zaehle))))))
```

Ein Operator, der nur sich selbst aufruft, gibt nie einen Wert, also hat `nie` auch keinen, den es weiterreicht. Der Swap kommt trotzdem zu einem Ende:

```fuga clean value=1,2,12,22
(defop kreis [(n Int)] -> Int (kreis n))
(let [t (+ (prev t 0) 1)
      nie (kreis 1)]
  (if true t nie))
;; === swap 2
(Moved [main t] [main takt])
(defop kreis [(n Int)] -> Int (kreis n))
(let [takt (+ (prev takt 0) 10)
      nie (kreis 1)]
  (if true takt nie))
```

Ein `prev` ohne Namen hält den Wert dessen, worauf es schaut. Zieht der Editor einen zweiten Draht aus `(* 2 t)`, bekommt es den Namen `d`, und `(prev d 0)` geht mit dem Wert weiter. Ebenso zurück:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@11 value=1,3,105,107,1009,1011
(let [t (+ (prev t 0) 1)]
  (+ 1 (prev (* 2 t) 0)))
;; === swap 2
(Moved [main *] [main d])
(let [t (+ (prev t 0) 1)
      d (* 2 t)]
  (+ 101 (prev d 0)))
;; === swap 4
(Moved [main d] [main *])
(let [t (+ (prev t 0) 1)]
  (+ 1001 (prev (* 2 t) 0)))
```

Heißt in der neuen Fassung etwas wie die Zelle und hat genau den Wert, ist es sie. `ton` war der Aufruf und ist jetzt der Draht zu `z1`:

```fuga clean value=1,3,5,1007,1009
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [ton (zaehler 1)] (+ ton (prev ton 0)))
;; === swap 3
(Moved [main ton zaehler] [main z1])
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [z1 (zaehler 1)
      ton z1]
  (+ ton (prev ton 0) 1000))
```

```fuga clean value=1,3,5,1007,1009
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [z1 (zaehler 1)
      ton z1]
  (+ ton (prev ton 0)))
;; === swap 3
(Moved [main z1] [main ton zaehler])
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(let [ton (zaehler 1)] (+ ton (prev ton 0) 1000))
```

Eine Zelle, die etwas anderes hielt, nimmt ihm den Platz nicht ([[SWAP-36]]). Das zweite `ton` fände nach seinem Namen das eine, das noch da ist; aber das ist das erste. Es hat keinen Platz, und der Swap ist abgelehnt:

```fuga clean value=101,203,305,407
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(+ (let [ton (zaehler 1)] (+ ton (prev ton 0)))
   (let [ton (+ (prev ton 0) 100)] ton))
;; === swap 3
(Moved [main ton zaehler] [main z1])
(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))
(+ (let [z1 (zaehler 1) ton z1] (+ ton (prev ton 0)))
   5)
```

Ebenso `c`, wenn `a` in einen Operator wandert und der Draht dazu jetzt `c` heißt:

```fuga clean value=101,202,303,404
(let [a (+ (prev a 0) 1)
      c (+ (prev c 0) 100)]
  (+ a c))
;; === swap 2
(Moved [main a] [main c g wert])
(defop g [] -> Int (let [wert (+ (prev wert 0) 1)] wert))
(let [c (g)] (+ c (prev c 0)))
```

Ein neuer Draht, in dessen Ausdruck das Genannte nicht steht, beginnt von vorn wie jeder neue. `kopie` hieß schon so und geht weiter, `neu` nicht:

```fuga clean value=1,3,5,1007,1409
(let [t (+ (prev t 0) 1)
      kopie t]
  (+ t (prev kopie 0)))
;; === swap 3
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)
      kopie takt
      neu takt]
  (+ takt (prev kopie 0) (* 100 (prev neu 0)) 1000))
```
