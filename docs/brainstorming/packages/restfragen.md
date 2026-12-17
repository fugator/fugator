# Restfragen: Fragen zum Entscheiden

Paket Restfragen, [Issue #204](https://github.com/fugator/fugator/issues/204). Stand vor der ersten Karte: 15.12.2026, geprüft an `main` bei 208e4a1, also mit den Paketen Raster und GPU und Islands. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket nimmt die offenen Fragen auf `main`, die kein Paket beantwortet. Johannes hat es am 14.12.2026 um 18:28 UTC so gewollt („Die 2 Vorschläge mach wir so“, auf den Vorschlag eines kleinen Pakets „Restfragen“ für die Fragen ohne Paket; der Vorschlag sagte dazu: „mit Karten nur dort, wo es wirklich eine Wahl gibt“). Damals zählte `python model/spec.py queue` vierundzwanzig offene Fragen; seit den Merges der Pakete Raster und GPU und Islands sind es sechsunddreißig. Zwölf davon nimmt das Paket:

| Frage | Kapitel | worum es geht | aus |
| --- | --- | --- | --- |
| [[NR-43]] | 10-reading | Blätter wie `08:00` | ADR-0036, ADR-0050 |
| [[NR-47]] | 53-purity | der Code, wo der Host eine Deklaration außerhalb eines Ticks auswertet | ADR-0042 |
| [[NR-48]] | 52-defop | `_` als Name eines `defop` oder eines seiner Parameter | ADR-0036, ADR-0040 |
| [[NR-55]] | 64-collections | `min-of` und `max-of` mit `0.0` und `-0.0` | ADR-0052 |
| [[NR-56]] | 48-for-each | zwei Binder eines `for-each` mit demselben Namen | ADR-0052 |
| [[NR-57]] | 64-collections | `(entered?)` im Körper eines `for-each` als Zustand | ADR-0052, ADR-0042 |
| [[NR-61]] | 64-collections | eine Grenze unter null | ADR-0052 |
| [[NR-62]] | 64-collections | eine `Seq` oder ein Pool hinter der ersten Sammlung eines `for-each` mit `:key` | ADR-0052 |
| [[NR-65]] | 62-effects | ein Operator sendet an ein Ziel, das es für ihn nicht gibt | ADR-0041 |
| [[NR-66]] | 62-effects | ein `when`, wo keine Wirkung stehen darf | ADR-0041 |
| [[NR-67]] | 62-effects | `output` in einem Operator, den ein `every-when` aufruft | ADR-0041 |
| [[NR-71]] | 64-collections | eine `Seq` als Ziel von `append` | ADR-0052 |

[[NR-48]] stand im Vorschlag nicht unter den elf Fragen ohne Paket, weil das Paket Typen (Pull Request 191) sie in seiner Tabelle „Nicht in diesem Paket“ nennt: „`_` an der Stelle eines Parameters im `defop` (NR-48) | Namen | bei der Frage“. Das Paket Namen ist aber schon entschieden ([[ADR-0040]], gemergt am 11.12.2026), und kein anderes Paket nimmt die Frage; deshalb steht sie hier. Die übrigen offenen Fragen nennt der Abschnitt „Nicht in diesem Paket“, jede mit ihrem Grund.

**Stand.** Jede der zwölf Fragen liegt als Notiz in `docs/spec/`, mit ihren Programmen, dem, was der Text sagt, und ihren Antworten; dieses Dokument wiederholt davon nur, was eine Entscheidung braucht, und nennt dazu die Sätze, die Regeln werden sollen. Das Modell hält an jeder Frage an: auf `main` bei 208e4a1 an 73 Beispielen der Spezifikation (`open=NR-…`), davon 22 an [[NR-57]], 15 an [[NR-71]] und 12 an [[NR-43]]. Die Werte unten habe ich aus den Sätzen der Antworten gerechnet und, wo es ging, mit `spec.py run` an einem Stellvertreter nachgerechnet, einem Programm, das nach entschiedenen Regeln tut, was die Antwort sagt; welcher es jeweils war, steht im Abschnitt „Belege“. Code trägt noch keine Datei.

**So liest du es.** Sieben Fragen bekommen eine Karte: [[NR-57]] ist ein Zweifel, an dessen Antwort viele Regeln außerhalb des Pakets hängen; an [[NR-47]], [[NR-71]] und [[NR-48]] verlangen zwei entschiedene Texte Verschiedenes, das sind Konflikte; [[NR-65]], [[NR-43]] und [[NR-67]] sind Zweifel. Die übrigen fünf beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln mit ihren Regeln (ADR-0047 Satz 4). Der Abschnitt „Einteilung“ sagt zu jeder, warum.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält unter jeder Empfehlung: Keine macht einen Wert von etwas abhängig, das nicht im Argument des Ticks steht; unter [[NR-55]] Antwort 1 entscheidet die feste Reihenfolge des Baums ([[COLL-52]]). Die Gesetze [[ZS-20]] bis [[ZS-23]] verlangen, dass ein umhülltes Programm „dieselben Werte und Fehler“ gibt wie `p`: Die Empfehlungen geben einem Programm `p` und dem umhüllten Programm dieselben Fehler, denn jeder hängt an einer Stelle im Text von `p`, nicht an der Hülle; ein Hinweis wie unter [[NR-67]] ist kein Fehler. [[ZS-24]] sagt, dass `prev` um einen Tick verschiebt, und gilt nur für Werte der Art `Int`, `Float` oder `Bool`; keine Empfehlung ändert, was `prev` mit ihnen tut. [[ZS-19]] und [[ZS-25]] berührt das Paket nicht. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen, die Konflikte und, was zweifelhaft ist (ADR-0047 Satz 1 und 2). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist.

| Karte | Frage | Art | entschiedener Text, den sie berührt |
| --- | --- | --- | --- |
| 1 | [[NR-57]] `(entered?)` im Körper eines `for-each` | Zweifel: Ein entschiedener Satz trägt zwei Lesarten. Eine Wurzel dieses Pakets ist die Frage nicht, denn die Regeln, die an ihrer Antwort hängen, gehören anderen Paketen: [[COLL-55]] bis [[COLL-58]], [[EACH-31]], [[EACH-32]], [[PREV-06]] mit [[EACH-14]], [[FN-02]], [[DEFOP-18]], [[DEFOP-19]], dazu Beispiele der Pakete Islands und Typen ([[PORT-31]], FN-15). Weil das zweifelhaft ist, bekommt sie eine Karte (ADR-0047 Satz 2). | kern 4.4 Nr. 5: „Das Bit ist Zustand des umgebenden Kontexts.“; ADR-0042 Z1: „Zustand hat, was eine Zelle anlegt: `prev`, der gehaltene Wert eines `every-when`, ein `for-each` mit Zustand im Körper, `(entered?)` in einem eigenen Zweig, nativer Zustand.“ |
| 2 | [[NR-47]] der Code, wo der Host außerhalb eines Ticks auswertet | Konflikt: Zwei Punkte der Liste zu P1 in [[ADR-0042]] treffen dieselbe Stelle mit verschiedenem Code, und kein entschiedener Text sagt, welcher gilt. Jede Antwort verengt einen der beiden. | ADR-0042, P1 Punkt 3 ([[PURE-13]]) und Punkt 4 ([[PURE-21]]); der erste Satz der Empfehlung zu P1 ([[PURE-35]]); `nf-abschluss.md` 4 Punkt 6 |
| 3 | [[NR-71]] eine `Seq` als Ziel von `append` | Konflikt: Die Tabelle unter P11 gibt der `Seq` an `append` nur die Rolle des Angehängten; die Karte zu F3 und [[COLL-06]] geben ihr den Typ einer Liste, und am Typ allein ist sie dann ein Ziel wie jede Liste. [[ADR-0052]] nennt den Widerspruch selbst. | Karte zu P11 „A: ja, als Tabelle der Bibliothek“ ([[COLL-01]]); der Grund unter F4, den die Karte zu F4 entschieden hat: „an eine `Seq`, die nichts speichert, hängt man nichts an“; Karte zu F3 „A: kein eigener Typ, eine Liste“; [[COLL-06]] |
| 4 | [[NR-48]] `_` an der Stelle eines Namens im `defop` | Konflikt: [[LET-09]] sagt „`_` bindet nichts“, ohne die Stelle einzuschränken; [[FORM-01]] verlangt für jede Kernform die Schreibweise ihres Kapitels, [[DEFOP-01]] hat dort Namen, und nach [[READ-08]] ist `_` kein Name. Die Empfehlung macht eine Ausnahme vom zweiten. | [[LET-09]] (P6 aus [[ADR-0036]]); [[FORM-01]] ([[ADR-0014]]); [[READ-08]] ([[ADR-0030]]); [[DEFOP-01]] (kern 2 Nr. 2) |
| 5 | [[NR-65]] ein Ziel, das es für einen Operator nicht gibt | Zweifel: [[ADR-0041]] hält unter „Offen“ fest, ob `pult` ein Ziel ist wie `system`; die Empfehlung schließt das und liest [[EFFECT-07]] als vollständige Liste | ADR-0041 unter „Offen“: „ob `pult` ein Ziel ist wie `system` (F69, F73 und F74 der Probe, 19-fehler und 35-speichern im Korpus)“; [[EFFECT-07]] |
| 6 | [[NR-43]] Blätter wie `08:00` | Zweifel: Die Frage selbst sagt, ihre Antwort gehöre zu den Deklarationen, die solche Blätter lesen, und bis dahin genüge es, dass das Modell anhält; ob dieses Paket jetzt einen Teil davon entscheidet, ist eine Wahl, und die vier Antworten bestimmen, was der Korpus an 24 Stellen schreiben darf | [[ADR-0030]] Satz 3 ([[READ-08]]), [[ADR-0050]] ([[READ-13]]) |
| 7 | [[NR-67]] `output` in einem Operator, den ein `every-when` aufruft | Zweifel: Der Nachtrag vom 03.12.2026 zu kern 7 Nr. 9 dehnt den Fehler für Events ausdrücklich auf aufgerufene Operatoren aus und nennt `output` nicht; ob die Empfehlung nur ein Schweigen füllt oder eine Grenze verschiebt, die der Nachtrag gezogen hat, ist zweifelhaft | E14: „Effekte im Körper geschehen nur in Ticks, in denen er läuft; `output` dort gibt einen Hinweis.“ ([[EFFECT-11]]); kern 7 Nr. 9, Nachtrag vom 03.12.2026 |

Ohne Karte bleiben fünf Fragen. Bei jeder sagt entschiedener Text schon, welche Lesart gilt, oder die Empfehlung ergänzt ihn, wo er schweigt, ohne etwas Entschiedenes zu ändern:

| Frage | Empfehlung | warum ohne Karte |
| --- | --- | --- |
| [[NR-55]] | Antwort 1: das frühere der beiden im Baum | kern 5.3 Nr. 3 sagt „mit fester Reihenfolge im Baum“ ([[COLL-46]]), [[COLL-59]] „`min-of` und `max-of` vergleichen im selben Baum“, und [[ADR-0052]] sagt zur Frage selbst: „P7 sagt nur, dass der feste Baum es festlegt.“ Antwort 1 sagt nur, welcher Ast. So rechnen auch `min` und `max` in WGSL (Abschnitt „Belege“). Antwort 3 nähme das Ergebnis vom Baum weg. |
| [[NR-56]] | Antwort 1: `E-NAME-02` am zweiten Binder | dieselbe Regel wie für `let` ([[LET-02]]), `fn` ([[FN-07]]) und `defop` ([[DEFOP-10]]); für `for-each` sagt kein Text etwas |
| [[NR-61]] | Antwort 1: wie null | Johannes hat dasselbe für die Schrittzahl auf der Karte zu P1 Teil 3 gewählt („A: wie null, ohne Warnung“, [[COLL-11]]); was bei null gilt, sagen [[COLL-12]], [[COLL-41]], [[COLL-43]] und [[COLL-14]] schon |
| [[NR-62]] | Antwort 1: nur die erste Sammlung zählt | [[EACH-08]] (kern 5.2 Nr. 2, wörtlich): „`:index` und `:key` beziehen sich auf die erste.“ Entschiedener Text sagt also, worauf sich `:key` bezieht; [[COLL-13]] und [[COLL-19]] lesen sich damit |
| [[NR-66]] | Antwort 1: der Code einer Wirkung an dieser Stelle | K4 ([[EFFECT-18]]) sagt, dass `when` „nur, wo Wirkungen stehen dürfen“ steht; ein `when` an einer anderen Stelle ist danach ein Fehler, und Antwort 1 und 2 geben ihm einen Code, Antwort 3 nicht. [[PURE-02]] („Umschreibungen zählen wie das, worauf sie umschreiben“) widerspricht dem nicht: Danach hat `(when c (nothing))` weder Zustand noch Wirkung, und der Fehler kommt aus K4, nicht aus einer Wirkung. Zwischen 1 und 2 entscheidet nur, welcher Code |

Zwei Reviews mit frischem Kontext haben diese Einteilung geprüft, bevor die erste Karte kommt (ADR-0047 Satz 3); was sie fanden und wie es eingearbeitet ist, steht im Pull Request.

## Die Fragen mit Karte

### NR-57 `(entered?)` im Körper eines `for-each` als Zustand (Karte 1)

**Die Frage.** Ein `(entered?)` direkt im Körper eines `for-each` liest das Bit des Elements ([[EACH-14]]): wahr, wenn Schlüssel oder Index neu sind. Dieses Bit legt der `for-each` für jedes Element an, nicht der Körper. Ob ein Körper, der es liest, „Zustand im Körper“ hat, wie Z1 aus [[ADR-0042]] sagt („ein `for-each` mit Zustand im Körper“), sagt kein Satz. kern 4.4 Nr. 5 sagt nur: „Das Bit ist Zustand des umgebenden Kontexts.“ Für den Körper eines `for-each` ist das der Element-Körper (kern 4.4 Nr. 1). Für einen `fn` hat [[ADR-0042]] unter F1 entschieden: „Steht der Aufruf in einem eigenen Zweig oder Element-Körper des `fn`, ist das Bit von `(entered?)` Zustand dieses Kontexts und damit eigener Zustand des `fn`“. „Der Aufruf“ ist dort der eines Operators, der `(entered?)` liest ([[FN-12]]); die Frage hält fest, „für `(entered?)` selbst im Element-Körper eines `fn` sagt F1 es nicht wörtlich“. Z4 aus [[ADR-0042]] nennt Zweige und Element-Körper zusammen: „Ein Operator, der `(entered?)` außerhalb seiner eigenen Zweige und Element-Körper liest, hat keinen Zustand und liest an seiner Aufrufstelle“.

**Antworten.**

1. Ja: Ein Körper, der das Bit des Elements liest, hat Zustand. Dann gelten für ihn alle Regeln über Zustand im Körper: kein Hinweis „`:key` ohne Zustand“, die Warnung bei wechselnder Länge, der Fehler über Events, und ein `fn`, ein Startwert, der Ausdruck hinter `:key` oder ein Operator unter `:pure` mit einem solchen `for-each` hat Zustand. Das empfehle ich: Es ist die Lesart, die [[ADR-0042]] unter F1 für den Aufruf im Element-Körper eines `fn` entschieden hat und die Z4 nahelegt, indem es Element-Körper neben Zweige stellt; und der Hinweis „`:key` ohne Zustand“ wäre hier falsch, denn ohne `:key` wäre ein anderes Element neu.
2. Nein: Zustand im Körper sind nur Zellen, die der Körper selbst anlegt. Dann hängt das Urteil an der Schreibweise: `(entered?)` direkt im Element-Körper eines `fn` wäre erlaubt, ein Operator `frisch`, der dasselbe Bit an der Aufrufstelle liest ([[DEFOP-17]]), bliebe nach F1 `E-REIN-01` ([[FN-12]]). Wo das Bit eines Elements lebt, wenn es kein Zustand ist, etwa in einem `fn`, der nichts halten darf, sagt Antwort 2 nicht; dort bleiben die Werte nicht bestimmt.

**Beispiele.** Die Werte sind Tick 1, Tick 2 und so fort; bei gleichen Werten in allen weiteren Ticks steht nur der erste Wechsel.

| Programm | Antwort 1 | Antwort 2 |
| --- | --- | --- |
| `(for-each [x [1 2] :key x] (entered?))` | `[true\|true]`, dann `[false\|false]`, ohne Befund | dieselben Werte; ob `W-HINWEIS-01` in Zeile 1 kommt, hängt an [[COLL-56]] („außer im Körper bleibt etwas je Element stehen“), und ob das Bit so etwas ist, sagt Antwort 2 nicht |
| `(let [a (prev a (for-each [x [1 2]] (entered?)))] a)` | `E-REIN-05` in Zeile 1: Der Startwert hat eigenen Zustand ([[PREV-06]], [[PREV-10]]) | `[true\|true]` in jedem Tick: Der Startwert wird einmal gerechnet |
| `(let [f (fn [] (for-each [x [1 2]] (entered?)))] (f))` | `E-REIN-01` in Zeile 1 ([[FN-02]]) | kein Befund; die Werte sind nicht bestimmt |
| `(defop frische [] -> (List Bool) :pure (for-each [x [1 2]] (entered?)))` und `(frische)` | `E-REIN-06` in Zeile 1 ([[PURE-19]]) | kein Befund; die Werte sind nicht bestimmt |
| `(for-each [x [1 2] :key x] (if (< x 2) (entered?) false))` | `[true\|false]`, dann `[false\|false]` | ebenso: Ein eigener Zweig ist unter beiden Antworten Zustand |
| ein `for-each` über Events, dessen Körper `(entered?)` liest | `E-ZUSTAND-01` ([[EACH-32]]) | kein Befund |

Die Zeilen 2 bis 4 hat das Modell mit `(if true (entered?) false)` an der Stelle von `(entered?)` nachgerechnet: Ein eigener Zweig ist nach Z1 Zustand, und es meldet genau diese Befunde. Antwort 2 in Zeile 2 hat es mit `(< x 2)` statt `(entered?)` nachgerechnet; das ergibt `[true|false]` in jedem Tick, also mit `(entered?)`, das im einzigen Lauf des Startwerts für beide Elemente wahr ist, `[true|true]`. Events kennt das Modell nicht (Kasten `library`); die letzte Zeile bleibt dort nicht bestimmt.

**Die 22 Beispiele, die heute an NR-57 halten.** So urteilen sie unter den beiden Antworten; „nicht bestimmt“ unter Antwort 2 heißt, dass die Antwort nicht sagt, wo das Bit lebt. Die Befunde unter Antwort 1 hat das Modell an einem Stellvertreter nachgerechnet: `(if true (entered?) false)` an der Stelle von `(entered?)`, und wo der Element-Körper einen `fn` ruft, der `frisch` ruft, das ganze `let` des `fn` in einem eigenen Zweig.

| Beispiel | Programm, kurz | Antwort 1 | Antwort 2 |
| --- | --- | --- | --- |
| [[NR-57]] | `(for-each [x [1 2] :key x] (entered?))` | `[true\|true]`, dann `[false\|false]`, ohne Befund | dieselben Werte; Hinweis wie oben offen |
| [[64-collections]], erstes | `(for-each [x [1 2] :key x] (frisch))`, `frisch` liest `(entered?)` an der Aufrufstelle | ebenso | ebenso |
| [[64-collections]], zweites | `(for-each [x [1 2] :key x] (count (neu)))`, `neu` hat einen eigenen `for-each` mit `(entered?)` | `[2\|2]` in jedem Tick, ohne Hinweis; das Modell hält heute vorher am Kasten `signatures` | `[2\|2]`; Hinweis wie oben offen |
| [[COLL-58]], erstes | `:key (+ x (count (for-each [y [1 2]] (entered?))))` | `E-REIN-01` in Zeile 1 | `[0\|0]`, dann `[1\|2]` |
| [[COLL-58]], zweites | dasselbe mit `(frisch)` im inneren `for-each` | `E-REIN-01` in Zeile 2 | `[0\|0]`, dann `[1\|2]` |
| [[COLL-58]], drittes | `:key (count (neu))` | `E-REIN-01` in Zeile 2 | `[0\|0]`, dann `[1\|2]` |
| [[PREV-09]] | `(prev a (neu))` | `E-REIN-05` in Zeile 2 | `[true\|true]` in jedem Tick |
| [[EACH-14]], erstes | `for-each` über `[1]`, dann `[1 2]`, Körper `(entered?)` | hält an [[NR-54]]: Ob `W-ZUSTAND-02` kommt ([[COLL-57]]), hängt daran, ob die Länge beim Übersetzen feststeht | `[true]`, dann `[false\|true]`, dann `[false\|false]` |
| [[EACH-14]], zweites | `(prev a (for-each [x [1 2]] (entered?)))` mit `a` aus einem äußeren `let` | `E-REIN-05` in Zeile 2 | `[true\|true]`, dann `[true]` |
| [[FN-02]] | ein `fn` mit `(for-each [x [1 2]] (entered?))` | `E-REIN-01` in Zeile 1 | nicht bestimmt |
| [[FN-17]] | derselbe `fn`, in zwei Zweigen aufgerufen | `E-REIN-01` in Zeile 2 | nicht bestimmt |
| [[DEFOP-04]] | `neu` in beiden Zweigen eines `if` | hält am Kasten `instances`: `neu` hat Zustand und wird in Zweigen aufgerufen | nicht bestimmt |
| [[DEFOP-17]] | ein `fn` ruft einen solchen Operator `e` in beiden Zweigen auf | `E-REIN-01` in Zeile 2, an beiden Aufrufen; dazu hält das Modell wie bei [[DEFOP-04]] am Kasten `instances` | nicht bestimmt |
| [[DEFOP-18]], erstes | Startwert: `for-each`, dessen Element-Körper einen `fn` ruft, der `frisch` ruft | `E-REIN-05` in Zeile 2 | `[true\|true]` in jedem Tick |
| [[DEFOP-18]], zweites | derselbe Körper in einem Operator `d`, den ein `fn` ruft | `E-REIN-01` in Zeile 3 | nicht bestimmt |
| [[DEFOP-19]] | `neu` mit `count` über den `for-each`, aus einem `fn` gerufen | `E-REIN-01` in Zeile 2 | `2` in jedem Tick |
| [[PURE-10]], erstes | `neu` mit `:pure` | `E-REIN-06` in Zeile 1 | nicht bestimmt |
| [[PURE-10]], zweites | `rein` mit `:pure` ruft `neu` | `E-REIN-06` in Zeile 2 | nicht bestimmt |
| [[PURE-10]], drittes | `d` mit `:pure`, Element-Körper ruft einen `fn`, der `frisch` ruft | `E-REIN-06` in Zeile 2 | nicht bestimmt |
| [[PORT-31]], erstes | `:init` am Leser: `(count (for-each [x [1 2]] (entered?)))` | `E-REIN-05` in Zeile 2 | `2`, dann `1` |
| [[PORT-31]], zweites | dasselbe, der Element-Körper ruft einen `fn`, der `frisch` ruft | `E-REIN-05` in Zeile 3 | `2`, dann `1` |
| [[PORT-31]], drittes | `:init` am Leser ruft `neu` | `E-REIN-05` in Zeile 3 | `2`, dann `1` |

In den Zeilen [[DEFOP-18]], [[PURE-10]], drittes, und [[PORT-31]], zweites, liest der Element-Körper das Bit über einen `fn` dazwischen ([[FN-11]]): `frisch` liest dort, wo der `fn` steht, also im Element-Körper. Den Befund unter Antwort 1 sagt dort N1 mit „über einen Aufruf“.

**Neuer Satz.** N1, Regel EACH-39 in 48-for-each:

> Ein Körper eines `for-each`, der das Bit des Elements liest, mit `(entered?)` oder über einen Aufruf, hat Zustand.

„Über einen Aufruf“ heißt: über einen Operator, der `(entered?)` außerhalb seiner eigenen Zweige und Element-Körper liest und deshalb an der Aufrufstelle liest ([[DEFOP-17]]), auch über einen `fn` dazwischen ([[FN-11]], [[DEFOP-18]]). Beispiele dafür sind das erste Beispiel aus [[64-collections]] (`frisch` direkt im Element-Körper) und die vier Zeilen, in denen ein `fn` dazwischen steht (`frisch` über einen `fn`). Alles Weitere folgt aus Regeln, die schon gelten: [[COLL-55]] bis [[COLL-58]], [[EACH-31]], [[EACH-32]], [[PREV-06]], [[FN-02]], [[DEFOP-19]]. Unter Antwort 2 hieße der Satz: „Das Bit des Elements, das `(entered?)` im Körper eines `for-each` liest, ist kein Zustand im Körper.“

**Was sich ändert.** Die 22 Beispiele oben bekommen ihr Urteil, die drei aus [[PORT-31]] eingeschlossen, die mit dem Paket Islands kamen. Dazu kommt das Beispiel, das das Paket Typen (FN-15 dort, ein Funktionswert) an NR-57 halten lässt; siehe „Überschneidungen“. Das Paket Raster und GPU hält kein Beispiel an NR-57 an: [[GPU-63]] fragt nur in einem GPU-Körper, und [[ADR-0058]] sagt dazu: „außerhalb hält die Frage nach dem Bit eines Elements ([[NR-57]]) so kein Programm an, das ohne das Paket einen Wert hatte.“

### NR-47 Welcher Code gilt, wo der Host außerhalb eines Ticks auswertet (Karte 2)

**Die Frage.** kern 9.1 hat für Deklarationen eine Zeile mit zwei Forderungen: „Ausdrücke und Delegates in Deklarationen; ausgenommen der Körper einer Deklaration mit eigener Island (`Test … :run`, NF Schritt 1) | rein; umgebungsfrei, wo der Host außerhalb eines Ticks auswertet“. Die Liste zu P1 in [[ADR-0042]] gibt im dritten Punkt ([[PURE-13]]): „Ausdrücke und Delegates in Deklarationen, außer dem Körper einer Deklaration mit eigener Island (`Test … :run`): E-REIN-03 (F35).“ Im vierten ([[PURE-21]]): „Wo umgebungsfrei verlangt ist, in Methoden, `Migrate`, `:else` an Feldern und an `Stored` und in Delegates von `Test … :expect`: E-FREI-01, für Gelesenes, Zustand und Wirkung (F28, F29, F33, F34).“ Eine Deklaration, die der Host außerhalb eines Ticks auswertet, wie eine `Route` in `34-protokolle`, steht unter beiden Punkten. Und der erste Satz der Empfehlung zu P1 ([[PURE-35]]): „ein Code je Stelle, gleich ob Zustand, Wirkung oder Gelesenes.“

Zwei weitere Texte sprechen für eine Lesart des vierten Punkts. Schritt 2 in `nf-abschluss.md`, am 03.12.2026 entschieden, nennt in Abschnitt 4 Punkt 6 unter „Wo umgebungsfrei verlangt ist“ als ersten Grund „Es läuft außerhalb eines Ticks“ und darunter neben `Migrate`, `:else` und `Test … :expect` auch „Ausdrücke und Delegates von Deklarationen, die der Host auswertet (Routen, Filter; W5 Regel 2)“; der vierte Punkt von P1 beginnt mit denselben Worten und nennt sie nicht. Und das Paket Islands ([[ADR-0056]], gemergt am 15.12.2026) gibt dem `:init` im Kopf einer Island `E-FREI-01`, obwohl der vierte Punkt den Kopf nicht nennt: „Ein `:init` im Kopf einer Island ist umgebungsfrei; was dort liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`.“ ([[PORT-22]], Satz N30), mit der Begründung: „der Kopf einer Island steht dort nicht, das ist die Lesart“. Es liest den vierten Punkt also als Stellen einer Art, nicht als abgeschlossene Liste. [[PORT-22]] ist seit dem Merge von Pull Request 165 entschieden.

**Antworten.**

1. `E-FREI-01` für Gelesenes, Zustand und Wirkung, wie an den Stellen des vierten Punkts; `E-REIN-03` bleibt für Deklarationen, die eine Island auswertet. Das empfehle ich: kern 9.1 verlangt an diesen Deklarationen „umgebungsfrei“, der vierte Punkt gibt dort, „wo umgebungsfrei verlangt ist“, `E-FREI-01`, und `nf-abschluss.md` 4 Punkt 6 zählt sie ausdrücklich dazu. So liest auch das Paket Islands den vierten Punkt, und `E-FREI-01` heißt dann überall dasselbe: Hier ist umgebungsfrei verlangt, aus einem der beiden Gründe von `nf-abschluss.md` 4 Punkt 6 (es läuft außerhalb eines Ticks, oder wer es schreibt, kennt den Kontext nicht, wie bei Methoden). Kosten: Der dritte Punkt gilt für weniger Deklarationen, als sein Wortlaut sagt. Der Code eines Verstoßes hängt daran, wer eine Deklaration auswertet, und ändert sich, wenn NK oder NI das für eine Deklaration anders entscheiden; wer eine `Venue` auswertet, ist offen (NR6 in `formal.md`), und wertet der Host sie aus, gäbe F35, das der dritte Punkt als Beispiel für `E-REIN-03` nennt, `E-FREI-01`. Die Meldung der Probe zu F35 („Rechne den Wert in einer Island und gib ihn ueber ein Control.“) setzt allerdings voraus, dass eine `Venue` ein Control lesen darf, also nicht umgebungsfrei sein muss; so gelesen bliebe F35 auch unter Antwort 1 `E-REIN-03`. Zustand und Wirkung, die in einer solchen Deklaration außerhalb eines `fn` stehen, bekommen einen anderen Code als in der zweiten Probe, die dort `E-REIN-03` gibt.
2. `E-REIN-03` für Zustand und Wirkung, `E-FREI-01` für Gelesenes. Kosten: Eine Stelle hätte zwei Codes, gegen [[PURE-35]].
3. `E-REIN-03` für alles, auch für Gelesenes. Das schlug die Frage selbst vor: Es nimmt den dritten Punkt so, wie er dasteht, folgt [[PURE-35]] mit „Stelle“ im Sinn der Zeilen von 9.1, und der Code bleibt derselbe, wenn NK oder NI später entscheiden, wer eine Deklaration auswertet. Kosten: `E-REIN-03` meldet dann auch Gelesenes, das „rein“ erlaubt, und der Satz der Meldung muss sagen, dass diese Deklaration umgebungsfrei sein muss; `E-FREI-01` heißt nur noch die Stellen des vierten Punkts und das `:init` im Kopf einer Island, nicht jede, an der umgebungsfrei verlangt ist, und das Paket Islands läse den vierten Punkt anders als dieses.

Für Gelesenes in einer Route und für Zustand in ihrem Delegate weicht jede Antwort von der zweiten Probe ab: Sie meldet dort nichts oder nur den Befund des `fn` (`E-REIN-01`).

Ich weiche von der Empfehlung der Frage ab, weil seit ihr das Paket Islands den vierten Punkt als Stellen einer Art liest; unter Antwort 3 hieße derselbe Punkt in zwei Paketen Verschiedenes. [[PORT-22]] kam unverändert auf `main`. Auch [[NR-73]], die mit Islands auf `main` kam, fragt, wer den `:default` eines `Control` auswertet, und nennt für den Code unter ihrer Antwort 1 diese Frage; unter Antwort 1 hier wäre das `E-FREI-01`.

**Beispiele.** Die Route aus `34-protokolle`; der Host wertet ihren Delegate aus, wenn eine Nachricht kommt. Die Programme stehen ausgeschrieben in [[NR-47]].

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| Der Delegate der Route liest `now`: `(fn [id x y] (Blob id (vec2 x (* y now))))` | `E-FREI-01` in Zeile 4 | `E-FREI-01` in Zeile 4 | `E-REIN-03` in Zeile 4 |
| Der Delegate ruft `traege` auf, einen Operator mit Zustand | `E-FREI-01` in Zeile 7, dazu `E-REIN-01` am Aufruf ([[FN-13]], [[PURE-09]]) | `E-REIN-03` in Zeile 7, dazu `E-REIN-01` | `E-REIN-03` in Zeile 7, dazu `E-REIN-01` |
| Die Route, wie sie im Korpus steht, liest nichts und hat keinen Zustand | kein Befund | kein Befund | kein Befund |
| Zustand in einer `Venue` (F35) | `E-REIN-03`, wenn eine Island die `Venue` auswertet, sonst `E-FREI-01`; wer es tut, ist offen | `E-REIN-03` | `E-REIN-03` |
| `Migrate`, das `now` liest (F29) | `E-FREI-01`, unter jeder Antwort ([[PURE-21]]) | | |

Das Modell kennt keine Deklarationen und hält an ihren Köpfen an (Kasten `library` in [[20-expressions]]). Daran ändert der Bau nichts: Die Beispiele der neuen Regel halten an `library`, bis die Deklarationen ins Modell kommen.

**Neuer Satz.** N2, Regel PURE-58 in 53-purity:

> Wertet der Host eine Deklaration außerhalb eines Ticks aus, meldet der Prüfer Gelesenes, Zustand und Wirkung in ihren Ausdrücken und Delegates mit `E-FREI-01`.

Unter Antwort 3 stünde dort `E-REIN-03`; unter Antwort 2 zwei Sätze, einer für Zustand und Wirkung, einer für Gelesenes.

### NR-71 Eine `Seq` als Ziel von `append` (Karte 3)

**Die Frage.** [[COLL-22]]: „`(append xs ys)` hängt die Elemente der Sammlung `ys` an `xs` an, an einen Pool in die niedrigsten freien Plätze.“ Welche Arten `append` nimmt, sagt die Tabelle unter P11 im Dokument des Pakets Sammlungen, die die Karte zu P11 („A: ja, als Tabelle der Bibliothek“) entschieden hat ([[COLL-01]]): In der Zeile `append` steht unter Liste und Pool „als Ziel und als Angehängtes“, unter `Seq` nur „als Angehängtes“. Unter F4 steht bei den Gründen für die Antwort A: „Nennte die Klammer das Ziel, stünden dort mit Liste und `Seq` zwei Ziele ohne Plätze, und an eine `Seq`, die nichts speichert, hängt man nichts an.“ Dagegen hat die Karte zu F3 „A: kein eigener Typ, eine Liste“ entschieden, und [[COLL-06]] sagt: „Eine `Seq` hat den Typ einer Liste; dass sie begrenzt ist und nicht gespeichert wird, leitet der Compiler ab.“ Am Typ allein ist eine `Seq` also ein Ziel wie jede Liste. [[ADR-0052]] nennt das selbst: „Die Tabelle unter P11 und ein Grund unter F4 geben der `Seq` an `append` nur die Rolle des Angehängten; einen Code für den Fehler nennt keine Datei, und [[COLL-06]] gibt der `Seq` den Typ einer Liste.“ [[COLL-08]]: „Eine `Seq` wird erst gespeichert, wo sie in einem `prev`, einem `send` oder einem Feld landet.“

**Antworten.**

1. Eine `Seq` als Ziel von `append` ist ein Fehler, mit dem neuen Code `E-SAMMLUNG-08`. Die Tabelle und der Grund unter F4 bleiben, wie sie stehen; wer an eine Folge anhängen will, hängt sie erst an eine leere Liste. Das empfehle ich: Es ändert nichts, was eine Karte entschieden hat, und nimmt aus [[COLL-06]] den zweiten Teil beim Wort: Der Compiler leitet ab, dass dort eine `Seq` ankommt, wie er es für [[COLL-13]] schon muss, denn ein `:key` über einer `Seq` ist `E-SAMMLUNG-06`. Kosten: Ein Wert vom Typ einer Liste ist an dieser Stelle verboten, wenn er eine `Seq` ist; am Typ allein sieht man es nicht.
2. Als Ziel ist eine `Seq` eine Liste, und `append` liefert eine Liste. `append` braucht so nur den Typ seines Ziels, wie [[COLL-06]] es nahelegt. Kosten: In der Tabelle unter P11 stünde unter `Seq` „als Ziel und als Angehängtes“, und der Grund unter F4 gälte nicht mehr; beides hat eine Karte entschieden.
3. Eine `Seq` ist als Ziel erlaubt, und `append` liefert wieder eine `Seq`, wie `for-each` und `filter` ([[COLL-09]]). Kosten: Die Tabelle und der Grund unter F4 ändern sich wie unter 2, und wie unter 1 muss der Compiler auch an einem Parameter wissen, ob dort eine `Seq` ankommt.

**Beispiele.**

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| `(append (range 3) [1])` | `E-SAMMLUNG-08` in Zeile 1 | `[0\|1\|2\|1]`, eine Liste | `[0\|1\|2\|1]`, eine `Seq` |
| `(for-each [x (append (range 3) [5]) :key x] (prev x 0))` | `E-SAMMLUNG-08` in Zeile 1 | `[0\|0\|0\|0]`, dann `[0\|1\|2\|5]` | `E-SAMMLUNG-06` in Zeile 1 ([[COLL-13]]) |
| `(if false (append (range 3) [1]) [5])` | `E-SAMMLUNG-08` in Zeile 1, auch im Zweig, der nicht läuft ([[IF-03]]) | `[5]` | `[5]` |
| `(append (append (list Int) (range 3)) [1])` | `[0\|1\|2\|1]`, unter jeder Antwort: Wer an eine Folge anhängen will, hängt sie erst an eine leere Liste | | |
| `(append [9] (range 2))` | `[9\|0\|1]`, unter jeder Antwort | | |
| `(let [xs (prev xs (range 3))] (append xs [9]))` | `[0\|1\|2\|9]` in jedem Tick, unter jeder Antwort: Gespeichert ist die Folge eine Liste ([[COLL-08]]) | | |

Die Werte unter Antwort 2 hat das Modell mit `[0 1 2]` statt `(range 3)` nachgerechnet; die drei letzten Zeilen rechnet es heute schon.

**Wo das Modell weiter hält.** Antwort 1 und 3 brauchen, dass der Prüfer weiß, ob am Ziel eine `Seq` ankommt. Wo der Text es nicht zeigt, an einem Parameter, am Zustand eines `fold` oder `iterate`, am Binder eines `for-each` oder an einem `if`, dessen einer Zweig eine `Seq` gibt und dessen anderer eine Liste, hält das Modell heute an NR-71 an, sobald das Programm irgendwo eine `Seq` bildet (die übrigen Beispiele in [[NR-71]]). Nach dem Bau hält es dort an der Frage, die genau das fragt: NR-89 aus dem Paket Typen („Woran der Compiler an einer Stelle, an der der Text keine Sammlung zeigt, etwa an einem Parameter, erkennt, ob dort eine `Seq` ankommt, sagt der Text nicht.“). Das Paket Typen nimmt den Kasten `signatures` weg, an dem das Modell heute an solchen Stellen auch hält; NR-89 sagt dazu: „[[NR-71]] (Antworten 1 und 3) setzt schon voraus, dass der Compiler es an einem Parameter weiß, sagt aber nicht, wie.“ Siehe „Kann vor der ersten Karte dazukommen“.

**Neuer Satz.** N10, Regel COLL-65 in 64-collections:

> Eine `Seq` als Ziel von `append` ist `E-SAMMLUNG-08`.

Unter Antwort 2 hieße er: „Als Ziel von `append` ist eine `Seq` eine Liste, und `append` liefert eine Liste.“; unter Antwort 3: „`append` mit einer `Seq` als Ziel liefert eine `Seq`.“ Unter beiden ersetzte die Entscheidung ADR-0071 die Zeile `append` der Tabelle unter P11 und den Grund unter F4; was entschieden ist, ändert sich nur durch eine neue Entscheidung.

### NR-48 `_` an der Stelle eines Namens im `defop` (Karte 4)

**Die Frage.** [[LET-09]] (P6 aus [[ADR-0036]]): „`_` bindet nichts, und ein `fn` mit `_` als Parameter braucht das Argument dort nicht; `(let [_ 1] 2)` ergibt 2.“ Für `for-each` sagt P6 dasselbe eigens ([[LET-15]]). Die Frage hält fest: „Für welche Stellen der erste Teil gilt, sagt der Satz nicht; einen `defop` nennt er nicht“. Dagegen stehen [[FORM-01]]: „Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist ein Fehler.“, [[DEFOP-01]], das an beiden Stellen einen Namen hat: „`(defop name [(p Typ) …] -> Typ körper)`: ein Ergebnis ohne Namen; mehrere Ergebnisse sind ein Record.“, und [[READ-08]]: „`_` ist kein Name“. Nimmt man diese drei so, wie sie dastehen, ist `_` an einer der beiden Stellen eine falsche Schreibweise, `E-FORM-03`. In einem `defop` schreibt der Korpus `_` weder als Namen noch als Parameter.

**Antworten.**

1. `_` bindet nichts, auch im `defop`: Ein `defop` braucht das Argument an der Stelle eines Parameters `_` nicht, und ein `defop`, der `_` heißt, definiert keinen Namen. Das empfehle ich, wie die Frage selbst: `_` heißt dann an jeder Stelle eines Namens dasselbe, wie [[ADR-0036]] es für `let` und `fn` sagt. Kosten: Es macht eine Ausnahme von [[FORM-01]] mit [[DEFOP-01]], so wie [[LET-09]] sie für `let` und `fn` schon macht; und ein `defop`, den kein Aufruf erreichen kann, ist kein Fehler.
2. An beiden Stellen `E-FORM-03`, wie jedes andere Blatt, das kein Name ist. Kosten: Ein Parameter, den der Körper nicht braucht, braucht einen Namen, anders als im `fn` nach [[LET-09]].
3. Ein Parameter `_` bindet nichts wie im `fn`; ein `defop`, der `_` heißt, ist `E-FORM-03`, denn kein Aufruf kann ihn erreichen. Kosten: `_` heißt am Namen eines `defop` etwas anderes als an seinen Parametern und im `let`, und an den Parametern macht auch diese Antwort eine Ausnahme von [[FORM-01]] mit [[DEFOP-01]].

**Beispiele.** Unter Antwort 2 ist `_` an beiden Stellen `E-FORM-03`, unter Antwort 3 nur am Namen des `defop`. Ist ein `defop` falsch geschrieben, prüft der Prüfer seinen Namen nicht weiter, wie heute bei `(defop if [(1x Int)] -> Int 1)`.

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| `(defop f [(_ Int)] -> Int 1)` / `(f 2)` | 1 | `E-FORM-03` in Zeile 1 | 1 |
| `(defop f [(_ Int) (_ Int)] -> Int 1)` / `(f 1 2)` | 1; kein `E-NAME-02` ([[DEFOP-10]]), denn `_` ist kein Name | `E-FORM-03` in Zeile 1 | 1 |
| `(defop _ [] -> Int 1)` / `1` | 1 | `E-FORM-03` in Zeile 1 | `E-FORM-03` in Zeile 1 |
| `(defop _ [] -> Int 1)` / `(defop _ [] -> Int 2)` / `1` | 1; kein `E-NAME-02` ([[DEFOP-11]]) | `E-FORM-03` in Zeile 1 und 2 | `E-FORM-03` in Zeile 1 und 2 |
| `(defop f [(_ Int)] -> Int 1)` / `(let [a (f b)` / `b (+ a 1)]` / `a)` | `E-KAUSAL-01` ([[ADR-0039]]) | `E-FORM-03` in Zeile 1; ob `f` dann etwas meint, sagt keine Regel | `E-KAUSAL-01` |
| `(defop if [(_ Int)] -> Int 1)` | `E-NAME-04` in Zeile 1 ([[LET-10]]) | `E-FORM-03` in Zeile 1 | `E-NAME-04` in Zeile 1 |

Die Werte und Befunde unter Antwort 1 und 3 hat das Modell mit `a` und `b` statt `_` nachgerechnet, wo der Name im Körper nicht vorkommt; die unter Antwort 2 mit `1x` statt `_`, einem anderen Blatt, das kein Name ist. Unter Antwort 2 sagt keine Regel, ob der Name eines solchen `defop` dann etwas meint; das bliebe eine neue Frage.

**Neue Sätze.** N11 und N12, Regeln DEFOP-36 und DEFOP-37 in 52-defop:

> Ein Parameter `_` eines `defop` bindet nichts, und der Operator braucht das Argument dort nicht.

> Ein `defop`, der `_` heißt, definiert keinen Namen.

Unter Antwort 2 hieße es statt beider: „`_` als Name oder Parameter eines `defop` ist `E-FORM-03`.“; unter Antwort 3 bliebe N11, und N12 hieße: „Ein `defop`, der `_` heißt, ist `E-FORM-03`.“

### NR-65 Ein Operator sendet an ein Ziel, das es für ihn nicht gibt (Karte 5)

**Die Frage.** [[EFFECT-07]] ([[ADR-0041]], Satz N4): „Ein Operator sendet an Deklarationen, die Nachrichten annehmen, an `show` und an `system`, nicht an die Ports einer Island.“ Einen Code nennt der Satz nicht. ADR-0041 hält unter „Offen“ fest: „ob `pult` ein Ziel ist wie `system` (F69, F73 und F74 der Probe, 19-fehler und 35-speichern im Korpus)“. Für den Körper einer Island gibt das Paket Islands den Code: „Ein Ziel im Körper einer Island, das es nicht gibt, meldet der Prüfer mit `E-PORT-04`.“ ([[ADR-0056]], Satz N18, Regel [[PORT-15]], seit dem 15.12.2026 entschieden.)

**Antworten.**

1. Derselbe Code wie im Körper einer Island, `E-PORT-04`: Für einen Operator gibt es nur die Ziele aus [[EFFECT-07]], und jeder andere Name ist ein Ziel, das es für ihn nicht gibt, ob er der Port einer Island ist, eine Deklaration, die keine Nachrichten annimmt, oder nirgends steht. Das empfehle ich: Ein Tippfehler im Namen eines Ziels fällt beim Prüfen auf, und ein Operator wird behandelt wie der Körper einer Island. `pult` in F69, F73 und F74 wird ein Fehler, bis eine Deklaration oder die Bibliothek es als Ziel einführt.
2. Ein eigener Code für den Port einer Island, und ein Name, den nichts kennt, bleibt offen, bis NH und NG sagen, welche Ziele es gibt.
3. Ein Name, den nichts deklariert, ist ein Ziel des Hosts wie `system`; nur der Port einer Island ist ein Fehler. Ein Tippfehler fällt dann erst zur Laufzeit auf oder nie.

**Beispiele.**

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| `(defop melde [(x Int)] -> Unit` / `(send x -> pult))` / `(melde 1)` | `E-PORT-04` in Zeile 2 | nicht bestimmt, bis NH und NG sagen, ob `pult` ein Ziel ist | kein Befund; das Modell hält wie bei `system` am Kasten `builtin-targets` |
| `(defop melde [(x Float)] -> Unit` / `(send x -> level))` / `(defisland ohr :tick 60 :out [(level Float)]` / `(melde 0.5))`, das Beispiel von [[EFFECT-07]] im Paket Islands | `E-PORT-04` in Zeile 2 | der eigene Code in Zeile 2 | ein Fehler in Zeile 2, mit dem Code, den das Paket dann vergibt |
| derselbe Operator sendet an den Namen einer Deklaration, die keine Nachrichten annimmt; welche Deklarationen Nachrichten annehmen, sagen ihre Kapitel | `E-PORT-04` in Zeile 2; das Modell hält vorher an `library` | ein Fehler nach [[EFFECT-07]], ohne Code | ebenso |
| derselbe Operator mit `(send x -> system)` | kein Befund; das Modell hält am Kasten `builtin-targets` | ebenso | ebenso |
| `(send 1 -> pult)` auf oberster Ebene | hält am Kasten `main-ports` (Paket Islands: ob `main` Ports hat, die niemand deklariert, gehört zu NH) | ebenso | ebenso |

Die letzte Zeile zeigt die Grenze der Antwort: Sie spricht nur von Operatoren. Was auf oberster Ebene ein Ziel ist, lässt das Paket Islands offen, und dieses Paket ändert daran nichts.

**Neuer Satz.** N3, Regel EFFECT-20 in 62-effects:

> Sendet ein Operator an etwas anderes als eine Deklaration, die Nachrichten annimmt, `show` oder `system`, meldet der Prüfer `E-PORT-04`.

Der Satz braucht `E-PORT-04` aus dem Paket Islands; der Code ist seit dem Merge von Pull Request 165 auf `main`.

### NR-43 Was Blätter wie `08:00` sind (Karte 6)

**Die Frage.** [[READ-08]] ([[ADR-0030]]): „`_` ist kein Name, und ein anderes Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt, auch nicht.“ [[READ-13]] ([[ADR-0050]]) sagt dasselbe für ein Blatt, das mit einem anderen Zeichen beginnt, das Unicode als Ziffer führt. Eine Zahl ist ein solches Blatt nach [[READ-06]] nur in den Formen `12`, `-3`, `0.5`, `-0.5`. Was es sonst ist, sagt kein Satz. Der Korpus schreibt so Uhrzeit und Datum (`08:00`, `2026-12-24` in `03`), Timecode (`00:03:20:00` in `10` und `29`) und einen Bruch (`2/60` in `11`), 24-mal in vier Dateien, immer dort, wo eine Deklaration sie liest: als Feld wie `:from 08:00` in einer `Rule`, aber auch geschachtelt, wie `(Key 00:00:10:00 0.0)` in einer `Timeline` oder `(Exception 2026-12-24 :value :closed)`. Keine Zahl sind nach READ-06 auch `1.`, `1e5`, `0x10` und `1_000`. Das Dokument zu [[ADR-0036]] schlug vor, solche Blätter „offen bis zu den Deklarationen, die sie lesen“ zu lassen; ADR-0036 nimmt diesen Satz ausdrücklich nicht als entschieden. Die Frage selbst endet: „Die Antwort gehört zu den Kapiteln der Deklarationen, die sie lesen; bis dahin genügt es, dass das Modell anhält.“

**Antworten.** Die ersten drei stehen in der Frage; die vierte ist ihr Schluss. Was unter Antwort 1 ein solches Blatt ist, das keine der vier Arten ist, wie `1e5`, sagt die Frage nicht; hier ist es `E-BLATT-01`, wie unter Antwort 2 und 3.

1. Es sind eigene Literale (Uhrzeit, Datum, Timecode, Bruch) mit eigenem Typ, und jedes andere solche Blatt ist `E-BLATT-01`. Dann müssen Schreibweise, Typ und Bereich je Art festgelegt werden, mit den Rechnungen auf ihnen; das gehört zur Bibliothek (NM).
2. Sie stehen nur, wo eine Deklaration sie liest, und sind sonst ein Fehler, `E-BLATT-01`. Was ein solches Blatt dort ist, sagt die Deklaration, wenn sie ins Modell kommt. Das empfehle ich: Es entscheidet jetzt nur, was der Prüfer in einem Ausdruck braucht, lässt den Korpus, wie er ist, und gibt den Deklarationen, was die Frage ihnen gibt. Kosten, wie die Frage sagt: „Den Fehler kennt der Prüfer erst, wenn die Deklaration ins Modell kommt.“ Ob eine Deklaration ein solches Blatt an einer Stelle annimmt, weiß er bis dahin nicht.
3. Sie sind überall ein Fehler, `E-BLATT-01`; der Korpus schreibt stattdessen einen Aufruf, etwa `(time 8 0)`. Das ändert 24 Stellen im Korpus.
4. Offen lassen, bis die Deklarationen kommen, wie die Frage sagt. Das Modell hält weiter an jedem solchen Blatt an.

**Beispiele.**

| Programm | Antwort 1 | Antwort 2 | Antwort 3 | Antwort 4 |
| --- | --- | --- | --- | --- |
| `(let [t 08:00] 1)` | 1 | `E-BLATT-01` in Zeile 1 | `E-BLATT-01` in Zeile 1 | hält an NR-43 |
| `(if false 08:00 1)` | `E-FORM-02` in Zeile 1: Die Zweige haben verschiedene Typen ([[IF-01]]) | `E-BLATT-01` in Zeile 1, auch im Zweig, der nicht läuft ([[IF-03]]) | ebenso | hält an NR-43 |
| `(let [a 1e5] a)` | `E-BLATT-01` in Zeile 1: keine der vier Arten | `E-BLATT-01` in Zeile 1 | ebenso | hält an NR-43 |
| `(let [a ١٢] a)` | `E-BLATT-01` in Zeile 1, wie `1e5` | `E-BLATT-01` in Zeile 1 | ebenso | hält an NR-43 |
| `(Rule :days [:sat :sun] :from 10:00 :to 18:00 :value :open)` aus `03-foyer` | eine Uhrzeit; was `Rule` mit ihr tut, sagt ihr Kapitel | was `Rule` dort liest | `E-BLATT-01`; der Korpus schreibt `(time 10 0)` | hält an `library` |
| `(Key 00:00:10:00 0.0)` in der `Timeline` aus `10-video` | ein Timecode | was `Timeline` dort liest: Das Blatt steht, wo eine Deklaration es liest, auch geschachtelt | `E-BLATT-01` | hält an `library` |

Das Modell kennt `Rule` und `Timeline` nicht und hält in den beiden letzten Zeilen unter den Antworten 1, 2 und 4 an `library`. `E-BLATT-01` ist ein neuer Code; einen Fehler für ein solches Blatt nennen weder das Fehlerkorpus noch die Probe. `E-FORM-03` passte nicht: Er meldet nach [[FORM-01]] eine Kernform in falscher Schreibweise, und ein Blatt ist keine Form.

**Neue Sätze.** Unter Antwort 2, N4 und N5, Regeln READ-20 und READ-21 in 10-reading:

> Ein Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt und keine Zahl ist, steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`.

> Ebenso ein Blatt, das mit einem anderen Zeichen, das Unicode als Ziffer führt, oder mit einem Minus und einem solchen Zeichen beginnt.

Welche Deklaration welche Blätter liest, sagt ihr Kapitel; bis dahin hält das Modell an ihrem Kopf an. Unter Antwort 3 hieße der erste Satz „… und keine Zahl ist, ist `E-BLATT-01`.“; unter Antwort 1 käme statt der Sätze ein Kapitel der Literale in NM, mit dem Satz, dass jedes andere solche Blatt `E-BLATT-01` ist; unter Antwort 4 kein Satz.

### NR-67 `output` in einem Operator, den ein `every-when` aufruft (Karte 7)

**Die Frage.** [[EFFECT-11]] ([[ADR-0041]], Z4): „`output` im Körper eines `every-when` gibt einen Hinweis.“ Die Quelle ist E14: „Effekte im Körper geschehen nur in Ticks, in denen er läuft; `output` dort gibt einen Hinweis.“ Im ersten Teil des Satzes gehört dazu, was ein Aufruf im Körper tut; ob „dort“ im zweiten Teil auch einen Operator meint, den der Körper aufruft, sagt der Text nicht. E4 nennt beides eigens, wo es beides meint: „`(reset-when c körper)` setzt alle `prev` im Körper und in aufgerufenen Operatoren zurück“. Und für den Fehler beim Lesen von Events hat der Nachtrag vom 03.12.2026 zu kern 7 Nr. 9 (NF Schritt 2) es eigens gesagt: „Der Fehler gilt durch Operatoren hindurch (ein aufgerufener Operator, der Events liest) und für eine Funktion von außen, die Events liest oder einfängt und im Körper aufgerufen wird.“ Für `output` sagt der Nachtrag nichts. Kommt Zustand über einen Aufruf, steht der Befund am Aufruf und nennt den Weg ([[PURE-10]]), wie `nf-abschluss.md` 4 Punkt 8 es für eingeschränktes Lesen sagt. Der Code ist `W-HINWEIS-10`.

Warum eine Karte: Man kann den Nachtrag so lesen, dass er zeigt, wie die Sätze von E14 durch Operatoren hindurch gemeint sind; dann füllt Antwort 2 nur aus, was für `output` noch nicht dasteht. Man kann ihn auch so lesen, dass er die Grenze nur für den Fehler verschoben hat und für den Hinweis nicht; dann gilt Antwort 1, und Antwort 2 dehnte [[EFFECT-11]] aus. Das ist zweifelhaft, also bekommt die Frage eine Karte (ADR-0047 Satz 2).

**Antworten.**

1. Nur im Text des Körpers: Ein `output` in einem aufgerufenen Operator gibt keinen Hinweis. Kosten: Wer das `output` in einen Operator zieht, verliert den Hinweis, obwohl in den übrigen Ticks dasselbe fehlt.
2. Auch durch Aufrufe, am Aufruf: Der Hinweis steht am Aufruf im Körper und nennt den Weg. Das empfehle ich: Es behandelt den Hinweis so, wie der Nachtrag den Fehler behandelt und wie [[PURE-10]] den Zustand, und der Hinweis steht dort, wo der Körper geschrieben ist. Kosten: Der Prüfer muss für den Hinweis ableiten, ob ein Operator ausgibt.
3. Auch durch Aufrufe, am `output`. Kosten: Derselbe Operator gibt den Hinweis an einer Stelle, die je nach Aufrufer stimmt oder nicht.

Es geht nur um einen Hinweis, nicht um einen Wert oder einen Fehler.

**Beispiele.** Ein Programm mit `output` bestimmt das Modell nicht (Kasten `outputs`); die Antwort entscheidet nur, ob und wo unter den Befunden der Hinweis steht.

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| `(defop zeige [] -> Unit` / `(output main 1))` / `(every-when true` / `(zeige))` | kein Hinweis | `W-HINWEIS-10` in Zeile 4, am Aufruf | `W-HINWEIS-10` in Zeile 2, am `output` |
| dasselbe mit einem Operator `innen` dazwischen: `zeige` ruft `innen`, `innen` gibt aus | kein Hinweis | `W-HINWEIS-10` am Aufruf von `zeige` im Körper; der Satz der Meldung nennt `zeige` und `innen` | am `output` in `innen` |
| `(defop zeige [] -> Unit` / `(output main 1))` / `(zeige)` | kein Hinweis, unter jeder Antwort | | |
| `(every-when true` / `(output main 1))` | `W-HINWEIS-10` in Zeile 2, unter jeder Antwort ([[EFFECT-11]]) | | |

**Neuer Satz.** N14, Regel EFFECT-22 in 62-effects:

> Erreicht ein Aufruf im Körper eines `every-when` ein `output`, auch über weitere Aufrufe, steht der Hinweis am Aufruf und nennt den Weg.

Unter Antwort 1 hieße er: „Ein `output` in einem Operator, den der Körper eines `every-when` aufruft, gibt keinen Hinweis.“; unter Antwort 3 stünde der Hinweis „am `output`“.

## Die Fragen ohne Karte

### NR-55 `min-of` und `max-of` mit gleichen Elementen verschiedener Bits

**Empfehlung.** Antwort 1 der Frage: Treffen im Baum zwei gleiche Elemente aufeinander, kommt das frühere heraus, das aus dem linken Ast.

**Was der Text sagt.** kern 5.3 Nr. 3 ([[COLL-46]]): „Aggregate nehmen genau eine Sammlung und keinen Delegate, mit fester Reihenfolge im Baum.“ [[COLL-59]] (P7 in [[ADR-0052]]): „`min-of` und `max-of` vergleichen im selben Baum.“ Zur Frage sagt [[ADR-0052]]: „P7 sagt nur, dass der feste Baum es festlegt.“ Nach [[ADR-0022]] ist `(= -0.0 0.0)` wahr und `(< -0.0 0.0)` falsch. Was `min` und `max` mit NaN ergeben, hat kern 10.3 an NM gegeben; ein NaN ist keinem Element gleich, und der Satz unten spricht nicht von ihm.

**Beispiele.** Der Baum ist der aus [[COLL-52]]: erst Nachbarn paarweise, ein übriges letztes Element geht eine Stufe höher. Bei drei Elementen `[a b c]` vergleicht er also erst `a` mit `b`, dann das Ergebnis mit `c`.

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| `(min-of [0.0 -0.0] :else 1.0)` | 0.0 | -0.0 | -0.0 |
| `(max-of [-0.0 0.0] :else 1.0)` | -0.0 | 0.0 | 0.0 |
| `(min-of [-0.0 1.0 0.0] :else 1.0)` | -0.0 | 0.0 | -0.0 |
| `(min-of [0.0 1.0 -0.0] :else 1.0)` | 0.0 | -0.0 | -0.0 |
| `(min-of [1.0 -0.0] :else 1.0)` | -0.0, unter jeder Antwort | | |

**Warum ohne Karte.** Siehe „Einteilung“. WGSL, auf das die GPU-Körper übersetzt werden, sagt von `min`: „Returns `e2` if `e2` is less than `e1`, and `e1` otherwise.“, und von `max`: „Returns `e2` if `e1` is less than `e2`, and `e1` otherwise.“ Bei zwei gleichen Werten gibt WGSL also den ersten, wie Antwort 1 im Baum. Ob die GPU das Vorzeichen einer Null hält, sagt [[AN-03]]: WGSL darf es übergehen. Auf der CPU gilt der Satz auf das Bit.

**Neuer Satz.** N6, Regel COLL-62 in 64-collections:

> Treffen im Baum von `min-of` oder `max-of` zwei gleiche Elemente aufeinander, kommt das frühere heraus.

### NR-56 Zwei Binder eines `for-each` mit demselben Namen

**Empfehlung.** Antwort 1 der Frage: `E-NAME-02` am zweiten Binder, wie bei `let`, `fn` und `defop`.

**Was der Text sagt.** „Jeder Name wird in einem `let` genau einmal gebunden“ (kern 2 Nr. 1, [[LET-02]]); zwei Parameter eines `fn` meldet der Prüfer mit `E-NAME-02` ([[FN-07]], [[ADR-0025]]), ebenso zwei Parameter eines `defop` ([[DEFOP-10]], [[ADR-0040]]). Für die Binder eines `for-each`, die Namen seiner Sammlungen und den hinter `:index`, sagt kein Text etwas. `_` bindet nichts ([[LET-15]]).

**Beispiele.**

| Programm | Antwort 1 | Antwort 2 |
| --- | --- | --- |
| `(for-each [x [1 2] x [3 4]] x)` | `E-NAME-02` in Zeile 1 | `[3\|4]`: Der spätere Binder verdeckt den früheren |
| `(for-each [x [5 6] :index x] x)` | `E-NAME-02` in Zeile 1 | `[0\|1]` |
| `(for-each [x [1 2]` / `x [3 4]]` / `x)` | `E-NAME-02` in Zeile 2, am zweiten Binder | `[3\|4]` |
| `(for-each [_ [1 2] _ [3 4]] 0)` | `[0\|0]`, unter jeder Antwort ([[LET-15]]) | |
| `(for-each [x [5 6] :index i] i)` | `[0\|1]`, unter jeder Antwort | |

Kein Programm in Korpus und Probe schreibt einen `for-each` mit zwei gleichen Bindern.

**Neuer Satz.** N7, Regel EACH-40 in 48-for-each:

> Tragen zwei Binder eines `for-each` denselben Namen, meldet der Prüfer `E-NAME-02` am zweiten.

„Binder“ sind die Namen vor den Sammlungen und der Name hinter `:index`; `_` ist kein Name ([[READ-08]]) und zählt nicht.

### NR-61 Eine Grenze unter null

**Empfehlung.** Antwort 1 der Frage: Eine Grenze unter null zählt wie null, wie die Schrittzahl.

**Was der Text sagt.** [[COLL-11]] (N9 in [[ADR-0052]]): „Eine Schrittzahl unter null zählt wie null.“ Auf der Karte zu P1 Teil 3 wählte Johannes am 11.12.2026 „A: wie null, ohne Warnung“. [[COLL-12]]: „`(bounded xs n)` schneidet nach n Elementen ab, und die Runtime warnt.“ [[COLL-43]]: „Ist die Schrittzahl von `iterate` größer als `:max`, macht es `:max` Schritte, und die Runtime warnt.“ [[COLL-41]]: „Ist `iterate-until` nach `:max` Schritten nicht fertig, ist sein Wert die Stufe nach `:max` Schritten.“ [[COLL-14]] sagt, was ein Pool mit `:capacity` Plätzen ist. Was eine Grenze unter null ist, sagt keiner.

**Beispiele.** „Wie null“ heißt: Es gilt, was der Satz der Grenze für null sagt, mit seiner Warnung der Runtime, wo er eine nennt, und ohne eine eigene für die Zahl unter null. Die Warnungen der Runtime zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]).

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| `(bounded [1 2 3] -1)` | `[]`; die Runtime warnt nach [[COLL-12]], weil abgeschnitten wird | `[]`, dazu eine Warnung für die Zahl unter null | Der Ausdruck scheitert in diesem Tick; `check` meldet die Zahl im Text |
| `(iterate 1 2 (fn [s i] (* s 2)) :max -1)` | 1; die Runtime warnt nach [[COLL-43]] | 1, dazu die Warnung für die Zahl | scheitert |
| `(iterate-all 1 2 (fn [s i] (* s 2)) :max -1)` | `[1]`; die Runtime warnt nach [[COLL-43]] | `[1]`, dazu die Warnung für die Zahl | scheitert |
| `(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 3 x)) :max -1)` | 0 | 0, dazu die Warnung | scheitert |
| `(count (pool Int :capacity -1 :domain :cpu))` | 0 | 0, dazu die Warnung | scheitert |
| `(bounded [1 2 3] 0)`, `:max 0` an `iterate`, `iterate-all` und `iterate-until`, `:capacity 0` | `[]`, 1, `[1]`, 0 und 0, unter jeder Antwort | | |

