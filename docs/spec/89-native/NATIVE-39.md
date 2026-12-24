---
type: rule
id: NATIVE-39
title: "Nativer Code liest nichts"
status: decided
implementation: "kein eigener Code: An einem `defnative` steht kein Wort dafür ([[NATIVE-25]]), und der Körper, den `natives_read` in [[89-native]] ihm gibt, liest nichts"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-39 Nativer Code liest nichts

> Was ein nativer Operator von Uhr, Dateien, Netz oder Geräten braucht, bekommt er als Argument.

Satz N39 zu W4 ([[ADR-0131]]). Was von außen kommt, liest eine Deklaration des Hosts, wie ein Gerät ([[86-devices]]) oder eine Datei ([[87-files]]); das Programm gibt dem Operator den Wert. So steht alles im Journal, und ein Nachspielen gibt dasselbe. Gesendet wird mit `send` im Programm. Ein Wort für „liest“ oder „sendet“ gibt es an einem `defnative` deshalb nicht ([[NATIVE-25]]); was [[EFFECT-01]] über einen nativen Operator sagt, „an dem "sendet" angegeben ist“, trifft bis dahin keinen.

Für den Prüfer liest ein Aufruf darum nur, was seine Argumente lesen. Im Startwert eines Ausgangs, der nichts lesen darf ([[PORT-22]]), steht er ohne Befund, mit der Uhr als Argument nicht:

```fuga clean open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f")
(defisland welt :tick 60
  :out [(wert Float :init (f 1.0))]
  (send 1.0 -> wert))
(port welt wert)
```

```fuga finding=E-FREI-01@4 open=native-code
(defnative f [(x Float)] -> Float
  :crate "a" :symbol "f" :small)
(defisland welt :tick 60
  :out [(wert Float :init (f (seconds now)))]
  (send 1.0 -> wert))
(port welt wert)
```
