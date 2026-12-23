---
type: rule
id: ISLAND-35
title: "Der Prüfer nennt die Eingänge des Ticks"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "`tick_inputs` in [[ISLAND-34]]"
---
# ISLAND-35 Der Prüfer nennt die Eingänge des Ticks

> Der Prüfer nennt je Island ihre Eingänge des Ticks, wie NE 8.1 Punkt 3 sie aufzählt: „was von anderen Islands gelesen wurde; Werte und Status von Geräten und Quellen; Events; angekommene `readback`; `now`, `tick-dt`, Show-Zeit“, auch was die Operatoren lesen, die sie aufruft.

Aus Z18 von [[ADR-0056]], mit kern 7 Nr. 12 ([[ISLAND-34]]) und NE 8.1 Punkt 3 (`brainstorming/ne-abschluss.md`, Zeile 1522). Im Modell nennt `tick_inputs` sie je Island, nach dem Alphabet und jeden einmal: einen Eingang im Kopf als `in` mit seinem Namen, ein Lesen mit `port` mit Island und Ausgang, ein Control mit seinem Namen ([[PORT-26]]), dazu `tick-rate`, `tick-dt` und `now`; `tick-dt` auch, wo `:time` an einem `xfade` ([[FADE-29]]) oder `retain` ([[FADE-43]]) es liest. Geräte und Quellen hält es am Kasten `sources`, `readback` am Kasten `library`, die Show-Zeit als Wert und ein `prev` über `tick-dt` oder `now` am Kasten `time-values`; was ein Operator der Bibliothek liest, sagt sein Kapitel in `AT_TICK_DT` ([[83-state-operators]]); kennt das Modell ihn nicht, hält es am Kasten `library`.

`a` liest ein Control und `tick-rate`, `main` den Ausgang von `a`, `b` liest nichts:

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (defisland a :tick 120 :out [(n Float :init 0.0)] (send (* (control helligkeit) tick-rate) -> n))
... (defisland b :tick 60 :out [(m Int :init 0)] (send 1 -> m))
... (port a n)'''
>>> tick_inputs(read(text))
{'a': ('control helligkeit', 'tick-rate'), 'b': (), 'main': ('port a n',)}
```

`tick-dt` und `now` rechnet das Modell ([[TIME-03]], [[TIME-04]]), und der Prüfer nennt sie wie `tick-rate`:

```pycon
>>> tick_inputs(read('''(defisland a :tick 120 :out [(n Float :init 0.0)] (send (seconds tick-dt) -> n))
... (< now now)'''))
{'a': ('tick-dt',), 'main': ('now',)}
```

Ruft eine Island einen Operator der Bibliothek, zählt mit, was er liest; `smooth` liest `tick-dt` ([[STATE-24]]):

```pycon
>>> tick_inputs(read('''(defisland a :tick 120 :out [(n Float :init 0.0)] (send (smooth 1.0 0.02) -> n))
... (port a n)'''))
{'a': ('tick-dt',), 'main': ('port a n',)}
```

Von einem Operator, den das Modell nicht kennt, weiß es das nicht und hält an:

```pycon
>>> tick_inputs(read('(no-such-op 1.0)'))
Traceback (most recent call last):
    ...
Unspecified: library: Operator no-such-op in Zeile 1
```

In [[SZ-02]] nennt der Prüfer nach Z18 für `klang` den Eingang `noten`, das Control `cutoff` und `tick-rate` (gelesen in `huelle`, das `klang` aufruft), für `main` die Ports `pegel` und `anschlag` von `klang`, das Control `helligkeit` und `tick-dt`. Das Modell hält dort am Kasten `library`, weil das Programm mit `module` beginnt.
