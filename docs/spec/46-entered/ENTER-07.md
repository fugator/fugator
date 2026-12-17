---
type: rule
id: ENTER-07
title: "Innerhalb durchsichtig"
status: decided
implementation: "kein eigener Code. Ein `reset-when` ist kein Kontext (ENTER-02), und was ENTER-04 und ENTER-08 für den Kontext festhalten, in dem es steht, liegt nicht in seinem Körper; `eval_reset_when` (RESET-02) lässt es stehen"
decisions:
  - "[[ADR-0080]]"
---
# ENTER-07 Innerhalb durchsichtig

> Innerhalb eines Kontexts ist ein `reset-when` für `(entered?)` durchsichtig.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „innerhalb ist es durchsichtig.“, mit der Quelle kern 4.4 Nr. 3 (E7). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Teil des Satzes aus kern 4.4 Nr. 3; "es" ist das `reset-when` aus dem ersten ([[ENTER-06]]). Innerhalb eines Kontexts ist ein `reset-when` kein eigener Kontext: `(entered?)` in seinem Körper liest den Kontext, in dem das `reset-when` steht ([[ENTER-02]]), und ein Reset ändert an dessen Eintritt nichts, weder im Tick des Resets noch danach. Das Bit dieses Kontexts liegt nicht im Körper ([[ENTER-04]]).

Auf oberster Ebene. Wer im Reset einen Eintritt sähe, bekäme `true,true,true`:

```fuga clean value=true,false,false
(reset-when true (entered?))
```

In einem Zweig, der im dritten Tick pausiert, ergibt sich dasselbe wie ohne `reset-when` (drittes Beispiel in [[ENTER-01]]). Wer im Reset einen Eintritt sähe, bekäme `true,true,false,true`:

```fuga clean value=true,false,false,true
(let [t (+ (prev t 0) 1)
      an (not (= t 3))]
  (if an
      (reset-when true (entered?))
      false))
```

Ein Startwert im Körper wird nach dem Reset neu gerechnet ([[RESET-02]]) und liest `(entered?)` in einem Tick ohne Eintritt. Wer im Reset einen Eintritt sähe, bekäme `true,true,true,true`:

```fuga clean value=true,true,false,false
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (let [e (prev e (entered?))]
      e)))
```

Ebenso ein `every-when` im Körper: Im Tick des Resets läuft sein Körper ([[EVERY-06]]), aber er sieht keinen Eintritt, denn seit seinem vorigen Lauf ist keiner geschehen ([[ENTER-08]]). Wer im Reset einen Eintritt sähe, bekäme 1, 1, 3, 3:

```fuga clean value=1,1,0,0
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (every-when false (if (entered?) t 0))))
```

Einen Eintritt, der noch auf den nächsten Lauf wartet, löscht ein solcher Reset ebenso wenig (letztes Beispiel in [[ENTER-08]]).