**Neuer Satz.** N8, Regel COLL-63 in 64-collections:

> Eine Grenze unter null zählt wie null: das n von `bounded`, `:max` und `:capacity`.

`:max` meint dabei jedes `:max` einer Sammlung: an `iterate`, `iterate-all` und `iterate-until`. `:capacity` gilt auch für einen Pool auf der GPU.

### NR-62 Eine `Seq` oder ein Pool hinter der ersten Sammlung eines `for-each` mit `:key`

**Empfehlung.** Antwort 1 der Frage: Nur die erste Sammlung zählt.

**Was der Text sagt.** [[COLL-13]] (N26): „Ein `:key` an einem `for-each` über eine `Seq` ist `E-SAMMLUNG-06`.“ [[COLL-19]] (N14): „`:key` an einem `for-each` über einen Pool mit `:domain :cpu` ist `E-SAMMLUNG-03`.“ [[EACH-08]], kern 5.2 Nr. 2 wörtlich: „`:index` und `:key` beziehen sich auf die erste.“ Der Grund unter [[COLL-13]]: „Über einer `Seq` hängt der Zustand am Index“. Steht die `Seq` an zweiter Stelle, hängt der Zustand am Schlüssel der ersten Sammlung, und die `Seq` wird nur gelesen. Neben einem Pool steht ohnehin keine zweite Sammlung ([[COLL-20]], [[COLL-21]]).

