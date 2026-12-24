---
type: rule
id: DEVICE-28
title: "Was Keyboard liefert"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`DEVICES` in [[86-devices]]"
---
# DEVICE-28 Was Keyboard liefert

> Ein Gerät der Art `Keyboard` hat die Ausgänge `pressed`, `released` und `text` vom Typ `(Events String)` und `held` vom Typ `(List String)`.

Satz N28 zu P5 ([[ADR-0124]]).

```fuga clean value=0,1,1
(Keyboard tasten)
(count (port tasten held))
;; @ 1 tasten pressed "a"
;; @ 1 tasten held ["a"]
```
```fuga clean value=0,1,0
(Keyboard tasten)
(count (port tasten text))
;; @ 1 tasten text "ä"
```
```fuga clean value=0,0,1
(Keyboard tasten)
(count (port tasten released))
;; @ 3 tasten released "a"
```
