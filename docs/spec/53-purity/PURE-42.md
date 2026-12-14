---
type: rule
id: PURE-42
title: "Für umgebungsfrei gibt es keine Zusage"
status: proposed
source: "kern 3 Nr. 2 (Nachtrag vom 03.12.2026, NF Schritt 2)"
implementation: "noch keine: Das Modell kennt keine Stelle, an der umgebungsfrei verlangt ist (Kästen `methods` und `pure-places` in [[53-purity]]); den Weg zum Gelesenen leitet es schon ab ([[DEFOP-17]])"
---
# PURE-42 Für umgebungsfrei gibt es keine Zusage

> Für "umgebungsfrei" gibt es keine; es wird geprüft, wo es verlangt ist (9.1), und der Fehler nennt den Weg zum Gelesenen.

Aus dem Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 2; „keine“ ist keine Zusage ([[PURE-41]]). Wo umgebungsfrei verlangt ist, sagen [[PURE-21]] und [[PURE-45]], welchen Code der Fehler hat, [[PURE-35]], und wo er steht, [[PURE-10]] und [[PURE-24]].

`weiter` liest über `frisch` das `(entered?)` an seiner Aufrufstelle. In einer Methode, die umgebungsfrei sein muss, verlangt der Satz E-FREI-01 am Aufruf `(weiter)` in Zeile 6, und der Satz der Meldung nennt den Weg: `weiter`, `frisch` und `(entered?)` in Zeile 1. Das Modell kennt Interfaces nicht (Kasten `methods` in [[53-purity]]); den Weg leitet es schon ab ([[PURE-51]]):

```fuga open=library
(defop frisch [] -> Bool (entered?))
(defop weiter [] -> Bool (frisch))
(definterface Teste [t]
  (teste [(x t)] -> Bool))
(instance Teste Int
  (teste [x] (weiter)))
(teste 1)
```
