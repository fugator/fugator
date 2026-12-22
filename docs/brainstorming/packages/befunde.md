# Befunde bei mehreren Fehlern: Fragen zum Entscheiden

Paket Befunde, [Issue #360](https://github.com/fugator/fugator/issues/360). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 7563afa. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Ein Programm mit mehr als einem Fehler ist beim Live-Coding der Normalfall. Welche Meldungen es dann bekommt, mit welchem Code und in welcher Zeile, sagt heute an vielen Stellen nur der Code des Modells. Die Engine darf daraus nichts ableiten (ADR-0054 Satz 5) und hält dort an.
2. Mein Maß für jede Empfehlung: **eine Meldung je Fehler, in der Zeile, in der man repariert, und keine Meldung, die mit der Reparatur eines anderen Fehlers von selbst verschwindet.**
3. **Eine Karte:** Gilt ein Fehler auch dann, wenn das Modell an einer anderen Stelle des Programms anhält? Ich empfehle ja. Entschiedener Text geht schon in diese Richtung. Ohne den Satz verlören 91 von 192 Programmen des Korpus ihre Fehlermeldung, solange der Spezifikation Teile fehlen.
4. Die acht übrigen Punkte bekommen keine Karte: Das Programm hat unter jeder Antwort einen Fehler, nur Code, Zeile oder Zahl der Meldungen sind anders ([[ADR-0079]] Satz 1). Bei den Hinweisen bleiben unter jeder Antwort die Werte gleich. Willst du zu einem doch eine Karte, bekommt er eine (Satz 5).
5. Meist empfehle ich als Satz, was das Modell heute tut. Wo sich etwas ändert, ist es heute uneinheitlich: Zum Beispiel steht der Fehler eines falschen Arguments bei einem eigenen `defop` in der Zeile des Arguments, bei `+` in der Zeile des Aufrufs.
6. An einer Stelle geht die Empfehlung weiter als das Modell: Ein leeres `(list)`, das nur ein unbekannter Operator benutzt, bekommt keinen Fehler mehr, denn der Operator könnte sagen, was hineingehört (P1-f).
7. Beim Prüfen fiel ein Fehler des Modells auf: Führt ein Verweis von einem Kreis zu einem anderen, der später kommt, fehlt `E-NAME-01`, obwohl [[CYCLE-02]] ihn verlangt. Der Bau repariert das.

## Die neun auf einen Blick

| | Frage | Empfehlung | heute |
| --- | --- | --- | --- |
| P1 | Fehler und Halt im selben Programm | der Fehler gilt, und ein Halt nimmt anderen Stellen nichts | gilt, aber manche Regel hört beim ersten Halt auf |
| P2 | Was aus einem Fehler folgt | keine Folgemeldung; bei Typen je Code und Zeile eine Meldung | fast ebenso |
| P3 | Zwei Codes passen | der Code der Stelle, die den Typ erwartet | hängt davon ab, wie der Ausdruck geschrieben ist |
| P4 | In welcher Zeile | wo das beginnt, was nicht passt; beim Aufruf also am Argument | mal Argument, mal Aufruf |
| P5 | Fehler in einer falsch geschriebenen Form | werden gemeldet, außer in einer Form, die Namen bindet | je Form verschieden |
| P6 | Kreis oder Vorwärtsverweis | wie das Modell, mit der Reparatur aus „Kurz“ 7 | nur im Code |
| P7 | Ein Name dreimal gebunden | jede Bindung nach der ersten ist `E-NAME-02` | ebenso |
| P8 | `:max 4.5` auf der GPU | nur `E-TYP-09` | `E-TYP-09` und `E-SCHLEIFE-02` |
| P9 | Werkzeug: ein Beispiel mit Fehler und Halt | `finding=` und `open=` in einem Block | das Werkzeug stürzt ab |

## Worum es geht

**Umfang.** Johannes hat es am 22.12.2026 um 14:34 UTC so gewollt: „Alles drei“ auf den Vorschlag des Koordinators, unter anderem „Meldungen bei mehreren Fehlern vorbereiten“. Anlass ist der Blindtest des Regeltexts vom selben Tag: Von 318 Programmen, deren Ergebnis Leser ohne den Code des Modells vorhersagten, wichen 15 ab, 12 davon wegen einer Lücke im Text, und die meisten dieser Lücken liegen hier. Das Paket beantwortet auch die Issues [#330](https://github.com/fugator/fugator/issues/330) (Zeile eines Lesefehlers), [#342](https://github.com/fugator/fugator/issues/342) (Zahl und Zeile der Typfehler) und [#357](https://github.com/fugator/fugator/issues/357) (Kreise, Vorwärtsverweise, Befunde an Namen). Von [#362](https://github.com/fugator/fugator/issues/362) (`prev` und `if`) beantwortet es die Punkte 2, 3, 6 und 7, dazu Punkt 4 (Zahl der Hinweise) und Punkt 5 (Zeile); Punkt 1, der Typ eines Startwerts, gehört nicht hierher. Von [#373](https://github.com/fugator/fugator/issues/373) (`reset-when`, `every-when`, `every`) beantwortet es die Punkte 2 bis 5; Punkt 1, dass ihre Bedingung ein `Bool` ist, gehört in deren Kapitel.

**Was die Engine davon hat.** „Meldet das Modell einen Fehler, meldet die Engine dieselben Befunde und gibt keinen Wert und keine Wirkung.“ (ADR-0054 Satz 3). Der Vergleich prüft Code und Zeile jedes Befunds; die Reihenfolge und den Wortlaut der Meldung prüft er nicht. Mit dem Paket können Gründe wegfallen, aus denen sie heute anhält: `line of a reading error` auf `main` und in den offenen Zweigen der Engine `number of findings`, `line of a finding`, `code of a finding`, `circle or forward reference` und `findings on names`.

**Stand.** „Heute“ heißt: das Urteil des Modells auf `main` bei 7563afa. Was unter einer Antwort herauskäme, habe ich von Hand aus ihrem Satz gerechnet; Code dafür gibt es noch nicht.

**So liest du es.** `E-TYP-09@2` heißt wie in den Beispielen des Vaults: der Befund `E-TYP-09` in Zeile 2. Die Zeilen zählen im gezeigten Programm. Warnungen und Hinweise lasse ich weg, außer in P2-j, P2-k, P4-h und P4-i, wo es um sie geht. A ist immer die Empfehlung. Die Sätze, die Regeln würden, heißen S1a, S1b und so weiter; ihre Nummern vergibt der Bau. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle.

**Karten.** Welche Punkte eine Karte bekommen, sagt [[ADR-0079]]: nur, wenn man die Antwort beim Schreiben oder auf der Bühne spürt.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Kein Satz hängt an Zeit oder Zufall, und S1b nimmt den Befunden sogar eine Abhängigkeit von der Reihenfolge im Text. Die Gesetze [[ZS-20]] bis [[ZS-23]] verlangen „dieselben Werte und Fehler“ für `p` und eine Fassung mit etwas darum herum; ihr Treiber vergleicht die Codes ohne Zeile und Zahl, also berühren P2, P4 und P7 sie nicht. Keine der Fassungen setzt `p` an eine Stelle mit eigenem Code (P3), macht aus einer richtig geschriebenen Form eine falsche (P5) oder schließt einen Kreis (P6). [[ZS-24]] spricht nur von Programmen, die Werte geben. Die Treiber laufen beim Bau. [[ZS-25]] und die Zusagen zum Swap, [[ZS-26]] bis [[ZS-30]], handeln von Läufen, und ein Programm mit einem Fehler läuft nicht.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| P1 | **Wurzel** | **ja** | F01 aus dem Korpus bekommt unter A seinen Fehler und unter B keinen (Satz 1) |
| P2 | Wurzel | keine | unter jeder Antwort hat das Programm einen Fehler, nur die Zahl der Meldungen ist anders |
| P3 | Wurzel | keine | nur der Code ist anders |
| P4 | Wurzel, mit einem Konflikt (siehe „Wurzeln und Konflikte“) | keine | nur die Zeile ist anders |
| P5 | kleine Frage | keine | die Form ist unter jeder Antwort ein Fehler |
| P6 | kleine Frage, mit einem Fehler des Modells gegen [[CYCLE-02]] | keine | nur Code und Zahl sind anders |
| P7 | kleine Frage | keine | nur die Zahl ist anders |
| P8 | Lesart von [[GPU-43]] | keine | nur die Zahl ist anders |
| P9 | Werkzeug | keine | keine Frage der Sprache |

## Wurzeln und Konflikte

**P1: Antwort B stünde gegen entschiedenen Text.** ADR-0010 Satz 1 endet: „Was außerhalb steht, prüft er weiter.“ Und nach [[ADR-0037]] Satz 4 „bekommt“ eine Datei des Korpus, für die Fehler eingetragen sind, „als Fehler genau die Paare aus Code und Zeile, die diese Einträge zusammen nennen“. `korpus/fehler/F12-kreis-ueber-operator.fuga` ist so eingetragen und hält zugleich an der Bibliothek an. Unter B fielen solche Einträge weg. Einen Satz, der es für jedes Programm sagt, gibt es aber nicht.

**P1 trägt alles andere.** Gilt der Halt vor dem Fehler, zählen P2 bis P8 nur in Programmen, die nirgends anhalten.

**P2 macht aus einer Lesart eine Regel.** ADR-0063 hält unter „Beim Eintrag festgelegt“ fest, was das Modell tut, und sagt zweimal dazu, dass kein Satz es sagt. Dort steht auch: „So folgt aus einem Befund kein zweiter in einer anderen Zeile“. Das stimmt für Befunde, die aus einem anderen folgen. Es heißt nicht, dass eine falsche Zahl im Text immer nur eine Meldung gibt (Beispiel P2-g).

**P2 und die Reinheit gehen verschieden vor.** Die Typen melden je Code und Zeile einmal, die Reinheit meldet jede Stelle: „Liegt eine Stelle in einer anderen, bekommt jede ihren Befund“ ([[PURE-09]]). Beides ist entschieden, und beides bleibt.

**P4 führt aus, was ADR-0063 sagt, und das Modell weicht davon ab.** Dort steht unter T1, „wo ein Fehler der Typen steht: in der Zeile der Stelle, an der der Typ nicht passt“. Die Empfehlung folgt dem auch dort, wo das Modell heute die Zeile des Aufrufs nimmt. Drei Texte ändern sich dadurch:

- Ein Eintrag unter `expects` an ADR-0063: `korpus/18-klang.fuga E-TYP-07@63`. Der Aufruf von `append` beginnt in Zeile 63, das falsche Argument `(Voice …)` in Zeile 64. Es wird `@64`. Der Eintrag steht außerhalb des Siegels, und dein Merge entscheidet ihn ([[ADR-0037]]).
- Ein Beispiel in [[54-types]]: `(let [c (prev c` ⏎ `[])]` ⏎ `(count c))` gibt `E-TYP-01@1`, „am `prev`“. Falsch ist der Startwert `[]`. Es wird `@2`.
- Die Erklärung in [[54-types]], `E-TYP-06` stehe „in der Zeile des Operators“, wird falsch; das Beispiel dazu bleibt.

## Die neun Punkte

### P1 Fehler und Halt im selben Programm (Karte)

> Ein Programm hat an einer Stelle einen Fehler, und an einer anderen kennt das Modell die Antwort nicht. Bekommt es den Fehler?

**Woher.** Das Modell kennt drei Urteile: „Befund, kein Befund und "nicht bestimmt"“ ([[00-foundations]]). Was gilt, wenn zwei davon zutreffen, sagt kein Satz für jedes Programm. Drei entschiedene Texte sagen es für Teile:

- ADR-0010 Satz 1: „Unter einer Form, die das Modell nicht kennt, urteilt es nicht. Der Prüfer liest dort nichts und sagt "nicht bestimmt" mit dem fehlenden Teil, auch in einem Zweig, der nie läuft. Was außerhalb steht, prüft er weiter.“
- [[ADR-0037]] Satz 4 für die eingetragenen Dateien des Korpus (oben).
- Zu [[READ-17]]: „Ein Fehler beim Lesen kommt vor allem, was der Prüfer danach mit den Bäumen tut, auch vor einem Halt an einem Blatt wie `1٫5`.“

Im Blindtest fehlte der Satz bei 28 von 318 Programmen.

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

P1-d. Was unter der unbekannten Form steht, liest der Prüfer nicht (ADR-0010):

```
(let [a (punkte a (+ 1 true))]
  a)
```

A: nicht bestimmt, kein Kreis und kein Typfehler. B: nicht bestimmt. Heute: nicht bestimmt.

P1-e. Was aus ihr herauskommt, passt an jede Stelle. Hier erwartet `f` an der zweiten Stelle trotzdem ein `Int`:

```
(defop f [(x Int) (y Int)] -> Int x)
(f (punkte 1) true)
```

A: `E-TYP-09@2`. B: nicht bestimmt. Heute: `E-TYP-09@2`. In `(+ (punkte 1) true)` dagegen erwartet niemand etwas Festes, und es bleibt unter jeder Antwort bei „nicht bestimmt“, wie bei `(+ _ true)`.

P1-f. Was in sie hineingeht:

```
(let [xs (list)]
  (punkte xs))
```

A: nicht bestimmt. B: nicht bestimmt. Heute: `E-TYP-01@1`, „nichts legt den Typ fest“. Nimmt `punkte` eine `(List Float)`, ist das Programm richtig, so wie `(count (append xs [0.5]))` es heute ist. Dasselbe gilt für eine große Zahl: `(let [n 2147483648] (punkte n))` ist heute `E-TYP-09@1`, und mit einem `Float` als Parameter wäre sie erlaubt.

**Was B kostet.** Im Korpus halten 187 von 192 Programmen irgendwo an, meist an der Bibliothek. 91 davon haben daneben einen Fehler und verlören ihn, darunter 46 der 48 Programme im Fehlerkorpus, denen das Modell heute einen Fehler gibt. Von 112 020 kleinen Programmen (jedes zwanzigste) wären es 51 020. Für B spricht: „Nicht bestimmt“ hieße dann immer, dass das Modell zu diesem Programm noch gar nichts sagt.

**Empfehlung: A.** Ein Fehler wird gemeldet, wenn er unter jeder Antwort auf die offene Stelle einer bleibt.

> S1a: Hat ein Programm einen Fehler, ist es falsch, auch wenn der Prüfer an einer anderen Stelle nicht bestimmt ist.

> S1b: Ist der Prüfer an einer Stelle nicht bestimmt, prüft er trotzdem jede andere, die nicht unter einer Form steht, die er nicht kennt.

> S1c: Was an einer Stelle herauskommt, an der der Prüfer nicht bestimmt ist, gilt ihm wie ein Loch.

> S1d: Eine Form, die der Prüfer nicht kennt, kann den Typ eines Namens festlegen, der unter ihr steht; dass sonst nichts ihn festlegt, ist dann kein Fehler.

S1c nimmt, was entschieden ist: „Ein Loch passt an jede Stelle“ ([[TYPE-06]]) und „Wo kein Typ erwartet wird, prüft das Modell nicht weiter, was vom Loch abhängt.“ ([[TYPE-07]]). S1d ist neu und nimmt manchen Programmen einen Fehler, den sie heute haben. F05 aus dem Fehlerkorpus, `(prev strokes (list))`, behält seinen: „Der Startwert allein bestimmt den Typ der Zelle“ ([[PREV-07]]), also kann kein Gebrauch dem leeren `(list)` dort helfen. Beim Schreiben heißt A: Den Kreis siehst du sofort, auch wenn die Engine `fill` noch nicht kann.

**Karte: ja.** Zu entscheiden ist A oder B an F01.

### P2 Was aus einem Fehler folgt

> Ein Fehler kann weitere Stellen unpassend machen. Bekommen sie eigene Meldungen?

**Woher.** ADR-0063, „Beim Eintrag festgelegt“: „Je Code und Zeile meldet der Prüfer der Typen einen Befund ([[54-types]]), auch wo in einer Zeile zwei Fehler gleicher Art stehen; kein Satz sagt das.“ Und: „Passen zwei Typen nicht zueinander, bleibt vom Versuch nichts, und was in beiden offen ist, legt danach nichts anderes mehr fest“, „Ein Name, dessen Gebräuche nicht zueinander passen, behält den Typ der früheren, die passten, und jeder weitere, der nicht passt, bekommt `E-TYP-10`. Ein Name vor seiner Bindung oder auf einem Kreis hat schon seinen Befund ([[LET-03]], [[CYCLE-01]]), und kein Befund der Typen kommt dazu.“ Für doppelte Parameter: „Bei drei gleichen Namen bekommt jeder spätere einen eigenen Befund“ (zu [[FN-07]] und [[DEFOP-10]]).

**Antworten.** A: So bleibt es, und ein zweimal gebundener Name kommt dazu. B: Jede Stelle meldet für sich, auch zweimal in einer Zeile, wie bei der Reinheit. C: Nur der erste Fehler des Programms, wie beim Lesen.

P2-a. Zwei Fehler gleicher Art in einer Zeile:

```
(= (not 1) (not 2))
```

A: `E-TYP-09@1`, einmal; nach der ersten Reparatur kommt der zweite. B: zweimal `E-TYP-09@1`. C: `E-TYP-09@1`. Heute: `E-TYP-09@1`.

P2-b. Dieselben Fehler in zwei Zeilen:

```
(= (not 1)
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

P2-d. Ein Gebrauch vor der Bindung, der dazu nicht passt:

```
(let [a b
      b true]
  (+ a 1))
```

A: `E-NAME-01@1`. B: `E-NAME-01@1` und ein Befund der Typen in Zeile 3. C: `E-NAME-01@1`. Heute: `E-NAME-01@1`. Stünde in Zeile 3 `(+ b 1)`, wäre das unter A und heute dazu `E-TYP-09@3`: Dort ist `b` schon gebunden, und der Fehler bleibt nach der Reparatur.

P2-e. Ein Name, zweimal gebunden:

```
(let [a 1
      a true]
  (not a))
```

A: `E-NAME-02@2`. B: `E-NAME-02@2, E-TYP-09@3`. C: `E-NAME-02@2`. Heute: `E-NAME-02@2, E-TYP-09@3`. Das Modell nimmt für `a` die erste Bindung. Ist die erste die falsche, führt die zweite Meldung in die Irre: Ohne `a 1` stimmt `(not a)`. Dasselbe gilt für zwei gleiche Parameter und zwei gleiche Namen im `for-each`.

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

P2-h. Was in einem Fehler offen bleibt, gibt keinen zweiten (Beispiel aus [[54-types]]). Der `fn` passt nicht, und für sein `v` kommt kein `E-TYP-01` dazu:

```
(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))
(zweimal (fn [v] (if true false
                   (= v true))) 1.0)
```

A: `E-TYP-09@2`. B: ebenso, dazu `E-TYP-01@2`. C: `E-TYP-09@2`. Heute: `E-TYP-09@2`.

P2-i. Zwei Verweise nach vorn in einer Zeile:

```
(let [a (+ b b)
      b 1]
  a)
```

A: `E-NAME-01@1, E-NAME-01@1`. B: ebenso. C: `E-NAME-01@1`. Heute: `E-NAME-01@1, E-NAME-01@1`.

P2-j. Zwei Hinweise in einer Zeile. Beide `every` lesen mit ihrer Bedingung Zustand, den der Cue neu beginnen lässt ([[RESET-05]]):

```
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 5) (every 2 (every 3 t))))
```

A: `W-HINWEIS-13@2, W-HINWEIS-13@2`, einer je `every`. B: ebenso. C: ebenso, denn Hinweise sind keine Fehler. Heute: `W-HINWEIS-13@2`.

P2-k. Zwei verschiedene Startwerte in einer Zeile:

```
(let [x 1] (+ (prev x 0) (+ (prev x 1) (prev x 2))))
```

A: `W-HINWEIS-02@1, W-HINWEIS-02@1`, am zweiten und am dritten `prev`. B, C: ebenso. Heute: `W-HINWEIS-02@1, W-HINWEIS-02@1`. Bei P2-j zählt das Modell also je Zeile, hier je Stelle.

**Empfehlung: A.** B bringt bei Typen Dopplungen zurück, die ADR-0063 vermeidet, und ändert Beispiele wie `(mod 0.5 0.25)` (bei [[NUM-14]], ein Befund für zwei falsche Argumente). C macht das Aufräumen nach einer größeren Änderung zu einem Fehler nach dem anderen.

> S2a: Passen zwei Typen nicht zueinander, bleibt vom Versuch nichts, und was in beiden offen ist, legt danach nichts anderes mehr fest.

> S2b: Je Code und Zeile gibt es höchstens einen Befund der Typen, auch wo in einer Zeile zwei Fehler gleicher Art stehen.

> S2c: Passt ein Gebrauch eines Namens zu dessen Ausdruck, aber nicht zu einem Gebrauch, der im Text davor steht, bekommt er `E-TYP-10`, und der Name behält den Typ der früheren.

> S2d: Ein Gebrauch, der vor der Bindung seines Namens steht, und jeder Gebrauch eines Namens, der auf einem Kreis liegt oder im selben `let`, unter denselben Parametern oder im selben `for-each` zweimal gebunden ist, gilt für die Typen wie ein Loch.

> S2e: `E-FORM-…`, `E-NAME-…`, `E-REIN-…` und `E-MUSTER-01` stehen an jeder Stelle, die falsch ist, auch mehrmals in einer Zeile.

> S2f: `W-ZUSTAND-…` und `W-HINWEIS-…` stehen an jeder Form, zu der sie etwas sagen, je Form einmal und auch mehrmals in einer Zeile.

> S2g: `W-HINWEIS-02` steht an jedem `prev`, dessen Startwert anders geschrieben ist als der des ersten `prev` auf denselben Namen im Text.

- **S2a** steht wörtlich in ADR-0063, ohne den Verweis. S2b und S2c sagen dasselbe wie ADR-0063, nur ohne „der Prüfer der Typen“ und mit der Bedingung, die in [[54-types]] daneben steht.
- **Zu S2b.** Befunde der Typen sind die Codes `E-TYP-…`, `E-AUFRUF-…`, `E-FUNKTION-…`, `E-MUSTER-02`, `E-MUSTER-03`, `E-SAMMLUNG-07`, `E-SPEICHER-01` und `E-ZEICHNEN-01`. Die Liste steht dann bei der Regel.
- **Zu S2c.** „Davor“ ist neu genau: Das Modell nimmt die Reihenfolge, in der es rechnet, und liest Argumente vor dem Kopf eines Aufrufs. In `(let [f (fn [x] 1)]` ⏎ `(f` ⏎ `(count [(f true)])))` steht `E-TYP-10` darum heute in Zeile 2 und nach S2c in Zeile 3.
- **Zu S2d.** Der Kreis steht so in ADR-0063; das Modell weicht ab, wo der Typ trotz des Kreises feststeht: `(let [a (count [a 1])]` ⏎ `(not a))` gibt heute `E-KAUSAL-01@1, E-TYP-09@2`, nach S2d nur den Kreis. Neu ist der zweimal gebundene Name.
- **Zu S2e.** Für `E-REIN-…` sagt [[PURE-09]] es, wo eine Stelle in einer anderen liegt; hier gilt es auch nebeneinander.
- **Zu S2f.** „Je Form einmal“ heißt: Steht ein `every-when` in zwei Resets, kommt der Hinweis einmal, wie im Beispiel in [[63-transitions]].
- **Zu S2g.** [[PREV-04]] sagt „einen Hinweis“ und lässt offen, an welchem Leser. Leerzeichen, Kommas und Kommentare zählen beim Vergleich nicht: `(+ 0 0)` und `(+  0 0)` sind gleich geschrieben.

**Karte: keine.**

### P3 Zwei Codes passen

> Manche Stelle erwartet einen Typ und hat dafür einen eigenen Code. Gilt er auch, wenn der falsche Typ erst weiter innen entsteht?

**Woher.** [[PREV-12]]: „An dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, wird der Typ der Zelle erwartet.“ ADR-0063 dazu: „An einer Zelle heißt der Fehler `E-TYP-05`, auch wo [[NUM-05]] oder [[NUM-06]] ihn begründen, an jeder anderen Stelle `E-TYP-09`“. [[LET-12]]: „Hat ein Ausdruck vor dem letzten eines Körpers nicht den Typ `Unit`, ist das ein Fehler.“ Der Code ist `E-TYP-08`. [[62-effects]] zu einem `if` mit verschiedenen Zweigen: „einen zweiten Befund nach [[LET-12]] gibt es dort nicht“.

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

P3-e. Die Zweige passen schon zueinander nicht (aus [[62-effects]]):

```
(let [a 1]
  (if true (nothing) 2)
  a)
