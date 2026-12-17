---
type: rule
id: PURE-55
title: "Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten"
status: dropped
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
implementation: "kein eigener Code: Der Aufruf eines Funktionsparameters ist kein Aufruf eines Operators, und was ein Operator hat und liest, leitet der Prüfer an seinem Text ab ([[DEFOP-19]], [[DEFOP-17]]), gleich mit welchen Typen er aufgerufen wird ([[PURE-15]])"
---
# PURE-55 Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten

> Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten; die Liste der abgeleiteten Eigenschaften steht in 9.4.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[PURE-15]] sagt dasselbe; „die Liste der abgeleiteten Eigenschaften steht in 9.4“ ist ein Verweis in `kern.md`, keine Regel. Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der letzte Satz von `kern.md` 3 Nr. 8. Z15 von [[ADR-0042]] wiederholt seinen ersten Teil und sagt, was daraus folgt ([[PURE-15]]). `kern.md` 9.4 führt die abgeleiteten Eigenschaften auf, darunter hat Zustand, sendet, liest und kann scheitern.

`wende` ruft seinen Funktionsparameter auf. Was die übergebene Funktion hat, sendet oder liest, bekommt `wende` nicht. Hier hat sie eigenen Zustand: `z` legt eine Zelle auf seinem Parameter an und ist damit E-REIN-01 ([[FN-02]]). `wende` bleibt trotzdem ohne Zustand, und der `fn` `h` darf ihn aufrufen: In Zeile 3 steht kein Befund ([[FN-13]]).:

```pycon
>>> facts = gather(read('''(defop wende [(g (Fn [Int] Int)) (x Int)] -> Int (g x))
... (let [z (fn [y] (prev y 0))
...       h (fn [] (wende z 2))]
...   (h))'''))
>>> [(x.code, x.line) for x in state_in_fn(facts)], [(x.code, x.line) for x in stateful_call_in_fn(facts)]
([('E-REIN-01', 2)], [])
```
