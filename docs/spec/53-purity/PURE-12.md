---
type: rule
id: PURE-12
title: ":init einer Sammlung bekommt beide Codes"
status: decided
decisions:
  - "[[ADR-0042]]"
implementation: "`state_in_init` in [[64-collections]] mit `state_in_init_of` aus [[PORT-31]]: Zustand in `:init` eines Pools ist E-REIN-05, und was [[FN-02]], [[FN-12]] und [[FN-13]] in einem `fn` darin melden, kommt dazu. Ein `fn`, der außerhalb von `:init` steht und dort nur genannt wird, bekommt wie ein `fn`, den ein Startwert aufruft, nur E-REIN-01."
---
# PURE-12 `:init` einer Sammlung bekommt beide Codes

> `:init` einer Sammlung teilt die Zeile mit dem Startwert und ist als `fn` geschrieben (kern 4.2 Nr. 2); er bekommt beide Codes, wie ein `fn` im Startwert.

Der zweite Satz im sechsten Punkt der Liste zu P1 ([[ADR-0042]]). „Die Zeile“ ist die Zeile von `kern.md` 9.1, in der der Startwert steht. `kern.md` 4.2 Nr. 2: „Der Startwert pro Platz einer Sammlung (`:init (fn [i] …)`) gehört zum Konstruktor der Sammlung“. Die beiden Codes sind E-REIN-05 und E-REIN-01 ([[PURE-09]]).

Mit `zaehler` aus [[FN-13]] verlangt der Satz E-REIN-05 und E-REIN-01 am Aufruf `(zaehler)` in Zeile 3; zu E-REIN-05 aus dem Satz kommt der aus [[PREV-09]], weil der Pool hier selbst ein Startwert ist. Einen Pool ohne `:domain :cpu` rechnet das Modell nicht und hält an (Kasten `gpu-pools` in [[64-collections]]); die Befunde zeigt die Sitzung für sich:

```pycon
>>> facts = gather(read('''(defrecord Punkt (x Int))
... (defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
... (let [ps (prev ps (pool Punkt :capacity 4 :init (fn [i] (Punkt :x (zaehler)))))]
...   ps)'''))
>>> sorted((f.code, f.line) for r in ('FN-13', 'PREV-09', 'PURE-12') for f in RULES[r](facts))
[('E-REIN-01', 3), ('E-REIN-05', 3), ('E-REIN-05', 3)]
```

Auch ohne `prev` ist `:init` der Startwert jedes Platzes (kern 4.2 Nr. 2), und der Satz verlangt dieselben beiden Codes in Zeile 3:

```pycon
>>> facts = gather(read('''(defrecord Punkt (x Int))
... (defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
... (let [ps (pool Punkt :capacity 4 :init (fn [i] (Punkt :x (zaehler))))]
...   ps)'''))
>>> sorted((f.code, f.line) for r in ('FN-13', 'PREV-09', 'PURE-12') for f in RULES[r](facts))
[('E-REIN-01', 3), ('E-REIN-05', 3)]
```

Mit einem Pool aus `Int` auf der CPU meldet das Modell beide Codes, hier an einem `prev` auf den Parameter des `fn`:

```fuga finding=E-REIN-01@1,E-REIN-05@1
(count (pool Int :capacity 2 :domain :cpu :init (fn [i] (prev i 0))))
```

Ebenso, wenn der `fn` einen Operator mit Zustand aufruft ([[FN-13]]), hier `zaehler` am Aufruf in Zeile 2:

```fuga finding=E-REIN-01@2,E-REIN-05@2
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(count (pool Int :capacity 2 :domain :cpu :init (fn [i] (zaehler))))
```

oder einen Operator, der `(entered?)` liest, in einem eigenen Zweig ([[FN-12]]), hier `frisch` aus [[DEFOP-17]]:

```fuga finding=E-REIN-01@2,E-REIN-05@2
(defop frisch [] -> Bool (entered?))
(count (pool Int :capacity 2 :domain :cpu :init (fn [i] (if (< i 1) (if (frisch) 1 0) 2))))
```

Liegt im `:init` ein `fn` in einem `fn`, bekommt jeder `fn` sein E-REIN-01, der `:init` aber ist ein Startwert und bekommt E-REIN-05 einmal ([[ADR-0069]]):

```fuga finding=E-REIN-01@1,E-REIN-01@1,E-REIN-05@1
(count (pool Int :capacity 2 :domain :cpu :init (fn [i] (let [g (fn [y] (prev y 0))] (g i)))))
```

Liegt ein `:init` in einem anderen, sind es zwei Startwerte, und jeder bekommt E-REIN-05, mit derselben Meldung:

```fuga finding=E-REIN-01@3,E-REIN-01@3,E-REIN-05@3,E-REIN-05@3
(count (pool Int :capacity 2 :domain :cpu :init
  (fn [i] (count (pool Int :capacity 2 :domain :cpu :init
    (fn [j] (prev j 0)))))))
```

Ohne Zustand im `fn` ist `:init` erlaubt:

```fuga clean value=2
(count (pool Int :capacity 2 :domain :cpu :init (fn [i] (* i 10))))
```

Ein Startwert hat auch außerhalb des `fn` keinen eigenen Zustand. Hier liegt die Zelle im `let` darum, und es bleibt bei E-REIN-05, denn im `fn` steht nichts Falsches:

```fuga finding=E-REIN-05@2
(count (pool Int :capacity 2 :domain :cpu
  :init (let [n (+ (prev n 0) 1)] (fn [i] n))))
```

Steht sie vor dem Pool, liest `:init` nur einen Wert:

```fuga clean value=2
(let [n (+ (prev n 0) 1)]
  (count (pool Int :capacity 2 :domain :cpu :init (fn [i] n))))
```
