---
type: rule
id: STORE-21
title: "Neustart ohne :resume"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "`restart` ([[65-stored]]) beginnt `main` und jede Island, die nicht wieder aufnimmt ([[STORE-22]], [[STORE-24]]), mit `begin` ohne Zellen und gibt dem neuen Lauf mit, was die `Stored` halten ([[STORE-28]])"
---
# STORE-21 Neustart ohne :resume

> Ohne `:resume` beginnt eine Island, die nicht exakt ist, nach einem Neustart wie beim ersten Start; `Stored` behält seinen Inhalt.

Aus Z3 ([[ADR-0074]], Satz N21); den Einschub über exakte Islands gibt es nur unter F3 A ([[STORE-24]]). `main` hat keinen Kopf und beginnt nach jedem Neustart neu ([[65-stored]]):

```fuga clean value=1,2,3,1,2
(let [n (+ (prev n 0) 1)]
  n)
;; === restart 3
```

Die Island aus Z4 ohne `:resume`: `heute` beginnt neu, mit dem, was `besucher` hält, und `(entered?)` ist im ersten Tick nach dem Neustart wieder wahr ([[ENTER-03]]). `main` liest die Ports einen Tick später ([[PORT-03]]) und nach dem Neustart zuerst wieder die `:init`. Eine Liste trägt Werte eines Typs, und `[1 true]` ist `E-TYP-09` ([[TYPE-04]]); darum zeigt `main` `frisch` als 1 oder 0:

```fuga clean value=[0|0],[1|1],[2|0],[0|0],[3|1],[4|0]
(Stored besucher :type Int :else 0)
(defisland logik :tick 60
  :out [(zahl Int :init 0) (frisch Bool :init false)]
  (let [t     (+ (prev t 0) 1)
        heute (+ (prev heute (stored besucher)) 1)]
    (when (< t 3) (Save besucher heute))
    (send (entered?) -> frisch)
    (send heute -> zahl)))
[(port logik zahl) (if (port logik frisch) 1 0)]
;; === restart 3
```

Wo die Ticks einer Island liegen, die neu beginnt, sagt [[STORE-33]]. Nach Tick 3 von `main` liegt mit `:tick 20` einer genau auf dem Neustart, und sie beginnt dort wie beim ersten Start:

```fuga clean value=0,1,1,0,1,1,1
(defisland a :tick 20
  :out [(o Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> o)))
(port a o)
;; === restart 3
```
