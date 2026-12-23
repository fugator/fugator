# Swap und Übergänge: Fragen zum Entscheiden

Paket Swap und Übergänge, [Issue #340](https://github.com/fugator/fugator/issues/340). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei a08912d. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Fünf Fragen sind liegen geblieben. Drei fragen, wie die Stelle einer Zelle heißt, wo N8 sie nicht eindeutig nennt ([[NR-40]], [[NR-42]], [[NR-60]]); zwei fragen nach Übergängen: was ein Name als ganzes Muster eines Zweigs von `xfade` bindet ([[NR-91]]) und was gilt, wenn bei `retain` Zeit und Gewicht nicht im selben Tick enden ([[NR-97]]). An den ersten dreien hält heute jeder Swap eines Körpers mit Zustand an, in dem so etwas steht. Nach dem Text der Programme sind das sechs Szenarien: SZ-01, SZ-05, SZ-07, SZ-08, SZ-11 und SZ-16.
2. Damit die Fragen entscheidbar werden, bringt das Paket einen Korpus aus 17 Fassungspaaren. Jedes Paar ist ein Programm aus einem Szenario oder dem Korpus, eine Änderung, wie man sie während der Show macht, und was man dabei erwartet. Jedes Paar habe ich unter jeder Antwort mit dem Modell gerechnet.
3. Zwei Punkte bekommen eine Karte, weil man ihre Antwort auf der Bühne spürt ([[ADR-0079]] Satz 1):
   - **K1, [[NR-60]]:** Zwei `if` nebeneinander, wie in SZ-05, SZ-08 und SZ-11, oder ein `every-when` unter `reset-when`, wie in SZ-01. Ich empfehle A: Der Swap ordnet sie zu wie Aufrufe ohne Bindung, erst über den unveränderten Text ohne die Zahlen darin, dann nach der Reihenfolge. Der Preis: Stellst du zwei solche Formen um, die sich nur in Zahlen unterscheiden, tauschen sie ihren Zustand. Unter B lehnt der Swap dort jede Änderung ab, sogar ein bloßes Umformatieren, außer du bestätigst einen Verlust; das widerspricht drei entschiedenen Sätzen ([[ZS-26]], [[ZS-28]], [[SWAP-02]]).
   - **K2, der Zweig eines `xfade`:** Ich empfehle, dass er nach seinem Fall heißt, wie bei `match`. Benennst du in SZ-01 den Fall `Drop` um, ist das dann ein Verlust; nach der Position liefe `Drop` weiter, dafür beginnt es neu, wenn du eine Szene davor einfügst und `Drop` im selben Swap umbaust. Die Umbenennung steht so im Korpus; das Einfügen mit Umbau habe ich dazugeschrieben, um die Lesarten zu trennen.
4. Ohne Karte, mit Empfehlung: [[NR-40]] das ganze Muster, wo der Fall den Zweig nicht allein nennt, Namen darin zählen als `_`; [[NR-42]] ein Ausdruck an `_` gibt der Stelle kein Segment (hier weiche ich von der Empfehlung der Frage ab); [[NR-91]] ein Fehler; [[NR-97]] die Zeit entscheidet. Dazu drei Punkte, die an K1 und [[NR-40]] hängen: derselbe Name zweimal an einer Stelle und ein verschobener Ausdruck folgen der Antwort von K1, und die Aufrufstelle von `random` in einem Zweig mit geschachteltem Muster braucht einen Satz neben [[RAND-02]], dessen entschiedener Text dort nichts sagt. Kein Programm eines Szenarios oder des Korpus trennt dort die Antworten so, dass man es sieht: Bei [[NR-97]] und beim verschobenen Ausdruck zeigt es nur eine Messung, sonst trennt keins sie ([[ADR-0079]] Satz 1, 2 und 4). Willst du zu einem Punkt doch eine Karte, bekommt er eine (Satz 5).
5. Gebaut wird erst auf dein Wort. Der Bau bringt die Entscheidung ADR-0108, zehn neue Sätze (SWAP-19 bis SWAP-23, INCR-35, FADE-49 bis FADE-51, RAND-09), den Code im Modell und die Beispiele, die heute an den fünf Fragen anhalten. Danach entscheidet dein Merge dieses Pull Requests.

## Die Punkte auf einen Blick

| | Frage | Beispiel | Empfehlung | Karte |
| --- | --- | --- | --- | --- |
| K1 | [[NR-60]] Zelle, Zweig oder Ausdruck ohne eindeutige Stelle | SZ-05: eine Schwelle geändert, zwei `if` nebeneinander | A: zuordnen wie Aufrufe ohne Bindung | ja |
| K2 | Der Zweig eines `xfade` | SZ-01: `Drop` heißt jetzt `Absturz` | nach seinem Fall, wie bei `match` | ja |
| P1 | [[NR-40]] Zweig mit geschachteltem Muster | `((Kommando (Weg id)) …)` neben `((Kommando (Leeren)) …)` | das ganze Muster, jeder Name darin zählt als `_` | nein |
| P2 | [[NR-42]] Zelle unter `_` | `_ (for-each …)` in 28-ledraum | kein Segment (C statt A) | nein |
| P3 | [[NR-91]] Name als ganzes Muster eines `xfade` | `(andere (hell andere))` | ein Fehler, `E-MUSTER-04` | nein |
| P4 | [[NR-97]] Zeit und Gewicht bei `retain` | `retain … :for 2.0` in 03-foyer bei 60 Hz | die Zeit entscheidet, das Gewicht wird nie kleiner als 0 | nein |
| P5 | [[NR-60]] derselbe Name zweimal an einer Stelle | `(+ (let [n …] n) (let [n …] n))` aus [[PREV-02]] | wie K1 | nein |
| P6 | [[NR-60]] ein Ausdruck, den der Swap verschiebt | `(+ n (count [1 2]))` wird `(+ 0 n (count [1 2]))` ([[INCR-09]]) | wie K1 | nein |
| P7 | Aufrufstelle in einem Zweig ohne eigenen Fall | `random` im Zweig `((Kommando (Weg id)) …)` | `case:` und das Muster, `case:A` bleibt | nein |

## Worum es geht

**Umfang.** Johannes schrieb am 22.12.2026 um 11:58 UTC: „Sonst noch was was wir anstoßen können ... Ist Grad Weihnachtsaktion ... Das sollten wir mitnehmen.“ Der Koordinator schlug ihm als Punkt 4 vor: „**Swap und Übergänge:** Ein kleiner Korpus aus alten und neuen Fassungen, damit die fünf liegen gebliebenen Fragen dazu entscheidbar werden. Alles bleibt bei Berichten und Vorlagen. Gebaut wird erst auf dein Wort.“ Das Paket umfasst die fünf Fragen [[NR-40]], [[NR-42]], [[NR-60]], [[NR-91]] und [[NR-97]]. N8 in `nd-abschluss.md` legt die Zeichenfolge einer Stelle ausdrücklich in die Hand eines solchen Korpus: „Die endgültige Zeichenfolge legt Stufe 0 am Testkorpus aus Fassungspaaren fest.“ Dieses Paket sagt, was eine Stelle unterscheiden muss; die Zeichenfolge legt es nicht fest (siehe „Nicht in diesem Paket“).

**Stand.** Das Modell rechnet den Swap seit dem Paket Speichern und Laden ([[ADR-0074]], [[69-swap]]). Eine Zelle findet es über ihre Stelle: die Zweige zu ihr, die äußerste Bindung und ihren Namen ([[SWAP-08]], [[SWAP-09]]). Wo das nicht eindeutig ist, hält es an: an einem Zweig von `match`, dessen Muster geschachtelt oder ein Name ist ([[NR-40]]), an einer Zelle in einem Ausdruck an `_` ([[NR-42]]), an zwei Zweigen an derselben Stelle, an einer Zelle ohne eigenen Namen, die nicht der ganze Wert einer Bindung ist, und an einem Ausdruck, den der Swap verschiebt ([[NR-60]]). Die Zweige eines `xfade` haben im Modell gar keine eigene Stelle; deshalb hält es bei jedem Swap eines `xfade`, dessen Zweige Zustand haben, an [[NR-60]] an. [[NR-91]] und [[NR-97]] halten ohne Swap an, am Text und im Lauf ([[63-transitions]]).

**Wo es heute anhält.** Gezählt über alle Programme unter `brainstorming/korpus/`, nach ihrem Text, je Körper mit Zustand:

| Frage | Körper mit Zustand, an denen jeder Swap anhält |
| --- | --- |
| [[NR-40]] | SZ-07 (`main`, `ablauf`, `klang`), SZ-11 `ablauf`, SZ-16 `world`, 01-julia, 15-strich-leben, 16-abend, 34-protokolle, 35-speichern, 38-ausfall, abend-welt und drei Dateien von `projekt/` |
| [[NR-42]] | 28-ledraum `main` (nur im alten Korpus) |
| [[NR-60]], zwei Zweige | SZ-05 `logik` (Zeilen 25 und 26), SZ-08 `main` (47 bis 49), SZ-11 `main` (92 und 93) |
| [[NR-60]], Zelle ohne Namen | SZ-01 `main`, Zeile 15: `farbe (reset-when neu (every-when eins (schritte)))` |
| [[NR-60]], Zweige eines `xfade` | SZ-01 `main`, SZ-11 `main`, 07-szenen, `projekt/show.fuga` |

Zwei Bindungen desselben Namens an derselben Stelle schreibt kein Programm; `korpus/swap-durchspiel.md` hielt das schon am 30.11.2026 fest: „Kein Name, der Zustand trägt, kommt in einem Körper zweimal vor.“ Die meisten geschachtelten Muster und fast jedes `_` stehen in einem `fn` eines `fold`, dessen Zweige keine Zelle halten; dort trennt keine Antwort etwas.

**So liest du es.** Erst kommen die Einteilung und die Konflikte, dann der Korpus, dann jeder Punkt: die Frage, die Antworten mit dem, was sie aus den Paaren machen, die Empfehlung und die Sätze, die der Bau bringt. Entschiedenen Text zitiere ich wörtlich. Die Werte unter jeder Antwort hat das Modell gerechnet, mit einem Werkzeug, das die Funktionen des Swaps je Antwort austauscht (siehe „Belege“); was „heute“ heißt, gibt `python model/spec.py run` auf `main` bei a08912d.

**Zusagen.** Unter den Empfehlungen halten alle Zusagen des Swaps. Belegt ist das an den 17 Paaren und den Proben dieses Dokuments, nicht an den Treibern: Der Treiber von [[ZS-26]] vergleicht heute nicht, „wo das Modell den Swap nicht rechnet, wie an einem `prev` ohne eigenen Namen ([[NR-60]])“, und erst nach dem Bau rechnet er dort mit.

- [[ZS-26]] („Ein Swap auf dieselbe oder eine gleichbedeutende Fassung (anders formatiert, `|>` statt verschachtelt, andere Kommentare) ändert weder Zustand noch Ausgabe.“): Den Swap auf dieselbe Fassung, wie die Zusage ihn prüft, habe ich für jedes Paar unter jeder Antwort gerechnet; unter den Empfehlungen ändert er nichts. Unter Antwort B von K1 hielte sie nicht mehr, ebenso wenig [[ZS-28]] und [[SWAP-02]] (siehe „Wurzeln und Konflikte“).
- [[ZS-27]] hält, denn was keine Antwort zuordnet, beginnt weiter wie bei einem frischen Start.
- [[ZS-28]] („Von A nach B und zurück nach A ist jede Zelle wieder dieselbe, die es auf beiden Seiten gab.“) hält unter A, denn die Zuordnung von K1 ist in beide Richtungen dieselbe: Ein Paar über den unveränderten Text ist es von beiden Seiten aus, und die übrigen ordnet die Reihenfolge, die auf beiden Seiten dieselbe ist.
- [[ZS-30]] hält, denn ein Ausdruck steht nur, wo seine Eingänge gleich sind, und zu ihnen gehört sein Text mit den Literalen darin ([[INCR-09]]); INCR-35 findet einen verschobenen Ausdruck nur unter derselben Stelle wieder, wie SWAP-19 eine Form. Dass [[ZS-30]] heute bei einem `prev` auf den eigenen Namen nicht hält, ist ein Fehler des Modells ohne Swap (Issue #352).
- [[ZS-10]], [[ZS-19]], [[ZS-20]] bis [[ZS-25]], [[ZS-29]] und [[AN-01]] bis [[AN-03]] halten unverändert. Keine spricht über einen Swap; wo [[ZS-20]] bis [[ZS-24]] für jeden Ausdruck gelten, auch für ein `xfade` oder ein `retain`, ändern FADE-49 bis FADE-51 beide Seiten des Gesetzes gleich.

Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C, denn Beispiele, die heute an einer offenen Frage anhalten, bekommen Werte.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| K1 [[NR-60]] | Wurzel für K2, P2, P5 und P6; Konflikt der Antwort B mit [[ZS-26]], [[ZS-28]] und [[SWAP-02]] | **ja** | Unter B lehnt der Swap jede Änderung an SZ-01, SZ-05, SZ-08 und SZ-11 ab, auch das Umformatieren, außer man bestätigt einen Verlust (FP-01 bis FP-05, FP-16); unter A geht sie durch (Satz 1) |
| K2 der Zweig eines `xfade` | Lesart von [[SWAP-09]] und [[MATCH-11]] gegen [[REWRITE-02]] mit [[FADE-15]] | **ja** | In SZ-01 beginnt `Drop` beim Umbenennen des Falls unter der einen Lesart neu und läuft unter der anderen weiter; die Änderung steht in `korpus/swap-durchspiel.md` vom 30.11.2026 (FP-08, Satz 1 und 3). FP-07 habe ich geschrieben, um zu trennen; die Karte steht auf FP-08 |
| P1 [[NR-40]] | kleine Frage; Antwort C widerspricht [[SWAP-09]] | keine | Unter jeder Antwort gibt jedes Paar dasselbe, auch der Swap von SZ-07 um 19:50 (FP-11 bis FP-13, FP-17; Satz 1 und 4) |
| P2 [[NR-42]] | kleine Frage; die Empfehlung ändert die der Frage | keine | Das einzige Programm des Korpus, das unter `_` etwas mit einer Stelle hält (28-ledraum, die Instanzen eines `for-each`, keine Zelle), gibt unter A, B und C dasselbe; nur ein Paar, das ich geschrieben habe, trennt sie (FP-15; Satz 3 und 4); unter D bekommt kein Programm des Korpus einen Fehler |
| P3 [[NR-91]] | Konflikt: Antwort 1 macht eine Ausnahme von [[MATCH-02]] | keine | Kein Programm eines Szenarios oder des Korpus schreibt einen Namen als ganzes Muster eines `xfade` (Satz 1 und 4) |
| P4 [[NR-97]] | Konflikt zwischen [[FADE-43]] und [[FADE-44]] | keine | Die Antworten trennt ein Tick, in dem das Gewicht 0 oder kleiner als ein Millionstel ist; in 03-foyer (`:for 2.0` bei 60 Hz) ist das der 120. Tick mit einem Gewicht von 6e-07. Sehen kann man das nicht, nur messen (Satz 2 und 4) |
| P5 [[NR-60]], derselbe Name zweimal | Teil von K1 | keine | Kein Programm eines Szenarios oder des Korpus schreibt es (Satz 1 und 4); es folgt der Antwort von K1 |
| P6 [[NR-60]], verschobener Ausdruck | Teil von K1 | keine | Einen Wert ändert es unter keiner Antwort ([[ZS-30]]), nur die Rechenzeit (Satz 2); es folgt der Antwort von K1 |
| P7 Aufrufstelle ohne Fall | Folge von P1; berührt entschiedenen Text von [[ADR-0092]] (P13) | keine | Kein Programm eines Szenarios oder des Korpus ruft `random` oder `new-id` in einem Zweig, den sein Fall nicht allein nennt (Satz 1 und 4) |

Die Karten kommen eine nach der anderen, K1 zuerst, weil K2 und P2 auf seiner Antwort stehen.

## Wurzeln und Konflikte

**K1 ist eine Wurzel.** Unter seiner Antwort A ordnet derselbe Satz drei Dinge zu: zwei Zweige an derselben Stelle, Zellen ohne eigenen Namen und Ausdrücke, die ein Swap verschiebt. Auf ihm stehen zwei andere Punkte. Nach der Lesart „Position“ von K2 sind die Zweige eines `xfade` die Zweige der `if`, für die es steht ([[FADE-15]]), und die ordnet K1. Nach der Empfehlung zu P2 fallen zwei `_` mit gleichen Zellen an dieselbe Stelle, und auch die ordnet K1. Unter B wäre beides ein Verlust. Die zwei Teile von [[NR-60]] ohne Karte, P5 und P6, folgen seiner Antwort.

**K1, Antwort B gegen drei entschiedene Sätze.** Unter B findet der Swap eine solche Zelle nie wieder, auch nicht beim Swap auf dieselbe Fassung. Ohne `confirm` lehnt er dann sogar das Umformatieren von SZ-01, SZ-05, SZ-08 und SZ-11 ab (FP-01, FP-03, FP-05, FP-16, je auf sich selbst). Mit `confirm` beginnt die Zelle neu, und in FP-16 springt `farbe` nach einem Swap auf dieselbe Fassung nach dem dritten Tick um einen Schritt: 324 statt 224. Das widerspricht [[ZS-26]], „ändert weder Zustand noch Ausgabe“, und [[ZS-28]], „Von A nach B und zurück nach A ist jede Zelle wieder dieselbe, die es auf beiden Seiten gab.“: Unter B beginnt eine solche Zelle nach A, B, A neu, obwohl es sie auf beiden Seiten gab. Es widerspricht auch [[SWAP-02]], „Eine reine Wertänderung ändert keine Zelle.“: FP-01 ändert nur die Schwelle 2 in 3, FP-03 nur 10 in 11, und unter B ist beides ein Verlust. B ginge also nur mit Ausnahmen in drei entschiedenen Sätzen.

**K1, Antwort C gegen entschiedene Beispiele.** C (ein Befund für zwei gleiche Namen an einer Stelle) hat eine Quelle: `korpus/swap-durchspiel.md` schlug in D3 vor: „Zweimal im selben Körper ist das ein Fehler nach der Regel "eindeutig".“ Es machte aber die entschiedenen Beispiele von [[PREV-02]] zu Fehlern, `(+ (let [n (+ (prev n 0) 1)] n) (let [n (+ (prev n 0) 1)] n))` mit 2, 4, 6 und dasselbe mit 10 im zweiten `let` mit 11, 22, 33. Für Zweige und für Zellen ohne Namen taugt C ohnehin nicht. Deshalb kommt C nicht auf die Karte.

**K2, zwei Lesarten entschiedenen Texts.** Für die Position spricht der Wortlaut von [[REWRITE-02]], „Stellen werden am umgeschriebenen Baum gebildet (`|>`, `when`, `every`, `xfade`, `derive`)“, mit [[FADE-15]], „Umschreibung auf `if` pro Zweig und `lerp`“: Das umgeschriebene `xfade` ist eine Reihe von `if` nebeneinander, und deren Zweige ordnet K1. Für den Fall spricht [[SWAP-09]], „Die Stelle enthält den Zweig immer; der Zweig eines `match` ist sein Fall, nicht seine Position.“, mit [[MATCH-11]], „Auswahl ohne Blende ist `match`, mit Blende `xfade`“. Dazu kommen N8, das als Beispiel `(Sturm)` schreibt, einen Fall, der im Korpus nur als Zweig eines `xfade` vorkommt (`korpus/projekt/show.fuga`), und `korpus/aenderungen/aufgaben.md` A5.3 zu 07-szenen: „Läuft die Show gerade in `Shader`: Der Zustand der Zweige hängt am Fall und nicht an der Position, also bleibt er. Das muss so festgelegt sein.“ Auf genau diesen Befund stützt sich der entschiedene Satz selbst: In `nd-abschluss.md`, Block 1, Schritt 4, aus dem [[SWAP-09]] stammt, steht „der Zweig eines `match` ist sein Fall, nicht seine Position (A5.3)“, und A5.3 handelt von einem `xfade`. [[SWAP-09]] und [[ADR-0074]] nennen A5.3 nicht. Auch die Erwartung in `swap-durchspiel.md` zum Umbenennen eines Falls, „Blendzustand neu“, passt zum Fall: Unter „Position“ bliebe der Blendzustand. Beide Lesarten widersprechen keinem entschiedenen Satz; der Fall braucht einen neuen Satz, die Position nicht. Ich empfehle den Fall: Ein Zweig hieße in `match` und `xfade` gleich, und wer ein `match` zu einem `xfade` macht, behält den Zustand seiner Zweige.

**P3, eine Ausnahme von [[MATCH-02]].** [[MATCH-02]]: „Ein Name bindet den Wert an seiner Stelle, auch als ganzes Muster: `(anders (zeige anders))`.“ Antwort 1 von [[NR-91]] macht davon eine Ausnahme für `xfade`. Das war der Grund, aus dem das Paket Übergänge eine Frage statt einer Wahl anlegte ([[ADR-0070]], P2). Antwort 3 biegt [[FADE-10]] und [[FADE-15]], denn der Zweig liefe mehrmals; Antwort 2 braucht eine Regel für den Fall, dass zwei Einträge gleich schwer sind (siehe P3).

**P4, [[FADE-43]] gegen [[FADE-44]].** Die beiden entschiedenen Sätze sagen mit genauen Zahlen dasselbe, in binary32 aber nicht immer. Jede Antwort gibt einem von ihnen den Vorrang: Unter „das Gewicht entscheidet“ bleibt ein Element manchmal einen Tick länger und manchmal einen Tick kürzer, als [[FADE-43]] sagt; unter „die Zeit entscheidet“ fällt es manchmal nicht schon „bei 0“ weg, wie [[FADE-44]] sagt, und das Gewicht darf dann nicht weiter fallen, eine Ausnahme vom Schritt, den [[FADE-44]] nennt („in jedem Tick um die Zeit von `tick-dt` in Sekunden geteilt durch t weniger“); „genau gerechnet“ ändert, wie [[FADE-44]] das Gewicht Tick für Tick rechnet, und damit das letzte Bit eines seiner Beispiele (0.25 wird 0.2500000298). Ich empfehle die Zeit (siehe P4).

**P7, ein Zusatz zu entschiedenem Text von [[ADR-0092]].** [[RAND-02]] schreibt die Aufrufstelle nach P13 von [[ADR-0092]]: „die Zweige (`then`, `else`, beim `match` `case:` und der Name des Falls)“. Einen Zweig, den sein Fall nicht allein nennt, deckt dieser Text nicht; dort hält [[RAND-02]] heute an [[NR-40]] an, auch ohne Swap. Die Antwort zu P1 sagt, wie ein solcher Zweig an seiner Stelle heißt, aber nicht, was die Aufrufstelle schreibt. Der Bau ändert den Text von [[RAND-02]] nicht; ein neuer Satz, RAND-09, sagt es für diese Zweige. Für jeden Zweig, den [[RAND-02]] heute schon nennt, bleibt der Weg derselbe, etwa `/main/x/case:A#0` aus seinem entschiedenen Beispiel, und damit jede Zahl, die `random` dort gibt.

## Der Korpus der Fassungspaare

Jedes Paar ist ein `fuga`-Block, wie [[ADR-0076]] einen Swap schreibt: die alte Fassung, dann die Zeile `;; === swap k`, nach dem k-ten Tick von `main`, mit `confirm`, wo der Swap einen Verlust bestätigt, dann die neue Fassung. Die Programme der Szenarien kann das Modell nicht ganz rechnen: Es hält schon vorher an `module`, `use`, Geräten und der Bibliothek an. Jedes Paar ist deshalb auf den Körper verkleinert, um den es geht; Operatoren der Bibliothek sind durch kleine `defop` ersetzt, `emit` und `output` durch Werte oder `send`. Was die Verkleinerung ändert, steht beim Paar.

Herkunft der Änderungen: Bei FP-09, FP-10, FP-13 und FP-17 stammt die Änderung aus dem Korpus oder einem Szenario, geschrieben vor diesem Paket (`korpus/swap-durchspiel.md`, `korpus/aenderungen/aufgaben.md` A5, [[SZ-07]] um 19:50). Bei FP-08 und FP-07 stammt die Art der Änderung aus `swap-durchspiel.md`, angewandt auf SZ-01. Die übrigen Änderungen habe ich geschrieben, als die kleinste Änderung, die man während der Show macht: eine Zahl, einen Ausdruck, die Reihenfolge. Um Antworten zu trennen, habe ich FP-15 geschrieben und in FP-07 zum Einfügen der Szene den Umbau von `Drop` dazugenommen; ohne den Umbau trennt FP-07 nichts. Die Proben bei K1, P1, P2 und P3 habe ich ebenso geschrieben, um zu zeigen, was ein Satz tut; sie stehen nicht im Korpus.

Die Werte unter „A“ und „B“ bei K1 gelten mit den Empfehlungen für die anderen Punkte; „Fall“ und „Position“ sind die Lesarten von K2.

### FP-01 SZ-05: eine Schwelle ändern

Herkunft: SZ-05, Island `logik`, Zeilen 25 und 26: `(when (entered?) (emit (Info "Logik beginnt frisch")))` und `(when neu (Save besucher heute))` stehen nebeneinander. Hier geben zwei `if` Werte statt der Wirkungen; der Zähler `heute` zählt Besucher, die näher als eine Schwelle kommen. Die Änderung nach dem dritten Tick: die Schwelle von 2 auf 3. Erwartung: Der Zähler läuft weiter, der nächste Besucher zählt mit der neuen Schwelle, und „beginnt frisch“ kommt nicht noch einmal.

```fuga
(let [t       (+ (prev t 0) 1)
      abstand (- 4 (mod t 5))
      nah     (< abstand 2)
      neu     (and nah (not (prev nah false)))
      heute   (+ (prev heute 0) (if neu 1 0))]
  (+ (if (entered?) 1000 0) (if neu (* 10 heute) 0)))
;; === swap 3
(let [t       (+ (prev t 0) 1)
      abstand (- 4 (mod t 5))
      nah     (< abstand 3)
      neu     (and nah (not (prev nah false)))
      heute   (+ (prev heute 0) (if neu 1 0))]
  (+ (if (entered?) 1000 0) (if neu (* 10 heute) 0)))
```

| | Werte in 10 Ticks |
| --- | --- |
| ohne Swap | 1000, 0, 10, 0, 0, 0, 0, 20, 0, 0 |
| heute | hält an: „NR-60: Ein Zweig hat im Körper keine eindeutige Stelle“ |
| K1 A | 1000, 0, 10, 0, 0, 0, **20**, 0, 0, 0 (der zweite Besucher zählt in Tick 7, mit der neuen Schwelle) |
| K1 B | abgelehnt: Die alte Fassung läuft weiter, 20 erst in Tick 8; mit `confirm` wie A |

### FP-02 SZ-05: einen Ausdruck im zweiten `if` umbauen

Dasselbe Programm; nach dem dritten Tick wird `(* 10 heute)` zu `(* 10 (+ heute 1))`. Erwartung wie bei FP-01.

| | Werte in 10 Ticks |
| --- | --- |
| heute | hält an wie FP-01 |
| K1 A | 1000, 0, 10, 0, 0, 0, 0, **30**, 0, 0 |
| K1 B | abgelehnt: 20 in Tick 8 |

### FP-03 SZ-08: eine Zahl in der ersten von drei Ausgaben

Herkunft: SZ-08 `main`, Zeilen 47 bis 49, drei `(output X (if zeigt …))` nebeneinander. Hier mit `send` an drei Ports. Die Änderung nach dem zweiten Tick: 10 wird 11 in der ersten Ausgabe. Erwartung: Links leuchtet heller, sonst bleibt alles.

```fuga
(let [n     (+ (prev n 0) 1)
      zeigt (< 4 n)]
  (send (if zeigt 0 (* 10 n)) -> links)
  (send (if zeigt 0 (* 20 n)) -> rechts)
  (send (if zeigt 1 n) -> wuerfel))
;; === swap 2
(let [n     (+ (prev n 0) 1)
      zeigt (< 4 n)]
  (send (if zeigt 0 (* 11 n)) -> links)
  (send (if zeigt 0 (* 20 n)) -> rechts)
  (send (if zeigt 1 n) -> wuerfel))
```

| | an `links` in 6 Ticks |
| --- | --- |
| heute | hält an: „NR-60: Ein Zweig hat im Körper keine eindeutige Stelle“ |
| K1 A | 10, 20, **33**, **44**, 0, 0 |
| K1 B | abgelehnt: 10, 20, 30, 40, 0, 0 |

### FP-04 SZ-08: die drei Ausgaben umstellen

Dasselbe Programm; nach dem zweiten Tick steht die Ausgabe an `wuerfel` zuerst. Erwartung: Alles bleibt, nur die Reihenfolge der Wirkungen ändert sich.

| | |
| --- | --- |
| heute | hält an wie FP-03 |
| K1 A | dieselben Werte, ab Tick 3 kommt `wuerfel` zuerst. Das `if` an `wuerfel` findet sein altes über den Text; die beiden anderen sehen ohne ihre Zahlen gleich aus, `(if zeigt 0 (* 10 n))` und `(if zeigt 0 (* 20 n))`, und gehen nach der Reihenfolge, die sich zwischen ihnen nicht ändert. Wie der Text allein zuordnet, zeigt die Probe bei K1 |
| K1 B | abgelehnt |

### FP-05 SZ-11: die Dauer einer Blende

Herkunft: SZ-11 `main`, Zeile 89, `zeigt (xfade (teil-bei k) :time 3.0 ((Ende) …) (_ bild))`, und darunter, Zeilen 92 und 93, zwei `if` nebeneinander im Körper: `(send (dmx-level (if laeuft …)) -> saal)` und `(output main (if (or laeuft probe) zeigt …))`. Hier mit einer Dauer, die das Modell in wenigen Ticks rechnet. Die Änderung nach dem vierten Tick, mitten in der Blende: `:time 0.06666667` wird `:time 0.1`. Erwartung: Die Blende läuft weiter, nur langsamer.

```fuga
(defenum Teil (Vorlauf) (Schleife) (Ende))
(let [n     (+ (prev n 0) 1)
      teil  (if (< n 3) (Schleife) (Ende))
      zeigt (xfade teil :time 0.06666667 ((Ende) 0.0) (_ 1.0))]
  (send (if (< n 6) 1 0) -> saal)
  (if (> n 0) (+ 10.0 zeigt) 0.0))
;; === swap 4
(defenum Teil (Vorlauf) (Schleife) (Ende))
(let [n     (+ (prev n 0) 1)
      teil  (if (< n 3) (Schleife) (Ende))
      zeigt (xfade teil :time 0.1 ((Ende) 0.0) (_ 1.0))]
  (send (if (< n 6) 1 0) -> saal)
  (if (> n 0) (+ 10.0 zeigt) 0.0))
```

| | Werte in 8 Ticks |
| --- | --- |
| ohne Swap | 11.0, 11.0, 10.75, 10.5, 10.25, 10.0, 10.0, 10.0 |
| heute | hält an: „NR-60: Die Zelle in Zeile 4 hat im Körper keine eindeutige Stelle“ (das Bit eines Zweigs des `xfade`) |
| K1 A, Fall oder Position | 11.0, 11.0, 10.75, 10.5, **10.333333015441895, 10.166666984558105**, 10.0, 10.0; die zwei `if` finden ihr altes über den Text |
| K1 B, Fall oder Position | abgelehnt: 10.25, 10.0 nach der alten Dauer, wegen der zwei `if`; mit `confirm` wie A |

An `saal` geht unter jeder Antwort in den Ticks 1 bis 5 eine 1 und danach eine 0.

### FP-06 SZ-01: eine Zahl im laufenden Zweig

Herkunft: SZ-01 `main`, das `xfade` mit `:inactive :freeze` und dem Zweig `((Drop) (reset-when (entered?) (drop-bild farbe hell (alter))))`. Hier zählt `alter` die Ticks im Zweig, und der Wert des Zweigs ist sein Vielfaches. Die Änderung nach dem vierten Tick, während `Drop` läuft: der Faktor 1.0 wird 1.5. Erwartung: `Drop` läuft weiter, das Alter zählt weiter.

```fuga
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
;; === swap 4
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.5 (alter))))
             ((Break) 0.25))]
  bild)
```

| | Werte in 7 Ticks |
| --- | --- |
| ohne Swap | 0.5, 0.5, 1.0, 2.0, 3.0, 4.0, 5.0 |
| heute | hält an: „NR-60: Die Zelle in Zeile 7 hat im Körper keine eindeutige Stelle“ |
| Fall, und Position mit K1 A | 0.5, 0.5, 1.0, 2.0, **4.5, 6.0, 7.5** (das Alter zählt weiter: 3, 4, 5) |
| Position mit K1 B | abgelehnt |

### FP-07 SZ-01: eine Szene einfügen und den laufenden Zweig umbauen

Dasselbe Programm. Nach dem vierten Tick, während `Drop` läuft, kommt vor `Drop` die Szene `Warmup` dazu, und im selben Swap wird `(* 1.0 (alter))` zu `(* 2.0 (+ 0.0 (alter)))`. Die Art der Änderung steht in `korpus/swap-durchspiel.md` für 07 und das Projekt: „Szene einfügen, Zweige umsortieren | andere Szenen bleiben“. Erwartung: `Drop` läuft weiter.

```fuga
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
;; === swap 4
(defenum Szene (Intro) (Warmup) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Warmup) 0.3)
             ((Drop)  (reset-when (entered?) (* 2.0 (+ 0.0 (alter)))))
             ((Break) 0.25))]
  bild)
```

| | Werte in 7 Ticks |
| --- | --- |
| heute | hält an wie FP-06 |
| Fall | 0.5, 0.5, 1.0, 2.0, **6.0, 8.0, 10.0** (`Drop` läuft weiter) |
| Position mit K1 A | 0.5, 0.5, 1.0, 2.0, **2.0, 4.0, 6.0** (`Drop` beginnt neu) |
| Position mit K1 B | abgelehnt |

Wie es unter „Position“ dazu kommt: `Intro` und `Break` finden ihr altes `if` über den Text. Unter den übrigen, dem alten `Drop` und den neuen `Warmup` und `Drop`, geht die Reihenfolge: Das alte `Drop` paart mit `Warmup`, das umgebaute `Drop` hat kein altes Gegenstück, tritt ein und beginnt neu. Nachgeprüft mit einer Szene `Warmup`, die gleich nach dem Swap läuft und `(entered?)` liest: Unter „Position“ tritt sie nicht ein, weil sie das Bit von `Drop` geerbt hat, unter „Fall“ tritt sie ein. `Break` spielt dabei keine Rolle. So kommt es nur, wenn die neue Szene vor dem laufenden Zweig steht und der im selben Swap seinen Text ändert: Steht `Warmup` hinter `Drop`, läuft `Drop` unter beiden Lesarten weiter (6.0, 8.0, 10.0). Fügt der Swap nur die Szene ein, oder ändert er dazu nur eine Zahl in `Drop`, geben beide Lesarten ebenfalls dasselbe, und ebenso beim bloßen Umstellen der Zweige.

### FP-08 SZ-01: einen Fall umbenennen

Dasselbe Programm. Nach dem vierten Tick heißt `Drop` überall `Absturz`. `korpus/swap-durchspiel.md` erwartet für 07 und das Projekt: „Enum-Fall umbenennen | Blendzustand neu; kein falscher Eintritt (Regel zu `entered?`)“. Wie „kein falscher Eintritt“ gemeint war, sagt der Text nicht: Unter der Lesart „Fall“ tritt `Absturz` ein, weil es ein neuer Zweig ist ([[ENTER-14]]); unter „Position“ tritt nichts ein.

```fuga
(defenum Szene (Intro) (Drop) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Drop))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Drop)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
;; === swap 4
(defenum Szene (Intro) (Absturz) (Break))
(defop alter [] -> Float
  (let [a (+ (prev a 0.0) 1.0)] a))
(let [n    (+ (prev n 0) 1)
      szene (if (< n 3) (Intro) (Absturz))
      bild (xfade szene :inactive :freeze
             ((Intro) 0.5)
             ((Absturz)  (reset-when (entered?) (* 1.0 (alter))))
             ((Break) 0.25))]
  bild)
```

| | Werte in 7 Ticks |
| --- | --- |
| heute | hält an wie FP-06 |
| Fall | abgelehnt: Der Zweig `Drop` lief und fehlt in der neuen Fassung, ein Verlust ([[SWAP-12]]) |
| Fall, mit `confirm` | 0.5, 0.5, 1.0, 2.0, **1.0, 2.0, 3.0** (`Absturz` beginnt neu) |
| Position | 0.5, 0.5, 1.0, 2.0, **3.0, 4.0, 5.0** (läuft weiter, auch ohne `confirm`) |

So ist es bei `match` heute schon ([[SWAP-09]]). Was mit dem Gewicht geschieht, das ein `xfade` mit `:time` für den alten Fall gespeichert hat, gehört zur Gestalt alter Werte (E17, Kasten `shapes`); hier blendet das `xfade` nicht.

### FP-09 07-szenen: eine Szene einfügen, während `Shader` läuft

Herkunft: `korpus/aenderungen/aufgaben.md` A5, „Füge zwischen Partikel und Shader eine Szene Rauch ein.“, mit dem Befund A5.3 (siehe „Wurzeln und Konflikte“). Jede Szene ist ein Operator mit Zustand. Die Änderung nach dem sechsten Tick, während `Shader` läuft.

```fuga
(defenum Szene (Malen) (Partikel) (Shader))
(defop malen [] -> Float (let [m (+ (prev m 0.0) 1.0)] m))
(defop partikel [] -> Float (let [p (+ (prev p 0.0) 10.0)] p))
(defop shader [] -> Float (let [s (+ (prev s 0.0) 100.0)] s))
(let [n     (+ (prev n 0) 1)
      szene (if (< n 3) (Partikel) (Shader))
      pic   (xfade szene :time 0.06666667 :inactive :freeze
              ((Malen)    (malen))
              ((Partikel) (partikel))
              ((Shader)   (shader)))]
  pic)
;; === swap 6
(defenum Szene (Malen) (Partikel) (Rauch) (Shader))
(defop malen [] -> Float (let [m (+ (prev m 0.0) 1.0)] m))
(defop partikel [] -> Float (let [p (+ (prev p 0.0) 10.0)] p))
(defop rauch [] -> Float (let [r (+ (prev r 0.0) 1000.0)] r))
(defop shader [] -> Float (let [s (+ (prev s 0.0) 100.0)] s))
(let [n     (+ (prev n 0) 1)
      szene (if (< n 3) (Partikel) (Shader))
      pic   (xfade szene :time 0.06666667 :inactive :freeze
              ((Malen)    (malen))
              ((Partikel) (partikel))
              ((Rauch)    (rauch))
              ((Shader)   (shader)))]
  pic)
```

| | Werte in 9 Ticks |
| --- | --- |
| heute | hält an: „NR-60: Die Zelle in Zeile 8 hat im Körper keine eindeutige Stelle“ |
| jede Antwort, mit K1 A | 10.0, 20.0, 47.5, 120.0, 237.5, 400.0, **500.0, 600.0, 700.0** (`Shader` läuft weiter) |
| Position mit K1 B | abgelehnt |

Hier trennt keine Lesart etwas, denn jeder Zweig ruft einen anderen Operator, und der Swap findet jede Instanz über ihren Operator ([[SWAP-04]]).

### FP-10 07-szenen: die Zweige umstellen

Dasselbe Programm; nach dem sechsten Tick steht `Shader` zuerst. Ergebnis wie FP-09: unter jeder Antwort mit K1 A 500.0, 600.0, 700.0, unter Position mit K1 B abgelehnt.

### FP-11 SZ-07: das Bild der Pause ändern

Herkunft: SZ-07 `main`, Zeilen 79 bis 83: `bild (match b ((Show _) show) ((Pause _) …) ((Notfall) …) (_ …))`. Die Muster `(Show _)` und `_` halten heute jeden Swap von `main` an. Hier zählt `show` die Bilder, `b` wechselt im fünften Tick von `Aus` zu `Show`. Die Änderung nach dem dritten Tick: das Bild der Pause. Erwartung: Die Show zählt weiter.

```fuga
(defenum Betrieb (Aus) (Standby) (Show (t Int)) (Pause (t Int)))
(let [n    (+ (prev n 0) 1)
      b    (if (< n 5) (Aus) (Show n))
      show (let [v (+ (prev v 0) 1)] v)
      bild (match b
             ((Show _)  show)
             ((Pause _) (* 2 show))
             (_         0))]
  bild)
;; === swap 3
(defenum Betrieb (Aus) (Standby) (Show (t Int)) (Pause (t Int)))
(let [n    (+ (prev n 0) 1)
      b    (if (< n 5) (Aus) (Show n))
      show (let [v (+ (prev v 0) 1)] v)
      bild (match b
             ((Show _)  show)
             ((Pause _) (* 3 show))
             (_         0))]
  bild)
```

| | Werte in 7 Ticks |
| --- | --- |
| heute | hält an: „NR-40: der Zweig in Zeile 8 hat keinen Fall, der ihn allein nennt“ |
| jede Antwort von [[NR-40]] | 0, 0, 0, 0, 5, 6, 7 |

### FP-12 SZ-07: einen Zweig vor `_` einfügen

Dasselbe Programm; nach dem dritten Tick kommt `((Standby) 5)` vor den Zweig `_`. Unter jeder Antwort von [[NR-40]]: 0, 0, 0, 0, 5, 6, 7. Unter Antwort C (die Nummer des Zweigs) rückt `_` von 3 auf 4; das ändert hier nichts, weil `_` keine Zelle hält. Hielte er eine, und hieße im Körper noch eine andere so, fände C sie nicht unter ihrem alten Zweig wieder.

### FP-13 15-strich-leben: einen Befehl ergänzen

Herkunft: `korpus/swap-durchspiel.md`, die zweite Zeile zu „01 Julia“: „Kommando `Undo` im `fold` ergänzen | bleibt, Name gleich“; das geschachtelte Muster `((FromCmd (Clear)) …)` steht in 15-strich-leben, 01-julia und SZ-16. Die Änderung nach dem vierten Tick.

```fuga
(defenum Cmd (Clear) (Erase (id Int)))
(defenum Ein (Strich (x Int)) (FromCmd (c Cmd)))
(let [n       (+ (prev n 0) 1)
      ev      (if (= n 3) [(FromCmd (Clear))] [(Strich n)])
      striche (fold (prev striche 0) ev
                (fn [s e] (match e
                            ((Strich x) (+ s x))
                            ((FromCmd (Clear)) 0)
                            ((FromCmd (Erase id)) (- s id)))))]
  striche)
;; === swap 4
(defenum Cmd (Clear) (Erase (id Int)) (Undo))
(defenum Ein (Strich (x Int)) (FromCmd (c Cmd)))
(let [n       (+ (prev n 0) 1)
      ev      (if (= n 3) [(FromCmd (Clear))] [(Strich n)])
      striche (fold (prev striche 0) ev
                (fn [s e] (match e
                            ((Strich x) (+ s x))
                            ((FromCmd (Clear)) 0)
                            ((FromCmd (Erase id)) (- s id))
                            ((FromCmd (Undo)) (- s 1)))))]
  striche)
```

| | Werte in 6 Ticks |
| --- | --- |
| heute | hält an: „NR-40: der Zweig in Zeile 8 hat keinen Fall, der ihn allein nennt“ |
| jede Antwort von [[NR-40]] | 1, 3, 0, 4, 9, 15 |

Die Zweige des `fn` halten keine Zelle; das Modell hält heute trotzdem an, weil es jedem Zweig eines `match` im Körper einen Fall gibt.

### FP-14 28-ledraum: die Schleife unter `_` ändern

Herkunft: 28-ledraum `main`, Zeile 36, `_ (for-each [w (walls Raum)] …)`. Hier sendet jede Wand eine Zahl. Die Änderung nach dem zweiten Tick: `(* w n)` wird `(* w (* 2 n))`.

```fuga
(let [n (+ (prev n 0) 1)
      _ (for-each [w [1 2 3]] (send (* w n) -> wand))]
  n)
;; === swap 2
(let [n (+ (prev n 0) 1)
      _ (for-each [w [1 2 3]] (send (* w (* 2 n)) -> wand))]
  n)
```

| | |
| --- | --- |
| heute | hält an: „NR-42: eine Zelle unter _ hat keine Bindung, die ihre Stelle nennt“ |
| [[NR-42]] A, B, C | Werte 1, 2, 3, 4; an `wand` in Tick 3 6, 12, 18 |
| [[NR-42]] D | kein Fehler: Die Schleife hält keinen Zustand |

### FP-15 28-ledraum: eine zweite Schleife unter `_` davor (geschrieben, um zu trennen)

Dasselbe Programm, aber jede Wand zählt ihre Summe in einer Zelle `g`; nach dem zweiten Tick kommt davor eine zweite Schleife unter `_` für ein LED-Band, auch mit `g`. Erwartung: Die Wände zählen weiter, das Band beginnt neu.

```fuga
(let [n (+ (prev n 0) 1)
      _ (for-each [w [1 2 3]] (let [g (+ (prev g 0) w)] (send g -> wand)))]
  n)
;; === swap 2
(let [n (+ (prev n 0) 1)
      _ (for-each [s [10 20]] (let [g (+ (prev g 0) s)] (send g -> band)))
      _ (for-each [w [1 2 3]] (let [g (+ (prev g 0) w)] (send g -> wand)))]
  n)
```

| | Tick 3 |
| --- | --- |
| heute | hält an wie FP-14 |
| [[NR-42]] A (`(_ 1)`, `(_ 2)`) und B (Position im `let`) | `band` bekommt den Zustand der Wände: 12, 24; die Wände beginnen neu: 1, 2, 3 |
| [[NR-42]] C (kein Segment) | `band` beginnt neu: 10, 20; die Wände zählen weiter: 3, 6, 9 |
| [[NR-42]] D | ein Fehler, schon in der alten Fassung: Unter `_` steht Zustand |

### FP-16 SZ-01: `farbe` unter `reset-when`

Herkunft: SZ-01 `main`, Zeile 15, `farbe (reset-when neu (every-when eins (schritte)))`. Die Zelle des `every-when` ist nicht der ganze Wert der Bindung, denn `reset-when` steht darum; [[SWAP-18]] nennt nur den Fall, in dem sie es ist. Die Änderung nach dem dritten Tick betrifft eine andere Bindung: `hell` wird von `(* 6 t)` zu `(* 8 t)`. Erwartung: `farbe` zählt weiter.

```fuga
(defop schritte [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [t     (+ (prev t 0) 1)
      eins  (= (mod t 2) 1)
      neu   (= t 7)
      farbe (reset-when neu (every-when eins (schritte)))
      hell  (* 6 t)]
  (+ (* 100 farbe) hell))
;; === swap 3
(defop schritte [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [t     (+ (prev t 0) 1)
      eins  (= (mod t 2) 1)
      neu   (= t 7)
      farbe (reset-when neu (every-when eins (schritte)))
      hell  (* 8 t)]
  (+ (* 100 farbe) hell))
```

| | Werte in 8 Ticks |
| --- | --- |
| ohne Swap | 106, 112, 218, 224, 330, 336, 142, 148 |
| heute | hält an: „NR-60: Die Zelle in Zeile 6 hat im Körper keine eindeutige Stelle“ |
| K1 A | 106, 112, 218, **232, 340, 348, 156, 164** |
| K1 B | abgelehnt: 224, 330, 336, 142, 148 |

### FP-17 SZ-07 um 19:50: in der Pause den Akt ändern

Herkunft: [[SZ-07]], Ablauf um 19:50: „am Rechner wird der Akt Malen geändert, und `Lauf` bekommt eine Nummer; die Pause steht weiter, im Saal ist nichts zu sehen“, um 20:05: „Malen läuft dort weiter, wo es stand“. Das Programm ist `main` aus `korpus/neu/SZ-07-ein-abend.fuga`, verkleinert: `b` kommt aus einem `if` statt vom Port, `malen-akt` zählt, die Pause zeigt das Hundertfache. Die Nummer an `Lauf` lasse ich weg; sie ändert die Gestalt eines Werts, den eine Nachricht trägt, und darüber entscheidet E17 (Kasten `shapes`). Der Swap nach dem fünften Tick, in der Pause: `malen-akt` zählt in Zehnerschritten.

```fuga
(defenum Akt (Intro) (Malen) (Finale))
(defenum Betrieb (Aus) (Standby) (Show (a Akt)) (Pause (a Akt)))
(defop malen-akt [] -> Int
  (let [m (+ (prev m 0) 1)] m))
(let [n      (+ (prev n 0) 1)
      b      (if (< n 2) (Standby) (if (< n 4) (Show (Malen)) (if (< n 7) (Pause (Malen)) (Show (Malen)))))
      laeuft (is b Show)
      akt    (match b ((Show a) a) ((Pause a) a) (_ (Intro)))
      frisch (and laeuft (is (prev b (Aus)) Standby))
      show   (reset-when frisch
               (let [v (if laeuft
                         (match akt
                           ((Intro)  0)
                           ((Malen)  (malen-akt))
                           ((Finale) 0))
                         (prev v 0))]
                 v))
      bild   (match b
               ((Show _)  show)
               ((Pause _) (* 100 show))
               (_         0))]
  bild)
;; === swap 5
(defenum Akt (Intro) (Malen) (Finale))
(defenum Betrieb (Aus) (Standby) (Show (a Akt)) (Pause (a Akt)))
(defop malen-akt [] -> Int
  (let [m (+ (prev m 0) 10)] m))
(let [n      (+ (prev n 0) 1)
      b      (if (< n 2) (Standby) (if (< n 4) (Show (Malen)) (if (< n 7) (Pause (Malen)) (Show (Malen)))))
      laeuft (is b Show)
      akt    (match b ((Show a) a) ((Pause a) a) (_ (Intro)))
      frisch (and laeuft (is (prev b (Aus)) Standby))
      show   (reset-when frisch
               (let [v (if laeuft
                         (match akt
                           ((Intro)  0)
                           ((Malen)  (malen-akt))
                           ((Finale) 0))
                         (prev v 0))]
                 v))
      bild   (match b
               ((Show _)  show)
               ((Pause _) (* 100 show))
               (_         0))]
  bild)
```

| | Werte in 9 Ticks |
| --- | --- |
| ohne Swap | 0, 1, 2, 200, 200, 200, 3, 4, 5 |
| heute | hält an: „NR-40: der Zweig in Zeile 8 hat keinen Fall, der ihn allein nennt“ |
| jede Antwort von [[NR-40]], mit K1 A oder B | 0, 1, 2, 200, 200, 200, **12, 22, 32** (die Pause steht, Malen läuft dort weiter, wo es stand) |

Das ist der einzige Swap, den ein Szenario selbst beschreibt und den der Korpus betrifft; [[SZ-06]] beschreibt fünf, aber keiner berührt eine der fünf Fragen. Das ganze SZ-07 rechnet das Modell auch nach dem Bau nicht: Es hält vorher an `module`, `use`, den Geräten und, mit der Nummer an `Lauf`, an `shapes` an.

## K1 [[NR-60]]: Zelle, Zweig oder Ausdruck ohne eindeutige Stelle

**Frage.** [[NR-60]]: „Welche Stelle eine Zelle hat, deren Name an derselben Stelle zweimal gebunden wird, die keinen eigenen Namen hat und nicht der ganze Wert einer Bindung ist, oder die das Bit eines von zwei Zweigen an derselben Stelle ist, sagt der Text nicht, und ebenso wenig, ob ein Swap einen Ausdruck wiederfindet, dessen Text die alte Fassung nur an einer anderen Stelle hat.“

**Die Antworten.**

- **A, zuordnen wie Aufrufe ohne Bindung (Empfehlung).** So, wie [[SWAP-05]] Instanzen ordnet, die nur eine Nummer unterscheidet: „erst über den unveränderten Aufruf, Wert-Literale nicht mitgezählt, dann über die Reihenfolge der übrigen.“ Hier für Formen derselben Art, deren Zustand die Stelle nicht unterscheidet: zwei `let`, die denselben Namen binden; eine Form, deren Zelle keinen eigenen Namen hat, in einem Teil des Werts einer Bindung, wie `prev`, `every-when`, `every`, `retain` oder `xfade` mit `:time`; zwei `if`, `when` oder `match` nebeneinander. Ihr Zustand folgt ihnen, auch das Bit jedes ihrer Zweige. Kosten: Zwei solche Formen, die sich nur in Zahlen unterscheiden, ordnet allein die Reihenfolge. Wer sie umstellt, vertauscht ihren Zustand, auch wenn er sonst nichts ändert (Probe unten).
- **B, ein Verlust.** Der Swap findet eine solche Zelle nie wieder; mit `confirm` beginnt sie neu ([[SWAP-12]]). Kosten: Jeder Swap von SZ-01, SZ-05, SZ-08 und SZ-11 braucht eine Bestätigung, auch der auf dieselbe Fassung, und [[ZS-26]], [[ZS-28]] und [[SWAP-02]] hielten nicht mehr (siehe „Wurzeln und Konflikte“).
- C, ein Befund für zwei gleiche Namen an einer Stelle, nennt die Frage nur für den ersten Fall; es widerspräche den entschiedenen Beispielen von [[PREV-02]] und kommt nicht auf die Karte (siehe „Wurzeln und Konflikte“).

**Was die Antworten aus den Paaren machen.**

| Paar | A | B |
| --- | --- | --- |
| FP-01 SZ-05, Schwelle | geht durch, der zweite Besucher zählt in Tick 7 | abgelehnt; mit `confirm` wie A |
| FP-02 SZ-05, Ausdruck | geht durch | abgelehnt |
| FP-03 SZ-08, Zahl | geht durch, `links` 33, 44 | abgelehnt |
| FP-04 SZ-08, umstellen | geht durch | abgelehnt |
| FP-05 SZ-11, Dauer | geht durch, die Blende läuft langsamer weiter | abgelehnt, wegen der zwei `if` der Zeilen 92 und 93 |
| FP-16 SZ-01, `farbe` | geht durch, `farbe` zählt weiter | abgelehnt |
| jedes dieser Paare auf sich selbst ([[ZS-26]]) | ändert nichts | ohne `confirm` abgelehnt; mit `confirm` springt `farbe` in FP-16 um einen Schritt |
| FP-06, FP-09, FP-10 unter der Lesart „Position“ von K2 | wie unter „Fall“ | abgelehnt |
| FP-07, FP-08 unter der Lesart „Position“ von K2 | siehe K2 | abgelehnt |

**Probe: Text zuerst, dann die Reihenfolge.** Zwei `if` nebeneinander, jedes mit einem `(entered?)` in seinem Zweig; nach dem dritten Tick stellt der Swap sie um und ändert sonst nichts.

```fuga
(let [t (+ (prev t 0) 1)]
  (+ (if (< 0 t) (if (entered?) 100 1) 0) (if (< 5 t) (if (entered?) 1000 2) 0)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (if (< 5 t) (if (entered?) 1000 2) 0) (if (< 0 t) (if (entered?) 100 1) 0)))
```

| | Werte in 7 Ticks |
| --- | --- |
| ohne Swap | 100, 1, 1, 1, 1, 1001, 3 |
| heute | hält an: „NR-60: Ein Zweig hat im Körper keine eindeutige Stelle“ |
| A | 100, 1, 1, **100**, 1, 1001, 3: Ohne ihre Zahlen sehen beide `if` gleich aus, `(if (< _ t) …)`, also geht die Reihenfolge, und das neue erste `if`, `(< 5 t)`, bekommt den Zustand des alten ersten. Das zweite, `(< 0 t)`, bekommt den Zustand eines Zweigs, der nie lief, und tritt in Tick 4 noch einmal ein |
| B | abgelehnt; mit `confirm` beginnen beide neu, mit denselben Werten wie unter A |

Schreibt die neue Fassung die Schwelle des zweiten `if` als `(> t 5)`, unterscheidet der Text sie: Unter A findet jedes `if` sein altes, und die Werte sind die ohne Swap, 100, 1, 1, 1, 1, 1001, 3.

**Probe: Zellen ohne Namen in einem Teil des Werts.** Ein `retain` in einem `for-each` und ein `xfade` mit `:time` in einer Summe halten heute jeden Swap an:

```fuga
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    r.weight))
;; === swap 3
(let [t (+ (prev t 0) 1)
      xs (if (< t 3) [1 2] [2])]
  (for-each [r (retain xs :key (fn [x] x) :for 0.06666667)]
    (* 2.0 r.weight)))
```

```fuga
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))))
;; === swap 3
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.5))))
```

| | `retain`, 5 Ticks | `xfade`, 6 Ticks |
| --- | --- | --- |
| heute | hält an: „NR-60: Die Zelle in Zeile 3 hat im Körper keine eindeutige Stelle“ | hält an: „NR-60: Die Zelle in Zeile 4 hat im Körper keine eindeutige Stelle“ |
| A | `[1.0\|1.0]`, `[1.0\|1.0]`, `[1.0\|0.75]`, **`[2.0\|1.0]`, `[2.0\|0.5]`**: Das fehlende Element blendet weiter aus | 2.0, 2.0, 1.8125, **1.75, 1.625, 1.5**: Die Blende läuft weiter, mit dem neuen Wert |
| B | abgelehnt | abgelehnt |

**Der Ausdruck (P6).** Unter A findet der Swap auch einen Ausdruck wieder, den er verschiebt, über seinen unveränderten Text unter derselben Stelle, und er bleibt stehen; unter B rechnet er wie beim ersten Mal. Das Beispiel in [[INCR-09]]: `(+ n (count [1 2]))` wird `(+ 0 n (count [1 2]))`; heute hält der Bericht an, unter A steht `(count [1 2])` nach dem Swap. Einen Wert ändert das unter keiner Antwort ([[ZS-30]]); es geht nur um Rechenzeit. Deshalb hat dieser Teil keine eigene Karte.

**Derselbe Name zweimal (P5).** Zwei `let` nebeneinander, die denselben Namen binden, wie in den Beispielen von [[PREV-02]], schreibt kein Programm eines Szenarios oder des Korpus; `swap-durchspiel.md` hielt am 30.11.2026 fest: „Kein Name, der Zustand trägt, kommt in einem Körper zweimal vor.“ Unter A ordnet sie derselbe Satz wie die Zweige: Im Beispiel von [[NR-60]] zählt nach dem Swap das zweite `x` in Zwanzigerschritten. Auch dieser Teil hat keine eigene Karte.

**Empfehlung: A.** N8 sieht eine Nummer dort vor, wo Gleiche sonst nicht zu unterscheiden sind („Operator (mit Nummer, wo nötig)“), und [[SWAP-05]] sagt schon, wie sie gezählt wird. Die Reihenfolge und der Text sind die des umgeschriebenen Baums ([[REWRITE-02]]), damit `|>` und die geschachtelten Aufrufe, für die es steht, gleich aussehen und dieselbe Reihenfolge haben, wie [[ZS-26]] es verlangt; so liest auch [[RAND-02]] den Text (`text_order` in [[75-identity]]). Den Preis, dass zwei Formen, die sich nur in Zahlen unterscheiden, beim Umstellen ihren Zustand tauschen, zahlt [[SWAP-05]] heute schon für zwei Aufrufe ohne Bindung; unter B wäre stattdessen jeder Swap dieser Körper ein Verlust.

**Sätze, die der Bau bringt (unter A).**

- **SWAP-19** „Formen derselben Art, deren Zustand die Stelle nicht unterscheidet, ordnet der Swap zu wie Instanzen, die nur eine Nummer unterscheidet: erst über die unveränderte Form, Wert-Literale nicht mitgezählt, dann über die Reihenfolge der übrigen.“ Beispiele: das Beispiel von [[NR-60]] mit dem Swap ergibt 11, 22, 33, 54; die erste Probe oben in beiden Fassungen, 100 in Tick 4 nach der Reihenfolge und 1 über den Text; FP-04.
- **SWAP-20** „Der Zustand in einer Form, die SWAP-19 zuordnet, folgt ihr, auch das Bit jedes ihrer Zweige.“ Beispiele: FP-01, in dem „beginnt frisch“ nach dem Swap nicht noch einmal kommt (keine 1000 nach Tick 3); die zweite Probe oben, `retain` und `xfade`.
- **INCR-35** „Was von einem Ausdruck steht, ordnet der Swap zu wie den Zustand einer Form.“ Beispiel: das von [[INCR-09]] oben.

## K2 Der Zweig eines `xfade`

**Frage.** Welche Stelle hat ein Zweig von `xfade`? Kein Text sagt es. [[SWAP-09]] sagt es für `match`; für `xfade` sagt [[REWRITE-02]] nur, dass seine Stellen am umgeschriebenen Baum gebildet werden, und [[FADE-15]], dass es für ein `if` je Zweig und `lerp` steht. Im Modell hat ein Zweig von `xfade` keine eigene Stelle; deshalb hält es heute an [[NR-60]] an. Ich habe den Punkt als eigenen Punkt angelegt, weil seine Antwort entscheidet, ob [[NR-60]] dort überhaupt gilt.

**Die Antworten.**

- **Fall (Empfehlung).** Der Zweig eines `xfade` ist wie der eines `match` sein Fall, mit dem Satz von P1 für geschachtelte Muster; `_` ist der Rest. Kosten: Wer einen Fall umbenennt, verliert das Bit seines Zweigs und jede Zelle darin, deren Name im Körper nicht eindeutig ist ([[SWAP-10]]), außer ein Hinweis wie `:was` hält sie (Kasten `hints`); so ist es bei `match` schon.
- **Position.** Die Zweige sind die `if` des umgeschriebenen Baums, und K1 ordnet sie: erst über den unveränderten Zweig, dann nach der Reihenfolge. Kosten: Wer vor dem laufenden Zweig eine Szene einfügt und ihn im selben Swap umbaut, gibt seinen Zustand der neuen Szene, und er selbst beginnt neu; unter K1 B ist jeder Swap eines solchen `xfade` ein Verlust.

**Was die Antworten aus den Paaren machen.**

| Paar | Fall | Position |
| --- | --- | --- |
| FP-06 SZ-01, Zahl in `Drop` | `Drop` läuft weiter | läuft weiter |
| FP-08 SZ-01, `Drop` heißt `Absturz` (aus `swap-durchspiel.md`) | abgelehnt; mit `confirm` beginnt `Absturz` neu | läuft weiter: 3.0, 4.0, 5.0 |
| FP-07 SZ-01, Szene vor `Drop` einfügen und `Drop` umbauen (geschrieben, um zu trennen) | `Drop` läuft weiter: 6.0, 8.0, 10.0 | `Drop` beginnt neu: 2.0, 4.0, 6.0; sein alter Zustand geht an `Warmup` |
| FP-07, nur einfügen, nur umstellen, oder `Warmup` hinter `Drop` | läuft weiter | läuft weiter |
| FP-05 SZ-11, FP-09 und FP-10 07-szenen | dasselbe | dasselbe |

**Empfehlung: Fall.** Ein Zweig heißt in `match` und `xfade` gleich ([[MATCH-11]]), N8 schreibt ihn als Fall `(Sturm)`, und A5.3 verlangt es für genau diesen Swap; der entschiedene Schritt 4, aus dem [[SWAP-09]] stammt, nennt A5.3 als seinen Grund. Für FP-08 erwartet `swap-durchspiel.md` „Blendzustand neu“, und das gibt nur der Fall. Unter „Position“ hinge der Zustand an einer Reihenfolge, die man beim Schreiben nicht sieht, und das einzige, was sie gewinnt, ist das Umbenennen eines Falls, das ein Hinweis später auch für `match` lösen muss. Der Satz unten gilt am umgeschriebenen Baum: Das `if`, für das ein Zweig steht, trägt dort seinen Fall. Damit widerspricht er [[REWRITE-02]] nicht.

**Satz, den der Bau bringt (unter „Fall“).**

- **SWAP-22** „Der Zweig eines `xfade` ist wie der eines `match` sein Fall.“ Beispiele: FP-08 mit und ohne `confirm`, FP-07. Unter „Position“ bringt der Bau keinen Satz; dann folgt es aus [[REWRITE-02]], [[FADE-15]] und SWAP-19.

## P1 [[NR-40]]: der Zweig mit geschachteltem Muster

**Frage.** [[NR-40]]: „Wie die Stelle einer Zelle einen Zweig von `match` nennt, dessen Muster geschachtelt ist, sagt der Text nicht.“ Dazu, aus ihrem Text: „Ebenso hat ein Zweig, dessen Muster ein Name oder `_` ist, keinen Fall, mit dem N8 ihn nennen könnte.“

**Die Antworten** (aus der Frage): A, das ganze Muster; B, der äußere Fall und eine Nummer; C, die Nummer des Zweigs.

**Was sie aus den Paaren machen.** Nichts Verschiedenes: FP-11, FP-12, FP-13 und FP-17 geben unter A, B und C dasselbe. Im Korpus stehen geschachtelte Muster und `_` fast nur in einem `fn` eines `fold`, wo kein Zweig eine Zelle hält, und in SZ-07 an Zweigen ohne eigenen Zustand.

**Empfehlung: A, mit einer Verfeinerung.** Wo der Fall einen Zweig nicht allein nennt, nennt ihn sein ganzes Muster, und jeder Name darin zählt als `_`: `((Kommando (Weg id)) …)` heißt `(Kommando (Weg _))`, `(anders (zeige anders))` heißt `_`. Wo der Fall ihn allein nennt, wie bei `((Weg id) …)`, bleibt es beim Fall, wie heute. Die Frage schrieb unter A: „ein Zweig mit einem Namen oder `_` heißt nach diesem“. Nach der Verfeinerung verliert keine Zelle ihren Zustand, wenn jemand nur einen Namen im Muster umbenennt; ohne sie bliebe die Zelle nur, wo [[SWAP-10]] sie über ihren eindeutigen Namen findet. Und ein Name als ganzes Muster ist der Rest wie `_` ([[MATCH-01]] nennt beides „Muster“). Benennt jemand einen inneren Fall um, ist das ein Verlust wie heute bei einem äußeren, außer der Name der Zelle ist im Körper auf beiden Seiten eindeutig ([[SWAP-10]]). C widerspricht [[SWAP-09]] („nicht seine Position“); B hängt den Zustand an die Reihenfolge der Zweige mit demselben äußeren Fall. Der Satz sagt nicht, was „Fall“ heißt, das bleibt bei [[MATCH-01]]; er sagt nur, wie ein Zweig heißt, den sein Fall nicht allein nennt.

**Probe: ein Name im Muster und ein Name als ganzes Muster.** Jeweils heißen zwei Zellen im Körper `n`, damit [[SWAP-10]] die Zelle nicht schon über ihren Namen findet. Nach dem zweiten Tick heißt `id` jetzt `x`, und der Zweig zählt in Zwanzigerschritten statt in Zweierschritten:

```fuga
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Weg 2))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg id)) (let [n (+ (prev n 0) id)] n))
  (anders 0))
;; === swap 2
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Weg 2))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  ((Kommando (Weg x)) (let [n (+ (prev n 0) (* 10 x))] n))
  (anders 0))
```

Und ein Rest-Zweig, der `anders` heißt und nach dem zweiten Tick `rest`, mit Zehnerschritten statt Einerschritten:

```fuga
(defenum Licht (Hell) (Dunkel) (Rot))
(let [t (+ (prev t 0) 1)
      l (if (< t 100) (Rot) (Hell))]
  (match l
    ((Hell) (let [n (+ (prev n 0) 5)] n))
    (anders (let [n (+ (prev n 0) 1)] n))))
;; === swap 2
(defenum Licht (Hell) (Dunkel) (Rot))
(let [t (+ (prev t 0) 1)
      l (if (< t 100) (Rot) (Hell))]
  (match l
    ((Hell) (let [n (+ (prev n 0) 5)] n))
    (rest (let [n (+ (prev n 0) 10)] n))))
```

| | `id` wird `x`, 4 Ticks | `anders` wird `rest`, 4 Ticks |
| --- | --- | --- |
| heute | hält an [[NR-40]] an | hält an [[NR-40]] an |
| A mit Verfeinerung | 2, 4, **24, 44**: Die Zelle bleibt | 1, 2, **12, 22**: Die Zelle bleibt; ebenso mit `_` statt `rest` |
| A, wie die Frage es schrieb | abgelehnt; mit `confirm` 2, 4, **20, 40**: Die Zelle beginnt neu | abgelehnt; mit `confirm` 1, 2, **10, 20** |
| B und C | wie A mit Verfeinerung | wie A mit Verfeinerung |

Benennt derselbe Swap stattdessen den inneren Fall um, `Weg` in `Pfad`, lehnt A ihn ab, und mit `confirm` beginnt die Zelle neu (2, 4, 20, 40); unter B und C bleibt sie (2, 4, 24, 44). Das ist der Preis von A, den die Frage nennt.

**Satz, den der Bau bringt.**

- **SWAP-21** „Hat ein Zweig keinen Fall, der ihn allein nennt, nennt ihn an seiner Stelle sein ganzes Muster, und jeder Name darin zählt als `_`.“ Beispiele: die zwei Beispiele von [[NR-40]] mit Swap ergeben 1, 2, 3, 4 und 1, 2, 4, 6; das von [[SWAP-09]], das heute an [[NR-40]] anhält, 1, 2, 4, 6; die beiden Proben oben.

## P7 Die Aufrufstelle in einem Zweig ohne eigenen Fall

**Frage.** Auch die Aufrufstelle von `random` und `new-id` nennt die Zweige ([[RAND-02]]), nach P13 von [[ADR-0092]] „beim `match` `case:` und der Name des Falls“. Für einen Zweig, den sein Fall nicht allein nennt, sagt der Text nicht, was dort steht; das Modell hält dort heute an [[NR-40]] an, auch ohne Swap.

**Was es ergibt.** Kein Programm eines Szenarios oder des Korpus ruft `random` oder `new-id` in einem solchen Zweig; gezählt habe ich 12 solche Aufrufe in 192 Programmen, keiner davon in einem solchen Zweig.

**Empfehlung.** Nach `case:` steht das Muster, das den Zweig nach SWAP-21 nennt; ein Zweig, den sein Fall allein nennt, behält den Namen des Falls. Der Text von [[RAND-02]] bleibt, wie er ist, und jeder Weg, den es heute gibt, bleibt derselbe, etwa `/main/x/case:A#0` aus dem entschiedenen Beispiel; damit bleibt jede Zahl, die `random` heute gibt.

**Satz, den der Bau bringt.**

- **RAND-09** „Hat ein Zweig eines `match` keinen Fall, der ihn allein nennt, schreibt die Aufrufstelle nach `case:` sein ganzes Muster, mit `_` für jeden Namen darin.“ Beispiele: Mit den zwei Enums der Probe bei P1 haben in `(let [x (match (Kommando (Weg 2)) ((Kommando (Leeren)) 0.0) ((Kommando (Weg id)) (random)) (_ (random)))] x)` die beiden Aufrufe die Wege `/main/x/case:(Kommando (Weg _))#0` und `/main/x/case:_#0`; mit `anders` statt `_` ebenso `case:_`. Das entschiedene Beispiel von [[RAND-02]] mit `case:A` und `case:B` bleibt.

## P2 [[NR-42]]: die Zelle unter `_`

**Frage.** [[NR-42]]: „Wie die Stelle einer Zelle die Bindung nennt, wenn die Zelle im Ausdruck an `_` liegt, sagt der Text nicht.“

**Die Antworten** (aus der Frage): A, `_` mit Nummer, `(_ 2)`; B, die Position im `let`; C, kein Segment; D, keine Zelle unter `_`, sonst ein Fehler.

**Was sie aus den Paaren machen.** FP-14 (28-ledraum) gibt unter A, B und C dasselbe, und unter D ist es kein Fehler, weil die Schleife keinen Zustand hält; was dort eine Stelle braucht, sind die Instanzen des `for-each`, keine Zelle. Nur FP-15, das ich geschrieben habe, trennt sie: Unter A und B bekommt eine neue Schleife unter `_` den Zustand der alten, unter C nicht. `korpus/21-ablauf` bindet `lifecycle` an `_`; das gibt es nicht mehr, `kern.md` setzt dafür `(when (entered?) …)`, `falling`, `removed` und `retain`.

**Empfehlung: C, nicht A wie in der Frage.** Ein Ausdruck an `_` gibt der Stelle kein Segment, als stünde er ohne Bindung da. Dafür spricht der entschiedene Text: [[LET-09]] „`_` bindet nichts“, [[RAND-02]] für die Aufrufstelle „`_` bindet nichts ([[LET-09]]) und gibt keinen Namen“, und [[SWAP-05]] kennt schon „Aufrufe ohne Bindung“. Die Kosten, die die Frage für C nennt, „Zwei `_`, die denselben Operator rufen, sähen gleich aus“, trägt K1 A: Zwei solche Zellen ordnet SWAP-19 wie zwei Aufrufe ohne Bindung, und FP-15 zeigt, dass das die richtige Schleife trifft, wo A und B die falsche treffen. Den zweiten Teil der Kosten, den die Frage nennt, „eine Zelle unter `_` könnte mit einer Zelle unter der Bindung darum zusammenfallen“, trägt K1 A ebenso: Fällt sie mit einer anderen Zelle desselben Namens zusammen, ist das der erste Fall von [[NR-60]] (P5), und SWAP-19 ordnet beide. Die Probe dazu: ein `_` und darunter ein Ausdruck ohne Bindung, beide mit einer Zelle `n`; nach dem zweiten Tick zählt die zweite in Zwanzigerschritten.

```fuga
(let [_ (let [n (+ (prev n 0) 1)] n)]
  (let [n (+ (prev n 0) 10)] n))
;; === swap 2
(let [_ (let [n (+ (prev n 0) 1)] n)]
  (let [n (+ (prev n 0) 20)] n))
```

Heute hält das Modell an [[NR-42]] an; unter C mit K1 A ergibt es 10, 20, **40, 60**: Die zweite Zelle zählt weiter, mit dem neuen Schritt. D bringt die Kosten zurück, die Antwort 2 von [[NR-30]] hatte und die Johannes nicht gewählt hat: ein Name, den niemand liest.

**Satz, den der Bau bringt.**

- **SWAP-23** „Ein Ausdruck an `_` gibt der Stelle kein Segment.“ Beispiele: das Beispiel von [[NR-42]] mit Swap ergibt 2, 2, 3, 3; das von [[SWAP-08]], das heute an [[NR-42]] anhält, 1, 1, 1, 2; FP-14; FP-15; die Probe oben. „Ausdruck an `_`“ statt „Bindung an `_`“, weil `_` nach [[LET-09]] nichts bindet.

## P3 [[NR-91]]: ein Name als ganzes Muster eines `xfade`

**Frage.** [[NR-91]]: „Was ein Name als ganzes Muster eines Zweigs von `xfade` bindet, wenn mehrere Einträge der Gewichte diesen Zweig treffen, sagt kein entschiedener Text.“

**Die Antworten** (aus der Frage): 1, es ist ein Fehler; 2, der Name bindet den Wert des Eintrags mit dem größten Gewicht; 3, der Zweig läuft einmal je Eintrag, mit dessen Gewicht.

**Was sie ergeben.** Kein Programm eines Szenarios oder des Korpus schreibt das; wo ein `xfade` einen Rest braucht, steht `_` (SZ-11, 07-szenen). Gerechnet an einem Programm, das ich geschrieben habe: Ein Rest-Zweig rechnet aus dem Fall eine Helligkeit, `Rot` gibt 1, `Gruen` 2, `Blau` 4.

```fuga
(defenum Farbe (Rot) (Gruen) (Blau))
(defop hell [(f Farbe)] -> Float
  (match f ((Rot) 1.0) ((Gruen) 2.0) ((Blau) 4.0)))
(let [t (+ (prev t 0) 1)
      f (if (< t 3) (Rot) (if (< t 5) (Gruen) (Blau)))]
  (xfade f :time 0.06666667 ((Rot) 0.0) (andere (hell andere))))
```

| | Werte in 6 Ticks |
| --- | --- |
| heute | hält an: „NR-91: der Name andere als ganzes Muster eines Zweigs von xfade in Zeile 6“ |
| 1, Fehler | `E-MUSTER-04` in Zeile 6 |
| 2, größtes Gewicht | 0.0, 0.0, 0.5, 1.0, **1.3333333730697632**, 4.0 |
| 3, je Eintrag | 0.0, 0.0, 0.5, 1.0, **2.0**, 4.0 |

Im fünften Tick trifft der Rest-Zweig zwei Einträge, `Gruen` und `Blau`, und beide sind gleich schwer. Unter 2 sagt die Antwort nicht, welcher dann „das größte Gewicht“ hat; gerechnet habe ich mit dem ersten, `Gruen`, und der Rest zeigt dessen Helligkeit für sein ganzes Gewicht. Unter 3 läuft er für jeden Eintrag einmal. Die Beispiele von [[NR-91]] selbst geben unter 2 und 3 dasselbe, weil ihr Zweig den Namen nicht liest.

Ohne Namen schreibt man den Rest-Zweig mit `_` und liest den Fall über das erste Argument des `xfade`, `(_ (hell f))`. Das ist nicht dasselbe wie unter 2 oder 3: `f` ist der Wert, auf den das `xfade` gerade blickt, und nicht der Wert eines Eintrags.

| `(_ (hell f))` statt `(andere (hell andere))` | Werte in 6 Ticks |
| --- | --- |
| heute und nach dem Bau | 0.0, 0.0, 0.5, 1.0, **2.6666667461395264**, 4.0: im fünften Tick schon `Blau` für das ganze Gewicht des Rests |

Mit `_` statt des Namens und sonst unverändert, `(_ (hell andere))`, läuft das Programm nicht: `andere` ist dann ein Name, den nichts bindet.

**Empfehlung: 1, ein Fehler.** Kein Programm braucht es, und aus einem Fehler kann später jede der beiden Bedeutungen werden, ohne dass ein Programm bricht; umgekehrt nicht. Antwort 3 liest [[FADE-10]], „das Gewicht eines Zweigs ist die Summe seiner Einträge“, und [[FADE-15]], „`if` pro Zweig“, neu, denn der Zweig liefe mehrmals; Antwort 2 versteckt den Sprung. Kosten: eine Ausnahme von [[MATCH-02]]; die Meldung sagt, dass ein Zweig von `xfade` seinen Wert nicht über einen Namen als ganzes Muster bindet und dass `_` mit dem ersten Argument des `xfade` den Wert liest, auf den es gerade blickt. Der Fehler gilt auch ohne `:time`, wo nur ein Eintrag den Zweig trifft ([[FADE-06]]), damit ein Programm nicht erst beim Blenden falsch wird.

**Satz, den der Bau bringt.**

- **FADE-49** „Ein Name als ganzes Muster eines Zweigs von `xfade` ist ein Fehler.“ Code `E-MUSTER-04`. Beispiele: die zwei Beispiele von [[NR-91]] bekommen den Befund in Zeile 4 und Zeile 2; das Programm oben bekommt ihn in Zeile 6; `(_ (hell f))` rechnet wie in der Tabelle, ohne Befund; mit `(_ 3.0)` als Rest rechnet es 0.0, 0.0, 0.75, 1.5, 2.0, 3.0.

## P4 [[NR-97]]: Zeit und Gewicht bei `retain`

**Frage.** [[NR-97]]: „Ein fehlendes Element bleibt in `retain`, solange die Summe von `tick-dt` kleiner als t Sekunden ist ([[FADE-43]]), und es fällt weg, wenn sein Gewicht 0 erreicht ([[FADE-44]]); was gilt, wenn das in verschiedenen Ticks geschieht oder t höchstens 0 ist, sagt kein entschiedener Text.“

**Die Antworten** (aus der Frage): 1, das Gewicht entscheidet; 2, die Zeit entscheidet, das Gewicht bleibt dazwischen bei 0; 3, das Gewicht ist 1 weniger der Summe geteilt durch t, genau gerechnet und dann gerundet. Für t höchstens 0 dazu: Das Element fällt sofort weg.

**Wie oft es vorkommt.** Gerechnet für 130 Paare aus zehn Tickraten (24, 25, 30, 50, 60, 90, 100, 120, 144 und 240 Hz) und dreizehn Werten von t (0.05, 0.1, 0.2, 0.25, 0.3, 0.5, 0.75, 1, 1.5, 2, 3, 5 und 10 s): In 61 enden Zeit und Gewicht nicht im selben Tick, immer um genau einen Tick, mal endet das Gewicht früher, mal später. Bei 60 Hz betrifft es 9 der 13 Werte, etwa `:for 1.0` und `:for 2.0`, wie in 03-foyer, wo das Gewicht später endet, und `:for 0.1`, wo es früher endet; bei `:for 0.5`, wie in SZ-03, enden beide zugleich.

| 60 Hz | letzter Tick, in dem das Element fehlt und noch da ist | Gewicht dort |
| --- | --- | --- |
| `:for 2.0`, 1: Gewicht | 120. Tick | 6.165355444e-07 |
| `:for 2.0`, 2: Zeit | 119. Tick | 0.008333950303 |
| `:for 0.1`, 1: Gewicht | 5. Tick | 0.1666665822 |
| `:for 0.1`, 2: Zeit | 6. Tick | 0 |
| `:for 0.1`, 3: genau | 6. Tick | 1.490116119e-08 |

Das Beispiel von [[NR-97]] (`:for 0.06666667`, 6 Ticks): unter 1 `…, [1.0|0.25], [1.0]`; unter 2 `…, [1.0|0.25], [1.0|0.0]`; unter 3 `[1.0|1.0], [1.0|1.0], [1.0|0.75], [1.0|0.5], [1.0|0.2500000298], [1.0|5.215406e-08]`. Mit `:for 0.0` unter jeder Antwort `[1|2], [1|2], [2], [2], [2], [2]`.

**Empfehlung: 2, die Zeit entscheidet.** [[FADE-43]] ist der Satz, der sagt, wie lange ein Element bleibt; [[FADE-44]] gibt ihm ein Gewicht („Dazu hat jedes Element das Feld `weight`“). Unter 2 hält `retain … :for 2.0` genau zwei Sekunden, wie es dasteht, und das Gewicht rechnet weiter so, wie [[FADE-44]] es sagt, Tick für Tick; es wird nur nie kleiner als 0, wie [[FADE-32]] es für `xfade` sagt („jedes bleibt zwischen 0 und 1“). Unter 3 enden beide stets zugleich, aber das Gewicht rechnet anders, als [[FADE-44]] es beschreibt, und sein entschiedenes Beispiel ändert sich im letzten Bit. Unter 1 bleibt ein Element manchmal einen Tick länger und manchmal einen Tick kürzer, als [[FADE-43]] sagt. Der Preis von 2: Wo das Gewicht vor der Zeit 0 erreicht, darf es nicht weiter fallen, eine Ausnahme vom Schritt, den [[FADE-44]] nennt; das sagt FADE-51. Für t höchstens 0 braucht 2 keinen eigenen Satz: [[FADE-43]] lässt das Element sofort wegfallen, und ein Gewicht wird nur für ein Element gerechnet, das bleibt; durch 0 geteilt wird nie.

**Sätze, die der Bau bringt.**

- **FADE-50** „Wann ein fehlendes Element wegfällt, sagt allein die Zeit, auch wo sein Gewicht früher oder später 0 erreicht.“ Beispiele: die zwei Beispiele von [[NR-97]]; `:for 2.0` bei 60 Hz, wo das Element im 120. Tick wegfällt.
- **FADE-51** „Das Gewicht eines fehlenden Elements wird nie kleiner als 0.“ Beispiel: `:for 0.1` bei 60 Hz, im sechsten Tick, in dem das Element fehlt: Nach dem Schritt von [[FADE-44]] allein wäre das Gewicht -8.940696716308594e-08, nach FADE-51 ist es 0.0. Das Beispiel von [[NR-97]] zeigt FADE-51 nicht, denn dort erreicht das Gewicht 0.0 schon nach [[FADE-44]] allein.

## Was der Bau ändert

Erst auf dein Wort, nach den Karten, in diesem Pull Request:

- **Die Entscheidung ADR-0108** mit den Antworten zu K1 und K2, jedem Punkt ohne Karte einzeln und den Verfeinerungen unten; versiegelt.
- **Zehn Sätze** unter den Empfehlungen: SWAP-19 bis SWAP-23 in [[69-swap]], INCR-35 in [[71-incremental]], FADE-49 bis FADE-51 in [[63-transitions]] und RAND-09 in [[75-identity]]; jeder mit Beispielen aus seinem Wortlaut, darunter die Paare und Proben dieses Dokuments. Unter „Position“ bei K2 entfällt SWAP-22.
- **Die fünf Fragen** werden `answered`, mit deinen Worten und dem Datum.
- **Beispiele, die heute anhalten, bekommen Werte:** drei von [[SWAP-08]] an [[NR-60]] und eins an [[NR-42]], eins von [[SWAP-09]] an [[NR-40]] und drei an [[NR-60]] (4, 5, 6, 7; ohne `confirm` abgelehnt mit 4, 5, 6, 6; 5, 6, 6, 6), eins von [[SWAP-18]] an [[NR-60]], der Bericht in [[INCR-09]]; die Beispiele der fünf Fragen ziehen in die neuen Regeln. Das macht den Pull Request Klasse C ([[ADR-0033]]).
- **Prosa, die die Fragen nennt:** [[ZS-26]] (Zeile 45: „Nicht verglichen wird, … wo das Modell den Swap nicht rechnet, wie an einem `prev` ohne eigenen Namen“), [[FADE-11]] (Zeile 23), [[FADE-43]] und [[FADE-44]] (Zeile 37), [[LET-09]] (Zeile 102), [[SWAP-08]] (Zeilen 50 und 72), [[SWAP-09]] (Zeilen 33 und 49), [[SWAP-18]] (`implementation` und Zeile 38), [[INCR-09]] (Zeile 168) und die Einbettungen der Fragen in [[30-names]], [[58-match]], [[63-transitions]] und [[69-swap]]. Wo eine dieser Notizen entschieden ist, ändert sich nur ihre Erklärung, nie der Satz oder ein entschiedenes Beispiel. Der Treiber von [[ZS-26]] vergleicht danach auch dort, wo er heute nicht vergleicht.
- **Das Modell:** In [[69-swap]] gibt `case_of` einem Zweig, den sein Fall nicht allein nennt, sein Muster (SWAP-21) und jedem anderen weiter den Namen seines Falls; `walk` gibt den Zweigen eines `xfade` ihren Fall (SWAP-22) und einem Ausdruck an `_` die Stelle, die er ohne Bindung hätte (SWAP-23); `found` und `moved` ordnen, was die Stelle nicht unterscheidet, mit derselben Zuordnung wie `instances` in [[SWAP-04]] (SWAP-19, SWAP-20); in [[71-incremental]] findet `shifted` einen verschobenen Ausdruck so wieder (INCR-35); in [[63-transitions]] meldet `scan_xfade` `E-MUSTER-04` (FADE-49), und `eval_retain` lässt ein Element mit der Zeit wegfallen und hält das Gewicht bei 0 (FADE-50, FADE-51). `labels_of` in [[RAND-02]] schreibt nach `case:` das Muster, wo `case_of` eins gibt (RAND-09). Der Text von [[RAND-02]] ändert sich nicht.
- **Prüfwerkzeuge** ändern sich nicht; ein neuer Check kommt nicht dazu.

**Verfeinerungen, die du nicht einzeln genannt hast** (AGENTS.md Regel 14):

1. P1: Das ganze Muster nennt einen Zweig nur dort, wo sein Fall ihn nicht allein nennt; sonst bleibt es beim Fall, wie heute. Namen im Muster zählen als `_`, und ein Name als ganzes Muster heißt `_`, nicht nach sich selbst, wie die Frage unter A schrieb.
2. K1: Text und Reihenfolge sind die des umgeschriebenen Baums, `|>` gelesen als die Aufrufe, für die es steht. Zwei Formen sind also auch dann gleich, wenn die eine `|>` schreibt und die andere verschachtelt.
3. K1: „Formen derselben Art“ heißt derselbe Kopf am umgeschriebenen Baum: `let`, `if` (auch für ein `when`, das für ein `if` steht), `match` und jede Form, deren Zelle keinen eigenen Namen hat, wie `prev`, `every-when`, `every`, `retain` und `xfade` mit `:time`; unter „Position“ von K2 auch die `if` eines `xfade`.
4. P7: Die Aufrufstelle schreibt einen solchen Zweig als `case:` und sein Muster, mit `_` für jeden Namen; jeder Weg, den es heute gibt, bleibt.
5. P2: Zwei Zellen, die unter C an dieselbe Stelle fallen, ordnet SWAP-19.
6. P3: Der Fehler gilt auch ohne `:time`.
7. P4: Für t höchstens 0 wird kein Gewicht gerechnet.
8. P5 und P6 folgen der Antwort von K1, ohne eigene Karte.

## Nicht in diesem Paket

- **Die Zeichenfolge einer Stelle.** N8 lässt sie Stufe 0 offen; dieses Paket sagt nur, was sie unterscheiden muss. Wie ein Hinweis eine Stelle schreibt, gehört zum Kasten `hints`.
- **Hinweise beim Swap** (`:was`, `Moved`, `Keep`, Kasten `hints`): Sie würden die Kosten von P1 und K2 tragen, das Umbenennen eines Falls. Ebenso die vierte Änderung von [[SZ-06]], `spur` wird `nachbild`: heute ein Verlust ohne Hinweis.
- **Die Gestalt alter Werte** (E17, Kasten `shapes`): die Nummer an `Lauf` in SZ-07 um 19:50 und das Gewicht, das ein blendendes `xfade` für einen umbenannten Fall gespeichert hat. Das Durchspielen der Szenarien fand am 22.12.2026, dass das Modell bei einem Swap, der einem Record ein Feld gibt, abstürzt (`KeyError: 'nr'`), statt nach [[SWAP-11]] („In beiden Fällen nur bei verträglichem Typ, sonst entscheidet E17.“) am Kasten `shapes` anzuhalten. Der Absturz ist ein Fehler des Modells und kein Punkt dieses Pakets; Issue #353 nimmt ihn auf, zusammen mit zwei anderen Fehlern im Code von [[69-swap]] (ein `for-each` in einem `for-each` verliert beim Swap seinen Zustand, und der Swap stürzt an `|>` mit einem `for-each` ab). Was die Zelle dann hält, nennt #353 eine Frage dieses Pakets. Das sehe ich anders: Es sagt E17 (`nd-abschluss.md`, Block 2, entschieden am 01.12.2026); das Modell kennt es noch nicht, und [[ADR-0074]] nennt die Gestalt alter Werte ausdrücklich als eigenes späteres Thema. Eine offene Frage ist es also nicht, sondern ein Bau von E17. #353 und der Bau dieses Pakets ändern beide den Code von [[69-swap]]; wer später kommt, passt sich an.
- **Was `main` nach einem Neustart zuerst liest.** Das Durchspielen fand in SZ-05, dass `main` nach einem Neustart ein Bild lang das `:init` eines Ports zeigt, obwohl die Island mit `:resume true` richtig weiterrechnet. Das sagt entschiedener Text schon: [[ADR-0074]] Z3, „`main` hat keinen Kopf und beginnt nach jedem Neustart neu; eine Nachricht aus dem alten Lauf kommt im neuen nicht an.“, und das entschiedene Beispiel von [[STORE-21]] zeigt nach dem Neustart `[0|false]`, die `:init`. Wer das ändern will, schlägt eine neue Entscheidung zu Z3 vor; mit dem Swap hat es nichts zu tun.
- **Der Ablauf eines Swaps** (Plan, Bewährungszeit, Kasten `probation`) und die Show-Engine.
- **Die ganzen Szenarien im Modell:** Sie halten vorher an `module`, `use`, Geräten und der Bibliothek an; dafür sind die Paare verkleinert.
- **Was ein Wert-Literal ist.** Die Durchsicht des Pakets Kern-Rest (PR 343) fand am 22.12.2026: [[SWAP-05]] vergleicht den unveränderten Aufruf „Wert-Literale nicht mitgezählt“, `masked` im Modell lässt aber jede Zahl weg, auch eine Kapazität, die nach kern 3 Nr. 9 und W8 Regel 4 eine Strukturstelle ist. `(- (teile 2) (teile 5))` mit `(pool Teil :capacity n)` im Körper, nach dem dritten Tick umgestellt zu `(- (teile 5) (teile 2))`, ergibt heute 0, 0, -1, -2, -3: Die Zellen gehen nach der Reihenfolge, nicht mit ihrer Kapazität. Ob eine Strukturstelle ein Wert-Literal ist, sagt kein Text; das ist eine eigene Frage zu einem entschiedenen Satz, kein Punkt dieses Pakets, denn keine Empfehlung hier hängt von ihr ab. Eine Notiz dazu gibt es noch nicht; ich schlage vor, sie als eigene Frage anzulegen (Skill `open-question`), mit dem Programm oben als Beispiel. SWAP-19 übernimmt den Begriff wörtlich, und was die Frage für [[SWAP-05]] beantwortet, gilt dann auch dort.

## Belege

Gerechnet am 22.12.2026 auf `main` bei a08912d, zuerst bei c2fef68; zwischen beiden ändert sich kein Ergebnis.

- **Heute:** `python model/spec.py run PROGRAMM --ticks N` für jedes Paar; die Meldungen oben sind seine Ausgabe.
- **Je Antwort:** Ein Werkzeug im Container, nicht im Pull Request, lädt das Modell (`Spec(...).load()`) und tauscht im Modul von [[69-swap]] `case_of`, `walk`, `found` und `moved` je Antwort aus, für K1 B, für P2 und für die Lesarten von K2; für [[NR-91]] `eval_xfade` und `scan_xfade`. Dann rechnet es jedes Paar mit dem Swap des Modells (`run_session`). Für [[NR-97]] rechnet es die Gewichte mit dem `-` und `/` des Modells in binary32 und die Zeit mit `tick-dt` als ganzer Zahl, wie [[FADE-43]] sie summiert. Die Zählung, wo es heute anhält, liest jedes Programm unter `brainstorming/korpus/` über den Treiber des Korpus und prüft je Körper mit Zustand die Formen der fünf Fragen; ebenso die Zählung zu P7 (12 Aufrufe von `random` und `new-id` in 192 Programmen).
- **Von Hand:** Der Skill `run-package` verlangt, die Ergebnisse von Hand auszurechnen. Hier rechnete sie das Werkzeug; von Hand nachgerechnet habe ich FP-01 unter A (der zweite Besucher in Tick 7), FP-07 unter beiden Lesarten und die erste Probe bei K1. Alle anderen Werte stammen allein aus dem Werkzeug. Für die Wege unter RAND-09 tauscht es `case_of` in `site_texts` ([[RAND-02]]) aus.
- **[[ZS-26]]:** jedes Paar, seine alte Fassung auf sich selbst, jedes Leerzeichen verdoppelt, wie `null_swap` in [[ZS-26]] es baut, mit `confirm` nach dem dritten Tick und ohne `confirm` nach dem zweiten; nach der Durchsicht unter den Empfehlungen noch einmal für jeden `fuga`-Block hier, auch die Proben.
- **Offene Pull Requests und Issues:** Keiner ändert die fünf Fragen, [[69-swap]], [[63-transitions]], [[71-incremental]] oder [[RAND-02]]. Berührt werden nahe Stellen: PR 343 (Kern-Rest) gibt in [[58-match]] jedem Zweig eines `match` ein Bit für `(entered?)` und verweist für dessen Stelle über einen Swap auf dieses Paket; das ändert keine Empfehlung, denn SWAP-21 nennt auch diesen Zweig. PR 345 lässt ein `prev` auf einen Feldpfad die Zelle seines Namens lesen ([[PREV-02]]); ein solches `prev` ist danach keine Zelle ohne eigenen Namen mehr, und K1 trifft es nicht. PRs 321 und 334 ändern [[RAND-05]] in [[75-identity]], nicht [[RAND-02]]. Issue #353 ändert den Code von [[69-swap]] (siehe „Nicht in diesem Paket“), Issue #352 den von [[INCR-09]] ohne Swap. Keiner nimmt die Nummern ADR-0108, SWAP-19 bis SWAP-23, INCR-35, FADE-49 bis FADE-51, RAND-09 oder `E-MUSTER-04`; PR 343 nennt ADR-0108 als die Nummer dieses Pakets.

## Was danach passiert

1. Du liest das Dokument, am besten erst die Lesefassung.
2. Wenn du so weit bist, kommen die zwei Karten, K1 zuerst, eine nach der anderen. Die Punkte ohne Karte entscheidet dein Merge.
3. Dann baue ich in diesem Pull Request, mit einer Durchsicht mit frischem Blick, und nenne ihn dir mit Nummer, Klasse und letztem Commit. Gemergt wird nur auf dein „merge PR“ mit seiner Nummer.

## Nachtrag vom 22.12.2026, 15:42 UTC: Was ein Wert-Literal ist, ist schon entschieden

Nach der Antwort zu K1, vor der zu K2. Unter „Nicht in diesem Paket“ sage ich, ob eine Strukturstelle ein Wert-Literal ist, sage kein Text. Das stimmt nicht; ich hatte die Tabelle der Wörter nicht gelesen. Zwei entschiedene Texte sagen es:

- `nd-abschluss.md`, Block 4 („entschieden am 01.12.2026“), N23, Tabelle: „strukturell; das Literal dort ist ein Struktur-Literal, jedes andere ein Wert-Literal“, für die „Eigenschaft eines Parameters oder einer Angabe: Ein Literal dort ist Struktur (W8 Regeln 2 und 4, K6)“.
- `korpus/befunde.md`, W8 Regel 4 („entschieden“): „Dazu gehören Typen, Größen, Kapazitäten und Obergrenzen (`:capacity`, `:max`, Tiefe von `history`), Takte, Schrittzahlen, …“ und „für Operatoren in Fuga folgt es aus dem Körper“.

In `(teile 2)` ist die 2 also ein Struktur-Literal, denn `n` geht in `:capacity`, und [[SWAP-05]] zählt sie mit: Jeder der beiden Aufrufe findet seinen unveränderten wieder. Mit einem Pool auf der CPU (`(pool Teil :capacity n :domain :cpu)`) ergibt das Programm dann 0, 0, -1, 2, 3; das Modell gibt 0, 0, -1, -2, -3. Der Satz „Wert-Literale sind Zahlen, Bools und Strings.“ in der Notiz von [[SWAP-05]] ist Erläuterung, kein Wortlaut, und hier zu weit; ihre entschiedenen Beispiele gelten unter beiden Lesarten, denn keines hat ein Struktur-Literal.

Es ist also ein Fehler des Modells und keine offene Frage; eine Notiz `NR-…` dazu gibt es nicht, sondern Issue #369 (Art `bug`). Für dieses Paket ändert sich nichts: SWAP-19 übernimmt „Wert-Literale nicht mitgezählt“ wörtlich und damit auch diese Bedeutung, und in keinem Paar und keiner Probe hier unterscheiden sich zwei Formen in einem Struktur-Literal. Unter der Antwort zu K1 findet der Swap damit auch zwei Formen, die sich nur in einem Struktur-Literal unterscheiden, am unveränderten Text wieder; ihren Zustand tauschen nur solche, die sich allein in Wert-Literalen unterscheiden.

## Nachtrag vom 22.12.2026, 20:17 UTC: INCR-35 heißt INCR-40

Nach beiden Karten und nach dem Bau. Die Regel, die dieses Dokument INCR-35 nennt („Was von einem Ausdruck steht, ordnet der Swap zu wie den Zustand einer Form.“), heißt im Bau INCR-40. PR 426 (feste Werte) vergibt INCR-35 bis INCR-39 für andere Regeln, und beide Pull Requests kommen gemeinsam nach `main`. Der Satz, die Beispiele und die Empfehlung bleiben, wie sie sind.
