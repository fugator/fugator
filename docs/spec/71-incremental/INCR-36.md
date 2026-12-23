---
type: rule
id: INCR-36
title: "Die Rate durch einen Port"
status: proposed
decisions:
  - "[[ADR-0115]]"
implementation: "`sent` und `deciding` in [[INCR-28]]: was jedes `send` an den Port sendet, und die Bedingungen der Kontexte um das `send`"
---
# INCR-36 Die Rate durch einen Port

> Ein Port einer Island des Programms hat für den Hinweis die höchste Rate dessen, was die Island an ihn sendet und wovon abhängt, ob sie sendet.

Die Antwort auf [[NR-131]] für den Port ([[ADR-0115]]). Ein Port ist damit für die Raten wie eine Zelle ([[INCR-29]]) zwischen zwei Islands, und der Hinweis steht an derselben Rechnung, ob ein Programm eine Island hat oder zwei. In 15-strich-leben rechnet `welt` die Striche mit `now` und sendet sie; `main` bekommt den Hinweis an dem `for-each` und dem `draw-strokes`, die sie lesen.

Eine Island sendet in jedem Tick `now`, und was in `main` daran hängt, bekommt den Hinweis, das `count` und die Liste darin:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2
(defisland uhr :tick 60 :out [(t Float :init 0.0)] (send (seconds now) -> t))
(count [(port uhr t)])
```

Der Wert selbst muss keine Rate haben; es genügt, dass an einer Bedingung mit einer Rate hängt, ob gesendet wird:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2
(defisland uhr :tick 60 :out [(t Float :init 0.0)] (when (< (seconds now) 1.0) (send 1.0 -> t)))
(count [(port uhr t)])
```

Hängt nichts davon an einer Rate, hat der Port keine. Die Island hier sendet an `t` eine Rate, an `u` keine, und `main` liest `u`:

```fuga clean value=1,1
(defisland uhr :tick 60 :out [(t Float :init 0.0) (u Float :init 0.0)] (do (send (seconds now) -> t) (send 1.0 -> u)))
(count [(port uhr u)])
```

Der Takt des Senders zählt nicht, denn Raten sagen, wie oft sich etwas höchstens ändern kann ([[INCR-28]]). Hier ändert sich der Port nur in jedem zweiten Tick von `main`:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2
(defisland uhr :tick 30 :out [(t Float :init 0.0)] (send (seconds now) -> t))
(count [(port uhr t)])
```

Ebenso über einen Eingang einer Island, der von einer anderen liest ([[PORT-20]]), und über einen Port von `main`:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1
(defisland zaehler :tick 60 :in [(t Float :from uhr)] :out [(n Int :init 0)] (send (count [t]) -> n))
(defisland uhr :tick 60 :out [(t Float :init 0.0)] (send (seconds now) -> t))
```

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1
(defisland zaehler :tick 60 :out [(n Int :init 0)] (send (count [(port main m :init 0.0)]) -> n))
(send (seconds now) -> m)
```

Auch wo ein `|>` den Wert an `send` gibt ([[DEFOP-31]]); das `1.0` daneben ändert daran nichts:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2
(defisland uhr :tick 60 :out [(t Float :init 0.0)] (do (send 1.0 -> t) (|> (seconds now) (send -> t))))
(count [(port uhr t)])
```

Ein Gerät ist keine Island des Programms und gibt keine Rate, wie in 36-bedienung ([[INCR-29]]).
