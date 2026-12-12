---
type: rule
id: PREV-07
title: "Der Startwert allein"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell prüft keine Typen und hält an, wo sich ein `Int` und ein `Float` begegnen oder eine Zelle zwischen `Bool`, `Int` und `Float` wechselt (Kasten `signatures` in [[20-expressions]])"
---
# PREV-07 Der Startwert allein

> Der Startwert allein bestimmt den Typ der Zelle; was mit der Zelle geschieht, wirkt nicht in ihn hinein.

Aus F2, Antwort A ([[ADR-0036]]). kern 3 Nr. 7 sagt: "Der Startwert eines `prev` bestimmt den Typ der Zelle (E1)." Der Satz hier sagt, dass nichts anderes es tut: Der Startwert ist die eine Stelle, an die ein Gebrauch nach [[TYPE-02]] nicht zurückwirkt. Hier ist der Startwert `0` und die Zelle ein `Int`; dass mit ihr in `(+ … 0.5)` gerechnet wird, macht sie nicht zum `Float`, und das ist ein Fehler ([[PREV-08]]). Das Modell hält an:

```fuga clean open=signatures
(let [x (+ (prev x 0) 0.5)]
  x)
```

Mit dem Startwert `0.0` ist die Zelle ein `Float`:

```fuga clean value=0.5,1.0,1.5,2.0
(let [x (+ (prev x 0.0) 0.5)]
  x)
```

Mit `0` und ganzen Zahlen bleibt sie ein `Int`:

```fuga clean value=1,2,3,4
(let [n (+ (prev n 0) 1)]
  n)
```
