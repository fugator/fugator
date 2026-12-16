---
type: rule
id: FADE-22
title: "Die Gestalt eines `xfade`"
status: decided
decisions:
  - "[[ADR-0070]]"
diagnostic: E-FORM-03
implementation: "`xfade_parts` in [[63-transitions]]; den Befund gibt [[FORM-01]]"
---
# FADE-22 Die Gestalt eines `xfade`

> Ein `xfade` hat zuerst die Gewichte, dann `:time` und `:inactive` je höchstens einmal, dann mindestens einen Zweig aus Muster und Ausdruck; sonst ist es `E-FORM-03`.

Aus P8 ([[ADR-0070]]). So schreiben es kern 1.2, `07-szenen`, `projekt/show.fuga` und SZ-01; die Zweige sind Paare wie bei `match` ([[MATCH-09]]). Die beiden Angaben stehen in beliebiger Folge:

```fuga clean value=1.0,1.0
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :inactive :freeze :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))
```

Ohne Zweig, mit einer Angabe zweimal, ohne Wert, mit einer anderen Angabe oder mit einer Angabe nach den Zweigen meldet der Prüfer `E-FORM-03` ([[FORM-01]]):

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell))
```

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :time 1.0 :time 2.0 ((Hell) 1.0) ((Dunkel) 0.25))
```

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :time)
```

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) :weg 1.0 ((Hell) 1.0) ((Dunkel) 0.25))
```

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) ((Hell) 1.0) ((Dunkel) 0.25) :time 1.0)
```

Ein Zweig mit zwei Ausdrücken ist kein Paar:

```fuga finding=E-FORM-03@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) ((Hell) 1.0 2.0) ((Dunkel) 0.25))
```
