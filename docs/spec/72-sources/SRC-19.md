---
type: rule
id: SRC-19
title: "Ein Trigger ist ein Ausgang von show"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`with_sources` in [[72-sources]] gibt `show` für jeden Trigger einen Ausgang `(Events Unit)`, und `show_sends` sendet in ihrem Tick `k` ein Event für jede Zeile des Drehbuchs, mit der der Trigger in `k` auslöst"
---
# SRC-19 Ein Trigger ist ein Ausgang von `show`

> Ein Trigger ist ein Ausgang von `show` vom Typ `(Events Unit)`, der in jedem Tick von `show` ein Event trägt, so oft er in ihm auslöst.

Aus F6, Antwort A ([[ADR-0090]], Karte K4), als Satz N19: Jeder Druck kommt an, wie oft und mit welchem Takt auch gelesen wird ([[ZS-25]]). Mit `port` und mit einem Eingang `:from show` liest ein Programm ihn wie den Ausgang einer Island (Z1); zu `fired?` siehe [[SRC-20]].

Zweimal ausgelöst, zwei Events:

```pycon
>>> text = '''(Trigger leeren)
... (defisland w :tick 120 (count (port show leeren)))
... ;; @ 1 leeren
... ;; @ 1 leeren'''
>>> island_values(text, 'w', 4)
[0, 0, 2, 0]
>>> island_values('''(Trigger leeren)
... (defisland w :tick 120 :in [(leeren (Events Unit) :from show)] (count leeren))
... ;; @ 1 leeren''', 'w', 4)
[0, 0, 1, 0]
```

`main` mit 60 Hz liest jeden Druck, auch zwei aus Ticks von `show`, die sie in einem Tick liest:

```fuga clean value=0,2,0,1
(Trigger leeren)
(count (port show leeren))
;; @ 1 leeren
;; @ 1 leeren
;; @ 4 leeren
```

Was `port` sonst an einem Trigger liest, sagt kein Satz; das Modell hält am Kasten `sources` an:

```fuga open=sources
(Trigger leeren)
(count (port leeren x))
```