```

A: `E-TYP-09@2`. B: `E-TYP-09@2`. C: `E-TYP-08@2, E-TYP-09@2`; das Beispiel änderte sich. Heute: `E-TYP-09@2`.

P3-f. Dasselbe mit einem anderen ersten Zweig:

```
(let [a 1]
  (if true true 2)
  a)
```

A: `E-TYP-09@2`. B: `E-TYP-09@2`. C: `E-TYP-08@2, E-TYP-09@2`. Heute: `E-TYP-08@2, E-TYP-09@2`. Ob der zweite Befund kommt, hängt heute am ersten Zweig.

**Empfehlung: A.** Der Code sagt, gegen welche Regel man verstößt: „Die Zelle ist ein `Bool`“ hilft mehr als „`x` ist kein `Bool`“, denn `x` ist richtig. Und derselbe Fehler hat denselben Code, ob ein Teil einen Namen hat oder nicht.

> S3a: Passt der Typ eines Ausdrucks nicht zu dem, den seine Stelle erwartet, hat der Befund den Code dieser Stelle, auch wenn der Typ aus einem Namen oder einem Teil des Ausdrucks kommt.

> S3b: Passen die Zweige eines Ausdrucks nicht zueinander, meldet der Prüfer nur das und nicht auch, dass der ganze Ausdruck nicht an seine Stelle passt.

**Was zuerst gilt.** `E-TYP-10` geht vor (S2c): Passt ein Name nur zu einem früheren Gebrauch nicht, nennt die Meldung beide Zeilen, und das hilft mehr als der Code der Stelle. `(let [n 2 a (+ n 0.5) b (prev n 0)] b)` bleibt also `E-TYP-10`. Eine Stelle ohne eigenen Code behält, was heute gilt: `E-TYP-06` und `E-TYP-07` für Sammlung und Element ([[COLL-03]], [[COLL-27]]), sonst `E-TYP-09`. S3b sagt nichts über andere Fehler im Inneren: P2-g behält seine zwei Befunde, und `E-FUNKTION-02` „kommt auch neben einen anderen Fehler“ ([[FN-32]]).

**Karte: keine.**

### P4 In welcher Zeile

> Was nicht passt, und die Form, in der es steht, können in verschiedenen Zeilen beginnen. Welche nennt der Befund?

**Woher.** ADR-0063 sagt es für die Typen in einem Halbsatz, T1: „wo ein Fehler der Typen steht: in der Zeile der Stelle, an der der Typ nicht passt“. Ob „die Stelle“ das Argument oder der Aufruf ist, bleibt offen. Für andere Codes steht die Zeile einzeln: „an der Zeile des späteren Parameters, wie bei [[LET-02]] an der Zeile der späteren Bindung“ (zu [[FN-07]]), „Der Befund steht in der Zeile des Backslashs“ (zu [[READ-10]]), `E-NAME-04` „an der Bindung“ ([[LET-10]]) und „an der Definition“ ([[DEFOP-12]]), ein Kreis in der Zeile, „der ersten des Kreises“ (ADR-0039), und bei `every-when` „in seinem Körper, in Zeile 2 an der `2`, nicht am `every-when`“ ([[62-effects]]). Von den 84 Stellen im Modell, die einen erwarteten Typ prüfen, nehmen 61 die Zeile der ganzen Form und 23 die eines Teils.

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

P4-c, noch einmal. Dasselbe mit Namen:

```
(let [b true
      a 1.5]
  (= a
     b))
