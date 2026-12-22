---
type: rule
id: DEVICE-94
title: "Was Serial nimmt"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`for_a_device` in [[DEVICE-90]]"
---
# DEVICE-94 Was Serial nimmt

> Ein Gerät der Art `Serial` nimmt `String`, eine Zeile je Nachricht.

Satz N94 zu P3 ([[ADR-0124]]).

```fuga clean value=() effects=-
(Serial arduino :device "COM3" :out [(wert Float :init 0.0)])
(when (< 1.0 (port arduino wert)) (send "an" -> arduino))
```
```fuga clean value=() effects="an"->arduino
(Serial arduino :device "COM3" :out [(wert Float :init 0.0)])
(send "an" -> arduino)
```
```fuga finding=E-TYP-09@2
(Serial arduino :device "COM3" :out [(wert Float :init 0.0)])
(send 1 -> arduino)
```
