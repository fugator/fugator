---
type: rule
id: INCR-39
title: "Die Rate durch einen Reset"
status: proposed
decisions:
  - "[[ADR-0115]]"
implementation: "`state_sites` und `resetting` in [[INCR-28]]: die Bedingung jedes `reset-when` um eine Stelle, an der Zustand entsteht, in einem Operator auch um seinen Aufruf"
---
# INCR-39 Die Rate durch einen Reset

> Zustand im Körper eines `reset-when` hat für den Hinweis auch die Rate der Bedingung.

Die Antwort auf [[NR-131]] für den Reset ([[ADR-0115]]). In einem Tick mit wahrer Bedingung „beginnt aller Zustand im Körper neu“ ([[RESET-02]]); ändert sich die Bedingung in jedem Tick, kann sich also auch der Zustand in jedem Tick ändern. Hier ist es die Zelle `xs`; den Hinweis bekommen `append`, das sie rechnet, und `count`, das sie liest, aber nicht der Startwert:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@3
(reset-when (< 1.0 (seconds now))
  (let [xs (append (prev xs [1.0]) [2.0])]
    (count xs)))
```

„Auch in aufgerufenen Operatoren“: Der Zustand liegt hier in `zaehler`. Den Hinweis bekommen in Zeile 1 die Liste, die den Zähler liest, in Zeile 2 der Aufruf und das `count`:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@2,W-KOSTEN-02@2
(defop zaehler [] -> (List Int) (let [n (+ (prev n 0) 1)] [n]))
(reset-when (< 1.0 (seconds now)) (count (zaehler)))
```

Auch ein `every-when` im Körper ist Zustand ([[EVERY-01]]):

```fuga finding=W-KOSTEN-02@1
(reset-when (< 1.0 (seconds now)) (count (every-when false [1 2])))
```

Hängt die Bedingung nur an einem Zähler, gibt der Reset keine Rate, auch wenn das Programm `now` liest:

```fuga clean
(let [n (+ (prev n 0) 1)]
  (+ (round-int (seconds now)) (reset-when (= n 3) (let [xs (append (prev xs [1.0]) [2.0])] (count xs)))))
```

Die Bedingung selbst liegt nicht im Körper. Ihr Zustand beginnt durch sie nicht neu und bekommt von ihr keine Rate:

```fuga clean
(reset-when (let [n (+ (prev n 0) 1)] (< (sum [n]) (round-int (seconds now)))) 1)
```

Ein `xfade` mit `:inactive :reset` steht für `(reset-when (entered?) k)` um jeden Zweig ([[FADE-25]]), und `(entered?)` hat die Rate dessen, was entscheidet, welcher Zweig läuft ([[INCR-38]]). Ohne `:inactive :reset` beginnt dort nichts neu:

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@3
(defenum Look (Hell) (Dunkel))
(xfade (if (< (seconds now) 1.0) (Hell) (Dunkel)) :inactive :reset
  ((Hell) (let [n (+ (prev n 0.0) 1.0)] (sum [n])))
  ((Dunkel) 0.0))
```

```fuga clean
(defenum Look (Hell) (Dunkel))
(xfade (if (< (seconds now) 1.0) (Hell) (Dunkel))
  ((Hell) (let [n (+ (prev n 0.0) 1.0)] (sum [n])))
  ((Dunkel) 0.0))
```

Auch hier liegt Zustand außerhalb der Zweige nicht im Körper; das `sum` im ersten Argument bekommt keinen Hinweis:

```fuga clean
(defenum Look (Hell) (Dunkel))
(xfade (if (< (let [n (+ (prev n 0) 1)] (sum [n])) (round-int (seconds now))) (Hell) (Dunkel)) :inactive :reset
  ((Hell) 1.0) ((Dunkel) 0.0))
```

Ohne Zustand im Körper beginnt dort nichts neu, und die Bedingung gibt ihm keine Rate:

```fuga clean value=2
(reset-when (< 1.0 (seconds now)) (count [1 2]))
```

```fuga clean value=2
(defop zwei [] -> (List Int) [1 2])
(reset-when (< 1.0 (seconds now)) (count (zwei)))
```

Ein Ausdruck, der das ganze `reset-when` enthält, liest die Bedingung als Argument ([[INCR-09]]) und bekommt den Hinweis:

```fuga finding=W-KOSTEN-02@1 value=2
(count (reset-when (< 1.0 (seconds now)) [1 2]))
```