```

A: `E-TYP-09@4`. B: `E-TYP-09@3`. Heute: `E-TYP-09@3`. Vertauscht man die zwei Bindungen, nennt das Modell heute Zeile 4, obwohl der Vergleich derselbe ist.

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

A: `E-TYP-09@3`. B: `E-TYP-09@1`. Heute: `E-TYP-09@3`. Mit `[1]` und `1` als Zweigen ist es `E-TYP-07@3`, umgekehrt `E-TYP-06@3`: Der frühere sagt, was erwartet wird.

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

P4-h. Ein Hinweis an einem `prev` über zwei Zeilen ([[PREV-05]]):

```
(prev
  (+ 1 2) 0)
```

A: `W-ZUSTAND-03@1`, am `prev`. B: ebenso. Andere Antwort: Zeile 2, am Ausdruck ohne Namen. Heute: `W-ZUSTAND-03@1`.

P4-i. Ein Hinweis, dessen Grund in einer anderen Zeile steht:

```
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 5)
    (every 2
      t)))
```

A: `W-HINWEIS-13@3`, am `every`, wie [[RESET-05]] es erklärt. B: ebenso. Andere Antwort: Zeile 2, am Reset, der den Schlag verschiebt. Heute: `W-HINWEIS-13@3`.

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

> S4a: Wo eine Regel nichts anderes sagt, steht ein Befund in der Zeile, in der beginnt, was falsch ist; bei einer Bindung, einem Parameter und einem Binder ist das der Name, bei einer Definition und einer Deklaration ihre Klammer.

> S4b: Passt ein Ausdruck nicht zu dem Typ, den seine Stelle erwartet, ist er falsch und nicht die Form, in der er steht.

> S4c: Passen zwei Ausdrücke nur zueinander nicht, etwa zwei Zweige, zwei Elemente einer Liste oder die zwei Seiten von `=`, ist der spätere falsch, in einer Rechnung oder einem Vergleich aber die Sammlung, die neben einem Element steht.

> S4d: Kommt der Wert eines Ausdrucks aus seinem Körper, bei `let`, `do`, `reset-when`, `every-when` und `every`, ist der letzte Ausdruck des Körpers falsch.

> S4e: Ein Fehler beim Lesen steht in der Zeile des Zeichens, an dem das Lesen ihn findet.

> S4f: Was am Ende des Textes noch offen ist, steht in der Zeile, in der es beginnt, bei mehreren Klammern die innerste.

> S4g: Ein Hinweis steht in der Zeile, in der die Form beginnt, zu der er etwas sagt, auch wenn der Grund in einer anderen Zeile steht.

**Zu S4g.** Bei einem Hinweis ist nichts falsch, darum hilft S4a dort nicht. Welche Form es ist, sagt seine Regel: bei `W-ZUSTAND-03` und `W-HINWEIS-02` das `prev`, bei `W-HINWEIS-13` das `every-when` oder `every`, bei `W-HINWEIS-14` das `reset-when`, bei `W-HINWEIS-03` der Aufruf ([[FN-21]]).

**Was S4d nicht trifft.** Ein `if`, ein `match`, ein `when` und ein `for-each` haben keinen Körper in diesem Sinn: Passt ihr Typ als Ganzes nicht, steht der Befund an ihnen. Bei P3-c in vier Zeilen wäre das eine Meldung am `if` statt heute zwei, eine je Zweig. [[FN-32]] sagt die Zeile selbst („in der Zeile seines letzten Ausdrucks“) und bleibt, wie es ist.

**Karte: keine.**

### P5 Fehler in einer falsch geschriebenen Form

> Eine Form ist nicht so geschrieben, wie sie muss. Prüft der Prüfer, was in ihr steht?

**Woher.** [[FORM-01]]: „Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler.“ Zu [[PREV-01]]: „Der Prüfer liest auch, was in einem `prev` steht.“ [[54-types]]: „Auch die Teile einer Form, die falsch geschrieben ist, bekommen ihre Typen“, mit einem Beispiel am `if`. [[ISLAND-09]] zeigt an `(defisland a)`, dass der Name trotzdem gilt: „Auch so ist `a` eine Island des Programms.“ Das Modell hält es je Form anders: Im `if` prüft es alles, im `prev` ohne Startwert und im `reset-when` ohne Körper nur die Namen, im `let` nichts.

**Antworten.** A: Die Ausdrücke in ihr werden geprüft, außer die Form bindet Namen. B: Nichts in ihr wird geprüft. C: Alles in ihr wird geprüft, was ein Ausdruck sein kann.

| Programm | A | B | C | heute |
| --- | --- | --- | --- | --- |
| `(if (+ true 1) 2)` | `E-FORM-02@1, E-TYP-09@1` | `E-FORM-02@1` | wie A | `E-FORM-02@1, E-TYP-09@1` |
| `(prev (+ true 1))` | `E-ZUSTAND-02@1, E-TYP-09@1` | `E-ZUSTAND-02@1` | wie A | `E-ZUSTAND-02@1` |
| `(reset-when (+ true 1))` | `E-FORM-03@1, E-TYP-09@1` | `E-FORM-03@1` | wie A | `E-FORM-03@1` |
| `(every (+ 1 true))` | `E-FORM-03@1, E-TYP-09@1` | `E-FORM-03@1` | wie A | `E-FORM-03@1` |
| `(if 1 2)` | `E-FORM-02@1` | `E-FORM-02@1` | dazu `E-TYP-09@1` an der `1` | `E-FORM-02@1` |
| `(let [a 1 b] (+ b 1))` | `E-FORM-03@1` | `E-FORM-03@1` | wie A, dazu ein Befund an `b` | `E-FORM-03@1` |
| `(let a (+ true 1))` | `E-FORM-03@1` | `E-FORM-03@1` | `E-FORM-03@1, E-TYP-09@1` | `E-FORM-03@1` |
| `(+ (if true) 1)` | `E-FORM-02@1` | `E-FORM-02@1` | `E-FORM-02@1` | `E-FORM-02@1` |

P5-a. Der Name einer falsch geschriebenen Island (aus dem Blindtest). Die `60.5` ist falsch, und `a` heißt schon das Control:

```
(Control a :default 0.0)
(defisland a :tick 60.5 :out [(n Int :init 0)] (send 1 -> n))
(control a)
```

A: `E-FORM-03@2, E-NAME-02@2`. B, C: ebenso. Heute: `E-FORM-03@2`; mit `:tick 60` meldet das Modell `E-NAME-02@2` ([[MOD-15]]).

P5-b. Ein Operator, einmal falsch und einmal richtig geschrieben:

```
(defop f [x] -> Int 1)
(defop f [(x Int)] -> Int 2)
(f 1)
```

A: `E-FORM-03@1, E-NAME-02@2`. B, C: ebenso. Heute: `E-FORM-03@1`.

P5-c. Ein Operator mit dem Namen einer Form, dazu falsch geschrieben:

```
(defop if [x] -> Int 1)
```

A: `E-FORM-03@1, E-NAME-04@1`. B, C: ebenso. Heute: `E-FORM-03@1`. [[LET-10]] verlangt `E-NAME-04`, wo ein Programm „an irgendeiner Stelle“ so einen Namen bindet, „auch als Namen eines `defop`“.

**Empfehlung: A.** Der Fehler in `(+ true 1)` ist echt und bleibt, wenn das `if` repariert ist. Fehlt aber einem `let` ein Ausdruck, weiß der Prüfer nicht, was die Namen in seinem Körper sind, und jede Meldung dort könnte mit der Reparatur verschwinden. A trennt genau das, und es hält sich an die Sätze bei [[PREV-01]] und in [[54-types]]; B stünde gegen beide.

> S5a: Ist eine Form falsch geschrieben, die keine Namen bindet, prüft der Prüfer die Ausdrücke in ihr, jeden für sich.

> S5b: In einer falsch geschriebenen Form, die Namen bindet, prüft der Prüfer nichts.

> S5c: Der Name, den eine falsch geschriebene Definition oder Deklaration nennt, ist trotzdem vergeben.

> S5d: Eine falsch geschriebene Form und jeder Gebrauch des Namens, den sie nennt, gelten dem Prüfer wie ein Loch.

> S5e: Ein `every` hat genau die Schreibweise, die sein Kapitel nennt; alles andere ist `E-FORM-03`.

- **S5e** fehlt heute: [[FORM-01]] spricht von einer „Kernform“, und `every` ist keine ([[LET-11]]). `(every 2)` steht nur als Beispiel in [[44-every-when]]. Für `xfade` und `|>` gibt es so einen Satz schon ([[FADE-22]], [[DEFOP-31]]). „Form“ meint in S5a bis S5d auch diese drei.

- **Namen binden** `let`, `fn`, `for-each`, `match`, `xfade` und jede Definition und Deklaration. Ein Tippfehler im Kopf einer Island verdeckt also die Fehler in ihrem Körper, bis er behoben ist, wie schon heute.
- **Falsch geschrieben** heißt `E-FORM-02`, `E-FORM-03` oder `E-ZUSTAND-02`. Ein `defop` am falschen Ort (`E-FORM-04`) zählt dazu, und in ihm prüft auch das Modell heute nichts. Ein Aufruf mit zu vielen oder zu wenigen Argumenten (`E-AUFRUF-01`) ist richtig geschrieben: Seine Argumente prüft der Prüfer weiter, wie im Beispiel `(entered? (+ 1 true))` in [[54-types]].
- **„Jeden für sich“** heißt: Die Form erwartet von ihren Teilen nichts mehr. `(if 1 2)` meldet nicht dazu, dass `1` keine Bedingung ist, denn vielleicht fehlt gerade die Bedingung.

**Karte: keine.**

### P6 Kreis oder Vorwärtsverweis

> [[CYCLE-01]] spricht vom „Graph“. Was hängt darin woran, und wie viele Kreise sind es?

**Woher.** [[CYCLE-01]]: „Ein Kreis im Graph muss durch ein `prev` oder ein `readback` laufen.“ [[CYCLE-02]]: „Liegt ein Vorwärtsverweis auf einem Kreis, meldet der Prüfer den Kreis und nicht den Vorwärtsverweis.“ [[LET-06]]: „Ein Name, der im selben `let` erst später kommt, verdeckt den äußeren noch nicht.“ ADR-0039: „die Wege eines Kreises trennt das Modell nicht“.

**Antworten.** A: Eine Bindung hängt an dem, worauf ihr eigener Ausdruck verweist, und eine innere Bindung steht für sich. B: Eine Bindung hängt auch an dem, worauf ihre inneren Bindungen verweisen.

| | Programm | A | B | heute |
| --- | --- | --- | --- | --- |
| a | `(let [a (let [b a] b)] a)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |
| b | `(let [a (let [b a] 1)] a)` | `E-NAME-01@1` | `E-KAUSAL-01@1` | `E-NAME-01@1` |
| c | `(let [x 1 y (let [x y] 1)] 1)` | `E-NAME-01@1` | `E-KAUSAL-01@1` | `E-NAME-01@1` |
| d | `(let [x (let [x x] 1)] 1)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |
| e | `(let [a (+ b c) b a c a] 1)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |
| f | `(let [f (fn [x] (f x))] 1)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |
| g | `(let [a (prev (+ a 1) 0)] a)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |
| h | `(let [x (prev x x)] 1)` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` | `E-KAUSAL-01@1` |

In b läuft kein Wert im Kreis: `a` ist 1, und niemand braucht `b`. Falsch ist nur, dass `b` ein `a` liest, das es noch nicht gibt. In g rechnet das `prev` seinen Ausdruck `(+ a 1)` in diesem Tick, und in h braucht der erste Tick den Startwert `x`; nur ein bloßer Name oder Feldpfad an der ersten Stelle blickt zurück ([[LET-03]]).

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

P6-c. Ein Name, der später zweimal kommt:

```
(let [a x
      x a
      x 2]
  a)
