---
type: rule
id: DATA-06
title: "Die Namen eines zerlegten Paars"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "[[DATA-04]] macht aus jedem Namen im Vektor eine Bindung eines `let`; `names_given` in [[30-names]] nennt sie [[FN-07]] und [[EACH-40]]"
---
# DATA-06 Die Namen eines zerlegten Paars

> Die Namen in einem solchen Vektor sind dort gebunden wie jeder andere Name des `for-each`, des `let` oder des `fn`.

Satz N28 zu Karte 2 ([[ADR-0112]], Wortlaut aus Nachtrag 2). Ein Name im Vektor hat eine Zelle wie jeder andere:

```fuga clean value=1,2,3
(let [[a b] (pair (+ (prev a 0) 1) 0)] a)
```

Beide Namen hängen am ganzen Paar; ein Kreis über einen Tick hinweg braucht auch hier `prev` ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@1
(let [[a b] (pair 1 a)] b)
```

Zweimal derselbe Name in einem Vektor, neben ihm im selben `let` ([[LET-02]]), unter den Parametern eines `fn` ([[FN-07]]) oder den Bindern eines `for-each` ([[EACH-40]]) ist `E-NAME-02`:

```fuga finding=E-NAME-02@1
(let [[a a] (pair 1 2)] a)
```

```fuga finding=E-NAME-02@1
(let [a 1 [a b] (pair 2 3)] a)
```

```fuga finding=E-NAME-02@1
(fold 0 (entries {"a" 1}) (fn [s [s v]] v))
```

```fuga finding=E-NAME-02@1
(for-each [[k v] [(pair 1 2)] x [(pair 3 4)] v [5]] k)
```

`_` ist kein Name ([[READ-08]]) und steht beliebig oft:

```fuga clean value=7
(let [[_ _] (pair 1 2) [_ _] (pair 3 4)] 7)
```

Ein innerer Name verdeckt einen äußeren ([[LET-08]]):

```fuga clean value=2
(let [a 1 [b c] (pair (let [[a b] (pair 2 3)] a) 0)] b)
```