**Beispiele.**

| Programm | Antwort 1 | Antwort 2 |
| --- | --- | --- |
| `(for-each [x [5 6] i (range 2) :key x] (prev x 0))` | `[0\|0]`, dann `[5\|6]` | `E-SAMMLUNG-06` in Zeile 1 |
| `(for-each [x [5 6] p (pool Int :capacity 2 :domain :cpu) :key x] (prev x 0))` | `E-SAMMLUNG-05` in Zeile 1 ([[COLL-21]]) | `E-SAMMLUNG-05` und `E-SAMMLUNG-03` in Zeile 1 |
| `(for-each [i (range 2) x [5 6] :key i] (prev x 0))` | `E-SAMMLUNG-06` in Zeile 1, unter jeder Antwort | |

Die erste Zeile hat das Modell mit `[0 1]` statt `(range 2)` nachgerechnet; die dritte rechnet es heute schon so.

**Neuer Satz.** N9, Regel COLL-64 in 64-collections:

> Ob ein `:key` an einem `for-each` über einer `Seq` oder einem Pool steht, entscheidet seine erste Sammlung.

### NR-66 Ein `when`, wo keine Wirkung stehen darf

**Empfehlung.** Antwort 1 der Frage: der Code, den eine Wirkung an dieser Stelle hat.

