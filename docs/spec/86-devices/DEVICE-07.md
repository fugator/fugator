---
type: rule
id: DEVICE-07
title: "Eine Zeile, die nicht passt"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`line_delivered` in [[DEVICE-06]]"
---
# DEVICE-07 Eine Zeile, die nicht passt

> Hat eine Zeile mehr oder weniger Werte, als das Gerät Einträge hat, oder passt einer nicht an seinen Eintrag, liefert das Gerät aus ihr nichts.

Satz N7 zu P3 ([[ADR-0124]]). Beim Einstecken kommt oft eine halbe Zeile an.

```pycon
>>> arduino, = read('(Serial a :device "COM3" :out [(wert Float :init 0.0) (taste Bool :init false)])')
>>> [line_delivered(arduino, line) for line in ('0.4', '0.4 1 2', '0.4 2', 'x 1', '0.4.1 1', '1_0 1', '٣ 1', '')]
[[], [], [], [], [], [], [], []]
```

Eine ganze Zahl außerhalb von 32 Bit passt an keinen `Int` ([[DEVICE-12]]), wohl aber an `Float`:

```pycon
>>> zaehler, = read('(Serial z :device "COM3" :out [(n Int :init 0) (x Float :init 0.0)])')
>>> line_delivered(zaehler, '2147483647 1'), line_delivered(zaehler, '2147483648 1'), line_delivered(zaehler, '7 2147483648')
([('n', 2147483647), ('x', 1.0)], [], [('n', 7), ('x', 2147483648.0)])
```
