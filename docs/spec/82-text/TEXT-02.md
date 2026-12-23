---
type: rule
id: TEXT-02
title: "Umgebungsfrei"
status: decided
decisions:
  - "[[ADR-0112]]"
  - "[[ADR-0133]]"
implementation: "Kein Name dieses Kapitels und von [[85-data]] steht unter den Namen, die Tick und Kontext lesen (`READ_NAMES`, `SITES`); jeder rechnet nur aus seinen Argumenten; wo `with_text` ([[TEXT-07]]) auf einen `WallTime` trifft, merkt es die Zeitzone als gelesen."
---
# TEXT-02 Umgebungsfrei

> Die Operatoren für Text und Daten sind umgebungsfrei, außer wo sie den Text eines `WallTime` geben.

Satz N2 zu P1 ([[ADR-0112]]), mit der Ausnahme aus [[ADR-0133]]: Der Text eines `WallTime` hängt an der Zeitzone des Rechners ([[TIME-43]]). Ein Operator mit `:pure` darf sie rufen ([[PURE-18]]):

```fuga clean value="ANNA!"
(defop gruss [(n String)] -> String :pure (format "{}!" (upper n)))
(gruss "Anna")
```

```fuga clean value=3
(defop summe [(xs (List Int))] -> Int :pure (or-else (at (sort xs) 2) 0))
(summe [3 1 2])
```

Auch ein `:init` darf es ([[PORT-22]]); `n` beginnt bei 7:

```fuga clean value=7,1,1
(defisland a :tick 120 :out [(n Int :init (or-else (parse-int "7") 0))] (send 1 -> n))
(port a n)
```
