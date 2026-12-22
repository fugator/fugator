---
type: rule
id: INCR-37
title: "Die Rate durch ein Stored"
status: proposed
decisions:
  - "[[ADR-0115]]"
implementation: "`rates_of` und `deciding` in [[INCR-28]]: was jedes `Save` in das `Stored` speichert, und die Bedingungen der Kontexte um das `Save`"
---
# INCR-37 Die Rate durch ein Stored

> `(stored x)` hat für den Hinweis die höchste Rate dessen, was ein `Save` in `x` speichert und wovon abhängt, ob das `Save` läuft.

Die Antwort auf [[NR-131]] für das `Stored` ([[ADR-0115]]). Ein `Stored` ist damit für die Raten wie eine Zelle über den Tick hinaus ([[STORE-03]], [[INCR-29]]).

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2
(Stored a :type Float :else 0.0)
(do (Save a (seconds now)) (count [(stored a)]))
```

Auch wo der Wert keine Rate hat, aber die Bedingung, unter der gespeichert wird:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2
(Stored a :type Int :else 0)
(let [n (+ (prev n 0) 1)] (do (when (< (seconds now) 1.0) (Save a n)) (count [(stored a)])))
```

Speichert ein Operator, zählt auch, was entscheidet, ob sein Aufruf läuft, und was der Aufruf ihm gibt:

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@3
(Stored a :type Int :else 0)
(defop merke [(x Int)] -> Unit (Save a x))
(do (when (< (seconds now) 1.0) (merke 1)) (count [(stored a)]))
```

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@3
(Stored a :type Float :else 0.0)
(defop merke [(x Float)] -> Unit (Save a x))
(do (merke (seconds now)) (count [(stored a)]))
```

Hängt nichts davon an einer Rate, hat das `Stored` keine, auch wenn das Programm an anderer Stelle `now` liest:

```fuga clean
(Stored a :type Float :else 0.0)
(do (Save a 1.0) (+ (seconds now) (fold 0.0 [(stored a)] (fn [b x] (+ b x)))))
```

Dasselbe gilt, wo ein anderes `a` neben `now` steht; hier bindet es ein `let`:

```fuga clean
(Stored a :type Float :else 0.0)
(let [a 1.0] (+ (+ a (seconds now)) (float (count [(stored a)]))))
```
