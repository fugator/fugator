---
type: rule
id: DEFOP-09
title: "Eine Bindung verdeckt den Namen eines defop"
status: proposed
decisions:
  - "[[ADR-0040]]"
implementation: "in `lookup_let` ([[LET-03]]), das vor `lookup_defop` sucht ([[52-defop]])"
---
# DEFOP-09 Eine Bindung verdeckt den Namen eines `defop`

> Eine Bindung verdeckt im ganzen `let` auch den Namen eines `defop`.

Wie bei einem Namen ohne Bindung ([[LET-08]]): Im `let`, das den Namen bindet, meint er die Bindung, außerhalb den `defop`.

```fuga clean value=3
(defop f [] -> Int 1)
(let [a (f)
      b (let [f 2] f)]
  (+ a b))
```

Im ganzen `let` heißt: auch in den Bindungen vor der eigenen. Dort ist der Name ein Vorwärtsverweis, und den gibt es nur in `prev` und `readback` ([[LET-03]]):

```fuga finding=E-NAME-01@2
(defop f [] -> Int 1)
(let [b (let [a (f)
              f 2]
          a)]
  (+ b (f)))
```

Ein `prev` darf nach vorn blicken, auch auf die eigene Bindung. Ein Zähler darf deshalb wie ein `defop` heißen, auch neben einem Aufruf des `defop`:

```fuga clean value=5,6,7
(defop takt [] -> Int 4)
(let [n (let [takt (+ (prev takt 0) 1)]
          takt)]
  (+ n (takt)))
```

Ohne den Aufruf zählt der Zähler nach dem Satz ebenso `1`, `2`, `3`. Einen `defop`, den niemand aufruft, rechnet das Modell aber nie, und es hält an ([[DEFOP-02]]):

```fuga clean open=signatures
(defop takt [] -> Int 4)
(let [takt (+ (prev takt 0) 1)]
  takt)
```

Einen Parameter mit dem Namen eines `defop` regelt [[DEFOP-13]].
