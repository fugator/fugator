---
type: rule
id: RAND-03
title: "Seed und Tick"
status: decided
decisions:
  - "[[ADR-0092]]"
implementation: "`run_of` in [[75-identity]]: der Tick der Island weniger ihr erster Tick im Lauf; eine Island, die wieder aufnimmt, bringt ihn mit (`resumed_first`)."
---
# RAND-03 Seed und Tick

> Der Seed jeder Island ist 0; der Tick ist die Nummer ihres Ticks seit ihrem Start im Lauf, ab 0.

Satz N47 ([[ADR-0092]]), aus P13. Eine Angabe `:seed` gibt es nicht ([[ISLAND-12]], [[ISLAND-14]]); zwei Islands bekommen trotzdem verschiedene Zahlen, weil ihr Name in der Aufrufstelle steht ([[RAND-02]]). Startet der Host neu, beginnt ein neuer Lauf und der Tick wieder bei 0: Im dritten Tick steht die Zahl des ersten.

```fuga clean value=0.5733332633972168,0.27327895164489746,0.5733332633972168
(let [r (random)] r)
;; === restart 2
```

Eine Island mit `:resume true` rechnet nach dem Neustart weiter, als hätte sie nicht angehalten ([[STORE-23]]); ihr Tick zählt darum weiter, und sie gibt dieselben Zahlen wie ohne Neustart ([[ZS-29]]). Nur `main` beginnt neu und liest im dritten Tick wieder das `:init` ([[STORE-21]]):

```fuga clean value=0.0,0.7724543213844299,0.8736114501953125,0.6939045190811157
(defisland i :tick 60 :resume true :out [(o Float :init 0.0)] (send (random 1) -> o))
(port i o)
```

```fuga clean value=0.0,0.7724543213844299,0.0,0.6939045190811157
(defisland i :tick 60 :resume true :out [(o Float :init 0.0)] (send (random 1) -> o))
(port i o)
;; === restart 2
```

Ein Swap beginnt keinen Lauf ([[69-swap]]): Der Tick zählt weiter, und `r` behält seine Aufrufstelle, auch mit einer Bindung davor.

```fuga clean value=0.5733332633972168,0.27327895164489746
(let [r (random)] r)
;; === swap 1
(let [z 1 r (random)] r)
```

Auch in einem anderen Takt zählt eine Island weiter: Im ersten Takt rechnet sie die Ticks 0 und 1, im zweiten 2 und 3.

```fuga clean value=0.0,0.7724543213844299,0.8736114501953125,0.6939045190811157,0.6939045190811157
(defisland i :tick 60 :out [(o Float :init 0.0)] (send (random 1) -> o))
(port i o)
;; === swap 2
(defisland i :tick 30 :out [(o Float :init 0.0)] (send (random 1) -> o))
(port i o)
```

Das gilt auch für Ticks, die sie nach dem Swap nachholt ([[LAG-12]]). `i` steht hier von 8 bis 46 Millisekunden und holt dann ihre Ticks 1 bis 3 mit der alten Fassung nach; bei 50 liest `main` die Zahl von Tick 3, danach die von Tick 4 und 5, den ersten der neuen Fassung:

```fuga clean value=0.0,0.7724543213844299,0.7724543213844299,0.48790669441223145,0.8470485806465149,0.8470485806465149,0.8470485806465149,0.6716911196708679
(defisland i :tick 120 :out [(o Float :init 0.0)] (send (random 1) -> o))
(port i o)
;; @ 1 i :stands 0.0375
;; === swap 2
(defisland i :tick 20 :out [(o Float :init 0.0)] (send (random 1) -> o))
(port i o)
```

Eine Island, die eine Fassung lang fehlt, beginnt dagegen neu ([[SWAP-03]]), und ihr Tick wieder bei 0:

```fuga clean value=0.0,0.7724543213844299,1.0,0.0,0.7724543213844299,0.8736114501953125
(defisland i :tick 60 :out [(o Float :init 0.0)] (send (random 1) -> o))
(port i o)
;; === swap 2
1.0
;; === swap 3
(defisland i :tick 60 :out [(o Float :init 0.0)] (send (random 1) -> o))
(port i o)
```

Rechnet ein Treiber einen Tick von `main` allein, hat der Tick keine Nummer, und das Modell kennt `random` dort nicht, wie `now` ([[TIME-03]]):

```pycon
>>> tick(read('(random)'), {})
Traceback (most recent call last):
NotModelled: time-values: random in Zeile 1: ein Tick ohne Nummer
```