**Was der Text sagt.** K4 ([[ADR-0003]], Regel [[EFFECT-18]]): „`(when c k)` ist `(if c k (nothing))`, hat den Typ `Unit` und steht nur, wo Wirkungen stehen dürfen.“ Ein `when` an einer anderen Stelle ist danach ein Fehler, auch wenn in ihm keine Wirkung steht; einen Code nennt kein Text. Wo keine Wirkung stehen darf: im Körper eines `fn` ([[FN-02]]), im Startwert eines `prev` ([[PREV-10]]) und wo Reinheit verlangt ist ([[PURE-06]]: „wo Reinheit verlangt ist, ist jede verboten, auch über einen Aufruf“). [[PURE-02]]: „Umschreibungen zählen wie das, worauf sie umschreiben“; für Zustand und Wirkung ist `(when c (nothing))` also `(if c (nothing) (nothing))`, das weder das eine noch das andere hat. Das hebt K4 nicht auf: Der Fehler kommt aus dem dritten Teil von K4, nicht aus einer Wirkung. Den Code einer Wirkung je Stelle nennt der Kasten `effect-purity` in [[62-effects]]: im Körper eines `fn` `E-REIN-02`, im Startwert `E-REIN-05`, unter `:pure` `E-REIN-06`, in einem rekursiven Operator `E-REKURSION-01`.

