---
type: rule
id: LAG-19
title: "Marken in einer Lücke"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`came_from` in [[LINE-27]]"
---
# LAG-19 Marken in einer Lücke

> Über eine Marke in der Lücke ist der Kopf gegangen und nicht gesprungen; steht er danach näher am Anfang als zuvor, zählt es als Sprung.

Satz Z6 ([[ADR-0181]], Karte 2: „A: Wo sie ohne den Hänger wäre“). Liegt im Hänger die Marke „Licht an“, geht das Licht danach an; mehrere Marken sind im selben Tick wahr:

```fuga clean value=[false|false|false],[true|true|false],[false|false|false]
(Timeline stueck (Marker an 0:01) (Marker aus 0:01.5) (Marker spaeter 0:03))
(let [k (playhead stueck)]
  [(passed? stueck.an k) (passed? stueck.aus k) (passed? stueck.spaeter k)])
;; @ 2 :stands 2.0
```

In einem Kreis, der im Hänger umlief, kommen die übrigen Marken in der nächsten Runde. Der Kopf geht hier von Tick 72 über mehrere Runden auf 73, und die Marke liegt bei 78:

```fuga clean value=false,false,false,false,false,false,true
(Timeline stueck (Loop 0:01 0:01.5) (Marker m 0:01.3))
(let [t (+ (prev t 0) 1)]
  (passed? stueck.m (playhead stueck :to (if (= t 1) (Some (seconds 1.2)) (None)))))
;; @ 2 :stands 2.0
```

[[LINE-27]] unterscheidet Gehen und Springen an vier `tick-dt`. Nach vorn ist damit die ganze Zeit seit dem vorigen gerechneten Tick gemeint, zurück eine Periode. Steht er nach einer Lücke auch nur wenig weiter vorn als zuvor, ist er gesprungen, und es zählt die Stelle eine Periode vor ihm; ohne Lücke ist ein so kleiner Schritt zurück kein Sprung:

```fuga clean value=false,true
(Timeline stueck (Marker m 0:01.18))
(let [t (+ (prev t 0) 1)]
  (passed? stueck.m (if (= t 1) (seconds 1.2) (seconds 1.19))))
;; @ 2 :stands 2.0
```

```fuga clean value=[false|false],[false|false]
(Timeline stueck (Marker m 0:01.18))
(let [t (+ (prev t 0) 1)]
  [(passed? stueck.m (if (= t 1) (seconds 1.2) (seconds 1.19)))
   (passed? stueck.m (if (= t 1) (seconds 1.24) (seconds 1.19)))])
```

Eine Grenze bleibt: Springt jemand genau im ersten Tick nach einer Lücke von zwei Sekunden um weniger als acht nach vorn, zählt auch das als gegangen:

```fuga clean value=[false|false],[true|false]
(Timeline stueck (Marker m 0:01))
(let [t (+ (prev t 0) 1)]
  [(passed? stueck.m (if (= t 1) (seconds 0.0) (seconds 8.0)))
   (passed? stueck.m (if (= t 1) (seconds 0.0) (seconds 8.1)))])
;; @ 2 :stands 2.0
```
