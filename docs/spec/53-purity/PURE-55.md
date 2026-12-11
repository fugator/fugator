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

`wende` ruft seinen Funktionsparameter auf; was die übergebene Funktion hat, bekommt `wende` nicht. Der `fn` hier hat eine eigene Zelle und ist E-REIN-01 in Zeile 2 ([[FN-02]]), aber `wende` hat keinen Zustand. Das Modell kennt eine Funktion als Argument nicht (Kasten `function-values` in [[50-fn]]); ein Beispiel mit Befund und Halt zugleich steht als Python-Sitzung:

```pycon
>>> facts = gather(read('''(defop wende [(g (Fn [Int] Int)) (x Int)] -> Int (g x))
... (wende (fn [y] (prev y 0)) 1)'''))
>>> [(f.code, f.line) for f in state_in_fn(facts)], own_cells(facts.top[0], facts)
([('E-REIN-01', 2)], [])
```