**Antworten.** 1 gibt den Code einer Wirkung an dieser Stelle; die Meldung muss dann das `when` nennen, denn es sendet nichts. 2 gibt einen eigenen Code. 3 meldet nichts, solange in `k` keine Wirkung steht, und liest damit den dritten Teil von K4 als überflüssig. Ich empfehle 1, wie die Frage: Wer an einer solchen Stelle `when` schreibt, hat dort eine Wirkung gemeint, und eine Stelle behält so ihren einen Code ([[PURE-35]]).

**Beispiele.** Die Programme aus [[NR-66]].

| Programm | Antwort 1 | Antwort 2 | Antwort 3 |
| --- | --- | --- | --- |
| `(let [f (fn [an] (when an (nothing)))]` / `(f true))` | `E-REIN-02` in Zeile 1 | der neue Code in Zeile 1 | `()` |
| `(let [x (prev x (do (when true (nothing)) 0))]` / `x)` | `E-REIN-05` in Zeile 1 | der neue Code | 0 |
| `(defop p [(an Bool)] -> Unit :pure (when an (nothing)))` / `(p true)` | `E-REIN-06` in Zeile 1 | der neue Code | `()` |
| `(defop r [(n Int)] -> Unit (if (< n 1) (nothing) (do (when true (nothing)) (r (- n 1)))))` / `(r 2)` | `E-REKURSION-01` in Zeile 1 | der neue Code | `()` |
| `(let [an true]` / `(when an (nothing)))` | `()`, unter jeder Antwort | | |

