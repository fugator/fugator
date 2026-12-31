---
type: rule
id: ISLAND-24
title: "Die Sendezeit im Bildtakt"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "`Clock.sends` in [[60-islands]]: im Bildtakt der Beginn des Ticks; er ist die Zeit des Ticks, wo nichts stillsteht ([[LAG-27]]), kein Tick davor lange rechnet ([[LAG-34]]) und kein Schirm wechselt ([[LAG-26]])"
---
# ISLAND-24 Die Sendezeit im Bildtakt

> Die Sendezeit einer Island im Bildtakt ist der Beginn des Rechnens ihres Ticks.

Aus F3 ([[ADR-0056]]), Satz N9. E15 sagt: "Die Sendezeit einer Island im Bildtakt ist der Zeitpunkt des Rechnens." Rechnen dauert, ein Zeitpunkt ist ein Punkt; der Satz nimmt den Beginn, den Augenblick, in dem der Tick seine Eingänge liest ([[ISLAND-05]]). Was der Tick sendet, geht erst ab, wenn er fertig ist ([[ISLAND-07]]). Die Sendezeiten einer Island im Bildtakt steigen also mit ihren Ticks, denn ein Tick beginnt erst, wenn der vorige fertig ist, und [[ISLAND-06]] gilt auch für sie.

`analyse` rechnet im Bildtakt, `licht` liest ihren Ausgang mit 80 Hz; das Bild für 16,667 ms sendet 0.5. Rechnet `analyse` es von 11 bis 14 ms, trägt die Nachricht 11 ms. Beginnt `licht` Tick 1 (12,5 ms) pünktlich, hat er um 14 ms, als die Nachricht abgeht, schon begonnen, und Tick 2 liest sie; beginnt er erst um 15 ms, liest Tick 1 sie. Rechnet `analyse` das Bild von 5 bis 8 ms, liest Tick 1 sie. Hieße die Sendezeit das Ende des Rechnens, läse im zweiten Fall Tick 2; hieße sie `now`, die Show-Zeit des Bildes, läse in allen drei Fällen Tick 2.

Im Modell rechnet jeder Tick ohne Dauer zu seiner Zeit, wenn das Drehbuch nichts anderes sagt ([[68-lag]]), auch im Bildtakt mit festem Takt 60 ([[ISLAND-23]]); dort ist der Beginn des Rechnens auch sein Ende und die Zeit des Ticks:

```fuga clean value=0.0,0.5,0.5
(defisland analyse :tick :display :out [(hell Float :init 0.0)]
  (send 0.5 -> hell))
(port analyse hell)
```