```

A: `E-KAUSAL-01@1, E-NAME-02@3`, `x` meint die erste Bindung. B: ebenso. Heute: `E-KAUSAL-01@1, E-NAME-02@3`. Stehen `x 2` und `x a` vertauscht, ist es `E-NAME-01@1, E-NAME-02@3`.

**Empfehlung: A.** So nennt der Prüfer einen Kreis nur, wo wirklich ein Wert in sich zurückläuft und ein `prev` helfen kann.

> S6a: Im Graph hängt eine Bindung an jeder Bindung, auf die ein Name in ihrem Ausdruck verweist, außer an der, auf deren Namen ein `prev` oder `readback` zurückblickt; was in einer inneren Bindung steht, zählt zu dieser.

> S6b: Außerhalb von `prev` und `readback` meint ein Name, von dem an seiner Stelle noch keine Bindung sichtbar ist, die im innersten `let`, das ihn bindet.

> S6c: Bindet ein `let` einen Namen mehr als einmal, meint jeder Gebrauch die erste dieser Bindungen.

> S6d: Bindungen, die einander brauchen, sind zusammen ein Kreis, und jeder Kreis bekommt einen Befund, in der Zeile seiner ersten Bindung.

> S6e: Ein Vorwärtsverweis liegt nur dann auf einem Kreis, wenn die Bindung, in der er steht, und die, auf die er zeigt, zum selben Kreis gehören.

**Karte: keine.**

### P7 Ein Name mehr als zweimal gebunden

> [[LET-02]] sagt: „Jeder Name wird in einem `let` genau einmal gebunden.“ Wie viele Befunde geben drei Bindungen?

```
(let [a 1 a 2 a 3] a)
```

A, jede nach der ersten: `E-NAME-02@1, E-NAME-02@1`. B, einer je Name: `E-NAME-02@1`. Heute: `E-NAME-02@1, E-NAME-02@1`.

**Empfehlung: A.** Für Parameter ist es entschieden: „Bei drei gleichen Namen bekommt jeder spätere einen eigenen Befund“ ([[FN-07]], [[DEFOP-10]]). Zwei Bindungen müssen weg oder anders heißen, und in drei Zeilen geschrieben zeigen die zwei Befunde auf beide.

> S7: Jede Bindung eines Namens nach der ersten im selben `let` ist `E-NAME-02`.

**Karte: keine.**

### P8 `:max 4.5` in einem GPU-Körper

> Die Grenze steht als Zahl im Text, ist aber kein `Int`. Ist das ein Fehler oder zwei?

**Woher.** [[GPU-43]] verlangt „eine Zahl im Text als Schrittzahl oder als `:max`“, sonst ist es `E-SCHLEIFE-02`. Dass `:max` ein `Int` ist, steht als Lesart bei [[GPU-44]], mit `(range 2 :max 4.0)` als `E-TYP-09`. Über Raster verlangt [[GPU-46]] dasselbe mit demselben Code.

```
(let [n 2]
  (generate (rel 1.0) (fn [p] (iterate p.uv.x n (fn [x i] (* x 0.5)) :max 4.5))))
