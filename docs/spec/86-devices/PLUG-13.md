---
type: rule
id: PLUG-13
title: "Eine Taste, die schon vorher gedrückt war"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Welche Tasten vor dem Fenster schon gedrückt waren, weiß der Host"
---
# PLUG-13 Eine Taste, die schon vorher gedrückt war

> Eine Taste, die gedrückt ist, wenn das Fenster nach vorn kommt oder ein `Keyboard` beginnt, liefert nichts, bis sie losgelassen und neu gedrückt ist.

Zu #823, Punkt 5 ([[ADR-0176]]). Wer mit Strg-Tab ins Fenster wechselt oder mit Strg-S einen Swap auslöst, der ein `Keyboard` bringt, hat diese Tasten nicht für das Programm gedrückt. Sie stehen weder in `pressed` noch in `held` noch in `text`, und auch ihr Loslassen kommt nicht an, denn zu einem `released` gehört ein `pressed` davor:

```fuga clean value=0,0
(Keyboard tasten)
(+ (count (port tasten held)) (count (port tasten released)))
```
