---
type: rule
id: EVERY-27
title: "In welcher Zeile der Zustand eines every steht"
status: interpretation
source: "Auslegung von „zweimal in derselben Zeile“ ([[ADR-0070]], „Beim Eintrag festgelegt“) mit [[PURE-34]] und [[FIND-07]]"
implementation: "`rewritten_every` in [[44-every-when]]: Der Schlag, den die Umschreibung einsetzt, bekommt die Zeile des `every`"
---
# EVERY-27 In welcher Zeile der Zustand eines `every` steht

> Ein Befund am Lauf-Zustand oder an der Zählung eines `every` steht in der Zeile, in der das `every` beginnt.

Eine Auslegung. `(every n k)` steht für `(every-when (pulse-every n) k)` und hat zwei Zellen: den Lauf-Zustand ([[EVERY-03]]) und die Zählung des Schlags ([[EVERY-14]]). Wo kein Zustand sein darf, gibt jede einen Befund ([[PURE-34]]), und [[ADR-0070]] sagt für ein `every` in einem `fn`: „zweimal in derselben Zeile“. Welche das ist, wenn das `every` über mehrere Zeilen geht, sagt der Satz hier: die, in der beginnt, was falsch ist ([[FIND-07]]), und das ist das `every`. Den Schlag schreibt niemand hin. Dass er im umgeschriebenen Baum an der Stelle von `n` steht ([[REWRITE-02]]), sagt, welche Zelle es ist, und nicht, in welcher Zeile der Befund steht.

Unter `:pure` stehen beide in Zeile 2, obwohl `n` in Zeile 3 steht:

```fuga finding=E-REIN-06@2,E-REIN-06@2
(defop f [] -> Int :pure
  (every
    2
    7))
(f)
```

Ebenso im Startwert eines `prev`:

```fuga finding=E-REIN-05@2,E-REIN-05@2
(let [a (prev a
          (every
            2
            7))]
  a)
```

Schreibt man den Schlag selbst hin, steht sein Befund an ihm, in Zeile 3:

```fuga finding=E-REIN-06@2,E-REIN-06@3
(defop f [] -> Int :pure
  (every-when
    (pulse-every 2)
    7))
(f)
```
