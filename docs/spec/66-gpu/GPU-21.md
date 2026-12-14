---
type: rule
id: GPU-21
title: ":gpu am defop ist eine geprüfte Zusage"
status: decided
source: "W7 Regel 4"
decisions:
  - "[[ADR-0058]]"
implementation: "Angaben am defop kennt das Modell nicht (Kasten options in [[52-defop]]); ohne :gpu meldet es am Aufruf ([[GPU-23]])."
---
# GPU-21 :gpu am defop ist eine geprüfte Zusage

> `:gpu` am `defop` ist eine freiwillige, geprüfte Zusage wie `:pure` (W3): Steht im Körper etwas, das auf der GPU nicht geht, erscheint der Fehler an der Definition.

Der Satz aus W7 Regel 4, wörtlich ([[ADR-0058]], Z1.11). `(defop kehr [(x Float)] -> Float :gpu (div! 1.0 x))` ist `E-GPU-05` an der Definition. Angaben am `defop` kennt das Modell nicht; es hält an:

```fuga clean open=options
(defop kehr [(x Float)] -> Float :gpu (* 2.0 x))
(kehr 1.0)
```

Ohne `:gpu` steht an der Definition kein Fehler, aber jeder Aufruf in einem GPU-Körper ist `E-GPU-05` am Aufruf, weil „kann scheitern“ je Ausprägung gilt (kern 9.4):

```pycon
>>> facts = gather(read('(defop kehr [(x Float)] -> Float (div! 1.0 x))\n(generate (rel 1.0) (fn [p] (kehr p.uv.x)))'))
>>> [(f.code, f.line) for f in RULES['GPU-18'](facts)], facts.undetermined
([('E-GPU-05', 2)], ['library: Operator div! in Zeile 1'])
```
