---
type: rule
id: PORT-28
title: "Keine Glättung"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0080]]"
implementation: "kein eigener Code: `show` sendet den Wert des Faders, wie er ist (`show_sends` in [[PORT-24]]); `smooth` gehört zur Bibliothek"
---
# PORT-28 Keine Glättung

> Was ein Programm aus einem Control liest, wird nicht von selbst geglättet.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Keine automatische Glättung“, mit der Quelle korpus/befunde.md E15. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Wortgleich aus E15, wie [[ADR-0056]] es unter Z1 zitiert; kern 7 Nr. 8: „Es wird nicht von selbst geglättet (E15).“ Glätten muss das Programm selbst, etwa mit `smooth` ([[STATE-24]]).

Der Fader springt von 0.8 auf 0.3, und `main` liest 0.3 ohne Zwischenwert:

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit)'''
>>> island_values(text, 'main', 3, faders={'helligkeit': {1: 0.3}})
[0.800000011920929, 0.30000001192092896, 0.30000001192092896]
```

```fuga clean value=0.800000011920929,0.800000011920929
(Control helligkeit :default 0.8)
(smooth (control helligkeit) 0.02)
```
