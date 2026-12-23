---
type: rule
id: CYCLE-03
title: "Woran eine Bindung hängt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`circles` in [[CYCLE-01]]; wem ein Gebrauch gehört, sagt `scan_let` in [[30-names]]"
---
# CYCLE-03 Woran eine Bindung hängt

> Im Graph hängt eine Bindung an jeder Bindung, auf die ein Name in ihrem Ausdruck verweist, außer an der, auf deren Namen ein `prev` oder `readback` zurückblickt; was in einer inneren Bindung steht, zählt zu dieser.

Satz S6a zu P6 ([[ADR-0109]]). Ein `prev` rechnet seinen Ausdruck in diesem Tick, wenn er kein bloßer Name ist, und braucht im ersten Tick seinen Startwert; nur auf den Namen an der ersten Stelle blickt es zurück ([[LET-03]]):

```fuga finding=E-KAUSAL-01@1,W-ZUSTAND-03@1
(let [a (prev (+ a 1) 0)] a)
```

```fuga finding=E-KAUSAL-01@1
(let [x (prev x x)] 1)
```

```fuga clean value=0,0
(let [a (prev a 0)] a)
```

Was in einem `fn` steht, gehört zur Bindung um ihn, auch wenn ihn niemand aufruft:

```fuga finding=E-KAUSAL-01@1
(let [f (fn [x] (f x))] 1)
```

Eine innere Bindung steht für sich. `a` ist hier 1, und niemand braucht `b`; falsch ist nur, dass `b` ein `a` liest, das es noch nicht gibt:

```fuga finding=E-NAME-01@1
(let [a (let [b a] 1)] a)
```

```fuga finding=E-NAME-01@1
(let [x 1 y (let [x y] 1)] 1)
```

Braucht `a` seine innere Bindung, läuft der Wert im Kreis:

```fuga finding=E-KAUSAL-01@1
(let [a (let [b a] b)] a)
```

Ein Name in seiner eigenen Bindung ebenso, denn er meint die innere ([[LET-17]]):

```fuga finding=E-KAUSAL-01@1
(let [x (let [x x] 1)] 1)
```