```

A: `E-TYP-09@2`. B: `E-SCHLEIFE-02@2, E-TYP-09@2`. Heute: `E-SCHLEIFE-02@2, E-TYP-09@2` (Gerät 2x1).

**Empfehlung: A.** `4.5` ist eine Zahl im Text. „Eine Schleife braucht eine Zahl im Text als Grenze“ ist hier die falsche Hilfe.

> S8: Auch eine Zahl mit Punkt ist eine Zahl im Text nach [[GPU-43]] und ein Literal nach [[GPU-46]]; dass sie kein `Int` ist, meldet allein `E-TYP-09`.

**Karte: keine.**

### P9 Werkzeug: ein Beispiel mit Fehler und Halt

> „Wo ein Programm einen Befund hat und das Modell zugleich anhält, steht es als Python-Sitzung, denn ein Beispiel mit beidem kennt das Werkzeug nicht.“ (ADR-0040)

Die Beispiele zu S1a bis S1c wären lauter solche Programme. In einer Python-Sitzung sieht sie der Vergleich mit der Engine nicht, denn er liest nur die Blöcke `fuga`.

**Empfehlung:** Ein Block darf einen Fehler unter `finding=` und dazu `open=` nennen; mit einer Warnung geht das schon heute. P1-b stünde dann als Block mit `finding=E-SAMMLUNG-08@1 open=library`; heute stürzt das Werkzeug daran ab (`CRASH`). Das ist eine Änderung am Prüfwerkzeug: Sie kommt als eigene Entscheidung, `area: tooling`, voraussichtlich ADR-0110, im selben Pull Request, mit einem Defekt in `model/selftest.py`, den sie melden muss (AGENTS.md Regel 18). **Gegenposition:** Es bleibt bei der Python-Sitzung; dann prüft die Engine S1a bis S1d nur an den kleinen Programmen und am Korpus.

> S9: Ein Beispiel darf einen Fehler unter `finding=` und zugleich `open=` nennen; dann hat das Programm genau diese Befunde, und das Modell hält zugleich an dieser Frage oder diesem Kasten an.

**Karte: keine.**

## Was der Bau ändert

- Neu: die Entscheidung `docs/decisions/ADR-0109.md` mit den Sätzen S1a bis S8, jeder Punkt einzeln (ADR-0047 Satz 4), gesiegelt zuletzt, und ADR-0110 für S9.
- Neue Regeln, je ein Satz: S1a bis S1d, S2e, S2f, S4a, S4g und S5a bis S5d in einem neuen Kapitel `92-findings` (Vorsatz `FIND`); S2a bis S2d, S3a, S3b und S4b bis S4d in [[54-types]]; S6a bis S6e und S7 in [[30-names]]; S4e und S4f in [[10-reading]]; S2g in [[40-state]]; S5e in [[44-every-when]]; S8 in [[66-gpu]].
- Code im Modell: Eine Regel, die an einer Stelle anhält, geht zur nächsten weiter. Im Korpus, in den Beispielen und in der Stichprobe brachen 13 Regeln so ab, am häufigsten [[COLL-57]] und [[COLL-65]]. Die Zeile eines Typfehlers kommt vom Ausdruck, der nicht passt, sein Code von der Stelle. Ein Name unter einer unbekannten Form bleibt offen. `prev` ohne Startwert, `reset-when`, `every-when` und `every` ohne Körper prüfen ihre Teile auch auf Typen. `W-HINWEIS-13` und `W-HINWEIS-14` kommen je Form statt je Zeile.
- Texte, die sich ändern: die drei unter „Wurzeln und Konflikte“, P4. Außer dem Beispiel dort habe ich unter 3835 Programmen in Beispielen keines gefunden, dessen Ergebnis sich ändert. Gesucht habe ich nach dem Bau der Programme und nach ihren Befunden, nicht mit einem geänderten Modell; der Bau kann noch welche finden.
- S4a gilt für jeden Code. Geprüft habe ich ihn an Typen, Namen, Kreisen und am Lesen. Zeigt der Bau eine entschiedene Regel mit einem Beispiel, das eine andere Zeile nennt, bleibt das Beispiel, und die Regel sagt ihre Zeile selbst.
- Wie viele Urteile der kleinen Programme sich ändern, zählt der Bau. `risk` gibt Klasse C.
- Kein Text einer versiegelten Entscheidung ändert sich, nur ein Eintrag unter `expects` an ADR-0063.

## Nicht in diesem Paket

| Was | worum es geht | wie weiter |
| --- | --- | --- |
| Reihenfolge der Meldungen | Das Modell ordnet nach Zeile und Code; der Vergleich mit der Engine sieht darauf nicht | Sache des Editors, sobald es einen gibt |
| Wortlaut der Meldung | Bei `(let [a (+ b c) b a c a] 1)` nennt das Modell „a -> b -> c -> a“, und diesen Weg gibt es nicht | ein kleiner Fehler im Modell, kein Urteil hängt daran |
| Ein Tippfehler im Namen | [[SZ-06]] verspricht: Tippfehler `mite`, „der Fehler steht im Editor“. Heute hält das Modell an, denn ein unbekannter Name könnte zur Bibliothek gehören | löst sich, wenn die Bibliothek feststeht; P1 hilft hier nicht |
| Welcher Code für ein Raster an falscher Stelle | das Paket „Rechnen mit Bildern“, das daneben vorbereitet wird | dort; was gilt, wenn daneben noch etwas falsch ist, sagt P1 |
| Zahl der Befunde bei den Codes der GPU und bei `W-KOSTEN-…` | Das Modell gibt sie je Zeile einmal | mit der GPU in der Engine; bis dahin fragt niemand danach |
| Die Bedingung von `reset-when` und `every-when` ist ein `Bool` | [[54-types]] sagt es, aber keine Regel (#373 Punkt 1) | eine eigene Regel in deren Kapiteln |
| Halte bei Rastern und GPU, veraltete Prosa, der Typ eines Startwerts | Abschnitte 3 und 4 des Blindtests | nicht hier |

## Belege

- `python model/spec.py check --no-drivers` auf `main` bei 7563afa: `Result: ok`.
- „Heute“: jedes Programm einzeln mit dem Prüfer des Modells auf `main` bei 7563afa, P8 mit einem Gerät von 2x1.
- Der Korpus: 192 Programme, wie der Treiber des Korpus sie liest. 91 haben einen Fehler und einen Halt, 2 nur einen Fehler, 96 nur einen Halt, 3 keines von beidem. Im Fehlerkorpus (89 Programme in `korpus/fehler/` und `probe/v2/neu/fehler/`) sind es 46, 2, 40 und 1.
- Kleine Programme: jedes zwanzigste, zusammen 112 020. 51 020 haben einen Fehler und einen Halt, 28 552 nur einen Fehler, 30 872 nur einen Halt, 1576 keines von beidem.
- Beispiele: 3835 verschiedene Paare aus Programm und Gerät in Blöcken `fuga`.
- Die Stellen, die einen erwarteten Typ prüfen: die Aufrufe von `expect` in den Notizen, 61 mit der Zeile der ganzen Form und 23 mit einer anderen.
- Der Blindtest: https://claude.ai/artifact/XR3JiXMVvFH6LWz9Gm1x54. Seine Aussage, an [[PURE-58]] gebe das Modell weniger Befunde, als der Text verlangt, stimmt so nicht: Auch ohne den Typfehler meldet das Modell dort nichts, weil es `OscRoutes` nicht kennt.
- Eine Durchsicht mit frischem Kontext hat das Dokument im Stand 209f67c gegen den entschiedenen Text gehalten (23 Einwände, 13 davon Muss); alle sind eingearbeitet, der Pull Request nennt jeden. Danach hat die Arbeit an der Engine die Sätze gegen ihre Gründe anzuhalten gehalten; daraus kamen S2f, S2g, S4g und S5e, und diese vier hat noch niemand mit frischem Kontext gelesen.

## Was danach passiert

Zu P1 kommt eine Karte, wenn du so weit bist. Willst du zu einem anderen Punkt eine Karte oder eine andere Antwort, sag welche; das kommt dann als Nachtrag ans Ende. Gebaut wird erst auf dein Wort: Dann kommen in diesen Pull Request die Entscheidungen, die Regeln mit ihren Beispielen und der Code, eine Durchsicht mit frischem Kontext liest alles, und ich nenne ihn dir für „merge PR“ mit seiner Nummer.

## Nachtrag vom 22.12.2026, 16:26 UTC: Antwort auf die Karte zu P1

Auf die Karte „Soll ein Fehler auch gelten, wenn das Modell woanders im Programm anhält?“ hast du am 22.12.2026 um 16:26:04 UTC „A: Ja, der Fehler gilt“ gewählt (empfohlen). Auf der Karte stand dazu: „(let [a (+ b 1.0) b (* a 0.5)] (output main (fill (rel 1.0) a))): Du siehst den Kreis a, b sofort, auch wenn das Modell fill noch nicht ganz kennt.“ Die andere Antwort war „B: Nein, der Halt geht vor“. Als du gewählt hast, stand kein Nachtrag in diesem Dokument; es galt der Stand 80634d7.

Damit gehen S1a bis S1d so in den Bau, wie sie oben stehen. Kein Satz ändert sich, und eine weitere Karte hat das Paket nicht. Die Punkte P2 bis P9 entscheidet dein Merge.

## Nachtrag vom 22.12.2026, 17:30 UTC: was der Bau an den Sätzen ändert

Du hast am 22.12.2026 um 16:28:22 UTC „Ja, bauen“ gewählt, auf die Karte „Soll ich das Paket "Befunde bei mehreren Fehlern" (PR 366) jetzt bauen?“. Beim Bau zeigten sich an einigen Stellen Lücken in den Sätzen, und zwei Sätze widersprachen einem entschiedenen Text oder reichten nicht weit genug. Alles hier ändert nur Zahl, Zeile oder Code der Meldungen; ob ein Programm falsch ist, ändert sich nur bei S5f (unten) und bei S1d (oben, P1-f). Eine Karte bekommt darum nichts davon ([[ADR-0079]] Satz 1). Dein Merge entscheidet es, und bis dahin kannst du zu jedem Punkt etwas anderes sagen.

### Zwei Sätze, anders als oben

S2d, die neue Fassung ersetzt die alte:

> S2d: Ein Gebrauch, der `E-NAME-01` bekommt, und jeder Gebrauch eines Namens, der auf einem Kreis liegt oder im selben `let`, unter denselben Parametern, im selben `for-each` oder im selben Muster mehr als einmal gebunden ist, gilt für die Typen wie ein Loch.

- „Der vor der Bindung seines Namens steht“ traf auch `(prev n 0)` vor `n`, und das ist richtig geschrieben. Gemeint war der Gebrauch, der schon seinen Befund hat.
- Das Muster fehlte: In `(match (P 1 true) ((P a a) (+ a 1.5)))` ist `a` zweimal gebunden (`E-NAME-02`), und ob `a` das `Int` oder das `Bool` ist, weiß niemand.
- „Zweimal“ heißt jetzt „mehr als einmal“, damit auch ein dreimal gebundener Name dazugehört.

S2f, die neue Fassung ersetzt die alte:

> S2f: `W-ZUSTAND-…` und `W-HINWEIS-…` stehen an jeder Form, zu der sie etwas sagen, je Form einmal und auch mehrmals in einer Zeile; nur `W-HINWEIS-13` und `W-HINWEIS-14` stehen je Zeile einmal.

- Für diese zwei sagt [[ADR-0070]] schon: „Je Zeile kommt ein Hinweis.“ Das habe ich beim Schreiben von P2-j übersehen. **P2-j ist damit falsch:** Richtig ist `W-HINWEIS-13@2`, einmal, wie heute. In „Was der Bau ändert“ fällt der Satz „`W-HINWEIS-13` und `W-HINWEIS-14` kommen je Form statt je Zeile“ weg.

### Vier Sätze mehr

Ohne sie hinge ein Ergebnis weiter daran, wie der Prüfer gebaut ist.

> S3c: Hat ein Ausdruck einen Befund der Typen, hat er trotzdem den Typ, den die Regel seiner Form auch ohne die falschen Teile nennt; nennt sie ihm keinen, gilt er wie ein Loch.

> S3d: Passen in einer Rechnung zwei Zahlen nicht zueinander, hat sie den Typ der ersten; ist eines der Argumente keine Zahl, gilt sie wie ein Loch.

Diese zwei gehören zu P2: Was wird aus einem Ausdruck, der schon seinen Fehler hat? `(= 1 true)` ist ein `Bool`, was auch immer seine Seiten sind; steht es an der Stelle einer Zahl, ist das ein zweiter Fehler, und er bleibt nach der Reparatur des ersten. `(+ 1.5 true)` dagegen könnte alles werden, und es kommt nichts dazu. S3d nimmt bei `(+ (count [1]) 2.5)` das `Int`, denn nach S4c ist das spätere Argument das falsche.

> S4h: Bleibt ein Typ offen, ist das ein `E-TYP-01`, bei der ersten leeren Liste oder dem ersten `(None)`, deren Typ er ist, sonst beim ersten Aufruf, sonst beim ersten Parameter; was nur auf einen anderen offenen Typ wartet, bekommt keinen eigenen.

S4h gehört zu P4: `(let [xs` ⏎ `(list)]` ⏎ `(count xs))` gibt `E-TYP-01@2`, an der leeren Liste. S4a sagt nur „wo beginnt, was falsch ist“, und bei einem Typ, den nichts festlegt, könnte das auch der Name oder das `count` sein.

> S5f: Steht ein Ausdruck in einer falsch geschriebenen Form oder ist er ein Argument eines Aufrufs, der `E-AUFRUF-01` bekommt, ist es kein Fehler, dass nichts seinen Typ festlegt.

S5f gehört zu P5: In `(if (list) 2)` und in `(count [1 2] (list))` bekäme das leere `(list)` sonst ein `E-TYP-01`, das mit der Reparatur der Form verschwindet. Das Programm bleibt falsch, es hat ja den Fehler der Form. Eine Meldung weniger gibt es auch, wo heute am `(list)` in `(entered? (list))` eine steht.

### Beispiele im Vault, die sich ändern

„Was der Bau ändert“ nannte eines. Es sind fünf in [[54-types]] und [[MOD-12]], und jedes folgt aus einem Satz:

| Programm | vorher | jetzt | warum |
| --- | --- | --- | --- |
| `(let [f (fn [x] (count [x [x]]))]` ⏎ `(f 1))` | `E-TYP-10@1, E-TYP-09@2` | `E-TYP-10@1, E-TYP-07@2` | S3a: `f` erwartet eine Sammlung, und eine `1` neben einer Sammlung ist `E-TYP-07` |
| `(not (filter 1 (fn [x] (x x))))` | `E-TYP-09@1` | `E-TYP-07@1` | S3a: `filter` erwartet eine Sammlung |
| `(let [c (prev c` ⏎ `[])]` ⏎ `(count c))` | `E-TYP-01@1` | `E-TYP-01@2` | S4h, wie oben angekündigt |
| `(let [n (sum (fn [y] 1))] n)` | `E-TYP-01@1, E-TYP-07@1` | `E-TYP-07@1` | S2a: Was in dem Fehler offen bleibt, gibt keinen zweiten |
| `(match (Pause) ((Pause) 1) (_ 2))` in [[MOD-12]] | `E-NAME-06@3` | `E-NAME-06@3, E-NAME-06@3` | S2e: Der Name steht zweimal da |

Im Korpus ändert sich neben `18-klang` eine zweite Zeile unter `expects` von ADR-0063: `korpus/fehler/F18-liste-im-gpu-koerper.fuga E-TYP-09@12` wird `@14`. Das `for-each` beginnt in Zeile 12, das falsche `(Boid2 …)` am Ende seines `let` in Zeile 14 (S4b, S4d).

### Was der Bau dazu festlegt

- **P2, Namen von Modulen.** `E-NAME-04`, `E-NAME-06` und `E-NAME-07` gab das Modell bei Modulen je Zeile einmal; nach S2e steht jeder an seiner Stelle.
- **P2, `W-HINWEIS-03`** steht am Aufruf und dort einmal, auch wenn der Aufruf zwei Funktionen übergeht.
- **P4, der Name in einer anderen Zeile als seine Klammer.** Bei einer Definition gilt die Zeile der Klammer (S4a). Das Modell nahm bei Records, Enums, Interfaces und Methoden die Zeile des Namens. Kein Beispiel zeigt einen Unterschied.
- **P5, ein Interface.** Wer ein falsch geschriebenes `definterface` nennt, in `instance`, `derive` oder `:where`, bekommt nichts dazu (S5d). Was in den Methoden einer solchen Instanz steht, prüft der Prüfer.
- **P5, die Fälle eines falsch geschriebenen `defenum`** sind nicht der Name, den es nennt. An `(Go)` hält das Modell an wie an jedem Namen, den es nicht kennt; ein zweiter Fehler wird daraus nicht (S1c).
- **S2g, Kommas.** Die Erklärung oben sagt, Kommas zählten beim Vergleich der Startwerte nicht. Ein Komma ist in Fuga kein Leerraum, sondern ein Fehler beim Lesen (`E-BLATT-01`). Es zählen Leerraum und Kommentare nicht. Der Satz S2g bleibt.
- **Ein Absturz weniger.** `(append [1] [2] [3])` ließ das Modell abstürzen; jetzt ist es `E-AUFRUF-01@1`.

### S9 in den Beispielen

Beispiele, die einen Fehler und einen Halt haben und bisher als Python-Sitzung standen, sind jetzt Blöcke `fuga`, damit auch die Engine sie sieht: bei [[LET-12]], [[NR-38]], [[DEFOP-17]], [[PURE-11]], [[PURE-19]], [[PURE-27]], [[PURE-33]], [[PURE-46]], [[PURE-57]], [[NR-80]], [[RASTER-32]], [[RASTER-34]] und in [[64-collections]]. Das Programm ist überall dasselbe. Zwei davon halten nicht mehr an: [[NR-38]], und das Beispiel bei [[DEFOP-06]], denn ein `defop` am falschen Ort vergibt nach S5c seinen Namen.

## Nachtrag vom 22.12.2026, 19:11 UTC: was die Durchsicht des Baus ändert

Eine Durchsicht mit frischem Kontext hat den Bau im Stand e9f6652 gegen dieses Dokument gelesen: 28 Einwände, 20 davon zwingend. Danach habe ich fehlerfreie Beispielprogramme mit Absicht kaputt gemacht, rund 70 000 an einer Stelle und 28 000 an zwei, und jede Meldung angesehen, die mit der Reparatur eines anderen Fehlers verschwindet. Das meiste waren Fehler im Code: Er hielt einen Satz von oben nicht ein, und das ist behoben. An sechs Stellen fehlte ein Satz, oder man konnte ihn auf zwei Arten lesen. Sie stehen hier.

Auch das ändert nur Zahl, Zeile oder Code der Meldungen. Falsch ist jedes Programm hier unter jeder Antwort, eine Karte bekommt darum nichts davon ([[ADR-0079]] Satz 1). Dein Merge entscheidet es, und bis dahin kannst du zu jedem Punkt etwas anderes sagen. Diese Sätze hat nach mir noch niemand mit frischem Kontext gelesen.

### Der Punkt, den du dir ansehen solltest: ein Aufruf mit falscher Zahl von Argumenten

> S5i: Bekommt ein Aufruf `E-AUFRUF-01`, `E-AUFRUF-02` oder `E-SAMMLUNG-07`, prüft der Prüfer seine Argumente jedes für sich, nicht gegen die Parameter.

`(f true 1)` für ein `(defop f [(x Int)] …)`: Ist das `true` das falsche Argument, oder ist es das, das weg soll? Das weiß niemand, bevor der Aufruf repariert ist. Der Prüfer tat bisher mal das eine, mal das andere: Bei einem `defop` meldete er beides, bei `mod` und bei einem `fn` nur den Aufruf. Mit S5i ist es überall eine Meldung. Was in einem Argument für sich falsch ist, wie `(+ 1 true)`, meldet er weiter.

**Das ändert zwei entschiedene Beispiele** bei [[DEFOP-24]], die mit dem Paket Typen kamen (Z1.16, F42 im Fehlerkorpus):

| Programm, nach `(defop mische [(a Float) (b Float) :gewicht …] …)` | vorher | jetzt |
| --- | --- | --- |
| `(mische 0.2 :gewicht 0.3)` | `E-AUFRUF-01`, `E-TYP-09` | `E-AUFRUF-01` |
| `(mische :gewicht 0.25 0.5 1.0)` | `E-AUFRUF-01`, `E-TYP-09` | `E-AUFRUF-01` |

Das `E-TYP-09` sagte dort, dass das Schlüsselwort `:gewicht` kein `Float` ist; fehlt nur das `b`, verschwindet es mit der Reparatur. Die andere Antwort wäre, jedes Argument an seiner Stelle zu prüfen, überall, auch bei `mod` und `fn`. Dann blieben die zwei Beispiele, und ein Aufruf hätte öfter zwei Meldungen für einen Fehler. Willst du das lieber, sag es, dann baue ich es um.

### Ein Satz, anders als im Nachtrag von 17:30 UTC

> S5f: Steht ein Ausdruck unmittelbar in einer falsch geschriebenen Form oder ist er ein Argument eines Aufrufs, der `E-AUFRUF-01`, `E-AUFRUF-02` oder `E-SAMMLUNG-07` bekommt, ist es kein Fehler, dass nichts seinen Typ festlegt.

„In einer Form“ konnte auch „irgendwo darin“ heißen. In `(if (count (list)) 1)` ist die Stelle, die der leeren Liste einen Typ geben müsste, das richtige `count`. Mit jeder Reparatur des `if` bleibt der Typ offen, also bleibt `E-TYP-01`. Die zwei anderen Codes sagen ebenso, dass der Aufruf nicht passt.

### Vier Sätze mehr

> S5g: Ein Gebrauch eines Namens, den der Prüfer nicht prüft oder der wie ein Loch gilt, kann den Typ des Namens festlegen; dass sonst nichts ihn festlegt, ist dann kein Fehler.

Das ist S1d, aber für Stellen in einer falsch geschriebenen Form und für doppelt gebundene Namen. `(let [xs (list)]` ⏎ `(let [a] (append xs [1])))` hat einen Fehler, das innere `let`. Ist es repariert, legt das `append` den Typ von `xs` fest. Ein `E-TYP-01` an der Liste kommt darum nicht dazu.

> S5h: Ob ein Typ eine Instanz hat, die eine falsch geschriebene `instance` oder ein falsch geschriebenes `derive` nennt, prüft der Prüfer nicht.

Sonst gibt ein Schreibfehler in einer `instance` ein `E-TYP-12` an jedem Aufruf ihrer Methode. Das war der häufigste Folgefehler, den die Durchsicht fand. Für andere Typen und andere Interfaces bleibt eine fehlende Instanz ein Fehler.

> S4i: Bekommt ein Parameter eines `fn` seinen Typ erst durch einen Aufruf oder durch eine Stelle, an der der Name des `fn` steht, und passt er damit im Körper nicht, ist das Argument oder dieser Name falsch und nicht der Gebrauch im Körper.

Bei `(let [f (fn [x] (+ x 1))]` ⏎ `(f` ⏎ `true))` stand der Befund in Zeile 1, mit `(mod x 2)` als Körper in Zeile 3. Jetzt steht er immer beim `true`, denn dort repariert man. Bekommt der `fn` seinen Typ von der Stelle, an der er selbst steht, wie in `(filter [true] (fn [x] (< x 1)))`, bleibt der Gebrauch im Körper der falsche.

> S2h: Jeder Gebrauch eines Namens, den zwei Definitionen definieren, und eines Feldes, das zweimal in seinem Record steht, gilt für die Typen wie ein Loch.

Das ist S2d für Definitionen und Felder. Stehen ein `f` für `Int` und ein `f` für `Bool` da, weiß niemand, welches `(f true)` meint. Es bleibt bei `E-NAME-02`.

### Zeilen

- **`E-NAME-04` am Namen einer Form steht am Namen,** auch bei einem `defop` und seinen Parametern, die in der nächsten Zeile stehen. S4a nennt für eine Definition die Klammer; [[LET-10]] zeigt es aber am Namen, und das Beispiel bleibt.
- **`E-AUFRUF-01`, `E-AUFRUF-02` und `E-SAMMLUNG-07` stehen am Aufruf,** nicht am überzähligen Argument, denn welches überzählig ist, zeigt erst die Reparatur. Vorher stand ein unbekanntes Schlüsselwort an einem `defop` in seiner eigenen Zeile.
- **`E-SAMMLUNG-08` steht am Ziel von `append`,** das die `Seq` ist, und nicht mehr am `append`.
- **Eine falsche Angabe hinter `:resume`** steht jetzt an der Island wie jede andere Angabe ihres Kopfes. Bei den Angaben eines `defop` sagt [[DEFOP-21]] die Zeile selbst.

### Weitere Beispiele und der Korpus

| Programm | vorher | jetzt | warum |
| --- | --- | --- | --- |
| `(range 2.5 [])` in [[64-collections]] | `E-AUFRUF-01@1, E-TYP-09@1` | `E-AUFRUF-01@1` | S5i |
| `(let [f (fn [xs] (mean xs (fn [x] x) :else 0))]` ⏎ `(f [1 2]))` in [[RASTER-54]] | hält an | `E-SAMMLUNG-07@1` | S5i: Der Prüfer liest jetzt die Sammlung und kennt ihren Typ. Das Beispiel dort endet nun mit `1` statt mit `(f [1 2])` und hält weiter an |

- Im Korpus verlieren `projekt/pult.fuga` (Zeile 13), `projekt/show.fuga` (Zeile 127) und `projekt/tests/szenen.fuga` (Zeile 17, zweimal) ein `E-NAME-07`. Es stand unter einer Form, die das Modell nicht kennt, und dort prüft der Prüfer nichts (S1b). Kein Eintrag unter `expects` nannte es.
- `(prev (+ true 1))` steht oben mit zwei Fehlern. Das stimmt; dazu kommt der Hinweis `W-ZUSTAND-03`, den das Dokument wie überall weglässt.

### Was dazu festgelegt ist

- **`prev` ohne Startwert in einem `fn`** bekommt `E-ZUSTAND-02` und `E-REIN-01`. Es sind zwei Fehler, und der zweite bleibt nach der Reparatur des ersten.
- **`(is Some)` und `(|> (+ 1))`** bekommen nur `E-FORM-03`, denn vielleicht fehlt gerade der Wert und nicht der Fall oder der Schritt.
- **Ein Pool ohne Typ am Kopf** ist trotzdem ein Pool (S3c): `(+ (pool 1 :capacity 4) 1)` hat zwei Fehler.
- **Weniger Abstürze.** Auf `main` stürzt das Modell noch an fünf weiteren Stellen ab, zum Beispiel an `(Save (if true) v)` und an `(let [pen (port stift)] pen)`. Jetzt meldet es dort den Fehler oder hält an. Der Bau selbst hatte dazu drei eigene Abstürze, einen davon an einem richtigen Programm mit einem `defop` namens `_`; sie sind behoben.

### Wo ein Fehler weiter zwei Meldungen hat

Gefunden und gelassen, weil jede davon stimmt und ein weiterer Satz mehr kostet, als er bringt:

- `(mean [1 2] 0)`, das `:else` vergessen: `E-AUFRUF-01` und `E-SAMMLUNG-01`, der sagt, was fehlt.
- Ein falscher Startwert: `(let [c (not (prev c []))] c)` bekommt mehrere Befunde. Welchen Typ ein Startwert hat, ist #362 Punkt 1 und nicht in diesem Paket.
- `(let [v []] v.x)`: `E-TYP-11`, weil eine Liste kein Feld hat, und `E-TYP-01`, weil ihr Typ offen ist ([[TYPE-29]]).
