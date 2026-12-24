---
type: rule
id: SWAP-66
title: "Ein became? beim Swap"
status: proposed
decisions:
  - "[[ADR-0166]]"
implementation: "`side_of` in [[69-swap]] lässt ein `became?` stehen, wie es geschrieben ist"
---
# SWAP-66 Ein became? beim Swap

> Ein Swap nimmt ein `became?` so, wie es dasteht, und nicht als das `rising`, für das es steht.

Der Satz aus [[ADR-0166]]; er beantwortet [[NR-233]]. `(became? x F)` ist nach [[STATE-09]] `(rising (is x F))`, und [[REWRITE-02]] nennt es nicht unter den Umschreibungen, an deren Baum der Swap seine Stellen bildet. Für den Swap sind `became?` und `rising` also zwei Operatoren, wie `rising` und `falling`: Was der eine sich merkt, übernimmt der andere nicht.

Hier meldet `drop` den Beginn des Drops, in Tick 4. Nach dem zweiten Tick soll es ein lauter Bass sein. Mit dem `became?` ginge verloren, was es sich merkt, und der Swap wird abgelehnt ([[SWAP-12]], [[SWAP-18]]); `drop` meldet weiter den Drop:

```fuga clean value=false,false,false,true,false,false,false,false
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)
      szene (if (< (mod t 5) 4) (Intro) (Drop))
      drop (became? szene Drop)]
  drop)
;; === swap 2
(let [t (+ (prev t 0) 1)
      bass (if (< (mod t 5) 2) 0.1 0.9)
      drop (rising (> bass 0.8))]
  drop)
```

Bestätigt gilt er, und das neue `rising` beginnt frisch. In Tick 3 ist der Bass schon laut; das ist keine Kante ([[STATE-08]]). Die erste kommt in Tick 7:

```fuga clean value=false,false,false,false,false,false,true,false
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)
      szene (if (< (mod t 5) 4) (Intro) (Drop))
      drop (became? szene Drop)]
  drop)
;; === swap 2 confirm
(let [t (+ (prev t 0) 1)
      bass (if (< (mod t 5) 2) 0.1 0.9)
      drop (rising (> bass 0.8))]
  drop)
```

Stand dort schon ein `rising`, gilt der Swap ohne Bestätigung. Das neue misst seinen ersten Tick an dem, was das alte sah, und meldet in Tick 3 etwas, das nicht geschehen ist:

```fuga clean value=false,false,true,false,false,false,true,false
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)
      szene (if (< (mod t 5) 4) (Intro) (Drop))
      drop (rising (is szene Drop))]
  drop)
;; === swap 2
(let [t (+ (prev t 0) 1)
      bass (if (< (mod t 5) 2) 0.1 0.9)
      drop (rising (> bass 0.8))]
  drop)
```

Auch das `rising`, für das ein `became?` steht, ist beim Swap ein anderer Operator. Wer die Kurzform ausschreibt, muss es bestätigen; hier bleibt es bei der 1:

```fuga clean value=0,1,0,0,0,1
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (if (became? (if (< (mod t 4) 2) (Intro) (Drop)) Drop) 1 0))
;; === swap 3
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (if (rising (is (if (< (mod t 4) 2) (Intro) (Drop)) Drop)) 10 0))
```

Ebenso umgekehrt:

```fuga clean value=0,10,0,0,0,10
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (if (rising (is (if (< (mod t 4) 2) (Intro) (Drop)) Drop)) 10 0))
;; === swap 3
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (if (became? (if (< (mod t 4) 2) (Intro) (Drop)) Drop) 1 0))
```

Gefragt wird nur, wo etwas verloren geht. Hier lief das `became?` noch nie, weil sein Zweig erst in Tick 3 an die Reihe kommt, und der Swap gilt sofort:

```fuga clean value=0,0,20,20,20,10
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) szene (if (< (mod t 4) 2) (Intro) (Drop))]
  (if (< t 3) 0 (if (became? szene Drop) 1 2)))
;; === swap 2
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) szene (if (< (mod t 4) 2) (Intro) (Drop))]
  (if (< t 3) 0 (if (rising (is szene Drop)) 10 20)))
```

Auf der GPU ist Zustand flüchtig ([[SWAP-58]]). Dort gilt der Swap ohne Nachfrage, und das neue `rising` beginnt frisch; den Drop, der in Tick 4 kommt, verpasst es:

