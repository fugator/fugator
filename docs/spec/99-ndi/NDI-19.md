---
type: rule
id: NDI-19
title: "Ein Finger auf einem NdiOut"
status: decided
decisions:
  - "[[ADR-0204]]"
diagnostic: E-GERAET-02
implementation: "`no_such_picture` in [[PLUG-08]]"
---
# NDI-19 Ein Finger auf einem NdiOut

> Steht hinter `:output` eines `Touch` ein `NdiOut`, meldet der Prüfer `E-GERAET-02`.

Satz N19 zu W6 ([[ADR-0204]]). Dort kommt nie ein Finger an. Ohne diesen Satz ginge er durch, denn ein `NdiOut` ist ein Bild-Ausgang ([[NDI-09]], [[PLUG-08]]).

```fuga finding=E-GERAET-02@2
(NdiOut sende)
(Touch tisch :output sende)
(count (port tisch held))
```
```fuga clean value=0
(NdiOut sende)
(Touch tisch :output main)
(count (port tisch held))
```
