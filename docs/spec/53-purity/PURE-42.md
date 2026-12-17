---
type: rule
id: PURE-42
title: "Für umgebungsfrei gibt es keine Zusage"
status: decided
implementation: "in Methoden `not_free_of_environment` in [[59-interfaces]] ([[PURE-22]]), mit dem Weg, den [[DEFOP-17]] ableitet; die übrigen Stellen kennt das Modell nicht (Kasten `pure-places` in [[53-purity]])"
decisions:
  - "[[ADR-0080]]"
---
# PURE-42 Für umgebungsfrei gibt es keine Zusage

> Für „umgebungsfrei“ gibt es keine Zusage; es wird geprüft, wo es verlangt ist (9.1), und der Fehler nennt den Weg zum Gelesenen.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Für "umgebungsfrei" gibt es keine; es wird geprüft, wo es verlangt ist (9.1), und der Fehler nennt den Weg zum Gelesenen.“, mit der Quelle kern 3 Nr. 2 (Nachtrag vom 03.12.2026, NF Schritt 2). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Aus dem Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 2; „keine“ ist keine Zusage ([[PURE-41]]). Wo umgebungsfrei verlangt ist, sagen [[PURE-21]] und [[PURE-45]], welchen Code der Fehler hat, [[PURE-35]], und wo er steht, [[PURE-10]] und [[PURE-24]].

`weiter` liest über `frisch` das `(entered?)` an seiner Aufrufstelle. In einer Methode, die umgebungsfrei sein muss, verlangt der Satz E-FREI-01 am Aufruf `(weiter)` in Zeile 6, und der Satz der Meldung nennt den Weg: `weiter`, `frisch` und `(entered?)` in Zeile 1. Den Weg leitet der Prüfer ab ([[PURE-51]]):

```fuga finding=E-FREI-01@6
(defop frisch [] -> Bool (entered?))
(defop weiter [] -> Bool (frisch))
(definterface Teste [t]
  (teste [(x t)] -> Bool))
(instance Teste Int
  (teste [x] (weiter)))
(teste 1)
```
