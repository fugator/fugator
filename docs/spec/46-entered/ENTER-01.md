---
type: rule
id: ENTER-01
title: "Der Eintritt"
status: decided
source: "kern 4.4 Nr. 1 (E7)"
---
# ENTER-01 Der Eintritt

> `(entered?)` ist ein im Tick fester Wert: wahr bei der ersten Aktivierung eines Kontexts, wenn er bei der vorigen Aktivierung des umgebenden Kontexts nicht aktiv war.

Welcher Kontext gemeint ist, sagt [[ENTER-02]]; für den Zweig eines `bypass` gilt eine Ausnahme ([[BYPASS-09]]). In den ersten vier Beispielen ist es ein Zweig eines `if`, aktiv in jedem Tick, in dem er läuft, und der umgebende Kontext ist die oberste Ebene, die in jedem Tick läuft; im letzten ist es die oberste Ebene selbst ([[ENTER-03]]).

Im ersten Tick läuft der Zweig zum ersten Mal:

```fuga clean value=true,false,false
(if true (entered?) false)
```

Die erste Aktivierung muss nicht im ersten Tick liegen. Hier läuft der Zweig ab dem dritten Tick:

```fuga clean value=false,false,true,false
(let [t (+ (prev t 0) 1)]
  (if (< t 3) false (entered?)))
```

Läuft ein Zweig nach einer Pause wieder, war er bei der vorigen Aktivierung des umgebenden Kontexts nicht aktiv, und es ist wieder ein Eintritt. Ein `every-when` im Zweig beginnt dabei nicht von vorn ([[EVERY-05]]). Im Beispiel läuft der Zweig im dritten Tick nicht:

```fuga clean value=true,false,false,true
(let [t (+ (prev t 0) 1)
      an (not (= t 3))]
  (if an (entered?) false))
```

Zwei Zweige, die sich abwechseln: Jeder Lauf ist ein Eintritt.

```fuga clean value=true,true,true,true
(let [an (not (prev an false))]
  (if an (entered?) (entered?)))
```

Im Tick fest heißt: Wer den Wert zweimal liest, bekommt zweimal dasselbe, auch nachdem das erste Lesen den Eintritt gesehen hat.

```fuga clean value=true,false,false
(let [a (entered?)
      b (entered?)]
  (if a b false))
```

Fest ist der Wert für jeden Leser. Im Körper eines `every-when` gilt ein Eintritt bis zum nächsten Lauf ([[ENTER-08]]), und dort kann `(entered?)` im selben Tick einen Eintritt sehen, den ein Leser daneben nicht mehr sieht. Ebenso ist `tick-dt` im Tick fest (kern 1.3) und im Körper eines `every-when` doch "die Summe seit dem letzten Lauf" (kern 7 Nr. 9).

## Modell

Das Bit eines Kontexts hält, ob er bei der vorigen Aktivierung des umgebenden Kontexts aktiv war ([[ENTER-04]]). `(entered?)` liest es aus den Zellen, also aus den Ticks davor ([[TICK-02]]); fehlt es, ist es die erste Aktivierung überhaupt. Um ein `(entered?)` in einem `bypass` liegen mehrere Kontexte, und es ist wahr, wenn einer von ihnen eintritt ([[BYPASS-09]]). Im Körper eines `every-when` liest es statt dessen, ob der Kontext seit dem vorigen Lauf des Körpers eintrat ([[ENTER-08]]). Bindet ein `let` oder ein Parameter den Namen `entered?`, wird statt dessen sein Wert aufgerufen ([[20-expressions]]).

```python
@form('entered?')
def eval_entered(node, env, run):
    top_level_runs(run)
    return any(entered(node, context, run) for context in contexts_of(node, run))


def entered(node, context, run):
    body = slower(node, context, run)
    return enters(context, run) if body is None else held(context, body, run)


def enters(context, run):
    """Was the context not active at the previous activation of the one around it? One without a bit never was; the
    branch of a bypass is then read through and says nothing (BYPASS-09)."""
    return run.cells.get((context, ENTRY), read_through(context, run)) is not True
```
