# Befunde bei mehreren Fehlern: Fragen zum Entscheiden

Paket Befunde, [Issue #360](https://github.com/fugator/fugator/issues/360). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 7563afa. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Ein Programm mit mehr als einem Fehler ist beim Live-Coding der Normalfall. Welche Meldungen es dann bekommt, mit welchem Code und in welcher Zeile, sagt heute an vielen Stellen nur der Code des Modells. Die Engine darf daraus nichts ableiten (ADR-0054 Satz 5) und hält dort an.
2. Mein Maß für jede Empfehlung: **eine Meldung je Fehler, in der Zeile, in der man repariert, und keine Meldung, die mit der Reparatur eines anderen Fehlers von selbst verschwindet.**
3. **Eine Karte:** Gilt ein Fehler auch dann, wenn das Modell an einer anderen Stelle des Programms anhält? Ich empfehle ja. Sonst verlieren 91 von 192 Programmen des Korpus ihre Fehlermeldung, solange der Spezifikation Teile fehlen.
4. Die acht übrigen Punkte bekommen keine Karte: Das Programm hat unter jeder Antwort einen Fehler, nur Code, Zeile oder Zahl der Meldungen sind anders ([[ADR-0079]] Satz 1). Willst du zu einem doch eine Karte, bekommt er eine (Satz 5).
5. Meist empfehle ich als Satz, was das Modell heute tut. Wo sich etwas ändert, ist es heute uneinheitlich: Zum Beispiel steht der Fehler eines falschen Arguments bei einem eigenen `defop` in der Zeile des Arguments, bei `+` in der Zeile des Aufrufs.
6. Beim Prüfen fiel ein Fehler des Modells auf: Führt ein Verweis von einem Kreis zu einem anderen, der später kommt, fehlt `E-NAME-01`, obwohl [[CYCLE-02]] ihn verlangt. Der Bau repariert das.

## Die neun auf einen Blick

| | Frage | Empfehlung | heute |
| --- | --- | --- | --- |
| P1 | Fehler und Halt im selben Programm | der Fehler gilt, und ein Halt nimmt anderen Stellen nichts | gilt, aber manche Regel hört beim ersten Halt auf |
| P2 | Was aus einem Fehler folgt | keine Folgemeldung; bei Typen je Code und Zeile eine Meldung | ebenso, außer am Namen, der zweimal gebunden ist |
| P3 | Zwei Codes passen | der Code der Stelle, die den Typ erwartet | hängt davon ab, wie der Ausdruck geschrieben ist |
| P4 | In welcher Zeile | wo das beginnt, was nicht passt; beim Aufruf also am Argument | mal Argument, mal Aufruf |
| P5 | Fehler in einer falsch geschriebenen Form | erst die Form reparieren, darunter wird nichts geprüft; ihr Name gilt | ebenso, außer bei `if`, `every` und `pulse-every`; der Name gilt nur bei manchen |
| P6 | Kreis oder Vorwärtsverweis | wie das Modell, mit der Reparatur aus „Kurz“ 6 | nur im Code |
| P7 | Ein Name dreimal gebunden | jede Bindung nach der ersten ist `E-NAME-02` | ebenso |
| P8 | `:max 4.5` auf der GPU | nur `E-TYP-09` | `E-TYP-09` und `E-SCHLEIFE-02` |
| P9 | Werkzeug: ein Beispiel mit Fehler und Halt | `finding=` und `open=` in einem Block | das Werkzeug stürzt ab |

## Worum es geht

**Umfang.** Johannes hat es am 22.12.2026 um 14:34 UTC so gewollt: „Alles drei“ auf den Vorschlag des Koordinators, unter anderem „Meldungen bei mehreren Fehlern vorbereiten“. Anlass ist der Blindtest des Regeltexts vom selben Tag: Von 318 Programmen, deren Ergebnis Leser ohne den Code des Modells vorhersagten, wichen 15 ab, 12 davon wegen einer Lücke im Text, und die meisten dieser Lücken liegen hier. Das Paket beantwortet auch die Issues [#330](https://github.com/fugator/fugator/issues/330) (Zeile eines Lesefehlers), [#342](https://github.com/fugator/fugator/issues/342) (Zahl und Zeile der Typfehler) und [#357](https://github.com/fugator/fugator/issues/357) (Kreise, Vorwärtsverweise, Befunde an Namen).

**Was die Engine davon hat.** „Meldet das Modell einen Fehler, meldet die Engine dieselben Befunde und gibt keinen Wert und keine Wirkung.“ (ADR-0054 Satz 3). Der Vergleich prüft Code und Zeile jedes Befunds; die Reihenfolge und den Wortlaut der Meldung prüft er nicht. Mit dem Paket können fünf ihrer Gründe anzuhalten wegfallen: `number of findings`, `line of a finding`, `line of a reading error`, `circle or forward reference` und `findings on names`.

**Stand.** „Heute“ heißt: das Urteil des Modells auf `main` bei 7563afa. Was unter einer Antwort herauskäme, habe ich von Hand aus ihrem Satz gerechnet; Code dafür gibt es noch nicht.

**So liest du es.** `E-TYP-09@2` heißt wie in den Beispielen des Vaults: der Befund `E-TYP-09` in Zeile 2. Die Zeilen zählen im gezeigten Programm. Warnungen lasse ich weg. A ist immer die Empfehlung. Die Sätze, die Regeln würden, heißen S1a, S1b und so weiter; ihre Nummern vergibt der Bau. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle.

**Karten.** Welche Punkte eine Karte bekommen, sagt [[ADR-0079]]: nur, wenn man die Antwort beim Schreiben oder auf der Bühne spürt.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Kein Satz hängt an Zeit oder Zufall, und S1c nimmt den Befunden sogar eine Abhängigkeit von der Reihenfolge im Text. Die Gesetze [[ZS-20]] bis [[ZS-23]] verlangen „dieselben Werte und Fehler“ für `p` und eine Fassung mit etwas darum herum; keine der Fassungen setzt `p` an eine Stelle mit eigenem Code (P3), macht aus einer richtig geschriebenen Form eine falsche (P5) oder schließt einen Kreis (P6). [[ZS-24]] spricht nur von Programmen, die Werte geben. Die Treiber dieser Gesetze laufen beim Bau. [[ZS-25]] und die Zusagen zum Swap, [[ZS-26]] bis [[ZS-30]], handeln von Läufen, und ein Programm mit einem Fehler läuft nicht.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| P1 | **Wurzel** | **ja** | F01 aus dem Korpus bekommt unter A seinen Fehler und unter B keinen (Satz 1) |
| P2 | Wurzel | keine | unter jeder Antwort hat das Programm einen Fehler, nur die Zahl der Meldungen ist anders |
| P3 | Wurzel | keine | nur der Code ist anders |
| P4 | Wurzel | keine | nur die Zeile ist anders |
| P5 | kleine Frage; ändert ein Beispiel in [[54-types]] (siehe „Wurzeln und Konflikte“) | keine | die Form ist unter jeder Antwort ein Fehler |
| P6 | kleine Frage, mit einem Fehler des Modells gegen [[CYCLE-02]] | keine | nur Code und Zahl sind anders |
| P7 | kleine Frage | keine | nur die Zahl ist anders |
| P8 | Lesart von [[GPU-43]] | keine | nur die Zahl ist anders |
| P9 | Werkzeug | keine | keine Frage der Sprache |

## Wurzeln und Konflikte

**P1 trägt alles andere.** Gilt der Halt vor dem Fehler, zählen P2 bis P8 nur in Programmen, die nirgends anhalten.

**P2 macht aus einer Lesart eine Regel.** ADR-0063 hält unter „Beim Eintrag festgelegt“ fest, was das Modell tut, und sagt zweimal dazu „kein Satz sagt das“. Die Sätze S2a bis S2c nehmen diese Worte. Dort steht auch: „So folgt aus einem Befund kein zweiter in einer anderen Zeile“. Das stimmt für Befunde, die aus einem anderen folgen. Es heißt nicht, dass eine falsche Zahl im Text immer nur eine Meldung gibt (Beispiel P2-g).

**P2 und die Reinheit gehen verschieden vor.** Die Typen melden je Code und Zeile einmal, die Reinheit meldet jede Stelle: „Liegt eine Stelle in einer anderen, bekommt jede ihren Befund“ ([[PURE-09]]). Beides ist entschieden, und beides bleibt.

**P5 widerspricht einem Satz im Kapitel, keiner Regel.** [[54-types]] sagt: „Auch die Teile einer Form, die falsch geschrieben ist, bekommen ihre Typen“, mit einem Beispiel am `if`. Bei fast allen anderen Formen tut das Modell das nicht. Unter der Empfehlung fällt der Satz weg, und das Beispiel verliert einen von zwei Befunden.

## Die neun Punkte

### P1 Fehler und Halt im selben Programm (Karte)

> Ein Programm hat an einer Stelle einen Fehler, und an einer anderen kennt das Modell die Antwort nicht. Bekommt es den Fehler?

**Woher.** Das Modell kennt drei Urteile: „Befund, kein Befund und "nicht bestimmt"“ ([[00-foundations]]). Was gilt, wenn zwei davon zutreffen, sagt kein Satz. Für das Lesen ist es geklärt: „Ein Fehler beim Lesen kommt vor allem, was der Prüfer danach mit den Bäumen tut, auch vor einem Halt an einem Blatt wie `1٫5`.“ (Erklärung zu [[READ-17]]). ADR-0054 beschreibt „nicht bestimmt“ so: „es hält an einem Kasten oder an einer offenen Frage, manchmal nach Befunden“. Im Blindtest betraf das 28 von 318 Programmen.

**Antworten.** A: Der Fehler gilt, auch neben einem Halt. B: Der Halt gilt vor jedem Fehler, das Programm ist „nicht bestimmt“.

P1-a. F01 aus dem Fehlerkorpus. `fill` und `output` kennt das Modell noch nicht ganz und hält daran an:

```
(let [a (+ b 1.0)
      b (* a 0.5)]
  (output main (fill (rel 1.0) a)))
```

A: `E-KAUSAL-01@1`, „Kreis ohne prev oder readback: a -> b -> a“. B: nicht bestimmt; die Engine darf den Kreis nicht melden, auch wenn sie ihn sieht (ADR-0054 Satz 4). Heute: `E-KAUSAL-01@1`.

P1-b. Der Fehler steht vor der offenen Stelle. `punkte` steht für einen Operator, den das Modell nicht kennt:

```
(let [zs (append (range 3) [1])
      xs (punkte 1)
      ys (append xs [1])]
  zs)
```

A: `E-SAMMLUNG-08@1`. B: nicht bestimmt. Heute: `E-SAMMLUNG-08@1`.

P1-c. Dasselbe Programm, nur in anderer Reihenfolge:

```
(let [xs (punkte 1)
      ys (append xs [1])
      zs (append (range 3) [1])]
  zs)
```

A: `E-SAMMLUNG-08@3`. B: nicht bestimmt. Heute: nicht bestimmt. Die Regel [[COLL-65]] hört beim ersten `append` auf, dessen Ziel sie nicht kennt ([[NR-89]]), und sieht den Fehler dahinter nicht. Ob das Programm einen Fehler hat, hängt heute also an der Reihenfolge der Zeilen.

P1-d. Was an der offenen Stelle selbst hängt:

```
(+ (punkte 1) true)
```

A: nicht bestimmt. B: nicht bestimmt. Heute: nicht bestimmt. Was `punkte` liefert, gilt dem Prüfer wie ein Loch, und `true` trifft auf nichts, das feststeht. Ebenso ist es bei einem echten Loch, `(+ _ true)`.

**Was B kostet.** Im Korpus halten 187 von 192 Programmen irgendwo an, meist an der Bibliothek. 91 davon haben daneben einen Fehler und verlören ihn, darunter 46 der 48 Programme im Fehlerkorpus, denen das Modell heute einen Fehler gibt. Von 112 020 kleinen Programmen (jedes zwanzigste) wären es 51 020. Für B spricht: „Nicht bestimmt“ hieße dann immer, dass das Modell zu diesem Programm noch gar nichts sagt.

**Empfehlung: A.**

> S1a: Hat ein Programm einen Fehler, ist es falsch, auch wenn der Prüfer an einer anderen Stelle nicht bestimmt ist.

> S1b: Was an einer Stelle herauskommt, an der der Prüfer nicht bestimmt ist, gilt ihm wie ein Loch.

> S1c: Ist der Prüfer an einer Stelle nicht bestimmt, prüft er jede andere trotzdem.

S1b nimmt, was entschieden ist: „Ein Loch passt an jede Stelle“ ([[TYPE-06]]) und „Wo kein Typ erwartet wird, prüft das Modell nicht weiter, was vom Loch abhängt.“ ([[TYPE-07]]). So kommt kein Fehler, den die Antwort auf die offene Frage wieder aufheben könnte. Beim Schreiben heißt A: Den Kreis siehst du sofort, auch wenn die Engine `fill` noch nicht kann.

**Karte: ja.** Zu entscheiden ist A oder B an F01.

### P2 Was aus einem Fehler folgt

> Ein Fehler kann weitere Stellen unpassend machen. Bekommen sie eigene Meldungen?

**Woher.** ADR-0063, „Beim Eintrag festgelegt“: „Je Code und Zeile meldet der Prüfer der Typen einen Befund ([[54-types]]), auch wo in einer Zeile zwei Fehler gleicher Art stehen; kein Satz sagt das.“ Und: „Passen zwei Typen nicht zueinander, bleibt vom Versuch nichts, und was in beiden offen ist, legt danach nichts anderes mehr fest“, „Ein Name, dessen Gebräuche nicht zueinander passen, behält den Typ der früheren, die passten, und jeder weitere, der nicht passt, bekommt `E-TYP-10`. Ein Name vor seiner Bindung oder auf einem Kreis hat schon seinen Befund ([[LET-03]], [[CYCLE-01]]), und kein Befund der Typen kommt dazu.“

**Antworten.** A: So bleibt es, und ein zweimal gebundener Name kommt dazu. B: Jede Stelle meldet für sich, auch zweimal in einer Zeile, wie bei der Reinheit. C: Nur der erste Fehler des Programms, wie beim Lesen.

P2-a. Zwei Fehler gleicher Art in einer Zeile:

```
(+ (not 1) (not 2))
```

A: `E-TYP-09@1`, einmal; nach der ersten Reparatur kommt der zweite. B: zweimal `E-TYP-09@1`. C: `E-TYP-09@1`. Heute: `E-TYP-09@1`.

P2-b. Dieselben Fehler in zwei Zeilen:

```
(+ (not 1)
   (not 2))
```

A: `E-TYP-09@1, E-TYP-09@2`. B: ebenso. C: `E-TYP-09@1`. Heute: `E-TYP-09@1, E-TYP-09@2`.

P2-c. Ein Name mit unpassenden Gebräuchen:

```
(let [f (fn [x] 1)]
  (+ (f 1)
     (+ (f true)
        (f false))))
```

A: `E-TYP-10@3, E-TYP-10@4`. B: ebenso. C: `E-TYP-10@3`. Heute: `E-TYP-10@3, E-TYP-10@4`.

P2-d. Ein Name vor seiner Bindung, der dazu nicht passt:

```
(let [a b
      b true]
  (+ a 1))
```

A: `E-NAME-01@1`. B: `E-NAME-01@1` und ein Befund der Typen in Zeile 3. C: `E-NAME-01@1`. Heute: `E-NAME-01@1`.

P2-e. Ein Name, zweimal gebunden:

```
(let [a 1
      a true]
  (not a))
```

A: `E-NAME-02@2`. B: `E-NAME-02@2, E-TYP-09@3`. C: `E-NAME-02@2`. Heute: `E-NAME-02@2, E-TYP-09@3`. Das Modell nimmt für `a` die erste Bindung. Ist die erste die falsche, führt die zweite Meldung in die Irre: Nimmt man sie weg, stimmt `(not a)`.

P2-f. Zwei Fehler, die nichts miteinander zu tun haben (Beispiel zu [[FORM-01]]):

```
(+ 1 2)
(let a 1)
```

A: `E-FORM-03@2, E-TYP-08@1`. B: ebenso. C: `E-TYP-08@1`; das entschiedene Beispiel änderte sich. Heute: `E-FORM-03@2, E-TYP-08@1`.

P2-g. Eine falsche Zahl, zwei Zeilen. Die `0` müsste `0.0` heißen:

```
(defop f [(x Float)] -> Float
  (let [y (+ (* (prev y 0) 0.9) x)]
    y))
(f 1.0)
```

A: `E-TYP-09@2, E-TYP-09@3`. B: ebenso. C: `E-TYP-09@2`. Heute: `E-TYP-09@2, E-TYP-09@3`. Die Zelle ist wegen der `0` ein `Int`. Das passt weder zu `0.9` noch zum Ergebnis von `f`. Keiner der zwei Befunde folgt aus dem anderen: Welche Seite falsch ist, weiß der Prüfer nicht.

**Empfehlung: A.** B bringt bei Typen Dopplungen zurück, die ADR-0063 vermeidet, und ändert entschiedene Beispiele wie `(mod 0.5 0.25)` ([[NUM-14]], ein Befund für zwei falsche Argumente). C macht das Aufräumen nach einer größeren Änderung zu einem Fehler nach dem anderen.

> S2a: Passen zwei Typen nicht zueinander, bleibt vom Versuch nichts, und was in beiden offen ist, legt danach nichts anderes mehr fest.

> S2b: Je Code und Zeile meldet der Prüfer der Typen einen Befund, auch wo in einer Zeile zwei Fehler gleicher Art stehen.

> S2c: Ein Name, dessen Gebräuche nicht zueinander passen, behält den Typ der früheren, die passten, und jeder weitere, der nicht passt, bekommt `E-TYP-10`.

> S2d: Ein Name vor seiner Bindung, auf einem Kreis oder mit mehr als einer Bindung im selben `let` hat schon seinen Befund, und kein Befund der Typen kommt dazu.

S2a bis S2c stehen wörtlich in ADR-0063, ohne die Verweise. In S2d ist „oder mit mehr als einer Bindung im selben `let`“ neu.

**Karte: keine.**

### P3 Zwei Codes passen

> Manche Stelle erwartet einen Typ und hat dafür einen eigenen Code. Gilt er auch, wenn der falsche Typ erst weiter innen entsteht?

**Woher.** [[PREV-12]]: „An dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, wird der Typ der Zelle erwartet.“ Der Code ist `E-TYP-05`; die Erklärung nennt ihn für einen Namen. [[LET-12]]: „Hat ein Ausdruck vor dem letzten eines Körpers nicht den Typ `Unit`, ist das ein Fehler.“ Der Code ist `E-TYP-08`. [[62-effects]] zu einem `if` mit verschiedenen Zweigen: „einen zweiten Befund nach [[LET-12]] gibt es dort nicht“.

**Antworten.** A: Es gilt der Code der Stelle, und es zählt der Typ, den der ganze Ausdruck für sich hat. B: Es gilt `E-TYP-09` an dem Teil innen, an dem der Prüfer den Widerspruch zuerst bemerkt. C: Beide Codes.

P3-a. Eine Zahl in eine Zelle für `Bool`, über ein `let`:

```
(prev (let [x 1] x) true)
```

A: `E-TYP-05@1`. B: `E-TYP-09@1`. C: beide. Heute: `E-TYP-09@1`.

P3-b. Dasselbe, nur mit einem Namen für das `let`:

```
(let [w (let [x 1] x)]
  (prev w true))
```

A: `E-TYP-05@2`. B: `E-TYP-05@2`. C: `E-TYP-05@2`. Heute: `E-TYP-05@2`. Heute ändert also ein Name für einen Teil den Code des Fehlers.

P3-c. Ein Ausdruck vor dem letzten:

```
(let [a true] (if a a a) 2)
```

A: `E-TYP-08@1`. B: `E-TYP-09@1`. C: beide. Heute: `E-TYP-09@1`. Mit Zahlen statt Namen, `(let [a true] (if a 1 2) 2)`, gibt auch heute `E-TYP-08@1`.

P3-d. Ein `Int` in eine Zelle für `Float`; das Ergebnis der Zelle passt dann nicht zu `-> Int`:

```
(defop f [(x Int)] -> Int (prev (+ x 1) 0.5))
(f 1)
```

A: `E-TYP-05@1, E-TYP-09@1`. B: `E-TYP-09@1`. C: `E-TYP-05@1, E-TYP-09@1`. Heute: `E-TYP-09@1`.

P3-e. Der Ausdruck passt in sich schon nicht (aus [[62-effects]]):

```
(let [a 1]
  (if true (nothing) 2)
  a)
```

A: `E-TYP-09@2`. B: `E-TYP-09@2`. C: `E-TYP-08@2, E-TYP-09@2`; das Beispiel änderte sich. Heute: `E-TYP-09@2`.

**Empfehlung: A.** Der Code sagt, gegen welche Regel man verstößt: „Die Zelle ist ein `Bool`“ hilft mehr als „`x` ist kein `Bool`“, denn `x` ist richtig. Und derselbe Fehler hat denselben Code, ob ein Teil einen Namen hat oder nicht.

> S3a: Passt der Typ eines Ausdrucks nicht zu dem, den seine Stelle erwartet, hat der Befund den Code dieser Stelle, auch wenn der Typ aus einem Namen oder einem Teil des Ausdrucks kommt.

> S3b: Ein Ausdruck, der schon in sich einen Fehler im Typ hat, passt danach an jede Stelle.

Eine Stelle ohne eigenen Code behält, was heute gilt: `E-TYP-06` und `E-TYP-07` für Sammlung und Element ([[COLL-03]], [[COLL-27]]), sonst `E-TYP-09`. S3b folgt aus S2a und steht als eigener Satz, weil P3-e an ihm hängt.

**Karte: keine.**

### P4 In welcher Zeile

> Was nicht passt, und die Form, in der es steht, können in verschiedenen Zeilen beginnen. Welche nennt der Befund?

**Woher.** Für viele Codes zeigen Beispiele die Zeile, aber fast immer in Programmen, in denen beide Zeilen gleich sind. In Worten steht sie nur an einzelnen Stellen: „Der Befund steht in der Zeile des Backslashs“ (zu [[READ-10]]), `E-NAME-04` „an der Bindung“ ([[LET-10]]), ein Kreis in der Zeile, „der ersten des Kreises“ (ADR-0039), und bei `every-when` „in seinem Körper, in Zeile 2 an der `2`, nicht am `every-when`“ ([[62-effects]]). Von den 84 Stellen im Modell, die einen erwarteten Typ prüfen, nehmen 61 die Zeile der ganzen Form und 23 die eines Teils.

**Antworten.** A: Die Zeile, in der beginnt, was nicht passt. B: Die Zeile, in der die Form beginnt, die den Typ erwartet, etwa der Aufruf. C: Wie heute, je Operator verschieden; dann bräuchte jeder einen eigenen Satz.

P4-a. Ein falsches Argument für `+`:

```
(+ 1
   true)
```

A: `E-TYP-09@2`. B: `E-TYP-09@1`. Heute: `E-TYP-09@1`.

P4-b. Dasselbe für einen eigenen Operator:

```
(defop f [(x Int) (y Int)] -> Int (+ x y))
(f 1
   true)
```

A: `E-TYP-09@3`. B: `E-TYP-09@2`. Heute: `E-TYP-09@3`.

P4-c. Zwei Werte, die nur zueinander nicht passen:

```
(= 1
   true)
```

A: `E-TYP-09@2`, am späteren. B: `E-TYP-09@1`. Heute: `E-TYP-09@1`.

P4-d. Eine Sammlung neben einem Element:

```
(= [1 2]
   1)
```

A: `E-TYP-06@1`, an der Sammlung, denn an ihr hängt der Vorschlag `for-each` ([[COLL-03]]). B: `E-TYP-06@1`. Heute: `E-TYP-06@1`.

P4-e. Die Zweige eines `if`:

```
(if true
  1
  false)
```

A: `E-TYP-09@3`. B: `E-TYP-09@1`. Heute: `E-TYP-09@3`.

P4-f. Das Ergebnis eines Operators kommt aus einem `let`:

```
(defop f [] -> Int
  (let [x 1]
    true))
(f)
```

A: `E-TYP-09@3`, wo der Wert herkommt. B: `E-TYP-09@1`. Heute: `E-TYP-09@2`, am `let`. Steht am Ende statt `true` ein Name, der ein `Bool` ist, gibt auch das Modell heute Zeile 3. Ebenso steht `E-TYP-08` für ein `let` vor dem letzten Ausdruck dann an dessen letztem Ausdruck.

P4-g. Namen, deren Ausdruck in der nächsten Zeile steht:

```
(let [a 1 a
      2]
  a)
```

A: `E-NAME-02@1`. B: `E-NAME-02@1`. Heute: `E-NAME-02@1`. Ebenso `E-KAUSAL-01` und `E-NAME-04`, an der Zeile des Namens.

Für das Lesen (#330) geht es um Fehler über zwei Zeilen. `⏎` heißt hier: neue Zeile.

| Text | A | andere Antwort | heute |
| --- | --- | --- | --- |
| `(` ⏎ `]` | `E-READ-01@2`, an der falschen Klammer | Zeile 1, wo die Klammer aufging | `E-READ-01@2` |
| `(` ⏎ `(` | `E-READ-01@2`, die innerste offene | Zeile 1, die äußerste | `E-READ-01@2` |
| `(` ⏎ `(` ⏎ `)` | `E-READ-01@1`, die einzige, die offen bleibt | Zeile 3, das Ende | `E-READ-01@1` |
| `"a` ⏎ `b` | `E-READ-01@1`, wo der String beginnt | Zeile 2, das Ende | `E-READ-01@1` |
| `"a` ⏎ `b\` | `E-READ-01@1`, wo der String beginnt | Zeile 2, am Backslash | `E-READ-01@1` |

Beim letzten Text nimmt der Backslash kein Zeichen mehr, denn der Text ist zu Ende. Es fehlt das Anführungszeichen. „Der Befund steht in der Zeile des Backslashs“ gilt für eine verbotene Folge, und hier gibt es keine Folge.

**Empfehlung: A.** Man springt in die Zeile und sieht, was zu ändern ist. Beim vergessenen `)` in Zeile 2 von vierzig nennt das Modell die Zeile der Klammer und nicht das Ende des Textes.

> S4a: Wo eine Regel nichts anderes sagt, steht ein Befund in der Zeile, in der beginnt, was falsch ist; bei einer Bindung ist das ihr Name.

> S4b: Passt ein Ausdruck nicht zu dem Typ, den seine Stelle erwartet, ist er falsch und nicht die Form, in der er steht.

> S4c: Passen zwei Ausdrücke nur zueinander nicht, ist der spätere falsch, bei `E-TYP-06` die Sammlung.

> S4d: Kommt der Wert eines Ausdrucks aus seinem Körper, wie bei `let` und `do`, ist der letzte Ausdruck des Körpers falsch.

> S4e: Ein Fehler beim Lesen steht in der Zeile des Zeichens, an dem das Lesen ihn findet.

> S4f: Was am Ende des Textes noch offen ist, steht in der Zeile, in der es beginnt, bei mehreren Klammern die innerste.

Ein `if` ist unter S4d kein Körper: Passt sein Typ als Ganzes nicht, steht der Befund am `if`. Bei P3-c in vier Zeilen wäre das eine Meldung am `if` statt heute zwei, eine je Zweig. `reset-when` und `every-when` haben einen Körper wie `let`.

**Karte: keine.**

### P5 Fehler in einer falsch geschriebenen Form

> Eine Form ist nicht so geschrieben, wie sie muss. Prüft der Prüfer, was in ihr steht?

**Woher.** [[FORM-01]]: „Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler.“ [[ISLAND-09]] zeigt an `(defisland a)`, dass der Name trotzdem gilt: „Auch so ist `a` eine Island des Programms.“ [[54-types]] sagt: „Auch die Teile einer Form, die falsch geschrieben ist, bekommen ihre Typen“, mit einem Beispiel am `if`; ebenso liest es dort die Zahl in `every` und `pulse-every`, wo sie falsch ist.

**Antworten.** A: Nichts darin wird geprüft, aber der Name einer Definition gilt. B: Was darin ein Ausdruck ist, wird geprüft.

| Programm | A | B | heute |
| --- | --- | --- | --- |
| `(if (+ true 1) 2)` | `E-FORM-02@1` | `E-FORM-02@1, E-TYP-09@1` | `E-FORM-02@1, E-TYP-09@1` |
| `(let a (+ true 1))` | `E-FORM-03@1` | `E-FORM-03@1, E-TYP-09@1` | `E-FORM-03@1` |
| `(prev (+ true 1))` | `E-ZUSTAND-02@1` | `E-ZUSTAND-02@1, E-TYP-09@1` | `E-ZUSTAND-02@1` |
| `(+ (if true) 1)` | `E-FORM-02@1` | `E-FORM-02@1` | `E-FORM-02@1` |

P5-a. Der Name einer falsch geschriebenen Island (aus dem Blindtest). Die `60.5` ist falsch, und `a` heißt schon das Control:

```
(Control a :default 0.0)
(defisland a :tick 60.5 :out [(n Int :init 0)] (send 1 -> n))
(control a)
```

A: `E-FORM-03@2, E-NAME-02@2`. B: ebenso. Heute: `E-FORM-03@2`; mit `:tick 60` meldet das Modell `E-NAME-02@2` ([[MOD-15]]).

P5-b. Ein Operator, einmal falsch und einmal richtig geschrieben:

```
(defop f [x] -> Int 1)
(defop f [(x Int)] -> Int 2)
(f 1)
```

A: `E-FORM-03@1, E-NAME-02@2`. B: ebenso. Heute: `E-FORM-03@1`.

**Für B** spricht: Der Fehler in `(+ true 1)` ist echt, und man sähe beide auf einmal. **Dagegen** spricht, dass der Prüfer in einer falschen Form raten müsste, was die Teile sind: In `(let [a 1 b] (+ b 1))` fehlt der Ausdruck für `b`, und jede Meldung über `b` verschwindet mit der Reparatur. Eine Regel, die je Form aufzählt, welche Teile sicher sind, wäre länger als der Nutzen.

**Empfehlung: A.**

> S5a: Ist eine Form nicht so geschrieben, wie ihre Regel es verlangt, prüft der Prüfer nichts, was in ihr steht.

> S5b: Der Name, den eine falsch geschriebene Definition oder Deklaration nennt, ist trotzdem vergeben.

> S5c: Eine falsch geschriebene Form und jeder Gebrauch ihres Namens gelten dem Prüfer wie ein Loch.

Ein Aufruf mit zu vielen oder zu wenigen Argumenten (`E-AUFRUF-01`) ist keine falsch geschriebene Form: Seine Argumente prüft der Prüfer weiter, wie im Beispiel `(entered? (+ 1 true))` in [[54-types]]. Bei `prev` ohne Startwert fällt unter A auch die Warnung `W-ZUSTAND-03` weg.

Der Preis: Ein Tippfehler im Kopf einer Island verdeckt die Fehler in ihrem Körper, bis er behoben ist. So ist es schon heute.

**Karte: keine.**

### P6 Kreis oder Vorwärtsverweis

> [[CYCLE-01]] spricht vom „Graph“. Was hängt darin woran, und wie viele Kreise sind es?

**Woher.** [[CYCLE-01]]: „Ein Kreis im Graph muss durch ein `prev` oder ein `readback` laufen.“ [[CYCLE-02]]: „Liegt ein Vorwärtsverweis auf einem Kreis, meldet der Prüfer den Kreis und nicht den Vorwärtsverweis.“ [[LET-06]]: „Ein Name, der im selben `let` erst später kommt, verdeckt den äußeren noch nicht.“ ADR-0039: „die Wege eines Kreises trennt das Modell nicht“.

**Antworten.** A: Eine Bindung hängt an den Namen in ihrem eigenen Ausdruck, und eine innere Bindung steht für sich. B: Eine Bindung hängt an jedem Namen in ihrem Ausdruck, auch in inneren Bindungen.

| | Programm | A | B | heute |
| --- | --- | --- | --- | --- |
| a | `(let [a (let [b a] b)] a)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |
| b | `(let [a (let [b a] 1)] a)` | `E-NAME-01@1` | `E-KAUSAL-01@1` | `E-NAME-01@1` |
| c | `(let [x 1 y (let [x y] 1)] 1)` | `E-NAME-01@1` | `E-KAUSAL-01@1` | `E-NAME-01@1` |
| d | `(let [x (let [x x] 1)] 1)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |
| e | `(let [a (+ b c) b a c a] 1)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |
| f | `(let [f (fn [x] (f x))] 1)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |

In b läuft kein Wert im Kreis: `a` ist 1, und niemand braucht `b`. Falsch ist nur, dass `b` ein `a` liest, das es noch nicht gibt.

P6-a. Ein Verweis von einem Kreis auf einen anderen, der später kommt:

```
(let [a (+ a c)
      c (+ c 1)]
  a)
```

A: `E-KAUSAL-01@1, E-KAUSAL-01@2, E-NAME-01@1`. B: ebenso. Heute: `E-KAUSAL-01@1, E-KAUSAL-01@2`. Der Verweis von `a` auf `c` liegt auf keinem Kreis, denn `c` braucht `a` nicht. [[CYCLE-02]] nimmt ihn nicht aus, und mit `c 1` meldet ihn auch das Modell. Das ist ein Fehler des Modells.

P6-b. Ein Name, der innen und außen erst später kommt:

```
(let [y (let [x (+ x 1)] x)
      x 5]
  y)
```

A: `E-KAUSAL-01@1`, `x` meint das innere. Meinte es das äußere, wäre es `E-NAME-01@1`. Heute: `E-KAUSAL-01@1`. In einem `prev` ist so ein Name schon entschieden mehrdeutig, `E-NAME-03` ([[LET-04]]); hier ist das Programm ohnehin falsch, und der nächste Name liegt am nächsten. Steht `x 5` vor `y`, gibt das Programm 6.

**Empfehlung: A.** So nennt der Prüfer einen Kreis nur, wo wirklich ein Wert in sich zurückläuft und ein `prev` helfen kann.

> S6a: Im Graph hängt eine Bindung an jeder Bindung, deren Name in ihrem Ausdruck steht; steht er dort in einer inneren Bindung, hängt diese daran.

> S6b: Außerhalb von `prev` und `readback` meint ein Name, von dem an seiner Stelle noch keine Bindung sichtbar ist, die im innersten `let`, das ihn bindet.

> S6c: Bindungen, die einander brauchen, sind zusammen ein Kreis, und jeder Kreis bekommt einen Befund, in der Zeile seiner ersten Bindung.

> S6d: Ein Vorwärtsverweis liegt nur dann auf einem Kreis, wenn seine beiden Bindungen zum selben Kreis gehören.

**Karte: keine.**

### P7 Ein Name mehr als zweimal gebunden

> [[LET-02]] sagt: „Jeder Name wird in einem `let` genau einmal gebunden.“ Wie viele Befunde geben drei Bindungen?

```
(let [a 1 a 2 a 3] a)
```

A, jede nach der ersten: `E-NAME-02@1, E-NAME-02@1`. B, einer je Name: `E-NAME-02@1`. Heute: `E-NAME-02@1, E-NAME-02@1`.

**Empfehlung: A.** Zwei Bindungen müssen weg oder anders heißen, und in drei Zeilen geschrieben zeigen die zwei Befunde auf beide.

> S7: Jede Bindung eines Namens nach der ersten im selben `let` ist `E-NAME-02`.

**Karte: keine.**

### P8 `:max 4.5` in einem GPU-Körper

> Die Grenze steht als Zahl im Text, ist aber kein `Int`. Ist das ein Fehler oder zwei?

**Woher.** [[GPU-43]] verlangt „eine Zahl im Text als Schrittzahl oder als `:max`“, sonst ist es `E-SCHLEIFE-02`. Dass `:max` ein `Int` ist, steht als Lesart bei [[GPU-44]], mit `(range 2 :max 4.0)` als `E-TYP-09`.

```
(let [n 2]
  (generate (rel 1.0) (fn [p] (iterate p.uv.x n (fn [x i] (* x 0.5)) :max 4.5))))
```

A: `E-TYP-09@2`. B: `E-SCHLEIFE-02@2, E-TYP-09@2`. Heute: `E-SCHLEIFE-02@2, E-TYP-09@2` (Gerät 2x1).

**Empfehlung: A.** `4.5` ist eine Zahl im Text. „Eine Schleife braucht eine Zahl im Text als Grenze“ ist hier die falsche Hilfe.

> S8: Auch eine Zahl mit Punkt ist eine Zahl im Text ([[GPU-43]]); dass sie kein `Int` ist, meldet allein `E-TYP-09`.

**Karte: keine.**

### P9 Werkzeug: ein Beispiel mit Fehler und Halt

> „Wo ein Programm einen Befund hat und das Modell zugleich anhält, steht es als Python-Sitzung, denn ein Beispiel mit beidem kennt das Werkzeug nicht.“ (ADR-0040)

Die Beispiele zu S1a bis S1c wären lauter solche Programme. In einer Python-Sitzung sieht sie der Vergleich mit der Engine nicht, denn er liest nur die Blöcke `fuga`.

**Empfehlung:** Ein Block darf `finding=` und `open=` zugleich tragen. Er verlangt dann genau diese Befunde und einen Halt an dieser Frage oder diesem Kasten. Das ist eine Änderung am Prüfwerkzeug: Sie kommt als eigene Entscheidung, `area: tooling`, voraussichtlich ADR-0110, im selben Pull Request, mit einem Defekt in `model/selftest.py`, den sie melden muss (AGENTS.md Regel 18). **Gegenposition:** Es bleibt bei der Python-Sitzung; dann prüft die Engine S1a bis S1c nur an den kleinen Programmen und am Korpus.

> S9: Ein Beispiel darf `finding=` und `open=` zugleich nennen; dann hat das Programm genau diese Befunde, und das Modell hält zugleich an dieser Frage oder diesem Kasten an.

**Karte: keine.**

## Was der Bau ändert

- Neu: die Entscheidung `docs/decisions/ADR-0109.md` mit den Sätzen S1a bis S8, jeder Punkt einzeln (ADR-0047 Satz 4), gesiegelt zuletzt, und ADR-0110 für S9.
- Neue Regeln, je ein Satz: S1a bis S1c, S4a und S5a bis S5c in einem neuen Kapitel `92-findings` (Vorsatz `FIND`); S2a bis S2c, S3a, S3b und S4b bis S4d in [[54-types]]; S2d, S6a bis S6d und S7 in [[30-names]]; S4e und S4f in [[10-reading]]; S8 in [[66-gpu]].
- Code im Modell: Eine Regel, die an einer Stelle anhält, geht zur nächsten weiter. Im Korpus, in den Beispielen und in der Stichprobe hielten 13 Regeln auf diese Weise an, am häufigsten [[COLL-57]] und [[COLL-65]]. Die Zeile eines Typfehlers kommt vom Ausdruck, der nicht passt. Der Code kommt von der Stelle. `if`, `every` und `pulse-every` lassen ihre Teile liegen, wenn sie falsch geschrieben sind.
- Beispiele im Vault, die sich ändern, soweit ich sie gefunden habe: `(if (+ 1 true)` ⏎ `1)` in [[54-types]] verliert `E-TYP-09` (P5), und die Python-Sitzung daneben zu `(every (+ 1 true) 1)` und `(pulse-every (+ 1 true))` ändert sich ebenso. Beides steht im Kapitel, nicht in einer Regel. Für P2, P3, P4, P6 und P8 habe ich unter 3835 Programmen in Beispielen keines gefunden, dessen Ergebnis sich ändert.
- S4a gilt für jeden Code. Geprüft habe ich ihn an Typen, Namen, Kreisen und am Lesen. Zeigt der Bau ein entschiedenes Beispiel mit einer anderen Zeile, bleibt das Beispiel, und seine Regel sagt die Zeile selbst.
- Wie viele Urteile der kleinen Programme sich ändern, zählt der Bau. `risk` gibt Klasse C.
- Kein Text einer versiegelten Entscheidung ändert sich.

## Nicht in diesem Paket

| Was | worum es geht | wie weiter |
| --- | --- | --- |
| Reihenfolge der Meldungen | Das Modell ordnet nach Zeile und Code; der Vergleich mit der Engine sieht darauf nicht | Sache des Editors, sobald es einen gibt |
| Wortlaut der Meldung | Bei `(let [a (+ b c) b a c a] 1)` nennt das Modell „a -> b -> c -> a“, und diesen Weg gibt es nicht | ein kleiner Fehler im Modell, kein Urteil hängt daran |
| Ein Tippfehler im Namen | [[SZ-06]] verspricht: Tippfehler `mite`, „der Fehler steht im Editor“. Heute hält das Modell an, denn ein unbekannter Name könnte zur Bibliothek gehören | löst sich, wenn die Bibliothek feststeht; P1 hilft hier nicht |
| Welcher Code für ein Raster an falscher Stelle | das Paket „Rechnen mit Bildern“, das daneben vorbereitet wird | dort; was gilt, wenn daneben noch etwas falsch ist, sagt P1 |
| Halte bei Rastern und GPU, veraltete Prosa, der Typ eines Startwerts | Abschnitte 3 und 4 des Blindtests | nicht hier |

## Belege

- `python model/spec.py check --no-drivers` auf `main` bei 7563afa: `Result: ok`.
- „Heute“: jedes Programm einzeln mit dem Prüfer des Modells auf `main` bei 7563afa, P8 mit einem Gerät von 2x1.
- Der Korpus: 192 Programme, wie der Treiber des Korpus sie liest. 91 haben einen Fehler und einen Halt, 2 nur einen Fehler, 96 nur einen Halt, 3 keines von beidem. Im Fehlerkorpus (89 Programme in `korpus/fehler/` und `probe/v2/neu/fehler/`) sind es 46, 2, 40 und 1.
- Kleine Programme: jedes zwanzigste, zusammen 112 020. 51 020 haben einen Fehler und einen Halt, 28 552 nur einen Fehler, 30 872 nur einen Halt, 1576 keines von beidem.
- Beispiele: 3835 verschiedene Programme in Blöcken `fuga`. Fünf davon haben eine falsch geschriebene Form und noch einen Befund; bei vier steht der zweite neben der Form und bleibt.
- Die Stellen, die einen erwarteten Typ prüfen: die Aufrufe von `expect` in den Notizen, 61 mit der Zeile der ganzen Form und 23 mit einer anderen.
- Der Blindtest: https://claude.ai/artifact/XR3JiXMVvFH6LWz9Gm1x54. Seine Aussage, an [[PURE-58]] gebe das Modell weniger Befunde, als der Text verlangt, stimmt so nicht: Auch ohne den Typfehler meldet das Modell dort nichts, weil es `OscRoutes` nicht kennt.

## Was danach passiert

Zu P1 kommt eine Karte, wenn du so weit bist. Willst du zu einem anderen Punkt eine Karte oder eine andere Antwort, sag welche; das kommt dann als Nachtrag ans Ende. Gebaut wird erst auf dein Wort: Dann kommen in diesen Pull Request die Entscheidungen, die Regeln mit ihren Beispielen und der Code, eine Durchsicht mit frischem Kontext liest alles, und ich nenne ihn dir für „merge PR“ mit seiner Nummer.
