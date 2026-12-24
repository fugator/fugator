---
type: rule
id: DEVICE-61
title: "Texte in der Normalform"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "keiner: Die Normalform bildet der Host, bevor das Gerät liefert"
---
# DEVICE-61 Texte in der Normalform

> Ein Text, den ein Gerät liefert, steht in der Normalform NFC.

Satz N61 ([[ADR-0124]]). Ein „ä“ kann als ein Zeichen oder als „a“ mit Punkten darüber kommen. Texte sind gleich, wenn ihre Codepunkte gleich sind (Karte 5 des Pakets „Text und Daten“); so ist das „ä“ einer Tastatur das „ä“ im Programm.

```fuga clean value=0,1,0
(Keyboard tasten)
(count (for-each [t (port tasten text)] t))
;; @ 1 tasten text "ä"
```
