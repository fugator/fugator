---
type: rule
id: ENUM-02
title: "Ein Fall ohne Payload steht in Klammern"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt keine Enums (Kasten `enums` in [[56-records]])"
---
# ENUM-02 Ein Fall ohne Payload steht in Klammern

> Ein Fall ohne Payload steht in Klammern, beim Bauen wie im Muster: `(Clear)`, `((Clear) …)`.

Bestätigt als Z5 ([[ADR-0036]]); kern 2 Nr. 4 schreibt `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, und der Korpus baut `(Control modus :default (Ruhe))`. Gebaut und im Muster steht `(Ruhe)` in Klammern; der Wert ist 0:

```fuga clean open=library
(defenum Modus (Ruhe) (Wild))
(let [m (Ruhe)]
  (match m
    ((Ruhe) 0)
    ((Wild) 1)))
```

Ohne Klammern ist `Ruhe` kein Fall, und das ist ein Fehler. Im Muster sagt es [[MATCH-05]]:

```fuga clean open=library
(defenum Modus (Ruhe) (Wild))
(let [m Ruhe]
  (match m
    ((Ruhe) 0)
    ((Wild) 1)))
```
