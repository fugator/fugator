---
type: rule
id: NATIVE-30
title: "Ohne `:small`"
status: decided
implementation: "`SMALL_CODE` in [[89-native]]: Nur der Code ohne die Angabe steht unter `LOOPS` ([[INCR-17]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-30 Ohne `:small`

> Ohne `:small` ist ein mit `defnative` erklärter Operator nicht klein.

Satz N30 zu P7 ([[ADR-0131]]), nach [[INCR-15]]: Klein ist nur, was „ohne nativen Code, der sich nicht als klein ausweist“ rechnet. Was nicht klein ist, bleibt stehen, solange sich seine Eingänge nicht ändern ([[INCR-07]]). Der Prüfer fragt danach an den Hinweisen zu den Kosten. Hier gibt `teuer` den Hinweis aus [[INCR-28]], weil etwas, das nicht klein ist, wegen eines Eingangs in jedem Tick läuft; `billig` gibt keinen:

```fuga finding=W-KOSTEN-02@3 open=native-code
(defnative teuer [(x Float)] -> Float
  :crate "a" :symbol "f")
(teuer (seconds now))
```

```fuga clean open=native-code
(defnative billig [(x Float)] -> Float
  :crate "a" :symbol "f" :small)
(billig (seconds now))
```
