---
type: rule
id: READ-17
title: "Anderer Leerraum"
status: proposed
decisions:
  - "[[ADR-0051]]"
diagnostic: E-READ-01
implementation: "die Prüfung steht in `read` ([[READ-01]]), die Meldung entsteht in `check_text` (Kapitel 90)"
---
# READ-17 Anderer Leerraum

> Anderer Leerraum ist außerhalb von Strings und Kommentaren ein Fehler beim Lesen.

Anderer Leerraum sind die 25 Zeichen, die Python außer Leerzeichen, Tab, U+000A und U+000D als Leerraum führt ([[NR-53]]), darunter das geschützte Leerzeichen U+00A0, der vertikale Tab U+000B und der Seitenvorschub U+000C. Der Prüfer meldet den Fehler als `E-READ-01` in der Zeile des Zeichens, und wie bei den Klammern ([[READ-04]]) nur den ersten Fehler beim Lesen.

Zwischen `1` und `2` steht hier ein U+00A0, im zweiten Beispiel zwischen `3` und `4` ein U+3000:

```fuga finding=E-READ-01@1
(+ 1 2)
```

```fuga finding=E-READ-01@2
(+ 1 2)
(+ 3　4)
```

Steht ein Fehler der Klammern davor, meldet der Prüfer ihn. Das U+00A0 steht hier in der zweiten Zeile:

```fuga finding=E-READ-01@1
)
(+ 1 2)
```

Der erste Fehler ist der, auf den das Lesen zuerst trifft. Eine Klammer, die nie schließt, findet es erst am Ende des Textes; im nächsten Beispiel meldet der Prüfer darum das U+00A0 in Zeile 2, nicht die offene Klammer aus Zeile 1:

```fuga finding=E-READ-01@2
(+ 1 2
(+ 3 4)
```

Ein Fehler beim Lesen kommt vor allem, was der Prüfer danach mit den Bäumen tut, auch vor einem Halt an einem Blatt wie `1٫5`. Zwischen `1` und `1٫5` steht ein U+00A0:

```fuga finding=E-READ-01@1
(+ 1 1٫5)
```

In einem String und in einem Kommentar ist es kein Fehler; dort steht wieder ein U+00A0:

```fuga clean value=1
(if false "a b" 1)
```

```fuga clean value=3
(+ 1 2) ; a b
```

```pycon
>>> [f'U+{ord(c):04X}' for c in map(chr, range(0x110000)) if c.isspace() and c not in ' \t\n\r']
['U+000B', 'U+000C', 'U+001C', 'U+001D', 'U+001E', 'U+001F', 'U+0085', 'U+00A0', 'U+1680', 'U+2000', 'U+2001', 'U+2002', 'U+2003', 'U+2004', 'U+2005', 'U+2006', 'U+2007', 'U+2008', 'U+2009', 'U+200A', 'U+2028', 'U+2029', 'U+202F', 'U+205F', 'U+3000']
>>> read('(+ 1 2)\n\u000c')
Traceback (most recent call last):
    ...
ReadError: Zeichen U+000C ist Leerraum, der keine Blätter trennt
```
