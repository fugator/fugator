---
type: rule
id: ENTER-02
title: "Kontext"
status: proposed
source: "kern 4.4 Nr. 1 (E7); `match`, der Element-Körper und Operatoren stehen als Kästen im Kapitel"
---
# ENTER-02 Kontext

> Kontext ist der nächste umgebende Zweig von `if` oder `match` oder der Element-Körper; für einen Operator die Aufrufstelle; für einen Delegate der Ort, an dem er steht.

Von diesen Kontexten kennt das Modell die Zweige von `if`. Liest ein `fn` `(entered?)`, hält es an ([[50-fn]]); die übrigen Kontexte stehen als Kästen im Kapitel. Steht `(entered?)` in keinem Zweig, ist sein Kontext die oberste Ebene ([[ENTER-03]]). `let`, `prev`, `reset-when` und `every-when` bilden keinen Kontext in diesem Sinn; den Körper eines `every-when` nennt kern 4.4 Nr. 3 einen langsameren Kontext. Was ein Reset an `(entered?)` ändert und was es im Körper eines `every-when` liest, sagen [[ENTER-06]], [[ENTER-07]] und [[ENTER-08]].

Es zählt der nächste Zweig. Im Beispiel läuft der äußere Zweig in jedem Tick, der innere nicht im zweiten:

```fuga clean value=true,false,true,false
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if true
      (if an (entered?) false)
      false))
```

Wer den äußeren Zweig nähme, bekäme `true,false,false,false`.

Die Bedingung eines `if` ist kein Zweig. Sie gehört zum Kontext, in dem das `if` steht, hier zum Zweig des äußeren `if`, der im zweiten Tick pausiert:

```fuga clean value=1,0,1,2
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (if (entered?) 1 2)
      0))
```

## Modell

Die Zweige um ein `(entered?)`, das ausgewertet wird, laufen in diesem Tick, und jeder hat sein Bit geschrieben, bevor er lief ([[ENTER-04]]). Der nächste ist der mit dem längsten Ort.

```python
def context_of(node, run):
    """The nearest branch around the node; the top level if there is none."""
    around = [place for place, name in run.fresh if name == ENTRY and lies_in(node.path, place)]
    return max(around, key=len, default=TOP)
```