```fuga clean value=gpu<0.0>,gpu<0.0>,gpu<0.0>,gpu<2.0>,gpu<2.0>
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) ps (pool Float :capacity 1 :init (fn [i] 0.5))]
  (for-each [p ps] (if (became? (if (< t 4) (Intro) (Drop)) Drop) 1.0 0.0)))
;; === swap 3
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) ps (pool Float :capacity 1 :init (fn [i] 0.5))]
  (for-each [p ps] (if (rising (is (if (< t 4) (Intro) (Drop)) Drop)) 3.0 2.0)))
```

Steht das gleiche `rising` schon daneben, kann der Swap die beiden nicht unterscheiden, und das erste nimmt, was sich das vorhandene gemerkt hat ([[SWAP-19]]). Frisch beginnt das zweite, das niemand angefasst hat; es verpasst den Drop in Tick 4:

```fuga clean value=[false|false],[false|false],[false|false],[true|false],[false|false]
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) szene (if (< t 4) (Intro) (Drop))]
  [(became? szene Drop) (rising (is szene Drop))])
;; === swap 3 confirm
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) szene (if (< t 4) (Intro) (Drop))]
  [(rising (is szene Drop)) (rising (is szene Drop))])
```

Ein Zuordnungshinweis sagt, welches das vorhandene ist ([[SWAP-36]]):

```fuga clean value=[false|false],[false|false],[false|false],[false|true],[false|false]
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) szene (if (< t 4) (Intro) (Drop))]
  [(became? szene Drop) (rising (is szene Drop))])
;; === swap 3 confirm
(Moved [main rising] [main (rising 2)])
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) szene (if (< t 4) (Intro) (Drop))]
  [(rising (is szene Drop)) (rising (is szene Drop))])
```

Bleibt das `became?` an seiner Stelle eines, gilt der Swap sofort, auch wenn er den Fall ändert. Es misst dann den neuen Fall an dem, was es vom alten weiß, wie das `rising` oben: In Tick 4 galt `Drop` nicht, darum meldet es in Tick 5 das Intro, das schon in Tick 4 begann:

```fuga clean value=false,true,false,false,true,false,false,true
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (became? (if (< (mod t 4) 2) (Intro) (Drop)) Drop))
;; === swap 4
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (became? (if (< (mod t 4) 2) (Intro) (Drop)) Intro))
```

Im Körper eines `every-when` fragt es nach dem neuen Fall erst beim nächsten Lauf, hier in Tick 4 ([[EVERY-18]]):

```fuga clean value=2,2,2,10,10,10
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) szene (if (< (mod t 4) 2) (Intro) (Drop))]
  (every-when (= (mod t 3) 1) (if (became? szene Drop) 1 2)))
;; === swap 2
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) szene (if (< (mod t 4) 2) (Intro) (Drop))]
  (every-when (= (mod t 3) 1) (if (became? szene Intro) 10 20)))
```

Ein Zuordnungshinweis nennt es `became?`, wie es dasteht ([[SWAP-39]]):

```fuga clean value=0,10,0,0,0,10
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (if (became? (if (< (mod t 4) 2) (Intro) (Drop)) Drop) 1 0))
;; === swap 1
(Moved [main became?] [main drop])
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)
      drop (became? (if (< (mod t 4) 2) (Intro) (Drop)) Drop)]
  (if drop 10 0))
```

`rising` nennt dort nichts, der Hinweis hat keine Wirkung ([[SWAP-45]]), und der Swap wird abgelehnt:

```fuga finding=W-SWAP-01@5 value=0,1,0,0,0,1
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (if (became? (if (< (mod t 4) 2) (Intro) (Drop)) Drop) 1 0))
;; === swap 1
(Moved [main rising] [main drop])
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)
      drop (became? (if (< (mod t 4) 2) (Intro) (Drop)) Drop)]
  (if drop 10 0))
```

Er trägt auch nicht von dem einen Wort zum anderen hinüber, was die Form sich merkt, so wenig wie von `rising` zu `falling`:

```fuga clean value=0,1,0,0,0,1
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (if (became? (if (< (mod t 4) 2) (Intro) (Drop)) Drop) 1 0))
;; === swap 1
(Moved [main became?] [main rising])
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (if (rising (is (if (< (mod t 4) 2) (Intro) (Drop)) Drop)) 10 0))
```