Das Modell meldet eine Wirkung an diesen Stellen noch nicht und hält an jedem `send`, `emit` und `output` dort am Kasten `effect-purity`. Ein `when` ohne Wirkung darin meldet es nach dem Bau mit dem Code der Stelle; steht in `k` eine Wirkung, hält es weiter am Kasten. Unter Antwort 3 rechnete es den Wert aus, wie es `(if an (nothing) (nothing))` im `fn` heute schon tut.

**Neuer Satz.** N13, Regel EFFECT-21 in 62-effects:

> Ein `when`, wo keine Wirkung stehen darf, meldet der Prüfer mit dem Code, den eine Wirkung dort hat.

## Neue Codes

| Code | Wann | zu |
| --- | --- | --- |
| `E-BLATT-01` | ein Blatt wie `08:00`: unter Antwort 2, wo keine Deklaration es liest; unter Antwort 3 überall; unter Antwort 1, wenn es keine der vier Arten ist | NR-43 Antworten 1 bis 3, N4, N5 |
| `E-SAMMLUNG-08` | eine `Seq` als Ziel von `append` | NR-71 Antwort 1, N10 |
| `E-PORT-04` | auch ein Operator, der an etwas sendet, das für ihn kein Ziel ist (der Code kommt aus dem Paket Islands) | NR-65 Antwort 1, N3 |

