---
type: rule
id: STATES-09
title: "Was ein Muster bindet"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`pattern_frame`, `as_in_a_match` und `naming` in [[94-states]]"
---
# STATES-09 Was ein Muster bindet

> Was das Muster hinter `:on` bindet, gilt im Ziel und hinter `:when` dieser Zeile, was das Muster der Gruppe bindet, in allen ihren Zeilen, und was ein Muster hinter `back-to` bindet, nirgends.

Der zweite Teil von S7 des Pakets ([[ADR-0145]], Karte 1). Eine Fernbedienung wählt den Zustand, in Tick 2 `(B)`, aber `(C)` lässt die Zeile in Tick 4 nicht zu; aus `(B)` geht es allein weiter:

```fuga clean value=1,1,2,2,2,2,1
(defenum Z (A) (B) (C))
(defenum T (Zeige Z))
(defisland pult :tick 60 :out [(op (Events T))]
  (let [n (+ (prev n -1) 1)]
    (when (= n 1) (send (Zeige (B)) -> op))
    (when (= n 3) (send (Zeige (C)) -> op))))
(match (states (A) :events (port pult op)
         (_ (to x :on (Zeige x) :when (not (= x (C)))))
         ((B) (to (A) :after 0.06)))
  ((A) 1) ((B) 2) ((C) 3))
```

Der Name aus dem Muster der Gruppe, im Ziel, hinter `:after` und hinter `:when`:

```fuga clean value=1,1,2,2,2,3,3
(defenum Z (Warte Float Int))
(match (states (Warte 0.03 1) ((Warte t k) (to (Warte (* t 2.0) (+ k 1)) :after t :when (< k 5))))
  ((Warte t k) k))
```

Ein `prev` auf ihn liest, was er im vorigen Tick war ([[PREV-01]]), wie in einem Zweig eines `match` ([[58-match]]). Hier wächst `k`, sobald es einmal gewachsen ist:

```fuga clean value=0,0,5,6,7,8
(defenum Z (Zahl Int))
(let [n (+ (prev n -1) 1)]
  (match (states (Zahl 0)
           ((Zahl k) (to (Zahl (+ k 5)) :when (= n 2)) (to (Zahl (+ k 1)) :when (> k (prev k k)))))
    ((Zahl k) k)))
```

Er verdeckt einen gleichen Namen von außen, auch für dieses `prev`:

```fuga clean value=0,0,5,6,7,8
(defenum Z (Zahl Int))
(let [n (+ (prev n -1) 1) k (* 10 n)]
  (match (states (Zahl 0)
           ((Zahl k) (to (Zahl (+ k 5)) :when (= n 2)) (to (Zahl (+ k 1)) :when (> k (prev k k)))))
    ((Zahl k) k)))
```

Außerhalb der Zeile gilt der Name aus `m` nicht, und das Muster hinter `back-to` bindet für niemanden etwas:

```fuga clean open=library
(defenum Z (A Int) (B))
(defenum T (Zeige Int))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(states (B) :events (port pult op)
  ((B) (to (A k) :on (Zeige k))
       (to (A k) :when true))
  ((A l) (to (B) :when true) (back-to (A m) :when (= m 1))))
```

Zweimal darf ein Muster keinen binden ([[MATCH-10]]), und ein Literal ist kein Muster ([[MATCH-01]]):

```fuga finding=E-NAME-02@3,E-MUSTER-01@4
(defenum Z (A Int Int) (B))
(states (B)
  ((A k k) (to (B) :when true))
  ((A 1 k) (to (A 1 1) :when true)))
```

Woher der Wert eines solchen Namens kommt, sagt das ganze `states`. Liest es etwas, das sich in jedem Tick ändert, hat auch der Name diese Rate ([[INCR-28]]):

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@3 value=0,0,2,2,2
(defenum Z (Zahl Int))
(match (states (Zahl 0)
         ((Zahl k) (to (Zahl (count [k 1])) :when (> (seconds now) 0.02))))
  ((Zahl k) k))
```

```fuga clean value=0,2,2,2
(defenum Z (Zahl Int))
(let [t (seconds now)]
  (match (states (Zahl 0) ((Zahl k) (to (Zahl (count [k 1])) :when (= k 0))))
    ((Zahl k) (+ k (* 0 (round-int t))))))
```

Ebenso ein Name hinter `:on`:

```fuga finding=W-KOSTEN-02@5,W-KOSTEN-02@5 value=0,0,0
(defenum Z (Zahl Int))
(defenum T (Setze Int))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (Zahl 0) :events (port pult op)
         ((Zahl k) (to (Zahl (count [j 1])) :on (Setze j)) (to (Zahl 0) :when (> (seconds now) 0.01))))
  ((Zahl k) k))
```

Zustand hinter `:when` beginnt neu, wenn die Gruppe wieder passt ([[STATES-18]]); er hat darum die Rate dessen, was den Zustand wechselt:

```fuga finding=W-KOSTEN-02@5,W-KOSTEN-02@5 value=1,2,2,2
(defenum Z (A) (B))
(match (states (A)
         ((A) (to (B) :when (> (seconds now) 0.01)))
         ((B) (to (A) :when (let [k (+ (prev k 0) 1)]
                              (> (count [k 1]) 2)))))
  ((A) 1) ((B) 2))
```

Was hinter `:events` steht, beginnt mit einem Wechsel nicht neu und hat diese Rate nicht:

```fuga clean value=1,2,2
(defenum Z (A) (B))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (let [k (+ (prev k 0) 1)] (if (> (count [k 1]) 5) (port pult op) (port pult op)))
         ((A) (to (B) :when (> (seconds now) 0.01))))
  ((A) 1) ((B) 2))
```
