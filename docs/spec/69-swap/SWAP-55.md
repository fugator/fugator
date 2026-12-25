---
type: rule
id: SWAP-55
title: "Jedes prev füllt neue Plätze aus seinem Startwert"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`begun` und `new_place` in [[SWAP-32]]"
---
# SWAP-55 Jedes `prev` füllt neue Plätze aus seinem Startwert

> Einen neuen Platz füllt jedes `prev`, das ihn liest, mit dem `:init` in seinem eigenen Startwert.

Satz K9 ([[ADR-0150]]), die Antwort auf [[NR-207]]. [[SWAP-32]] sagt, dass jeder neue Platz mit dem Wert beginnt, „den `:init` in der neuen Fassung für ihn gibt“; hier steht, welches. Es ist wie im ersten Tick, in dem jedes `prev` seinen eigenen Startwert sieht ([[PREV-04]]). `ps` beginnt ohne, `qs` mit `:init`; der neue dritte Platz ist für `ps` leer und für `qs` eine 20, einen Tick lang, danach steht in der Zelle, was `ps` geschrieben hat:

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@6 value=[<_|_>|<0|10>],[<_|_>|<_|_>],[<_|_|_>|<_|_|20>],[<_|_|_>|<_|_|_>]
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu))
      qs (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] (* 10 i))))]
  [ps qs])
;; === swap 2
(let [ps (prev ps (pool Int :capacity 3 :domain :cpu))
      qs (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] (* 10 i))))]
  [ps qs])
```

Ein `:init`, das nur am geschriebenen Pool steht, füllt den neuen Platz nicht. Einen Tick später kommt er mit dem Pool selbst:

```fuga clean value=<_|_>,<0|1>,<0|1|_>,<0|1|2>
(let [a (pool Int :capacity 2 :domain :cpu :init (fn [i] i))
      b (prev a (pool Int :capacity 2 :domain :cpu))]
  b)
;; === swap 2
(let [a (pool Int :capacity 3 :domain :cpu :init (fn [i] i))
      b (prev a (pool Int :capacity 3 :domain :cpu))]
  b)
```

Hat der Startwert mehrere Zweige, gilt der, den die neue Fassung rechnet:

```fuga clean value=<0|1>,<0|1>,<0|1|2>
(let [ps (prev ps (if true (pool Int :capacity 2 :domain :cpu :init (fn [i] i)) (pool Int :capacity 2 :domain :cpu)))] ps)
;; === swap 2
(let [ps (prev ps (if true (pool Int :capacity 3 :domain :cpu :init (fn [i] i)) (pool Int :capacity 3 :domain :cpu)))] ps)
```

Ein Platz, den der Startwert leer lässt, ist frei, und `append` nimmt ihn, bis die Zelle neu geschrieben ist:

```fuga finding=W-HINWEIS-02@2,W-HINWEIS-02@6 value=1,0,1,0
(let [ps (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] i)))
      qs (prev ps (pool Int :capacity 1 :domain :cpu))]
  (- (count (append qs [7])) (count qs)))
;; === swap 2
(let [ps (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))
      qs (prev ps (pool Int :capacity 2 :domain :cpu))]
  (- (count (append qs [7])) (count qs)))
```

Vergrößert ein zweiter Swap den Pool, bevor ein `prev` die Plätze des ersten gelesen hat, und nennen die `prev` verschiedene `:init`, hält das Modell an:

```fuga finding=W-HINWEIS-02@4,W-HINWEIS-02@10,W-HINWEIS-02@16 open=shapes ticks=4
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 1 :domain :cpu))
          qs (prev ps (pool Int :capacity 1 :domain :cpu :init (fn [i] i)))]
      (count qs))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 2 :domain :cpu))
          qs (prev ps (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))]
      (count qs))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0
    (let [ps (prev ps (pool Int :capacity 3 :domain :cpu))
          qs (prev ps (pool Int :capacity 3 :domain :cpu :init (fn [i] i)))]
      (count qs))))
```