Keine neue Frage; trifft der Bau eine, nimmt er die nächste freie Nummer ab NR-96.

## Nicht in diesem Paket

| Frage | warum nicht hier |
| --- | --- |
| NR-39, NR-44, NR-45 | beantwortet das Paket Typen (Pull Request 191, ADR-0063) |
| NR-46 | beantwortet das Paket Islands ([[ADR-0056]], gemergt) |
| NR-49, NR-50, NR-52 | gehören zum Paket Übergänge (Pull Request 199), Karten 5 bis 7 |
| NR-40, NR-42 | Die Stelle einer Zelle nach N8 („Die endgültige Zeichenfolge legt Stufe 0 am Testkorpus aus Fassungspaaren fest.“); sie zählt erst beim Swap, den das Modell nicht kennt, und das Paket Typen gibt beide an ND. Unter keiner Antwort ändert sich ein Wert, den das Modell heute rechnet. |
| NR-41 | mehrere Typparameter eines eigenen Interface; die Frage gibt keine Empfehlung, weil die Antwort an der Form für fremden Code und an NM hängt; das Paket Typen gibt sie an NJ |
| NR-54 | wann eine Länge beim Übersetzen feststeht; das Paket Raster nennt sie und lässt sie offen, und ihre Antwort hängt an der Grenze im Typ (K20), die mit den Typen kommt. Sie könnte hier stehen, wenn du willst |
| NR-77 | welche Bits `sin` und die anderen Funktionen der Bibliothek auf der CPU geben; das gehört zur Bibliothek (NM) und zur Engine |
| NR-78 bis NR-84 | kamen mit dem Paket Raster und GPU auf `main` (bd16dcc), nachdem der Umfang dieses Pakets stand; siehe „Kann vor der ersten Karte dazukommen“ |
| NR-58, NR-73 bis NR-76, NR-86 | kamen mit dem Paket Islands auf `main` (0acfb44), nachdem der Umfang dieses Pakets stand; [[NR-73]] hängt an [[NR-47]] (siehe dort) |
| NR-87, NR-89, NR-90, NR-92 bis NR-95 (Typen), NR-88, NR-91 (Übergänge) | Fragen, die die offenen Pakete mitbringen; sie liegen noch nicht auf `main` |

### Kann vor der ersten Karte dazukommen

- NR-89 aus dem Paket Typen („Eine `Seq`, die nur ihr Typ zeigt“) hängt eng an [[NR-71]]: Erst mit ihrer Antwort weiß der Prüfer an einem Parameter, ob dort eine `Seq` ankommt, und kann [[NR-71]] Antwort 1 dort melden statt anzuhalten. Ist Pull Request 191 vor der ersten Karte auf `main`, kann sie hier dazukommen.
- [[NR-78]] bis [[NR-84]], die offenen Fragen des Pakets Raster und GPU (was `readback` von einem Volumen liefert, eine feste Größe in zwei Dimensionen, `:zero` bei einem Enum, `:scale` an `readback`, `:resize` an einer Zelle, `sample` mit Filter auf einem Typ mit eigener `Lerp`-Instanz, wann sich die Größe eines Rasters in einer Zelle ändert). Jede hat schon eine Empfehlung.

