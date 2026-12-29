---
type: rule
id: INCR-30
title: "Kein Hinweis im Körper eines every-when"
status: decided
decisions:
  - "[[ADR-0085]]"
implementation: "`runs_where` in [[INCR-28]]"
---
# INCR-30 Kein Hinweis im Körper eines every-when

> Im Körper eines `every-when` gibt `check` den Hinweis `W-KOSTEN-02` nicht.

Neuer Wortlaut N3, Karte F3b, Antwort A ([[ADR-0085]]). `every-when` ist das Mittel für Rechnungen, die nur ab und zu laufen sollen (`kern.md` 7 Nr. 20). Von Hand: In 18-klang, Zeile 87, gibt `(every 256 (rms-of verlauf))` keinen Hinweis, auch wenn `verlauf` die Rate „in jedem Tick“ hat. Außerhalb des Körpers gäbe `check` am `fold` den Hinweis ([[INCR-28]]), hier nicht:

```fuga clean
(every-when true (fold 0.0 [1.0 2.0] (fn [a x] (+ a (* x (seconds now))))))
```

Ebenso im Körper von `every`, denn `(every n k)` steht für `(every-when (pulse-every n) k)` (kern 1.2, [[44-every-when]]):

```fuga clean
(every 2 (fold 0.0 [1.0 2.0] (fn [a x] (+ a (* x (seconds now))))))
```

Eine Funktion wird dort gerechnet, wo sie aufgerufen wird ([[INCR-20]]). Ruft nur der Körper eines `every-when` einen Operator auf, rechnet sein Körper dort, und es gibt auch in ihm keinen Hinweis:

```fuga clean
(defop teuer [] -> Float (fold 0.0 [1.0 2.0] (fn [a x] (+ a (* x (seconds now))))))
(every-when true (teuer))
```

Ruft ihn auch etwas außerhalb auf, gibt es den Hinweis dort, am Aufruf in Zeile 3 und im Körper:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@3
(defop teuer [] -> Float (fold 0.0 [1.0 2.0] (fn [a x] (+ a (* x (seconds now))))))
(+ (every-when true (teuer))
   (teuer))
```

Ein rekursiver Operator ruft sich auch selbst auf. Wo dieser Aufruf rechnet, sagen die Aufrufe von außen: Stehen sie alle im Körper eines `every-when`, gibt es keinen Hinweis, sonst am Aufruf in Zeile 2 und an allem, was in Zeile 1 nicht klein ist, dem `fold` und dem Aufruf von `f`:

```fuga clean
(defop f [(n Int)] -> Float (if (< n 1) (fold (seconds now) [1.0 2.0] (fn [a x] (+ a x))) (f (- n 1))))
(every-when true (f 2))
```

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@2
(defop f [(n Int)] -> Float (if (< n 1) (fold (seconds now) [1.0 2.0] (fn [a x] (+ a x))) (f (- n 1))))
(f 2)
```

Den Wert des `every-when` kann etwas außerhalb lesen. Es hat dann seine Rate, denn Raten sagen, wie oft sich etwas höchstens ändern kann, und bekommt den Hinweis:

```fuga finding=W-KOSTEN-02@2
(let [xs (every 300 (for-each [i [1 2]] (* (float i) (seconds now))))]
  (for-each [x xs] (* x 2.0)))
```

Heißt noch ein Operator so, kann dieser Aufruf auch den anderen meinen ([[TYPE-33]]), und wo der Körper in Zeile 1 rechnet, zeigt erst die Reparatur:

```fuga finding=E-NAME-02@2
(defop f [(n Int)] -> Float (if (< n 1) (fold (seconds now) [1.0 2.0] (fn [a x] (+ a x))) (f (- n 1))))
(defop f [(n Int)] -> Float 1.0)
(every-when true (f 2))
```

Kein Aufruf im `every-when` ist es hier; welches `f` er auch meint, das erste rechnet nie nur dort:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,E-NAME-02@2
(defop f [] -> Float (sum [1.0 (seconds now)]))
(defop f [] -> Float 1.0)
(f)
```
