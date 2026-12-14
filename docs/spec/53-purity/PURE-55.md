---
type: rule
id: PURE-55
title: "Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten"
status: proposed
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
implementation: "noch keine: Das Modell kennt Funktionen als Argument nicht (Kasten `function-values` in [[50-fn]]) und keine Typparameter (Kasten `options` in [[52-defop]])"
---
# PURE-55 Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten

> Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten; die Liste der abgeleiteten Eigenschaften steht in 9.4.

Der letzte Satz von `kern.md` 3 Nr. 8. Z15 von [[ADR-0042]] wiederholt seinen ersten Teil und sagt, was daraus folgt ([[PURE-15]]). `kern.md` 9.4 führt die abgeleiteten Eigenschaften auf, darunter hat Zustand, sendet, liest und kann scheitern.

`wende` ruft seinen Funktionsparameter auf. Was die übergebene Funktion hat, sendet oder liest, bekommt `wende` nicht. Hier hat sie eigenen Zustand: `z` legt eine Zelle auf seinem Parameter an und ist damit E-REIN-01 ([[FN-02]]). `wende` bleibt trotzdem ohne Zustand, und der `fn` `h` darf ihn aufrufen: In Zeile 3 steht kein Befund ([[FN-13]]). Eine Funktion als Argument kennt das Modell nicht; dort hält es am Kasten `function-values` in [[50-fn]] an:

```pycon
>>> facts = gather(read('''(defop wende [(g (Fn [Int] Int)) (x Int)] -> Int (g x))
... (let [z (fn [y] (prev y 0))
...       h (fn [] (wende z 2))]
...   (h))'''))
>>> [(x.code, x.line) for x in state_in_fn(facts)], [(x.code, x.line) for x in stateful_call_in_fn(facts)]
([('E-REIN-01', 2)], [])
>>> list(function_values(facts))
Traceback (most recent call last):
    ...
NotModelled: function-values: z in Zeile 3 hält eine Funktion und steht nicht am Kopf eines Aufrufs
```