Was davon dazukommt, entscheidest du. Kommt etwas dazu, nehme ich es vor der ersten Karte mit Beispielen und Einteilung in dieses Dokument auf, und ein neues Review prüft das; sonst bleibt es für eine spätere Runde.

## Überschneidungen

| mit | was |
| --- | --- |
| Islands (Pull Request 165, auf `main`) | [[NR-65]] Antwort 1 braucht `E-PORT-04` ([[PORT-15]]); [[NR-47]] Antwort 1 liest den vierten Punkt von P1 wie [[PORT-22]]; das `:init` eines Lesers hält an NR-57 ([[PORT-31]], drei Beispiele); [[NR-73]] fragt, wer den `:default` eines `Control` auswertet, und nennt für den Code [[NR-47]] |
| Raster und GPU (Pull Request 181, auf `main`) | [[GPU-63]] fragt nur in einem GPU-Körper, ob der Körper eines `for-each` Zustand hat, und hält kein Beispiel an NR-57; [[NR-61]] gilt auch für `:capacity` eines Pools auf der GPU; [[AN-03]] sagt, wie genau die GPU [[NR-55]] Antwort 1 folgt |
| Typen, Records und `match` (Pull Request 191) | ein Funktionswert hält an NR-57 (FN-15 dort); NR-89 hängt an [[NR-71]], und mit 191 fällt der Kasten `signatures`; die Tabelle „Nicht in diesem Paket“ gibt [[NR-48]] an „Namen“ |
| Übergänge (Pull Request 199) | keine Frage gemeinsam; die Karten dort kommen vor diesen |

Gebaut wird, wenn 191 auf `main` ist (181 und 165 sind es schon): [[NR-57]] ändert auch ein Beispiel von 191, und [[NR-71]] hält dann an NR-89. Bis dahin bleibt das Modell unberührt.

## Was der Bau rechnet

Nach dem Bau hält das Modell an keiner der zwölf Fragen mehr an. Nicht bestimmt bleiben, mit ihrem Kasten oder ihrer Frage: alles in Deklarationen ([[NR-43]], [[NR-47]], eine Deklaration als Ziel unter [[NR-65]]: `library`), Events ([[NR-57]], letzte Zeile: `library`), eine Länge, die erst [[NR-54]] festlegt ([[NR-57]], [[EACH-14]]), Aufrufe in Zweigen (`instances`), Wirkungen an reinen Stellen ([[NR-66]]: `effect-purity`), Ausgaben ([[NR-67]]: `outputs`), Ziele des Hosts ([[NR-65]]: `builtin-targets`, `main-ports`), die Art eines Ziels, die der Text nicht zeigt ([[NR-71]]: NR-89), und die Warnungen der Runtime ([[NR-61]]: `warnings`).

## Belege

- Gelesen: die zwölf Fragen in `docs/spec/`; [[ADR-0022]], [[ADR-0030]], [[ADR-0036]], [[ADR-0040]], [[ADR-0041]], [[ADR-0042]], [[ADR-0047]], [[ADR-0050]], [[ADR-0052]], [[ADR-0058]]; `kern.md` 2 Nr. 1, 4.4 Nr. 1 und 5, 5.2 Nr. 2, 5.3 Nr. 3, 7 Nr. 9 mit dem Nachtrag vom 03.12.2026, 9.1; die Meldung der Probe zu F35 (`probe/v2/neu/fehler/F35-zustand-in-deklaration.fuga`); `nf-abschluss.md` 4 Punkt 6; `formal.md` NR6; `korpus/befunde.md` E4, E14; die Dokumente und Regeln der Pakete Islands (PORT-15, PORT-22, PORT-31), Typen (NR-89) und Übergänge in ihren Zweigen (Stand 14.12.2026, 20:00 UTC).
- Mit `spec.py run` auf `main` bei c997366, bd16dcc und 208e4a1: Jede der zwölf Fragen hält an ihren Programmen an. Stellvertreter: für [[NR-57]] `(if true (entered?) false)` an der Stelle von `(entered?)` und, wo ein `fn` `frisch` ruft, das ganze `let` des `fn` in einem eigenen Zweig (gibt die Befunde der Tabelle der 19 Beispiele) und `(< x 2)` für Antwort 2 (gibt `[true|false]` in jedem Tick); für [[NR-62]] `(for-each [x [5 6] i [0 1] :key x] (prev x 0))` (`[0|0]`, dann `[5|6]`); für [[NR-71]] `(append [0 1 2] [1])` und `(for-each [x (append [0 1 2] [5]) :key x] (prev x 0))` (`[0|0|0|0]`, dann `[0|1|2|5]`); für [[NR-61]] dieselben Programme mit 0 (`[]`, 1, `[1]`, 0, 0); für [[NR-48]] `(defop f [(a Int)] -> Int 1) (f 2)` und `(defop f [(a Int) (b Int)] -> Int 1) (f 1 2)` (beide 1), `(defop 1x [] -> Int 1) 1` und `(defop if [(1x Int)] -> Int 1)` (beide nur `E-FORM-03`), `(defop if [(a Int)] -> Int 1)` (`E-NAME-04`); für [[NR-56]] `(for-each [x [1 2] y [3 4]] y)` und `(for-each [_ [1 2] _ [3 4]] 0)`; für [[NR-55]] `(min-of [-0.0 1.0] :else 1.0)` (-0.0). `(let [f (fn [an] (if an (nothing) (nothing)))] (f true))` ergibt `()`, wie [[NR-66]] Antwort 3 es sagt. `(send 1 -> pult)` auf oberster Ebene hält an `main-ports`. `(if false 1.0 1)` hält heute am Kasten `signatures`; [[IF-01]] nennt `E-FORM-02`.
- WGSL, Text der Spezifikation in gpuweb/gpuweb, Zweig `main` (`wgsl/index.bs`), gelesen am 14.12.2026: `min` „Returns `e2` if `e2` is less than `e1`, and `e1` otherwise.“, `max` „Returns `e2` if `e1` is less than `e2`, and `e1` otherwise.“; zu den Nullen: „Negative zero and positive zero compare as equal.“
- Gezählt mit `git grep` an 208e4a1: 73 Beispiele mit `open=NR-…` für die zwölf Fragen (NR-43 12, NR-48 7, NR-55 2, NR-56 2, NR-57 22, NR-61 4, NR-62 1, NR-65 2, NR-66 4, NR-67 2, NR-71 15, NR-47 keines); an bd16dcc waren es 70, mit 19 an NR-57; im Zweig von Typen halten 20 an NR-57, eines mehr als an bd16dcc.
- Korpus: Blätter wie `08:00` in `03-foyer`, `10-video`, `11-zwei-rechner` und `29-springen`, 24 Stellen, alle dort, wo eine Deklaration sie liest.
- Die Nummern sind in der Planung des Projekts reserviert: ADR-0071, Regeln ab READ-20, PURE-58, DEFOP-36, COLL-62, EACH-39, EFFECT-20 (gezählt über `main` und die Zweige 161, 189 und 197), Fragen ab NR-96, Codes ab `E-SAMMLUNG-08`; `E-BLATT` ist ein neues Präfix.

## Was danach passiert

Die Karten kommen erst, wenn du sagst, dass du bereit bist, nach den Karten der Übergänge: sieben, eine nach der anderen in der Reihenfolge der Einteilung, jede mit einer Nachricht, die ihre Beispiele mit Werten nennt. Jede Wahl schreibe ich sofort mit Datum und Uhrzeit in den Text des Pull Requests. Ab der ersten Karte ändert sich dieses Dokument nur noch durch Nachträge am Ende.

Gebaut wird, wenn Typen (191) auf `main` ist. Dann bringt derselbe Pull Request alles Übrige (ADR-0043 Satz 6): die Entscheidung ADR-0071 mit deinen Antworten, jedem Satz, der eine Regel wird, und jeder Frage ohne Karte; die Regeln mit ihren Beispielen; den Code im Modell; die zwölf Fragen als beantwortet. Davor prüft ein Review mit frischem Kontext den ganzen Pull Request. Gemergt wird nur auf dein „merge PR n“.

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2). Hängt ein Satz an einer Karte, steht sie in der Spalte „zu“; mit einer anderen Antwort ändert sich sein Wortlaut, wie bei der Frage gesagt.

| Nr | Regel | zu | Satz |
| --- | --- | --- | --- |
| N1 | EACH-39 | NR-57, Karte 1 | Ein Körper eines `for-each`, der das Bit des Elements liest, mit `(entered?)` oder über einen Aufruf, hat Zustand. |
| N2 | PURE-58 | NR-47, Karte 2 | Wertet der Host eine Deklaration außerhalb eines Ticks aus, meldet der Prüfer Gelesenes, Zustand und Wirkung in ihren Ausdrücken und Delegates mit `E-FREI-01`. |
| N3 | EFFECT-20 | NR-65, Karte 5 | Sendet ein Operator an etwas anderes als eine Deklaration, die Nachrichten annimmt, `show` oder `system`, meldet der Prüfer `E-PORT-04`. |
| N4 | READ-20 | NR-43, Karte 6 | Ein Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt und keine Zahl ist, steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`. |
| N5 | READ-21 | NR-43, Karte 6 | Ebenso ein Blatt, das mit einem anderen Zeichen, das Unicode als Ziffer führt, oder mit einem Minus und einem solchen Zeichen beginnt. |
| N6 | COLL-62 | NR-55 | Treffen im Baum von `min-of` oder `max-of` zwei gleiche Elemente aufeinander, kommt das frühere heraus. |
| N7 | EACH-40 | NR-56 | Tragen zwei Binder eines `for-each` denselben Namen, meldet der Prüfer `E-NAME-02` am zweiten. |
| N8 | COLL-63 | NR-61 | Eine Grenze unter null zählt wie null: das n von `bounded`, `:max` und `:capacity`. |
| N9 | COLL-64 | NR-62 | Ob ein `:key` an einem `for-each` über einer `Seq` oder einem Pool steht, entscheidet seine erste Sammlung. |
| N10 | COLL-65 | NR-71, Karte 3 | Eine `Seq` als Ziel von `append` ist `E-SAMMLUNG-08`. |
| N11 | DEFOP-36 | NR-48, Karte 4 | Ein Parameter `_` eines `defop` bindet nichts, und der Operator braucht das Argument dort nicht. |
| N12 | DEFOP-37 | NR-48, Karte 4 | Ein `defop`, der `_` heißt, definiert keinen Namen. |
| N13 | EFFECT-21 | NR-66 | Ein `when`, wo keine Wirkung stehen darf, meldet der Prüfer mit dem Code, den eine Wirkung dort hat. |
| N14 | EFFECT-22 | NR-67, Karte 7 | Erreicht ein Aufruf im Körper eines `every-when` ein `output`, auch über weitere Aufrufe, steht der Hinweis am Aufruf und nennt den Weg. |
