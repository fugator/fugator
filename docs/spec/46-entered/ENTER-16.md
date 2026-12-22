---
type: rule
id: ENTER-16
title: "Derselbe Zweig eines match"
status: decided
source: "kern 4.4 Nr. 2 (E7)"
decisions:
  - "[[ADR-0106]]"
implementation: "`note_branches` in [[ENTER-04]] und `list_entry` in [[ENTER-08]], die `eval_match` in [[58-match]] vor jedem Zweig ruft; das Bit eines Zweigs liegt an der Stelle seines Paars"
---
# ENTER-16 Derselbe Zweig eines `match`

> Derselbe Zweig eines `match` mit anderem Payload ist kein Eintritt.

Aus N1 ([[ADR-0106]], ohne Karte). Ein Zweig von `match` ist ein Kontext ([[ENTER-02]]), und ein Zweig ist ein Paar aus Muster und Ausdruck ([[MATCH-09]]: „Zweige sind Paare (W10)“). Ob er bei der vorigen Aktivierung des umgebenden Kontexts lief, hält sein Bit ([[ENTER-04]]); welchen Wert das Muster dabei traf, zählt nicht. Den zweiten Satz von kern 4.4 Nr. 2, den Eintritt im `for-each`, tragen [[EACH-14]] und [[COLL-24]].

Im ersten Tick läuft der Zweig `(Some x)` zum ersten Mal; im zweiten läuft er wieder, mit `2` statt `1`, und das ist kein Eintritt:

```fuga clean value=true,false,false,false
(let [n (+ (prev n 0) 1)
      v (if (< n 3) (Some n) (None))]
  (match v ((Some x) (entered?)) ((None) false)))
```

Wäre ein anderer Payload ein Eintritt, ergäbe sich `true, true, false, false`. Läuft der Zweig einen Tick nicht und dann wieder, ist das ein Eintritt, wie bei `if` ([[ENTER-01]]):

```fuga clean value=true,false,true,false
(let [n (+ (prev n 0) 1)
      v (if (= n 2) (None) (Some n))]
  (match v ((Some x) (entered?)) ((None) false)))
```

Ein anderer Zweig ist ein Eintritt, auch wenn er einen äußeren Fall mit dem ersten teilt: Tick 1 läuft der erste Zweig, Tick 2 der zweite zum ersten Mal, Tick 3 und 4 derselbe zweite mit `3` und `4`. Wie die Stelle eines solchen Zweigs über einen Swap heißt, fragt [[NR-40]]; im Lauf hat jeder Zweig seine eigenen Zellen:

```fuga clean value=true,true,false,false
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(let [n (+ (prev n 0) 1)
      e (if (< n 2) (Kommando (Leeren)) (Kommando (Weg n)))]
  (match e
    ((Kommando (Leeren)) (entered?))
    ((Kommando (Weg id)) (entered?))
    (_ false)))
```

Auch `_` ist ein Zweig: Tick 2 läuft er zum ersten Mal, Tick 3 wieder, mit `(Blau)` statt `(Gruen)`:

```fuga clean value=false,true,false,false
(defenum Farbe (Rot) (Gruen) (Blau))
(let [n (+ (prev n 0) 1)
      f (if (< n 2) (Rot) (if (< n 3) (Gruen) (Blau)))]
  (match f ((Rot) false) (_ (entered?))))
```

Zwei Zweige, jeder tritt einmal ein:

```fuga clean value=true,true,false,false
(defenum Phase (A) (B))
(let [t (+ (prev t 0) 1)]
  (match (if (< t 2) (A) (B))
    ((A) (entered?))
    ((B) (entered?))))
```

Ebenso über einen Operator, der am Ort seines Aufrufs liest ([[DEFOP-17]]):

```fuga clean value=true,false,false,false
(defenum Phase (A) (B))
(defop frisch [] -> Bool (entered?))
(match (A)
  ((A) (frisch))
  ((B) false))
```

Im Startwert eines `prev` ist ein Zweig eines `match` ein eigener Zweig, und `(entered?)` darin ist `E-REIN-05` ([[ENTER-09]]), wie bei `if`:

```fuga finding=E-REIN-05@2
(defenum Phase (A) (B))
(let [x (prev x (match (A) ((A) (entered?)) ((B) false)))] x)
```

Ein Literal ist kein Muster ([[MATCH-01]]); daneben rechnet das Modell das `(entered?)` im Zweig und hält an nichts an:

```pycon
>>> facts = gather(read('''(let [p 1]
...   (match p
...     (1 (entered?))
...     (_ false)))'''))
>>> [(f.code, f.line) for f in RULES['MATCH-01'](facts)]
[('E-MUSTER-01', 3)]
>>> [u.split(':')[0] for u in facts.undetermined]
[]
```
