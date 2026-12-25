---
type: rule
id: STORE-23
title: "Weiterrechnen nach :resume"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "`restart` ([[65-stored]]) gibt einer Island, die wieder aufnimmt ([[STORE-22]]), ihre Zellen und die Zahl ihrer begonnenen Ticks mit, und `begin` rechnet ihren nächsten Tick in ihrem Takt"
---
# STORE-23 Weiterrechnen nach :resume

> Mit `:resume true` rechnet eine Island nach einem Neustart weiter, als hätte sie nach ihrem letzten gerechneten Tick nicht angehalten.

Aus Z4 ([[ADR-0074]], Satz N23), die Auslegung von [[STORE-22]] für das Modell: Es kennt weder Snapshot noch Journal, nur was sie bewirken. Eine Ausnahme ist die Instanz eines nativen Operators ohne `:snapshot`: Sie beginnt neu, und alles andere in der Island rechnet weiter ([[NATIVE-46]]). Die Island aus F3 mit `:resume true` sendet 1, 2, 3 und im zweiten Lauf 4, 5. `main` beginnt neu und liest zuerst wieder `:init`:

```fuga clean value=0,1,2,0,4,5
(defisland zaehler :tick 60 :resume true
  :out [(n Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (send k -> n)))
(port zaehler n)
;; === restart 3
```
