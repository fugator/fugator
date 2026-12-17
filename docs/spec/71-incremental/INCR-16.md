---
type: rule
id: INCR-16
title: "Verschmelzen"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
implementation: "kein eigener Code: Der Bericht zeigt, was zusammen laufen darf; Kleines rechnet das Modell mit seinem Verbraucher ([[INCR-33]])"
---
# INCR-16 Verschmelzen

> Verschmelzen darf die Runtime überall, wo alle Teile an denselben Eingängen hängen; Kleines auch mit einem Verbraucher, der öfter läuft.

Der dritte Satz von kern 7 Nr. 15, wörtlich ([[ADR-0085]]). Verschmelzen sieht man an keinem Wert. Der Bericht zeigt, wo es erlaubt ist: Teile, die nicht klein sind, dürfen nur dann zusammen laufen, wenn ihre Zeilen in jedem Tick dieselben sind; liefe ein Teil mit einem anderen, dessen Eingänge sich geändert haben, verletzte das [[INCR-06]].

```fuga clean value=12,12,24,24
(let [n  (+ (prev n 0) 1)
      k  (if (< n 3) 1 2)
      xs (for-each [i [1 2 3]] (* i 2))
      ys (for-each [x xs] (* x k))]
  (fold 0 ys (fn [a y] (+ a y))))
```

```pycon
>>> report('''(let [n  (+ (prev n 0) 1)
...       k  (if (< n 3) 1 2)
...       xs (for-each [i [1 2 3]] (* i 2))
...       ys (for-each [x xs] (* x k))]
...   (fold 0 ys (fn [a y] (+ a y))))''')
L S S S  (for-each [i [1 2 3]] (* i 2))
L S S S  [1 2 3]
L S L S  (for-each [x xs] (* x k))
L S L S  (fold 0 ys (fn [a y] (+ a y)))
```

Die Runtime darf `ys` und den `fold` verschmelzen, `xs` nicht mit ihnen: Sonst liefe `xs` in Tick 3. Die Kette aus `nf-abschluss.md`, `(|> xs (for-each [x] (* x 2.0)) (filter (fn [x] (> x 0.0))) (for-each [x] (sqrt x)))`, hängt in allen drei Teilen nur an `xs`; ändert sich `xs`, laufen alle drei, sonst keiner. `|>` mit dieser Schreibweise und `sqrt` kennt das Modell nicht (Kästen `rewrites` und `library`).
