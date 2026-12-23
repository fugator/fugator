---
type: rule
id: REWRITE-02
title: "Stellen am umgeschriebenen Baum"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`rewritten_every` in [[44-every-when]]: der Körper steht an seinen Stellen im Text, die Bedingung `(pulse-every n)` an der Stelle von `n`; `xfade` rechnet jeden Zweig an der Stelle des Zweigs ([[63-transitions]]). Für `|>`, `when` und `derive` baut das Modell keinen umgeschriebenen Baum; was sie einsetzen, sagt [[REWRITE-01]]. `bypass` schreibt es im Baum aus; die Ausnahme für seine Stellen macht [[BYPASS-05]]"
---
# REWRITE-02 Stellen am umgeschriebenen Baum

> Stellen werden am umgeschriebenen Baum gebildet (`|>`, `when`, `every`, `xfade`, `derive`)

Aus Z1.17 des Pakets Übergänge ([[ADR-0070]]), wortgleich aus der Tabelle der Entscheidungen in `nd-abschluss.md` (E16, E20), wo `|>` als `\|>` steht. kern 1.2 sagt es für die Zuordnung beim Hot-Swap: "Stellen für die Zuordnung beim Hot-Swap werden am umgeschriebenen Baum gebildet (W2 Regel 6)." Eine Umschreibung hat damit keine eigenen Stellen: Was in ihrem Text steht, hat die Stelle, die es im Baum hat, für den sie steht. Eine Ausnahme macht [[BYPASS-05]]: Was in einem `bypass` steht, hat die Stelle, die es ohne das `bypass` hätte.

`(every 2 k)` steht für `(every-when (pulse-every 2) k)`; der Körper hat in beiden dieselbe Stelle, und seine Zelle zählt in beiden gleich:

```fuga clean value=1,1,2,2
(let [t (+ (prev t 0) 1)]
  (every 2
    (let [n (+ (prev n 0) 1)] n)))
```

```fuga clean value=1,1,2,2
(let [t (+ (prev t 0) 1)]
  (every-when (pulse-every 2)
    (let [n (+ (prev n 0) 1)] n)))
```

Ein Befund im Körper steht dort, wo der Körper im Text steht, hier ein `prev` ohne Namen in Zeile 2 ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@2 value=0,0,2,2
(every 2
  (prev (+ 1 1) 0))
```

Ebenso in einem Zweig von `xfade`, das für ein `if` je Zweig und `lerp` steht ([[FADE-15]]): Der Befund steht in der Zeile des Zweigs.

```fuga finding=W-ZUSTAND-03@3 value=0.0,2.0,2.0
(defenum Look (Hell) (Dunkel))
(xfade (Hell)
  ((Hell) (prev (+ 1.0 1.0) 0.0))
  ((Dunkel) 0.0))
```
