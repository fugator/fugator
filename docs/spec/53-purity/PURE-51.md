---
type: rule
id: PURE-51
title: "Was ein Operator liest, leitet der Compiler ab"
status: proposed
source: "kern 3 Nr. 8 (NF Schritt 2, 03.12.2026)"
implementation: "[[DEFOP-17]]; Registry, `explain`, Editor und Graph gibt es im Modell nicht"
---
# PURE-51 Was ein Operator liest, leitet der Compiler ab

> Der Compiler leitet ab, was ein Operator liest, samt dem, was er aufruft; Registry, `explain` und Editor zeigen es bei der Signatur, der Graph als Drähte von außen (K10, P.10, G7).

Aus `kern.md` 3 Nr. 8. Für `(entered?)` leitet der Prüfer es ab, auch durch Aufrufe hindurch ([[DEFOP-17]]); was sonst gelesen werden kann ([[PURE-49]]), kennt das Modell nicht.

`weiter` liest nichts selbst, ruft aber `frisch` auf und liest damit `(entered?)` an seiner eigenen Aufrufstelle, hier in einem Zweig, der im zweiten Tick pausiert:

```fuga clean value=true,false,true,false
(defop frisch [] -> Bool (entered?))
(defop weiter [] -> Bool (frisch))
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an (weiter) false))
```

Der Weg, den der Prüfer ableitet, nennt die Operatoren und das `(entered?)`:

```pycon
>>> facts = gather(read('(defop frisch [] -> Bool (entered?))\n(defop weiter [] -> Bool (frisch))\n(weiter)'))
>>> reads_at_call(facts.top[1], facts)
'weiter, frisch: (entered?) in Zeile 1'
```
