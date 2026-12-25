---
type: rule
id: LETTER-03
title: "Eine Schriftdatei fehlt"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "kein eigener Code: Das Modell rechnet jede Schrift, auch die mitgebrachte, mit den Maßen der Probeschrift (T1, [[LETTER-24]])"
---
# LETTER-03 Eine Schriftdatei fehlt

> Ist die Datei einer Schrift nicht da, noch nicht geladen oder keine Schrift, gilt an ihrer Stelle die mitgebrachte.

Satz N3 zu P2 ([[ADR-0161]]). Der Text steht da, in der falschen Schrift, und der Host meldet es ([[FILE-72]]). `pictures` gibt je Tick, wie weit jedes Texel gedeckt ist, `None`, wo nichts ist. Ist die Datei dann da, oder ist ihr Inhalt keine Schrift, läuft es ebenso weiter; die Probeschrift des Modells sieht in jeder Datei gleich aus:

```pycon
>>> text = '''(Font schrift :file "assets/Inter.ttf" :watch true)
... (text "a" :font schrift :size 2.0)'''
>>> pictures(text, 1, (4, 2))
[[None, 1.0, 1.0, None, None, 1.0, 1.0, None]]
>>> pictures(text + '\n;; @ 1 schrift (Font)\n;; @ 2 schrift :unreadable', 3, (4, 2)) == pictures(text, 1, (4, 2)) * 3
True
>>> [f.code for f in missing_files(text, [])]
['W-HINWEIS-24']
```
