# Module: Fragen zum Entscheiden

Paket Module, [Issue #209](https://github.com/fugator/fugator/issues/209). Stand vor der ersten Karte: 14.12.2026, geprüft an `main` bei 721360c und an den Zweigen der offenen Pakete Islands (Pull Request 165, bei 478ede1) und Typen, Records und `match` (Pull Request 191, bei 0b102a9). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Ein Programm in Fuga steht heute in einer Datei. Der Korpus schreibt aber schon Programme über mehrere Dateien: `korpus/projekt/` ist eine Show aus fünfzehn Modulen, und zehn der 41 nummerierten Programme holen ein anderes mit `use` herein. Dieses Paket klärt, was ein Modul von einem anderen sieht: ob jedes Modul seine eigenen Namen hat, was `(use m)` bringt, was passiert, wenn zwei Module denselben Namen tragen, wie ein Modul einen Namen für sich behält, was Ausdrücke auf oberster Ebene eines Moduls tun, das nicht das Wurzelmodul ist, und wohin `main` sendet. Das ist die Gruppe NH aus kern.md 10.3, soweit sie nicht schon entschieden ist: „NH: Module, Sichtbarkeit (`defop-`), `main` und implizite Ports (K11, K12, P.3). Aus NF Schritt 2: der Vorschlag, dass ein Operator nur lesen kann, was in seinem Modul sichtbar ist (`use`, wie in A2); A2.2 (ein `use` bringt eine Island und ein Gerät mit).“ Den Teil „Namen“ von NH hat das Paket Namen schon entschieden ([[ADR-0040]]); es hat dabei festgehalten: „Was andere Module sehen, bleibt beim dritten bei NH.“ Johannes hat dieses Dokument am 14.12.2026 gewollt (21:46:11 UTC „Brauchen wir auf jeden Fall beides“, Module und Speichern und Laden als Pakete nach Übergänge und Restfragen; 21:46:34 UTC „Ja“ dazu, die Dokumente noch in der Nacht vorzubereiten, ohne das Modell anzufassen, die Karten erst, wenn er bereit ist).

**Stand.** Das Modell kennt keine Module. Es liest jedes Programm als eine Datei und hält an jedem `(module …)` und jedem `(use …)` am Kasten `library` an („Form module“, „Form use“). Das trifft alle 161 Dateien in `korpus/` und `probe/v2/neu/`, denn jede beginnt mit `(module …)`, und die sieben Szenarien SZ-01 bis SZ-07. Kein Beispiel der Spezifikation schreibt `module` oder `use`. Ein Name mit `/` ist heute ein gewöhnlicher Name: `(let [l/glow 1.5] l/glow)` ergibt 1.5. Die Werte unten habe ich aus den Sätzen der Antworten gerechnet und, wo es ging, mit `spec.py run` an einem Stellvertreter nachgerechnet: einem Programm aus einer Datei, das nach entschiedenen Regeln tut, was die Antwort für mehrere Module sagt; welche es waren, steht im Abschnitt „Belege“. Code trägt noch keine Datei.

**So liest du es.** Sieben Punkte bekommen eine Karte: zwei Wurzeln (F1, F2), ein Konflikt (F3), drei Zweifel (F4 bis F6) und eine Frage an die Werkzeuge (T1). Die zwölf kleinen Fragen P1 bis P12 und die sechs Folgerungen Z1 bis Z6 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln mit ihren Sätzen (ADR-0047 Satz 4). Der Abschnitt „Einteilung“ sagt zu jedem Punkt, warum. Die Beispiele schreiben ein Programm aus mehreren Modulen so, wie T1 es vorschlägt: alle Module untereinander, getrennt durch eine Zeile `;; ---`, das erste ist das Wurzelmodul, und die Zeilen zählen durch alles hindurch. In Tabellen steht nur das Wurzelmodul, eine Form je Zeile; die anderen Module stehen im Abschnitt „Die Module der Beispiele“.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält unter jeder Empfehlung: Kein Wert hängt an der Reihenfolge der Module oder Dateien. Wo zwei Module denselben Namen bringen, wählt der Prüfer nicht, sondern meldet `E-NAME-06` (F2), und zwei Islands desselben Namens gibt es nicht (F3), sodass ISLAND-25 („Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen.“, im Zweig von 165) eine Ordnung bleibt. [[ZS-19]] (Nie im selben Tick) und ZS-25 (Islands, „Einmal und nie verloren“, im Zweig von 165) berührt nur F6: Ein Ausgang von `main` stellt zu wie jeder andere Ausgang. Die Gesetze [[ZS-20]] bis [[ZS-24]] umhüllen die Ausdrücke von `main`; `(module …)` und `(use …)` gehören nicht dazu ([[TICK-03]]), und die kleinen Programme, an denen sie geprüft werden, schreiben keines. Keine Empfehlung ändert den Text einer versiegelten Entscheidung; F1 liest „im ganzen Programm“ in vier Sätzen neu, und deshalb bekommt F1 eine Karte. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen, die Konflikte und, was zweifelhaft ist (ADR-0047 Satz 1 und 2). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist, nach den Karten der Pakete Übergänge und Restfragen.

| Karte | Frage | Art | entschiedener Text, den sie berührt |
| --- | --- | --- | --- |
| 1 | F1 Hat jedes Modul seine eigenen Namen? | Wurzel und Konflikt: An der Antwort hängen F2, F3, F5 und die meisten kleinen Fragen. Vier Sätze sagen von einem Namen, er gelte „im ganzen Programm“; die Empfehlung liest das als „in seinem Modul und dort, wo `use` ihn hinbringt“. | [[ADR-0040]], Satz 3 ([[DEFOP-07]]): „E1 meint Namen im Graph: Der Name eines `defop` gilt im ganzen Programm, auch vor seiner Definition.“; Satz 4 ([[DEFOP-08]]); Satz 7 ([[DEFOP-11]]); daneben dort: „Was andere Module sehen, bleibt beim dritten bei NH.“; REC-14 und IFACE-10 im Zweig von 191, beide `decided` |
| 2 | F2 Was bringt `(use m)`, und was gilt bei zwei gleichen Namen? | Wurzel: Jeder Name, den ein Modul nicht selbst definiert, hängt daran; kein entschiedener Text sagt es. | kern 2 Nr. 7: „`(module name)`, danach `(use a b c)` (W10; `:only`, `:as`, Sichtbarkeit: NH).“; W10 (entschieden): „`:only` und `:as` an `use`, Sichtbarkeit und Projektordner gehören zu NH (X2).“ |
| 3 | F3 Gelten Namen von Islands und Deklarationen je Modul? | Konflikt: Entschiedene Sätze setzen voraus, dass ein solcher Name im Programm genau eine Island meint, und die Stelle nach ND hat kein Segment für ein Modul; P.5 im Korpus will dagegen Namen mit Modul. | ISLAND-16 („Zwei Islands mit demselben Namen meldet der Prüfer mit `E-NAME-02`.“) und ISLAND-25 im Zweig von 165, beide `decided`; `nd-abschluss.md` N8: „Eine Stelle ist ein Vektor von Segmenten in dieser Reihenfolge: Island, Bindung, Operator (mit Nummer, wo nötig), Element-Schlüssel, Zweig, Schritt, Name.“ |
| 4 | F4 Was tun Ausdrücke auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist? | Zweifel: Der entschiedene Satz spricht nur vom Wurzelmodul. Die Empfehlung macht die anderen Ausdrücke zum Fehler; das trifft neun Programme des Korpus und SZ-07. | [[TICK-01]] (kern 7 Nr. 3): „Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main` im Bildtakt.“ |
| 5 | F5 Wie behält ein Modul einen Namen für sich? | Zweifel: kern 10.3 nennt in der Klammer `defop-`, die Empfehlung nimmt stattdessen eine Angabe `:private`. | kern 10.3: „Sichtbarkeit (`defop-`)“; W6 (entschieden): „Über `defnative`, `defprocess` und `defop-` entscheiden NJ, NI und NH.“ |
| 6 | F6 Wohin sendet `main`, wenn das Ziel keine Deklaration ist? | Zweifel: K12 spricht von impliziten Ports; das Paket Islands hat die Frage ausdrücklich NH gegeben; 23 Beispiele halten daran. | [[ADR-0041]], Karte zu F2: „… und (when neu (for-each [x xs] (send x -> p))) geht.“; ADR-0056, Empfehlung zu F7 (im Zweig von 165): „Ob `main` Ports hat, die niemand deklariert, gehört zu NH“ |
| 7 | T1 Wie schreibt ein Beispiel ein Programm aus mehreren Modulen? | Werkzeug: Was geprüft wird, ändert sich; das ist ein Vorschlag wie eine Entscheidung (AGENTS.md Regel 18), wie ADR-0062 im Paket Raster. | [[ADR-0037]] und [[ADR-0010]] (was der Treiber des Korpus liest), `docs/conventions.md` (Kopfzeile eines Beispiels) |

Ohne Karte bleiben die kleinen Fragen und die Folgerungen. Bei jeder sagt entschiedener Text schon, welche Lesart gilt, oder die Empfehlung ergänzt ihn, wo er schweigt, ohne etwas Entschiedenes zu ändern:

| Punkt | Empfehlung, kurz | warum ohne Karte |
| --- | --- | --- |
| P1 | Ohne `use` sieht ein Modul Kernformen, Umschreibungen, kern 1.3 und das Eigene; die Bibliothek erst über `use` | So schreibt jede Datei des Korpus: alle 82 in `korpus/` haben `(use core …)`. kern 1.3 nennt die eingebauten Namen ohne Modul. |
| P2 | Ein Programm ohne `(module …)` ist ein Wurzelmodul und sieht die ganze Bibliothek | Kein Beispiel der Spezifikation ändert damit sein Urteil. |
| P3 | Das Programm ist das Wurzelmodul mit allem, was es über `use` erreicht, jedes Modul einmal | P.7: „Wer das Modul benutzt, bekommt die Island genau einmal, auch wenn drei Module es benutzen. Module sind keine Vorlagen (K11).“ |
| P4 | `(module name)` zuerst und einmal; der Name aus Teilen mit Punkten; zwei Module desselben Namens `E-NAME-02` | kern 2 Nr. 7 und W10 nennen die Reihenfolge; der Rest folgt dem Korpus. |
| P5 | `use` nur auf oberster Ebene, ein Modul höchstens einmal, `:only` und `:as` nur bei einem Modul, ein fehlendes Modul `E-MODUL-01` | W10 nennt `:only` und `:as`; der Rest sind Fehler der Schreibweise. |
| P6 | `x/name` heißt `name` aus dem Modul mit `:as x`; ein solcher Name wird nie gebunden | spec-v0.2 schrieb Namen zwischen Dateien so (`br/soft-brush`); mit Punkten ginge es nicht, weil [[READ-09]] daraus einen Feldpfad macht. |
| P7 | Module dürfen einander benutzen, auch im Kreis | Der Name eines `defop` gilt auch vor seiner Definition ([[DEFOP-07]]); ein Kreis ändert keinen Wert. |
| P8 | `use` reicht nichts weiter | Nur so sieht man an den `use` eines Moduls, woher seine Namen kommen. |
| P9 | `instance` und `derive` gelten im ganzen Programm | IFACE-05 (`decided`, im Zweig von 191) sagt wörtlich „im Programm“. |
| P10 | Gleiche Fallnamen in einem Modul `E-NAME-02`; Typen und Fälle verdecken Namen der Bibliothek | löst den Kasten `type-names` aus 191 wie [[DEFOP-08]] und REC-14 es für `defop` und Typen sagen; 16-abend hat H8 schon so umgangen |
| P11 | Welche Datei welches Modul ist und welches die Wurzel, sagt das Projekt | P.1: „braucht ein Projekt eine Datei ausserhalb der Sprache? Hier ja“; die Spezifikation braucht nur den Namen. |
| P12 | NR-58 Antwort 1: Der eigene Ausgang geht vor | Das Paket Islands hat die Frage NH gegeben; Antwort 1 ist die Lesart, die 34-protokolle meint, und dieselbe wie „das Eigene verdeckt“ in F2. Sie steht auf `main`, sobald 165 gemergt ist. |
| Z1 bis Z6 | Folgerungen | Abschnitt „Folgerungen aus entschiedenem Text“ |

Ein Review mit frischem Kontext prüft diese Einteilung, bevor die erste Karte kommt (ADR-0047 Satz 3); was es findet und wie es eingearbeitet ist, steht im Pull Request.

## Was schon gilt

Entschieden und auf `main`:

- kern 1.1, Tabelle der Kernformen: „Definitionen | `module`, `use`, `defop`, `defrecord`, `defenum`, `definterface`, `instance`, `defisland`“. Nach [[LET-10]] (Satz 1 von [[ADR-0040]]) bindet kein Programm die Namen `module` und `use`: `E-NAME-04`.
- kern 2 Nr. 7: „`(module name)`, danach `(use a b c)` (W10; `:only`, `:as`, Sichtbarkeit: NH).“ W10 in `korpus/befunde.md` ist entschieden: „`(module name)` und danach `(use a b c)` statt `use` im Kopf des Moduls.“ und „`:only` und `:as` an `use`, Sichtbarkeit und Projektordner gehören zu NH (X2).“
- W6 (entschieden): „Über `defnative`, `defprocess` und `defop-` entscheiden NJ, NI und NH.“
- [[TICK-01]] (kern 7 Nr. 3, `decided`): „Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main` im Bildtakt.“ Ganz endet der Satz in kern.md mit „(E13; K11, K12, P.3: NH)“. [[TICK-03]] ([[ADR-0023]]): „Eine Definition auf oberster Ebene des Wurzelmoduls gehört nicht zu den Ausdrücken, die die Island `main` bilden.“ [[TICK-05]] sagt dasselbe für Deklarationen.
- [[ADR-0040]], die zwölf Sätze über Namen. Für Module zählen Satz 3 „E1 meint Namen im Graph: Der Name eines `defop` gilt im ganzen Programm, auch vor seiner Definition.“, Satz 4 „Heißt ein `defop` wie ein Name aus kern 1.3 oder der Bibliothek, meint dieser Name im ganzen Programm den `defop`.“ und Satz 7 „Zwei `defop` mit demselben Namen meldet der Prüfer mit `E-NAME-02` an der zweiten Definition.“ Daneben: „Was andere Module sehen, bleibt beim dritten bei NH.“ Unter „Folgen“: „Offen bleibt, was zu NH gehört: welche Namen andere Module sehen, gleiche Fallnamen in zwei Enums und Methoden von Interfaces.“ Die Gegenposition zu F3 dort: „Haskell lässt einen Namen der Prelude zu, verlangt dann aber den Modulnamen oder ein Verbergen (Haskell 2010, 5.5.2 und 5.6.2); eine solche Angabe gehörte zu NH.“
- [[ADR-0030]] unter „Folgen“: „Nach [[READ-09]] sind auch Modulpfade Feldpfade, etwa `kopffarben.painting` in `(module kopffarben.painting)` in `korpus/01-julia` und in `(use kopffarben.painting)` in `korpus/35-speichern`. Heute ändert das nichts, denn unter `module` und `use` liest der Prüfer nichts (`library`). Wenn diese Formen ins Modell kommen, muss ihr Kapitel sagen, wie es einen solchen Pfad liest.“
- [[ADR-0041]], Karte zu F2 (Typ `Unit` für einen `for-each` über Wirkungen): „35-speichern bleibt, wie es ist, und (when neu (for-each [x xs] (send x -> p))) geht.“ Und: „Mit `warne` aus F4 und einem Port `p` sendet dieses Programm 1, dann 2, dann die Warnung:“ `(let [_ (send 1 -> p)] (send 2 -> p) (warne "x"))`.

Entschieden in den Zweigen der offenen Pakete, auf `main`, sobald sie gemergt sind:

- Typen, Records und `match` (Pull Request 191, ADR-0063; Johannes hat die 39 Regeln am 14.12.2026 angenommen, sie sind dort `decided`): REC-13 „Der Name eines Records, eines Enums, eines Falls und eines Interfaces beginnt mit einem Großbuchstaben; sonst ist es `E-NAME-04`.“; REC-14 „Ein solcher Name gilt im ganzen Programm, auch vor seiner Definition; zwei Records, Enums oder Interfaces desselben Namens und zwei Fälle desselben Namens in einem Enum sind `E-NAME-02`.“; IFACE-05 „Steht `(instance Lerp Float …)` zweimal im Programm, oder `(derive Lerp Look)` neben `(instance Lerp Look …)`, ist die zweite ein Fehler; …“; IFACE-10 „Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt.“; IFACE-13 „Ein `defop` und eine Methode desselben Namens sind `E-NAME-02`.“ Der Kasten `type-names` dort: „Ein Fall, der wie ein Fall eines anderen Enums heißt (H8), oder wie ein Record, ein Enum oder ein Interface, und ein Name eines Typs oder Falls, der einen Namen der Bibliothek trifft, gehören zum Namensraum (NH, ADR-0063 P11). Dort hält das Modell an.“
- Islands (Pull Request 165, ADR-0056): ISLAND-15 „Eine Island heißt nicht `main` oder `system`; sonst meldet der Prüfer `E-NAME-05`.“; ISLAND-16 „Zwei Islands mit demselben Namen meldet der Prüfer mit `E-NAME-02`.“; ISLAND-25 „Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen.“; PORT-13 „Hinter `->` steht der Name eines Ziels: im Körper einer Island ein eigener Ausgang, eine Deklaration, die Nachrichten annimmt, `show` oder `system`.“; PORT-15 „Ein Ziel im Körper einer Island, das es nicht gibt, meldet der Prüfer mit `E-PORT-04`.“ Die Empfehlung zu F7 dort sagt: „Auf oberster Ebene, in `main`, sagt das Paket nicht, was ein Ziel ist: Ob `main` Ports hat, die niemand deklariert, gehört zu NH (kern 10.3: „`main` und implizite Ports (K11, K12, P.3)“). Dort hält ein Ziel, das keine Deklaration ist und nicht `show` oder `system`, am Kasten `main-ports`.“ Der Kasten `sources` dort nennt „Islands anderer Module“ und „ein Ziel, das von `use` kommen kann“. NR-58 gibt das Paket an NH.

Was vorliegt, ohne entschieden zu sein (`korpus/befunde.md` beginnt mit „Nichts davon ist entschieden.“):

- K11: „Module mit Ausdrücken auf oberster Ebene (implizite Island `main` mit `output`) lassen sich nicht als Szene importieren. Regel: wiederverwendbar ist nur, was `defop` ist; `output` steht nur im Wurzel-Patch.“ K12: „Implizite Island braucht implizite Ports: `(port world strokes)` legt den Eingang an.“ NF Schritt 2 hat K12 „bestätigt für Operatoren; ob der Kopf einer Island vollständig sein muss, bleibt bei NG“. H8: „Gleiche Fallnamen in zwei Enums (`Pause`): Namensraum der Fälle klären.“
- Die Befunde P.1 bis P.21 aus `korpus/projekt/`, die das Paket braucht: P.3 „nur das Wurzelmodul hat einen Koerper auf oberster Ebene (die implizite Island main). Alle anderen Module duerfen nur definieren. Sonst gaebe es mehrere main.“; P.5 „Liegen sie bei der Szene, heissen sie malen.wobble und sturm.wobble: Namen mit Modul.“; P.6 „Ein Control, das nur eine Szene intern braucht, soll im Pult nicht auftauchen und von aussen nicht setzbar sein (:private).“; P.7 (oben); P.13 „Regel-Kandidat: ein Modul mit Island darf nur vom Wurzelmodul und von Szenen benutzt werden.“; P.15 „Ohne Sichtbarkeit ist jeder Operator eines Moduls oeffentlich und taucht in der Suche des Editors und im Vorschlag des LLM auf. (defop- …) oder :private.“; P.19 „(Send world cmd (Clear)) nennt die Island world, die dieses Modul nicht benutzt (kein use abend.welt). Verweise in Aktionen muessen genauso aufgeloest werden wie im Code.“
- A2.2 in `korpus/aenderungen/aufgaben.md`: „`(use korpus.audio)` bringt die Island `ohr` und das Gerät `line-in` mit. Ein `use` hat also Wirkung nach außen (K11).“
- `nf-abschluss.md` 4 Punkt 4: „Dass ein Operator nur lesen kann, was in seinem Modul sichtbar ist (`use`, wie in A2), ist ein Vorschlag an NH.“
- Spezifikation v0.2 (`spec-v0.2.md`), vom Korpus in der Schreibweise abgelöst (W10): `use` im Kopf des Moduls mit `:only` und `:as`, „Privat ist Standard, `:pub` exportiert. Referenzen zwischen Dateien über Namen (`br/soft-brush`).“ `abgleich.md` 2.3 hält fest, dass der Korpus anders schreibt: „Privat ist Standard, `:pub` exportiert“ gegen „alles öffentlich, `defop-` 1×“.

## Die Module der Beispiele

Die Beispiele unter den Karten benutzen diese Module. Ein Programm ist das Wurzelmodul in der Tabelle, darunter jedes Modul, das es nennt, getrennt durch `;; ---` (T1). Gezählt wird eine Form je Zeile.

```fuga
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
;; ---
(module stat)
(defop sum [(xs (List Int))] -> Int 0)
;; ---
(module mitte)
(use stat)
(defop drei [] -> Int (sum [1 1 1]))
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
;; ---
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
;; ---
(module deko)
(defop hell [] -> Float 0.5)
(* (hell) 2.0)
```

`(glow 1.0)` aus `fx` ergibt 5.0, aus `licht` 1.5. `sum` aus `stat` gibt immer 0, das eingebaute `sum` aus kern 1.3 summiert. `(port zaehl n)` ergibt im Wurzelmodul Tick für Tick 0, 1, 1, 1. Wo ein Wert in Ticks steht, sind es die Ticks 1, 2, 3, 4; bei gleichem Wert in jedem Tick steht er einmal.

## Die Fragen mit Karte

### F1 Hat jedes Modul seine eigenen Namen? (Karte 1)

**Die Frage.** Definieren zwei Module denselben Namen, ist das ein Fehler, oder hat jedes Modul seinen eigenen? Und wo gilt ein Name, den ein Modul definiert: in seinem Modul, in jedem Modul, das es benutzt, oder im ganzen Programm? [[ADR-0040]] hat für den Namen eines `defop` „im ganzen Programm“ gesagt (Satz 3, 4 und 7), als ein Programm noch eine Datei war, und das Andere an NH gegeben: „Was andere Module sehen, bleibt beim dritten bei NH.“ Für Records, Enums, Fälle und Interfaces sagt REC-14 im Zweig von 191 dasselbe „im ganzen Programm“, und für Methoden gilt nach IFACE-10, was für einen `defop` gilt.

**Antworten.**

- **A: Jedes Modul hat seine eigenen Namen.** Der Name eines `defop`, eines Records, eines Enums, eines Falls, eines Interfaces und einer Methode gilt in seinem Modul, dort auch vor seiner Definition, und in jedem Modul, in das `use` ihn bringt (wie, sagt F2). „Im ganzen Programm“ in [[DEFOP-07]], [[DEFOP-08]], [[DEFOP-11]] und REC-14 heißt dann: in diesen Modulen. Zwei Module dürfen denselben Namen definieren; `E-NAME-02` gilt für zwei Definitionen in einem Modul. Islands und Deklarationen nimmt F3 aus.
- **B: Ein Namensraum für das ganze Programm.** Die Sätze gelten wörtlich: Jeder Name gilt in allen Modulen des Programms, zwei Module mit demselben Namen sind `E-NAME-02`, und ein `defop`, der wie ein Name der Bibliothek oder aus kern 1.3 heißt, verdeckt ihn in jedem Modul. `use` holt dann nur Module ins Programm; welche Namen ein Modul sieht, entscheidet es nicht.

**Empfehlung A.** Mit B hängt, was ein Name in einem Modul meint, an jedem anderen Modul des Programms, auch an einem, das man nie geöffnet hat. Das ist genau der Fall, den [[ADR-0040]] unter B von F3 schon im Korpus fand: „27-bloom definiert einen eigenen `bloom`, den 02-partikel aus der Bibliothek ruft. Unter B und C ist 27 richtig; kern 10.4 schickt die gleichen Namen mit zwei Bedeutungen an NH, NI und NM.“ Unter B würde jedes Programm, das 27 und 02 zusammen benutzt, in 02 einen anderen `bloom` rufen, ohne dass sich in 02 etwas ändert. Ebenso SZ-07: Es benutzt `szenario.live` (SZ-06), das in Fassung B einen eigenen `smooth` definiert („Änderung 2: ein eigenes smooth, gedacht für etwas anderes“), und ruft selbst in Zeile 56 `(smooth licht 0.05)` aus der Bibliothek; unter B ruft es den aus SZ-06. In VL (vvvv gamma) gilt dasselbe wie unter A: „Each document can only see the nodes that can be found in the list of its dependecies“, und zwei Dokumente, die einander nicht nennen, dürfen gleiche Namen tragen. A ändert keinen versiegelten Text. Es verengt aber die Lesart von „im ganzen Programm“ in vier Sätzen, von denen zwei aus entschiedenen Sätzen stammen ([[DEFOP-07]], [[DEFOP-08]] aus [[ADR-0040]]) und zwei entschieden sind (REC-14, IFACE-10 über [[DEFOP-07]]); deshalb ist es eine Karte.

**Beispiele.** Die Werte gelten unter A in jedem Tick; unter B steht der Befund nach [[DEFOP-11]] oder REC-14.

| Wurzelmodul | A | B |
| --- | --- | --- |
| `(module show)` `(use fx)` `(defop helfer [(x Float)] -> Float (+ x 1.0))` `(glow 1.0)` | 5.0: `glow` aus `fx` ruft `helfer` aus `fx` | `E-NAME-02`: zwei `defop` namens `helfer` |
| `(module show)` `(use fx)` `(defop helfer [(x Float)] -> Float (+ x 1.0))` `(helfer 1.0)` | 2.0: der eigene `helfer` (F2) | `E-NAME-02` |
| `(module show)` `(use mitte)` `(+ (sum [1 2 3]) (drei))` | 6: `show` sieht das eingebaute `sum`; nur `mitte` sieht das aus `stat`, und `(drei)` ist 0 | 0: Der `sum` aus `stat` meint nach [[DEFOP-08]] im ganzen Programm den `defop` |
| zwei Module `a` und `b`, jedes mit `(defrecord P …)`, verschieden aufgebaut; `show` benutzt beide und ruft nur ihre Operatoren | rechnet; `P` meint in `a` und in `b` je das eigene | `E-NAME-02` nach REC-14 |
| SZ-07 mit `szenario.live` in Fassung B | `smooth` in Zeile 56 meint, was F2 sagt; der `smooth` aus SZ-06 gilt in SZ-06 | `smooth` in SZ-07 Zeile 56 meint den aus SZ-06 |

Die Zeile mit `P`: In `a` steht `(defrecord P (x Float))` und `(defop fa [] -> Float (let [p (P :x 0.5)] p.x))`, in `b` `(defrecord P (x Float) (y Float))` und `(defop fb [] -> Float (let [p (P :x 0.25 :y 1.0)] p.y))`; `show` rechnet `(+ (fa) (fb))`. Unter A ergibt das 1.5.

**Gegenposition.** B ist einfacher zu erklären und zu bauen: ein Name, eine Bedeutung, wie heute in einer Datei. Wer ein Programm liest, muss unter B nie fragen, aus welchem Modul ein Name kommt. Die Fälle, in denen A hilft, sind unter B Fehler, die der Prüfer meldet (zwei `defop` gleichen Namens), bis auf einen: dass ein eigener `defop` einen Namen der Bibliothek verdeckt. Den meldet B nicht, und deshalb empfehle ich A.

**Folgen unter A, die du nicht einzeln entscheidest.**

- Die Stelle nach ND N8 nennt den Operator beim Namen. Tragen zwei Module denselben Namen, braucht das Segment „Operator“ auch das Modul. N8 lässt die Schreibweise offen („Die endgültige Zeichenfolge legt Stufe 0 am Testkorpus aus Fassungspaaren fest.“); ein neues Segment kommt nicht dazu. Was es für einen Swap heißt, wenn ein `defop` von einem Modul in ein anderes wandert, gehört zum Paket Speichern und Laden.
- Für Methoden gilt es durch IFACE-10 von selbst; IFACE-13 („Ein `defop` und eine Methode desselben Namens sind `E-NAME-02`.“) gilt in einem Modul.
- [[DEFOP-09]] (eine Bindung verdeckt einen `defop`) und [[DEFOP-13]] gelten unverändert; sie sprechen von dem Namen, den das Modul sieht.

**Neue Sätze.** N1 bis N3 im Abschnitt „Wortlaut“.

### F2 Was bringt `(use m)`, und was gilt bei zwei gleichen Namen? (Karte 2)

**Die Frage.** Nur unter F1 A. Holt `(use fx)` die Namen von `fx` ohne Vorsatz herein, sodass `(glow 1.0)` geht, oder nur mit Vorsatz, `fx/glow`? Was gilt, wenn zwei benutzte Module denselben Namen bringen, wenn das Modul ihn selbst definiert, und wenn er wie ein eingebauter Name aus kern 1.3 heißt? kern 2 Nr. 7 und W10 nennen `:only` und `:as` und geben sie an NH.

**Antworten.**

- **A: ohne Vorsatz; gleiche Namen erst beim Gebrauch ein Fehler.** `(use m)` bringt jeden öffentlichen Namen von `m` ohne Vorsatz; `(use m :only [a b])` nur `a` und `b`; `(use m :as x)` jeden als `x/name` und keinen ohne Vorsatz. Eine eigene Definition verdeckt im ganzen Modul einen Namen, den `use` bringt, wie [[DEFOP-08]] es für einen Namen der Bibliothek sagt. Ein Name, den `use` bringt, verdeckt einen gleichen Namen aus kern 1.3. Bringen zwei `use` denselben Namen ohne Vorsatz, ist jeder Gebrauch dieses Namens ohne Vorsatz `E-NAME-06`, an der Stelle des Gebrauchs. Ein Name, den ein Modul des Programms trägt, den dieses Modul aber nicht sieht, ist `E-NAME-07`, mit dem `use` als Vorschlag.
- **B: Namen aus dem Projekt nur mit Vorsatz.** Ein Modul des Projekts bringt seine Namen nur als `x/name`; `x` ist das `:as` oder sonst der letzte Teil des Modulnamens (`fx/glow`, `pinsel/zeichne-striche`). Die Bibliothek bringt ihre Namen ohne Vorsatz. Zwei gleiche Namen können nicht zusammenstoßen.
- **C: wie A, aber der Fehler steht am `use`.** Bringen zwei `use` denselben Namen ohne Vorsatz, ist das zweite `use` `E-NAME-06`, auch wenn das Modul den Namen nie gebraucht, außer es definiert ihn selbst.

**Empfehlung A.** Der Korpus ruft Namen aus anderen Modulen durchweg ohne Vorsatz: `show.fuga` ruft `(malen)`, `(sturm)` und `(finale)` aus drei Modulen, `malen.fuga` ruft `zeichne-striche` aus `abend.lib.pinsel`, 07-szenen `(partikel-szene)`; kein `use` im Korpus hat `:only` oder `:as`. B verlangt an jeder dieser Stellen einen Vorsatz und braucht für die Bibliothek eine Ausnahme. Zwischen A und C entscheidet, ob ein Zusammenstoß, den niemand benutzt, ein Fehler ist: Unter C macht eine neue Fassung der Bibliothek, die einen Namen dazubekommt, jedes Modul falsch, das sie und ein Modul mit diesem Namen benutzt, auch wo der Name nie vorkommt. Unter A trifft es nur, wer den Namen ohne Vorsatz schreibt, und die Meldung sagt, welche zwei Module ihn bringen. So hält es auch Haskell 2010 (5.5.2: ein Name, der aus zwei Modulen kommt, ist erst beim Gebrauch mehrdeutig), und die Anleitung „How to ns“ für Clojure rät, Namen anderer Namensräume mit einem Kürzel zu schreiben statt sie alle hereinzuholen; das erlaubt A mit `:as`, ohne es zu verlangen. Dass ein Name aus `use` einen Namen aus kern 1.3 verdeckt, ist die Lesart von [[DEFOP-08]]: Ein `defop`, der wie ein Name aus kern 1.3 heißt, „meint dieser Name im ganzen Programm“; mit F1 A heißt das in seinem Modul und dort, wohin `use` ihn bringt. Die Bibliothek kommt nach P1 selbst über `use`; ein Name aus einem Modul des Projekts, der einen der Bibliothek trifft, ist deshalb ein Zusammenstoß zweier `use` und `E-NAME-06`, kein stilles Verdecken.

**Beispiele.** Die Module stehen oben; `E-NAME-07` nennt das `use`, das fehlt, unter B den Vorsatz.

| Wurzelmodul | A | B | C |
| --- | --- | --- | --- |
| `(module show)` `(use fx)` `(glow 1.0)` | 5.0 | `E-NAME-07` in Zeile 3; `(fx/glow 1.0)` ergibt 5.0 | 5.0 |
| `(module show)` `(use fx licht)` `(glow 1.0)` | `E-NAME-06` in Zeile 3: `glow` kommt aus `fx` und aus `licht` | `E-NAME-07` in Zeile 3 | `E-NAME-06` in Zeile 2 |
| `(module show)` `(use fx licht)` `(helfer 1.0)` | 10.0 | `E-NAME-07` in Zeile 3 | `E-NAME-06` in Zeile 2, obwohl `glow` nie vorkommt |
| `(module show)` `(use fx)` `(use licht :as l)` `(+ (glow 1.0) (l/glow 1.0))` | 6.5 | `E-NAME-07` in Zeile 4, für `glow` | 6.5 |
| `(module show)` `(use fx licht)` `(defop glow [(x Float)] -> Float x)` `(glow 1.0)` | 1.0: der eigene `glow` | 1.0 | 1.0 |
| `(module show)` `(use fx :only [glow])` `(helfer 1.0)` | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 |
| `(module show)` `(use stat)` `(sum [1 2 3])` | 0: `sum` aus `stat` verdeckt den eingebauten | 6; `(stat/sum [1 2 3])` ergibt 0 | 0 |
| SZ-07 mit SZ-06 in Fassung B, `(smooth licht 0.05)` in Zeile 56 | `E-NAME-06` in Zeile 56, wenn `smooth` aus einem Modul der Bibliothek kommt, das SZ-07 benutzt (welches, sagt NM) | `smooth` der Bibliothek | `E-NAME-06` am `use` in Zeile 3 |

**Gegenposition.** B macht jeden Namen eindeutig, ohne dass der Prüfer je über einen Zusammenstoß urteilen muss, und ein Leser sieht an jedem Aufruf, woher er kommt. Das hat Gewicht für die Suche im Editor und für ein Sprachmodell, das Code vorschlägt (P.15). Der Preis ist jede Zeile des Korpus, die heute einen Namen aus einem anderen Modul ruft. C meldet früh, aber auch, was nie stört.

**Folgen unter A, die du nicht einzeln entscheidest.**

- [[LET-08]], [[DEFOP-09]] und [[DEFOP-13]] gelten für einen Namen aus `use` wie für jeden Namen ohne Bindung: Ein `let` oder ein Parameter verdeckt ihn.
- Ein Name aus `use` verdeckt einen Kopf einer Umschreibung nicht anders als [[LET-11]] es für Bindungen sagt; Satz 8 von [[ADR-0040]] bleibt: „Ein Name, den eine Umschreibung einsetzt, meint immer den Operator des Kerns oder der Bibliothek, auch wo das Programm denselben Namen bindet oder definiert.“
- `E-NAME-06` und `E-NAME-07` sind neue Codes.

**Neue Sätze.** N4 bis N8.

### F3 Gelten Namen von Islands und Deklarationen je Modul? (Karte 3)

**Die Frage.** Eine Island (`defisland`) und eine Deklaration (`Control`, `Camera`, `OscOut`, `Cues` …) haben einen Namen, den andere lesen: `(port world strokes)`, `(control wobble)`, `:from huion`, ein `send` an `qlab`. Sieht ein Modul diese Namen nur über `use`, wie die Namen aus F1? Und dürfen zwei Module eine Island oder eine Deklaration gleichen Namens haben?

**Antworten.**

- **A: sichtbar über `use`, eindeutig im Programm.** Ein Modul sieht eine Island oder Deklaration, wenn es sie selbst hat oder ein Modul benutzt, das sie hat; F2 gilt für sie wie für jeden Namen. Zwei Islands, zwei Deklarationen oder eine Island und eine Deklaration desselben Namens sind `E-NAME-02`, auch in verschiedenen Modulen.
- **B: je Modul, wie ein `defop`.** Zwei Module dürfen beide eine Island `klang` oder ein Control `wobble` haben; jedes meint das eigene, andere Module schreiben `x/wobble`. Die Ordnung der Islands, die Stelle und das Journal brauchen dann das Modul im Namen.
- **C: im ganzen Programm sichtbar, ohne `use`, und eindeutig.** Wie A, aber jedes Modul sieht jede Island und jede Deklaration des Programms.

**Empfehlung A.** B widerspricht entschiedenen Sätzen aus dem Paket Islands: ISLAND-25 ordnet Islands „nach ihrem Namen“, und das ist nur eine Ordnung, wenn kein Name zweimal vorkommt; ISLAND-16 meldet zwei Islands desselben Namens. Die Stelle nach ND N8 beginnt mit dem Segment „Island“ ohne Modul. Unter A bleiben alle drei, wie sie sind, und ein Journal, ein Pult oder ein `Stored` nennt eine Island oder ein Control ohne Modul. Zwischen A und C entscheidet der Vorschlag aus `nf-abschluss.md` 4 Punkt 4: „Dass ein Operator nur lesen kann, was in seinem Modul sichtbar ist (`use`, wie in A2), ist ein Vorschlag an NH.“ A nimmt ihn an. Dann sieht man an den `use` eines Moduls, welche Islands und Controls es lesen kann, und P.19 bekommt die Antwort, die es selbst fordert: „Verweise in Aktionen muessen genauso aufgeloest werden wie im Code.“ Die eine Stelle im Korpus, die das trifft, ist `projekt/pult.fuga`, und sie braucht ein `(use abend.welt)`; sie braucht es auch unter C, für den Fall `Clear` (F1). Was A kostet, zeigt P.5: zwei Szenen können nicht je ein eigenes Control `wobble` haben; sie heißen dann `malen-wobble` und `sturm-wobble`.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(module show)` `(use takt)` `(port zaehl n)` | 0, 1, 1, 1 | 0, 1, 1, 1 | 0, 1, 1, 1 |
| `(module show)` `(use anzeige)` `(port zaehl n)`; `anzeige` benutzt `takt` | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | 0, 1, 1, 1 |
| `(module show)` `(use anzeige)` `(stand)` | 0, 1, 1, 1: `anzeige` sieht `zaehl` | ebenso | ebenso |
| `(module show)` `(use takt)` `(defisland zaehl :tick 60 :out [(n Int :init 5)] (send 2 -> n))` `(port zaehl n)` | `E-NAME-02` in Zeile 3 und an der Island in `takt` | 5, 2, 2, 2: die eigene Island; beide laufen | `E-NAME-02` wie A |
| SZ-07 benutzt `szenario.rueckkopplung` (SZ-04); beide haben `(Camera kamera :device 0)` | `E-NAME-02` in SZ-07 Zeile 9 und SZ-04 Zeile 4 | zwei Kameras am Gerät 0; `kamera` meint in SZ-07 die eigene | `E-NAME-02` wie A |
| `projekt/pult.fuga` Zeile 13: `(Send world cmd (Clear))`, ohne `use abend.welt` | `E-NAME-07` in Zeile 13, für `world` und für `Clear` | ebenso | `E-NAME-07` in Zeile 13, nur für `Clear` |
| ein `(Control wobble …)` in `abend.szenen.malen` und eines in `abend.szenen.sturm` (P.5) | `E-NAME-02` an beiden | zwei Controls; das Pult schreibt `m/wobble` und `s/wobble` | `E-NAME-02` an beiden |

In der vierten Zeile steht der Befund unter A an beiden Islands, weil zwischen zwei Modulen keine die zweite ist; in einem Modul steht er an der zweiten, wie ISLAND-16 und [[DEFOP-11]] es halten.

**Gegenposition.** P.5 sagt selbst, wofür B gut wäre: Szenen, die ihre Controls mitbringen, ohne sich um die Namen anderer Szenen zu kümmern, wie Module mit eigenen `defop`. Unter A muss, wer zwei fertige Module zusammen benutzt, sie umbenennen, wenn beide ein Control `tempo` haben. C wäre am nächsten an P.5s „globale Variablen der Show“ und braucht für Controls kein `use`, verliert aber, was der Vorschlag aus NF will: am Kopf eines Moduls zu sehen, was es liest.

**Folgen unter A.** A2.2 gilt: Ein `use` bringt Islands und Geräte ins Programm, und jede gibt es nach P3 einmal. Der Kasten `sources` aus 165 nennt „Islands anderer Module“ und „ein Ziel, das von `use` kommen kann“; was ein Programm von einer Island eines anderen Moduls liest, rechnet das Modell nach dem Bau wie das einer eigenen, und an Deklarationen hält es weiter an (NG).

**Neue Sätze.** N9 und N10.

### F4 Was tun Ausdrücke auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist? (Karte 4)

**Die Frage.** [[TICK-01]] sagt, die Ausdrücke auf oberster Ebene des Wurzelmoduls bilden `main`. Von den anderen Modulen sagt kein entschiedener Text etwas. Neun Programme des Korpus benutzen ein Modul, das selbst Ausdrücke auf oberster Ebene hat: 07-szenen und 11-zwei-rechner benutzen `korpus.partikel` (02-partikel, Zeile 14), 07-szenen und 37-last `korpus.raymarch` (05, Zeile 38), 10-video, 21-ablauf und 30-playbacks `korpus.licht` (09, Zeile 34), 21-ablauf auch `korpus.audio` (04, Zeile 24), 28-ledraum `korpus.szene3d` (25, Zeile 18), 35-speichern und 38-ausfall `kopffarben.painting` (01-julia, Zeile 52). Ebenso SZ-07, das die Szenarien SZ-01, SZ-03, SZ-04 und SZ-06 benutzt; jedes endet mit einem `output`. Das Projekt in `korpus/projekt/` hält sich an P.3: Nur `show.fuga` hat Ausdrücke auf oberster Ebene.

**Antworten.**

- **A: ein Fehler.** Auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist, stehen nur Definitionen und Deklarationen; jeden anderen Ausdruck dort meldet der Prüfer mit `E-MODUL-03`. Dasselbe Modul als Wurzelmodul eines eigenen Programms ist richtig.
- **B: erlaubt, aber nicht gerechnet.** Die Ausdrücke laufen nur, wenn das Modul das Wurzelmodul ist; als benutztes Modul gibt es einen Hinweis und rechnet sie nicht.
- **C: sie gehören auch zu `main`.** Jedes Modul im Programm trägt seine Ausdrücke zu `main` bei.

**Empfehlung A.** So sagen es K11 („Regel: wiederverwendbar ist nur, was `defop` ist; `output` steht nur im Wurzel-Patch.“) und P.3 („Alle anderen Module duerfen nur definieren. Sonst gaebe es mehrere main.“), und so ist das Projekt geschrieben. C widerspricht P.3, und welcher Ausdruck zuletzt steht und damit der Wert von `main` ist (kern 2 Nr. 12), hinge an einer Reihenfolge der Module, die kein Text kennt. B ist bequem: Eine Datei wie SZ-03 liefe für sich und gäbe zugleich Operatoren an SZ-07. Aber unter B steht in einer Datei Code, der nicht läuft, je nachdem, wer sie benutzt; der Kern sagt „Die Datei ist die Wahrheit“ (kern 2 Nr. 10), und unter A sagt der Prüfer an der Stelle, was nicht läuft. Weil der entschiedene Satz nur vom Wurzelmodul spricht und A neun Programme des Korpus und SZ-07 falsch macht, ist es ein Zweifel und bekommt eine Karte.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(module show)` `(use deko)` `(hell)`, darunter `deko` in den Zeilen 5 bis 7 | `E-MODUL-03` in Zeile 7, an `(* (hell) 2.0)` | 0.5, mit einem Hinweis in Zeile 7 | nicht bestimmt: `main` hätte Ausdrücke aus zwei Modulen, und kein Text sagt, welcher zuletzt steht |
| `deko` allein, als Wurzelmodul | 1.0 | 1.0 | 1.0 |
| 07-szenen (`(use korpus.partikel korpus.raymarch)`) | `E-MODUL-03` in 02-partikel Zeile 14 und in 05-raymarch Zeile 38 | zwei Hinweise; `(partikel-szene)` und `(raymarch-szene)` gibt es in keinem Modul | drei Ausdrücke in `main`, Reihenfolge offen |
| SZ-07 | `E-MODUL-03` in SZ-01, SZ-03, SZ-04 und SZ-06, je am ersten Ausdruck auf oberster Ebene | vier Hinweise; die Akte `glut-akt`, `malen-akt` und `ringe-akt` gibt es noch nicht („auf keiner Seite ausgeschrieben“) | fünf `main`-Körper in einem |
| `korpus/projekt/` mit `show.fuga` als Wurzel | kein Befund aus F4 | ebenso | ebenso |

**Gegenposition.** Unter A braucht jedes Szenario, das SZ-07 benutzen soll, zwei Dateien: ein Modul mit dem Akt als `defop` und ein Wurzelmodul, das ihn zeigt. Für das Live-Coding ist B näher an dem, was man tut: eine Szene für sich bauen und sie später in die Show holen, ohne die Datei zu teilen. Der Hinweis unter B sagte dann, dass ihr `main` in der Show nicht läuft.

**Folgen unter A.** Die neun Programme des Korpus bekommen den Befund unter `expects` ([[ADR-0037]]), wie das Paket Islands es mit `E-PORT-02` an sieben Programmen getan hat; der Text des Korpus ändert sich nicht. SZ-07 meldet den Befund, bis das Paket der Szenarien die Akte als Operatoren schreibt; das betrifft den Thread, der die Szenarien durch das Modell führt.

**Neuer Satz.** N11.

### F5 Wie behält ein Modul einen Namen für sich? (Karte 5)

**Die Frage.** P.15: „Ohne Sichtbarkeit ist jeder Operator eines Moduls oeffentlich und taucht in der Suche des Editors und im Vorschlag des LLM auf. (defop- …) oder :private.“ `projekt/lib/fx.fuga` schreibt `(defop- weich-kante [(x Float)] -> Float (smoothstep 0.0 0.1 x))`, das einzige `defop-` im Korpus. kern 10.3 nennt NH „Sichtbarkeit (`defop-`)“, und W6 gibt `defop-` an NH. Spezifikation v0.2 hatte es andersherum: „Privat ist Standard, `:pub` exportiert.“

**Antworten.**

- **A: öffentlich ist Standard; `:private` als Angabe.** Eine Definition mit `:private` sieht nur ihr eigenes Modul. Beim `defop` steht `:private` unter den Angaben hinter dem Typ des Ergebnisses, wie `:pure` ([[DEFOP-21]] kennt dann vier Angaben); bei `defrecord`, `defenum`, `definterface` und `defisland` direkt hinter dem Namen. Ein Name, den ein anderes Modul so nicht sieht, ist dort `E-NAME-07`.
- **B: `defop-`.** Ein eigener Kopf, nur für `defop`, wie im Korpus und in Clojure (`defn-`). Für Records, Enums und Islands gäbe es nichts oder weitere Köpfe (`defrecord-` …).
- **C: privat ist Standard, `:pub` macht öffentlich.** Wie v0.2.
- **D: keine Sichtbarkeit.** Alles ist öffentlich.

**Empfehlung A.** Eine Angabe passt in die Schreibweise, die es schon gibt: Angaben stehen zwischen dem Typ des Ergebnisses und dem Körper ([[DEFOP-21]]), und `:private` gilt so für jede Definition, nicht nur für `defop`. `defop-` wäre ein neuer Kopf, also eine achtzehnte Kernform oder eine Umschreibung, und [[DEFOP-12]] („Der Name eines `defop` beginnt mit einem Kleinbuchstaben und nicht mit `def`“) und [[LET-10]] müssten ihn mitzählen. P.6 schlägt für Controls dasselbe Wort vor. C dreht um, was der Korpus schreibt: Jeder `defop`, den ein anderes Modul ruft, bräuchte `:pub`, in `korpus/projekt/` jeder Operator außer `weich-kante`. Weil kern 10.3 `defop-` in der Klammer nennt und A ein anderes Mittel wählt, ist es ein Zweifel und bekommt eine Karte.

**Beispiele.** `fx` hier mit `(defop helfer [(x Float)] -> Float :private (* x 10.0))`; unter B mit `defop-`, unter C trägt `glow` die Angabe `:pub`, unter D steht nichts.

| Wurzelmodul | A | B | C | D |
| --- | --- | --- | --- | --- |
| `(module show)` `(use fx)` `(glow 1.0)` | 5.0: `glow` ruft `helfer` in seinem eigenen Modul | 5.0 | 5.0 | 5.0 |
| `(module show)` `(use fx)` `(helfer 1.0)` | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | 10.0 |
| `(module show)` `(use fx :only [helfer])` | `E-NAME-07` in Zeile 2 | `E-NAME-07` in Zeile 2 | `E-NAME-07` in Zeile 2 | kein Befund |
| `(defop helfer [(x Float)] -> Float :private :private (* x 10.0))` | `E-FORM-03`: eine Angabe zweimal ([[DEFOP-21]]) | `E-FORM-03`: `:private` ist keine Angabe | `E-FORM-03` | `E-FORM-03` |
| `projekt/lib/fx.fuga` Zeile 9, `(defop- weich-kante …)` | wird `(defop weich-kante [(x Float)] -> Float :private (smoothstep 0.0 0.1 x))` | bleibt | bleibt ohne Angabe; `nachleuchten` in Zeile 4 bekommt `:pub` | `defop-` ist kein Kopf; wird `defop` |

**Gegenposition.** `defop-` steht im Korpus und in kern 10.3, ist kürzer und fällt beim Lesen am Kopf auf. C ist die sichere Seite: Was ein Modul nach außen gibt, steht ausdrücklich da, und ein Sprachmodell sieht nur, was gemeint ist (P.15).

**Folgen unter A.** Ein öffentlicher `defop` darf in seiner Signatur einen privaten Typ tragen; ein anderes Modul kann den Wert weitergeben, den Namen des Typs aber nicht schreiben. Für Deklarationen sagt A nichts: Was `:private` an einem `Control` heißt (P.6: nicht im Pult, nicht von außen setzbar), gehört zu NK, das die Angaben der Deklarationen festlegt.

**Neue Sätze.** N12 und N13.

### F6 Wohin sendet `main`, wenn das Ziel keine Deklaration ist? (Karte 6)

**Die Frage.** Im Körper einer Island ist ein Ziel ein eigener Ausgang, eine Deklaration, `show` oder `system` (PORT-13), und jedes andere `E-PORT-04` (PORT-15). `main` hat keinen Kopf und damit keinen deklarierten Ausgang. Was ist `(send 1 -> p)` auf oberster Ebene, wenn `p` keine Deklaration ist? kern 10.3 gibt das NH: „`main` und implizite Ports (K11, K12, P.3)“. 23 Beispiele auf `main` halten daran am Kasten `main-ports`, im Zweig von 165 sind es 24, darunter Beispiele von [[EFFECT-03]], [[EFFECT-05]], [[EFFECT-08]], [[EFFECT-14]], [[TICK-06]] und [[LET-12]] bis [[LET-14]]; ihre Texte sagen „sendet in jedem Tick 1 an `p`“, und [[LET-14]] schreibt dazu: „Ob `main` einen Port `p` hat, …“.

**Antworten.**

- **A: ein Ausgang von `main`.** Auf oberster Ebene ist ein Ziel, das keine Deklaration ist und nicht `show` oder `system`, ein Ausgang der Island `main`. Er hat den Typ, den seine `send` liefern; eine andere Island liest ihn mit `:from main`, mit `:init` am Leser.
- **B: `E-PORT-04`, wie im Körper einer Island.** `main` sendet nur an Deklarationen, `show` und `system`.
- **C: offen lassen.** Der Kasten `main-ports` bleibt.

**Empfehlung A.** K12 sagt es für die Eingänge: „Implizite Island braucht implizite Ports: `(port world strokes)` legt den Eingang an.“ A sagt dasselbe für die Ausgänge. Die entschiedene Karte zu F2 von [[ADR-0041]] sagt von `(when neu (for-each [x xs] (send x -> p)))` „geht“, und das Beispiel dort spricht von „einem Port `p`“; unter A stimmt beides auf oberster Ebene wörtlich, und die 23 Beispiele rechnen, wie ihre Texte es sagen. Unter B würden sie `E-PORT-04` und müssten in eine Island umziehen. Im Korpus sendet `main` nirgends an ein solches Ziel, und keine Island liest `:from main`; der Korpus entscheidet also nicht. Weil B die Regel der Islands wörtlich auf `main` überträgt und damit genauso gut begründet ist, ist es ein Zweifel.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(send 1 -> p)` | in jedem Tick die Nachricht 1 an den Ausgang `p` von `main`; Wert `()` | `E-PORT-04` in Zeile 1 | nicht bestimmt (`main-ports`) |
| `(let [an false]` / `(if an (send 1 -> p) (nothing)))`, aus [[EFFECT-03]] | keine Nachricht; Wert `()` | `E-PORT-04` in Zeile 2: Ein Ziel prüft der Prüfer, bevor gerechnet wird | nicht bestimmt |
| `(let [_ (send 1 -> p)] (send 2 -> p) (warne "x"))`, aus [[ADR-0041]] | 1, dann 2 an `p`, dann die Warnung | `E-PORT-04` an beiden `send` | nicht bestimmt |
| `(OscOut qlab :address "10.0.0.5" :port 53000)` und `(send 1.0 -> qlb)`, vertippt | ein Ausgang `qlb` von `main`, den niemand liest | `E-PORT-04` in Zeile 2 | nicht bestimmt |
| `(send 1 -> p)` und `(send 1.5 -> p)` | ein Fehler des Typs, wie bei zwei verschiedenen Typen an einem Ausgang einer Island | `E-PORT-04` an beiden | nicht bestimmt |

**Gegenposition.** Unter A wird ein Tippfehler im Ziel still zu einem Ausgang, den niemand liest; unter B meldet ihn der Prüfer, wie im Körper jeder Island. Werkzeuge können das unter A auffangen (kern 10.3 unter „Einzeln“, für die Werkzeuge: „`check` kann Controls und Ports nennen, die niemand liest“), aber das ist ein Hinweis, kein Fehler. Und B macht `main` zu einer Island wie jede andere, nur ohne Kopf.

**Neue Sätze.** N14 und N15, in 61-ports.

### T1 Wie schreibt ein Beispiel ein Programm aus mehreren Modulen? (Karte 7)

**Die Frage.** Ein Beispiel der Spezifikation ist heute ein Block ` ```fuga ` mit einem Programm aus einer Datei; seine Kopfzeile nennt Befunde mit Zeile (`finding=E-NAME-02@2`) oder Werte. Die Regeln dieses Pakets brauchen Beispiele aus mehreren Modulen, und der Treiber des Korpus liest jede Datei für sich, auch die fünfzehn Module von `korpus/projekt/`.

**Antworten.**

- **A: ein Block, eine Trennzeile.** Ein Beispiel aus mehreren Modulen steht in einem Block; eine Zeile `;; ---` trennt die Module, das erste ist das Wurzelmodul, und die Zeilen zählen durch den ganzen Block, die Trennzeilen mit. Der Treiber des Korpus liest `korpus/projekt/` als ein Programm mit dem Wurzelmodul, das `fugator.toml` nennt, und findet ein Modul, das ein `use` nennt, unter den Dateien seines Ordners und der Ordner darunter nach dem Namen in seinem `(module …)`.
- **B: ein Block je Modul.** Jeder Block nennt sein Modul in der Kopfzeile (`module=fx`), die Erwartung steht am Block des Wurzelmoduls; Zeilen zählen je Block.
- **C: keine Beispiele aus mehreren Modulen.** Die Regeln zeigen nur, was in einer Datei geht; das Übrige prüft ein Treiber über `korpus/projekt/` und die Szenarien.

**Empfehlung A.** Ein Block bleibt ein Programm, wie heute, und die Kopfzeile bleibt, wie sie ist; Obsidian zeigt die Module untereinander, wie sie oben in „Die Module der Beispiele“ stehen. Eine Zeile `;; ---` ist für Fuga ein Kommentar, also liest ein Werkzeug, das sie nicht kennt, ein falsches, aber kein kaputtes Programm. Unter B hinge an einer Kopfzeile, welche Blöcke zusammengehören. C ließe N1 bis N13 ohne eigene Beispiele, gegen AGENTS.md Regel 9 („Sentence first, then examples, then code.“).

**Beispiel unter A.** Der Block hat 11 Zeilen; ein Befund in `licht` stünde in Zeile 10 oder 11:

```fuga
(module show)
(use fx)
(use licht :as l)
(+ (glow 1.0) (l/glow 1.0))
;; ---
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
;; ---
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

Ergibt 6.5 in jedem Tick.

**Gegenposition.** Mit B sieht jedes Modul aus wie eine eigene Datei, auch in den Zeilen, und ein Befund nennt die Zeile so, wie der Prüfer sie in der Datei melden wird.

**Folge.** T1 ist ein Vorschlag an die Werkzeuge (Bereich `tooling`); er wird ADR-0075 und im Pull Request dieses Pakets eingetragen, wie [[ADR-0062]] im Paket Raster. Ein neuer Prüfschritt bekommt einen Fehler in `model/selftest.py`, den er melden muss (AGENTS.md Regel 18): ein Beispiel, dessen zweites Stück nicht mit `(module …)` beginnt.

## Kleine Fragen ohne Karte

Jede mit Empfehlung, einem Beispiel und den anderen Antworten. Sie gelten unter F1 A und F2 A; mit einer anderen Antwort dort ändert sich, was in der Spalte „hängt an“ steht.

**P1 Was ein Modul ohne `use` sieht.** Empfehlung: die Kernformen, die Köpfe der Umschreibungen (kern 1.2, [[LET-11]]), die Namen aus kern 1.3 und seine eigenen Definitionen und Deklarationen. Einen Namen der Bibliothek bringt erst ein `use` seines Moduls. Welches Modul der Bibliothek welchen Namen hat, sagt NM; bis dahin hält das Modell an einem Namen, den es nicht kennt, am Kasten `library` an, wie heute. Beispiel: `(module show)` `(sum [1 2 3])` ergibt 6, ohne `use`; `(module show)` `(rising false)` ist, sobald NM die Module nennt, `E-NAME-07` mit dem Vorschlag `(use core)`, heute nicht bestimmt. Andere Antworten: Die Bibliothek ist immer sichtbar (dann wäre `(use core)` in allen 82 Dateien des Korpus überflüssig); oder nur `core` ist immer sichtbar. Hängt an F2.

**P2 Ein Programm ohne `(module …)`.** Empfehlung: Es ist ein Wurzelmodul und sieht jeden Namen der Bibliothek. So bleibt jedes Beispiel der Spezifikation, wie es ist, und eine Zeile im Editor oder in `spec.py run` ist ein Programm. Andere Antwort: `E-MODUL-02`; dann müsste jedes der rund 2500 Beispiele mit `(module …)` beginnen.

**P3 Was zum Programm gehört.** Empfehlung: das Wurzelmodul und jedes Modul, das von ihm aus über `use` zu erreichen ist, jedes genau einmal, wie viele Module es auch benutzen (P.7). Ein Modul im Projekt, das niemand benutzt, gehört nicht dazu; seine Islands laufen nicht. Was das Projekt sonst dazunimmt, etwa das Venue (P.2), gehört nicht zu diesem Paket. Beispiel: `show` benutzt `fx` und `licht`, `licht` benutzt `fx`: Das Programm hat drei Module, und ein `defisland` in `fx` gibt es einmal. Andere Antwort: jedes Modul im Projektordner (dann liefe `tests/szenen.fuga` in der Show mit).

**P4 Die Form `module`.** Empfehlung: `(module name)` ist die erste Form eines Moduls und steht dort genau einmal; sonst `E-MODUL-02`. Der Name besteht aus Teilen, die durch Punkte getrennt sind; jeder Teil ist ein Name, der mit einem Kleinbuchstaben beginnt (`abend.szenen.malen`, `korpus.pga-gen`); sonst `E-MODUL-02`. Zwei Module desselben Namens in einem Programm sind `E-NAME-02`. Beispiele: `(use fx)` `(module show)` meldet `E-MODUL-02` in Zeile 2; `(module show)` `(module zwei)` ebenso; `(module Show)` meldet `E-MODUL-02` in Zeile 1. Die beiden Dateien `20a-hotswap` und `20b-hotswap` im Korpus heißen beide `korpus.hotswap`; sie sind zwei Fassungen eines Moduls vor und nach einem Swap und nie im selben Programm. Andere Antwort: Ein Modul ohne `(module …)` heißt wie seine Datei.

**P5 Die Form `use`.** Empfehlung: `module` und `use` stehen nur auf oberster Ebene, sonst `E-FORM-04`, wie ein `defop` ([[DEFOP-06]]). Ein `use` darf überall auf oberster Ebene hinter `(module …)` stehen; die Reihenfolge der `use` bedeutet nichts, wie die der Definitionen ([[DEFOP-07]]). Ein Modul nennt ein anderes in seinen `use` höchstens einmal und sich selbst nie; `:only` und `:as` stehen nur an einem `use` mit genau einem Modul; sonst `E-MODUL-02`. Nennt ein `use` ein Modul, das es nicht gibt, meldet der Prüfer `E-MODUL-01` am `use`. Beispiele: `(module show)` `(use fx licht :as l)` meldet `E-MODUL-02` in Zeile 2; `(module show)` `(use fx)` `(use fx)` meldet `E-MODUL-02` in Zeile 3; `(module show)` `(use show)` meldet `E-MODUL-02` in Zeile 2; `(let [a (use fx)] a)` meldet `E-FORM-04`. Ob ein Modul fehlt oder zur Bibliothek gehört, weiß der Prüfer erst, wenn NM die Module der Bibliothek nennt; bis dahin hält das Modell an einem `use` eines Moduls, das nicht im Programm steht, am neuen Kasten `library-modules` an. `korpus.pga-gen` in 22-pga ist so ein Fall: Die Datei wird nach ihrem Kommentar „erzeugt und eingebunden“ und liegt nicht im Korpus. Andere Antwort: ein doppeltes `use` ist harmlos.

**P6 Namen mit Vorsatz.** Empfehlung: Ein Blatt `x/name` mit Zeichen vor und hinter dem `/` ist ein Name mit Vorsatz; er meint `name` aus dem Modul, das `:as x` in diesem Modul nennt. Steht kein `:as x` im Modul oder hat das Modul keinen öffentlichen Namen `name`, ist es `E-NAME-07`. Einen Namen mit Vorsatz bindet kein `let`, kein Parameter und keine Definition; sonst `E-NAME-04`. `/` allein bleibt die Division. Beispiele: `(module show)` `(use fx :as f)` `(f/glow 1.0)` ergibt 5.0; `(module show)` `(use fx)` `(fx/glow 1.0)` meldet `E-NAME-07` in Zeile 3; `(let [l/glow 1.5] l/glow)` meldet `E-NAME-04` in Zeile 1, heute ergibt es 1.5 (kein Beispiel der Spezifikation schreibt einen solchen Namen). Andere Antwort: der Name des Moduls als Vorsatz, `abend.lib.fx/glow`; der Punkt darin macht nach [[READ-09]] einen Feldpfad daraus, und `malen.wobble` aus P.5 wäre ein Feld von `malen`.

**P7 Module im Kreis.** Empfehlung: Zwei Module dürfen einander benutzen, auch über weitere. Da nach F4 nur das Wurzelmodul Ausdrücke hat und der Name eines `defop` auch vor seiner Definition gilt, ändert ein Kreis keinen Wert; ruft ein `defop` über den Kreis sich selbst, ist das Rekursion nach kern 3 Nr. 6, wie unter [[DEFOP-07]]. Beispiel: `a` benutzt `b` und definiert `(defop f [] -> Float (+ (g) 1.0))`, `b` benutzt `a` und definiert `(defop g [] -> Float 2.0)`; `(f)` im Wurzelmodul `a` ergibt 3.0. Andere Antwort: `E-MODUL-02` an einem `use`, das einen Kreis schließt.

**P8 `use` reicht nichts weiter.** Empfehlung: `use` bringt nur Namen, die das benutzte Modul selbst definiert oder deklariert, nicht die, die es selbst mit `use` holt. Beispiel: `(module show)` `(use mitte)` `(sum [1 2 3])` ergibt 6, weil `mitte` den `sum` aus `stat` nicht weiterreicht. Andere Antwort: alles weiterreichen (dann hinge, was `show` sieht, an jedem `use` jedes Moduls darunter), oder ein Weiterreichen auf Wunsch (eine Angabe, die heute niemand braucht).

**P9 `instance` und `derive`.** Empfehlung: Sie gelten im ganzen Programm, auch in Modulen, die ihr Modul nicht benutzen. Das sagt IFACE-05 schon („Steht `(instance Lerp Float …)` zweimal im Programm, … ist die zweite ein Fehler“, `E-TYP-14`), und eine Methode wählt ihre Instanz nach dem Typ. Ein Modul, das eine Instanz für einen Typ eines anderen Moduls schreibt, ist erlaubt. Beispiel: `farben` hat `(defenum Farbe (Rot) (Blau))` und `(derive Eq Farbe)`, `show` benutzt `farben`: `(= (Rot) (Rot))` ergibt `true`. Stehen `(instance Lerp Float …)` in `fx` und in `licht`, ist es `E-TYP-14`, auch wenn kein Modul beide benutzt. Andere Antwort: die Regel aus v0.2, „genau eine Instanz pro Interface und Typ im Projekt, im Modul des Interfaces oder des Typs“.

**P10 Gleiche Fallnamen (H8) und Typen mit Namen der Bibliothek.** Empfehlung: In einem Modul sind zwei Fälle desselben Namens, auch aus zwei Enums, und ein Fall, der wie ein Record, ein Enum oder ein Interface heißt, `E-NAME-02`. Ein Record, ein Enum, ein Fall oder ein Interface, der wie einer der Bibliothek heißt, verdeckt ihn in seinem Modul, wie [[DEFOP-08]] es für einen `defop` sagt. In zwei Modulen gilt F1 und F2: Benutzt `show` zwei Module mit einem Fall `Pause`, ist `(Pause)` dort `E-NAME-06`. Damit fällt der Kasten `type-names` aus 191. Beispiele: `(defenum OpCmd (Go) (Pause))` und `(defenum Betrieb (Aus) (Pause))` in einem Modul melden `E-NAME-02` in Zeile 2 (16-abend schreibt deshalb `(Anhalten)`: „(Pause) als Fall in OpCmd und in Betrieb waere ein Namenskonflikt.“); `(defrecord Rot (x Float))` und `(defenum Ampel (Rot) (Gruen))` melden `E-NAME-02` in Zeile 2; `(defenum Wahl (Some) (Keins))` und `(match (Some) ((Some) 1) (_ 2))` ergeben 1. Andere Antwort: Der Typ, den die Stelle erwartet, wählt den Fall (dann ginge 16-abend mit `(Pause)` in beiden Enums, und `(Pause)` allein, ohne erwarteten Typ, wäre ein Fehler).

**P11 Das Projekt.** Empfehlung: Welche Datei welches Modul enthält und welches Modul das Wurzelmodul ist, sagt das Projekt, nicht die Sprache (P.1; `korpus/projekt/fugator.toml` nennt `root = "show.fuga"`). Die Spezifikation verlangt nur, dass zu jedem Namen hinter `use` höchstens ein Modul gehört (P4). Andere Antwort: Der Name eines Moduls sagt den Pfad seiner Datei (`abend.szenen.malen` liegt in `abend/szenen/malen.fuga`); das Projekt schreibt es anders (`szenen/malen.fuga`).

**P12 NR-58, ein Ausgang und eine Deklaration mit demselben Namen.** Empfehlung: Antwort 1, der eigene Ausgang geht vor: Heißen ein Ausgang einer Island und eine Deklaration gleich, meint ein `send` im Körper der Island den Ausgang. Das ist die Lesart von 34-protokolle („gemeint ist wohl der Ausgang“) und dieselbe wie „das Eigene verdeckt, was von außen kommt“ in F2. Beispiel aus der Frage: `(Http wetter)` und `(defisland welt :tick 60 :out [(wetter Int :init 0)] (send 1 -> wetter))`, dazu `(port welt wetter)`: 0, 1, 1, 1. Andere Antworten: 2 die Deklaration geht vor, 3 `E-NAME-02` am Ausgang. Die Frage steht auf `main`, sobald 165 gemergt ist; vorher bleibt sie hier.

## Folgerungen aus entschiedenem Text

Jede folgt aus einem entschiedenen Satz und braucht deine Wahl nicht; der Merge bestätigt sie.

| Nr | Folgerung | aus |
| --- | --- | --- |
| Z1 | Nur das Wurzelmodul bildet `main`. [[TICK-03]], [[TICK-04]] und [[TICK-05]] gelten für das Wurzelmodul, wie sie sagen; Definitionen und Deklarationen anderer Module gehören ebenso wenig zu `main`. Kein neuer Satz. | [[TICK-01]] |
| Z2 | `module` und `use` sind vergeben: `(let [use 1] use)` ist `E-NAME-04` an der Bindung. Kein neuer Satz. | [[LET-10]], Satz 1 von [[ADR-0040]] |
| Z3 | Unter `module` und `use` ist ein Blatt mit Punkten der Name eines Moduls, kein Feldpfad: In `(use kopffarben.painting)` zeigt `kopffarben.painting` nicht auf den Namen `kopffarben` ([[LET-07]]). Neuer Satz N29. | [[ADR-0030]] unter „Folgen“ (oben zitiert) |
| Z4 | Ein fehlendes Modul ist ein Befund: `E-MODUL-01` am `use`, und kein Name, der aus ihm kommen könnte, wird dazu noch einmal gemeldet. Neuer Satz N30. | `abgleich.md` 3.4 (Zeile „Diagnosen mit ID, Code, Ursachenkette, Kandidaten, Fixes als Delta“): „ein fehlendes Modul ist eine Diagnose mit allem, was daran hängt“; `ne-abschluss.md` unter „Weitergereicht“: „Schritt 5: eine Ursache, eine Meldung (fehlendes Modul)“ |
| Z5 | Was eine Geste im Live-Betrieb mit einem fehlenden Modul tut, sagt ND schon: „Was sich gar nicht vorbereiten lässt (Speicher, Pipeline, fehlendes Modul, gesperrter Kernel), ist eine Baustelle statt einer Ablehnung.“ Dieses Paket ändert daran nichts; das Modell kennt keine Gesten. | `nd-abschluss.md`, Nachtrag 8 |
| Z6 | Ein Operator, der den Port einer Island eines anderen Moduls liest, liest ihn wie den einer eigenen; das Lesen ist in jedem Operator erlaubt, und unter F3 A muss das Modul die Island sehen. Kein neuer Satz. | kern 1.3, Nachtrag vom 03.12.2026: „Lesen darf das jeder Operator (3 Nummer 8).“; P.9 |

## Neue Codes

| Code | wann | Karte |
| --- | --- | --- |
| `E-MODUL-01` | ein `use` nennt ein Modul, das es nicht gibt | P5, Z4 |
| `E-MODUL-02` | `module` oder `use` falsch geschrieben: `module` nicht zuerst oder zweimal, ein Modulname nicht aus Teilen mit Kleinbuchstaben, ein Modul zweimal oder sich selbst im `use`, `:only` oder `:as` an einem `use` mit mehreren Modulen | P4, P5 |
| `E-MODUL-03` | ein Ausdruck auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist | F4 A |
| `E-NAME-06` | ein Name ohne Vorsatz, den zwei `use` bringen | F2 A, P10 |
| `E-NAME-07` | ein Name, den ein Modul des Programms trägt, den dieses Modul aber nicht sieht; ein Name mit Vorsatz ohne passendes `:as` | F2, F3, F5, P6 |

Wo ein bestehender Code passt, nimmt das Paket ihn: `E-NAME-02` für doppelte Namen, `E-NAME-04` für einen Namen, den man nicht binden darf, `E-FORM-04` für eine Definition, die nicht auf oberster Ebene steht, `E-FORM-03` für eine Angabe zweimal, `E-PORT-04` nur unter F6 B. Einen neuen Hinweis braucht nur F4 B; dann nähme das Paket den nächsten freien nach den Paketen Übergänge und Restfragen.

## Nicht in diesem Paket

| Punkt | warum nicht hier |
| --- | --- |
| Das Venue als Schnittstelle des Programms: P.2, P.4, P.8, P.16, `requires-venue` | Was ein Venue ist und was es liefern muss, gehört zu den Geräten und Deklarationen (NK) und zum Cluster (NL). P3 sagt nur, dass das Projekt es dazunimmt. Die Gruppe NH nannte es „neu und wichtig“; es braucht ein eigenes Paket. |
| K24, `main` im Cluster | NL |
| P.17, P.18, Presets und ihr Namensraum | Presets und Cues sind Deklarationen der Abläufe (NK); P.18 fragt, ob Presets, Fälle und Operatoren einen Namensraum teilen, und hängt an der Schreibweise der Presets |
| P.14, benannte Parameter in der Signatur | gehört zu K1 und den Signaturen; das Paket Typen (191) nennt Standardwerte als NR-87 |
| P.20, P.21, Tests mit `:with` | NK und NI (Abläufe, Tests); dass ein Test ein eigenes Wurzelmodul ist, sagt P3 |
| N31.6 (`{}` als Map), N31.7 (Paare zerlegen im Binder, Kasten `destructuring` in [[48-for-each]]), N25.6 (Feldzugriff über zwei Stufen), N21.1, N21.8 | Die Gruppe NH in `korpus/befunde.md` führt sie, sie handeln aber von Namen und Schreibweise, nicht von Modulen. N31.7 könnte vor der ersten Karte dazukommen, wenn du willst. |
| `defnative`, `defprocess` | NJ und NI (W6) |
| A3.3, Umbenennen über das ganze Projekt | ein Werkzeug; unter F1 A und F3 A weiß es, welche Module es treffen muss |
| Was ein Swap als neuen Code zählt, wenn eine Datei über `use` dazukommt, und ob Namen von `Stored` ein Modul tragen | Paket Speichern und Laden (läuft parallel). Unter F3 A ist ein `Stored` eine Deklaration mit einem Namen, der im Programm eindeutig ist; ein Modul braucht er nicht. |
| P.13, der Regel-Kandidat „ein Modul mit Island darf nur vom Wurzelmodul und von Szenen benutzt werden“ | „Szene“ ist kein Begriff der Sprache; P3 und F3 A reichen: Die Island gibt es einmal, wer sie benutzt. Ein Hinweis dafür wäre ein Werkzeug. |

## Überschneidungen

| mit | was |
| --- | --- |
| Islands (Pull Request 165) | F3 (ISLAND-16, ISLAND-25), F6 (Kasten `main-ports`, PORT-13, PORT-15), P12 (NR-58); der Kasten `sources` nennt „Islands anderer Module“ und „ein Ziel, das von `use` kommen kann“ |
| Typen, Records und `match` (Pull Request 191) | F1 (REC-14, IFACE-10, IFACE-13), P9 (IFACE-05), P10 (Kasten `type-names`, REC-13) |
| Namen ([[ADR-0040]], auf `main`) | F1 liest Satz 3, 4 und 7 neu; F2 baut auf Satz 4 und Satz 8 |
| Wirkungen ([[ADR-0041]]) | F6 |
| Restfragen (Pull Request 206) | [[NR-65]] dort fragt, was gilt, wenn ein Operator an ein Ziel sendet, das es für ihn nicht gibt, und empfiehlt `E-PORT-04`; F6 hier fragt dasselbe für `main` auf oberster Ebene. Ein Operator, den `main` ruft, ist nicht `main`: F6 A gilt nicht im Körper eines `defop`. |
| Speichern und Laden (parallel) | Swap über Module, Namen von `Stored` (oben) |
| die Szenarien (Pull Request 144) und der Thread, der sie nach 165, 181 und 191 durchs Modell führt | SZ-07 ist das einzige Szenario aus mehreren Modulen; unter F4 A meldet es `E-MODUL-03` viermal, unter F3 A `E-NAME-02` an `kamera` |

Gebaut wird, wenn 165 und 191 auf `main` sind: F3, F6 und P12 hängen an Regeln von 165, F1, P9 und P10 an Regeln von 191. Bis dahin bleibt das Modell unberührt.

## Was der Bau rechnet

Nach dem Bau liest das Modell `module` und `use`. Jede der 161 Dateien in `korpus/` und `probe/v2/neu/` wird über ihre ersten Zeilen hinaus gelesen; was dort neu als Befund oder Wert herauskommt, trägt der Bau unter `expects` ein ([[ADR-0037]]), und der Pull Request wird Klasse C. `korpus/projekt/` wird ein Programm aus zwölf Modulen mit `show.fuga` als Wurzel, dazu das Venue, das das Projekt wählt (P3); `tests/szenen.fuga` ist ein Programm für sich. Die 23 Beispiele am Kasten `main-ports` rechnen unter F6 A, wie ihre Texte sagen. Kein anderes Beispiel der Spezifikation ändert sein Urteil (P2). Nicht bestimmt bleiben: ein `use` eines Moduls, das nicht im Programm steht (neuer Kasten `library-modules`, bis NM die Module der Bibliothek nennt), jeder Name der Bibliothek (`library`), Deklarationen und Geräte als Quellen und Ziele (`sources`, NG). `model/selftest.py` hat einen Fehler, der am Kopf `module` ansetzt; der Bau passt ihn an, und T1 bringt einen neuen.

## Belege

- Gelesen: `kern.md` 1.1, 1.3 mit dem Nachtrag vom 03.12.2026, 2 Nr. 7, 10 und 12, 7 Nr. 3, 10.3; `korpus/befunde.md` W6, W10, K11, K12, H8, P.1 bis P.21, die Gruppe NH, NF Schritt 2; `korpus/aenderungen/aufgaben.md` A2.1, A2.2, A3.3; `nf-abschluss.md` 4 Punkt 4; `nd-abschluss.md` N8 und Nachtrag 8; `ne-abschluss.md` G3 und „Weitergereicht“; `abgleich.md` 2.3 und 3.4; `spec-v0.2.md` (Module); [[ADR-0023]], [[ADR-0030]], [[ADR-0037]], [[ADR-0040]], [[ADR-0041]], [[ADR-0047]]; [[TICK-01]], [[TICK-03]], [[TICK-05]], [[LET-07]], [[LET-10]], [[READ-09]], [[DEFOP-06]] bis [[DEFOP-13]], [[DEFOP-21]], der Kasten `main-ports` in [[62-effects]]; im Zweig von 165 ADR-0056 (F7), ISLAND-15, ISLAND-16, ISLAND-25, PORT-13, PORT-15, NR-58, der Kasten `sources`; im Zweig von 191 ADR-0063 (P11), REC-13, REC-14, REC-15, IFACE-05, IFACE-10, IFACE-13, der Kasten `type-names`; alle Dateien in `korpus/projekt/`, die ersten Zeilen aller Dateien in `korpus/`; die Szenarien SZ-01 bis SZ-07.
- Mit `spec.py run` auf `main` bei 721360c: `(module show) 1` hält an „Form module“, `(use core) 1` an „Form use“, 01-julia an beiden und weiter; `(let [l/glow 1.5] l/glow)` ergibt 1.5; `(sum [1 2 3])` ergibt 6. Im Zweig von 191 (bei 0b102a9), als Stellvertreter für mehrere Module: `(defop helfer [(x Float)] -> Float (* x 10.0)) (defop glow [(x Float)] -> Float (* (helfer x) 0.5)) (glow 1.0)` ergibt 5.0 (F1, F2, F5); mit einem zweiten `helfer` `E-NAME-02` (F1 B); `(defop glow [(x Float)] -> Float (* x 5.0)) (defop lglow [(x Float)] -> Float (+ x 0.5)) (+ (glow 1.0) (lglow 1.0))` ergibt 6.5 (F2, T1); `(defop drei [] -> Int 0) (+ (sum [1 2 3]) (drei))` ergibt 6 und mit einem eigenen `sum`, der 0 gibt, 0 (F1); zwei Records `P` und `Q` an der Stelle der beiden `P` ergeben 1.5 (F1); `(defop glow [(x Float)] -> Float x) (glow 1.0)` 1.0 (F2); `(defop g [] -> Float 2.0) (defop f [] -> Float (+ (g) 1.0)) (f)` 3.0 (P7); `(defenum Farbe (Rot) (Blau)) (= (Rot) (Rot))` `true` (P9); `(defenum Wahl (Some) (Keins)) …` und die zwei Enums mit `Pause` halten am Kasten `type-names`, mit `Etwas` statt `Some` ergibt der `match` 1 (P10); `:pure :pure` meldet `E-FORM-03` (F5). Im Zweig von 165 (bei 478ede1): `(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n)) (port zaehl n)` ergibt 0, 1, 1, 1, ebenso über `(defop stand [] -> Int (port zaehl n))` (F3); mit `:init 5` und `(send 2 -> n)` 5, 2, 2, 2 (F3 B); zwei Islands `zaehl` melden `E-NAME-02` in Zeile 2 (F3 A); `(defisland welt :tick 60 :out [(wetter Int :init 0)] (send 1 -> wetter)) (port welt wetter)` ergibt 0, 1, 1, 1 (P12); `(defop hell [] -> Float 0.5) (* (hell) 2.0)` ergibt 1.0 (F4).
- Gezählt mit `git grep` an 721360c: 161 Dateien `*.fuga` unter `docs/brainstorming/` (82 in `korpus/`, 79 in `probe/v2/neu/`), jede beginnt mit `(module …)`; alle 82 in `korpus/` benutzen `core`; `:only` und `:as` stehen an keinem `use`; kein Name mit `/` zwischen zwei Zeichen außerhalb von Kommentaren und Zeichenketten; 23 Beispiele mit `open=main-ports` (im Zweig von 165 24); kein Block der Spezifikation mit `(module` oder `(use`. Die neun Programme unter F4 und ihre Zeilen habe ich aus den Formen auf oberster Ebene der benutzten Dateien gelesen (eine Form, deren Kopf weder eine Definition noch großgeschrieben ist).
- VL (vvvv gamma), The Gray Book, „Documents and scope“ (thegraybook.vvvv.org, gelesen am 14.12.2026): „Each document can only see the nodes that can be found in the list of its dependecies“. Clojure: die Anleitung „How to ns“ von Stuart Sierra (stuartsierra.com, 2016) und die Referenz zu Namensräumen auf clojure.org, gelesen am 14.12.2026. Haskell 2010, Abschnitte 5.5.2 und 5.6.2, wie [[ADR-0040]] sie nennt.
- Die Nummern sind in der Planung des Projekts reserviert: ADR-0073 für die Entscheidung, ADR-0075 für T1, Fragen NR-100 bis NR-109 (gebraucht hat das Dokument keine; sie bleiben für den Bau, ungenutzte gehen zurück), das Kapitel 70-modules mit dem Präfix MOD, die Codes `E-MODUL-01` bis `E-MODUL-03`, `E-NAME-06` und `E-NAME-07` (in keinem Zweig vergeben). PORT-32 und PORT-33 sind die nächsten freien nach dem Paket Islands; zählt 165 bis zum Bau weiter, nimmt der Bau die nächsten freien.

## Was danach passiert

Die Karten kommen erst, wenn du sagst, dass du bereit bist, nach den Karten der Übergänge und der Restfragen: sieben, eine nach der anderen in der Reihenfolge der Einteilung, jede mit einer Nachricht, die ihre Beispiele mit Werten nennt. Jede Wahl schreibe ich sofort mit Datum und Uhrzeit in den Text des Pull Requests. Ab der ersten Karte ändert sich dieses Dokument nur noch durch Nachträge am Ende.

Gebaut wird, wenn Islands (165) und Typen (191) auf `main` sind. Dann bringt derselbe Pull Request alles Übrige (ADR-0043 Satz 6): die Entscheidung ADR-0073 mit deinen Antworten, jedem Satz, der eine Regel wird, und jedem Punkt ohne Karte; ADR-0075 für T1; das Kapitel 70-modules mit seinen Regeln und Beispielen; den Code im Modell; die Einträge unter `expects` im Korpus. Davor prüft ein Review mit frischem Kontext den ganzen Pull Request. Gemergt wird nur auf dein „merge PR n“.

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2). Hängt ein Satz an einer Karte, steht sie in der Spalte „zu“; mit einer anderen Antwort ändert sich sein Wortlaut oder er fällt weg. Die Regeln in 70-modules zählen von MOD-01 an; die in 61-ports nehmen die nächsten freien Nummern.

| Nr | Regel | zu | Satz | mehr als in der Empfehlung |
| --- | --- | --- | --- | --- |
| N1 | MOD-01 | F1, Karte 1 | Der Name eines `defop`, eines Records, eines Enums, eines Falls, eines Interfaces und einer Methode gilt in dem Modul, das ihn definiert, und in jedem Modul, in das `use` ihn bringt. | |
| N2 | MOD-02 | F1, Karte 1 | Sagt eine Regel, ein solcher Name gelte im ganzen Programm, meint sie diese Module. | nennt keine Regel beim Namen, damit auch künftige Sätze so gelesen werden |
| N3 | MOD-03 | F1, Karte 1 | Ein `defop`, ein Record, ein Enum, ein Fall oder ein Interface darf in zwei Modulen denselben Namen tragen. | |
| N4 | MOD-04 | F2, Karte 2 | `(use m)` bringt jeden öffentlichen Namen von `m` ohne Vorsatz in das Modul, `(use m :only [a b])` nur `a` und `b`, `(use m :as x)` jeden als `x/name`. | |
| N5 | MOD-05 | F2, Karte 2 | Eine eigene Definition verdeckt im ganzen Modul einen gleichen Namen, den `use` bringt. | |
| N6 | MOD-06 | F2, Karte 2 | Ein Name, den `use` bringt, verdeckt einen gleichen Namen aus kern 1.3. | |
| N7 | MOD-07 | F2, Karte 2 | Bringen zwei `use` denselben Namen ohne Vorsatz, und definiert das Modul ihn nicht selbst, meldet der Prüfer jeden Gebrauch dieses Namens ohne Vorsatz mit `E-NAME-06`. | |
| N8 | MOD-08 | F2, Karte 2 | Einen Namen, den ein anderes Modul des Programms trägt, den dieses Modul aber nicht sieht, meldet der Prüfer mit `E-NAME-07`. | gilt auch für einen privaten Namen (F5) und einen Namen mit falschem Vorsatz (P6) |
| N9 | MOD-09 | F3, Karte 3 | Der Name einer Island oder einer Deklaration gilt in ihrem Modul und in jedem Modul, in das `use` ihn bringt. | |
| N10 | MOD-10 | F3, Karte 3 | Zwei Islands, zwei Deklarationen oder eine Island und eine Deklaration desselben Namens sind `E-NAME-02`, auch in verschiedenen Modulen. | Eine Island und eine Deklaration gleichen Namens nennt die Empfehlung nicht ausdrücklich; `:from` kann beide meinen. Der Befund steht in einem Modul an der zweiten, zwischen zwei Modulen an beiden. |
| N11 | MOD-11 | F4, Karte 4 | Auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist, stehen nur Definitionen und Deklarationen; jeden anderen Ausdruck dort meldet der Prüfer mit `E-MODUL-03`. | |
| N12 | MOD-12 | F5, Karte 5 | Eine Definition mit der Angabe `:private` sieht nur ihr eigenes Modul. | |
| N13 | MOD-13 | F5, Karte 5 | `:private` steht beim `defop` unter seinen Angaben hinter dem Typ des Ergebnisses, bei `defrecord`, `defenum`, `definterface` und `defisland` direkt hinter dem Namen. | Die Liste der Angaben eines `defop` in [[DEFOP-21]] wächst um eine; der Satz selbst bleibt. |
| N14 | PORT-32 | F6, Karte 6 | Auf oberster Ebene ist ein Ziel, das keine Deklaration ist und nicht `show` oder `system`, ein Ausgang der Island `main`. | |
| N15 | PORT-33 | F6, Karte 6 | Ein solcher Ausgang hat den Typ, den die `send` an ihn liefern. | Verschiedene Typen an demselben Ausgang sind ein Fehler des Typs wie an einem Ausgang einer Island; ein Leser ohne `:init` ist `E-PORT-02` (PORT-07 im Zweig von 165). |
| N16 | MOD-14 | P1 | Ohne `use` sieht ein Modul die Kernformen, die Köpfe der Umschreibungen, die Namen aus kern 1.3 und seine eigenen Definitionen und Deklarationen. | |
| N17 | MOD-15 | P1 | Einen Namen der Bibliothek bringt erst ein `use` seines Moduls. | |
| N18 | MOD-16 | P2 | Ein Programm ohne `(module …)` ist ein Wurzelmodul und sieht jeden Namen der Bibliothek. | |
| N19 | MOD-17 | P3 | Das Programm ist das Wurzelmodul mit jedem Modul, das von ihm aus über `use` zu erreichen ist, jedes genau einmal. | |
| N20 | MOD-18 | P4 | `(module name)` ist die erste Form eines Moduls und steht dort genau einmal; sonst meldet der Prüfer `E-MODUL-02`. | |
| N21 | MOD-19 | P4 | Der Name eines Moduls besteht aus Teilen, die durch Punkte getrennt sind, und jeder Teil ist ein Name, der mit einem Kleinbuchstaben beginnt; sonst meldet der Prüfer `E-MODUL-02`. | |
| N22 | MOD-20 | P4 | Zwei Module desselben Namens in einem Programm sind `E-NAME-02`. | |
| N23 | MOD-21 | P5 | `module` und `use` stehen nur auf oberster Ebene; sonst meldet der Prüfer `E-FORM-04`. | |
| N24 | MOD-22 | P5 | Ein Modul nennt ein anderes in seinen `use` höchstens einmal und sich selbst nie, und `:only` und `:as` stehen nur an einem `use` mit genau einem Modul; sonst meldet der Prüfer `E-MODUL-02`. | |
| N25 | MOD-23 | P5 | Nennt ein `use` ein Modul, das es nicht gibt, meldet der Prüfer `E-MODUL-01` am `use`. | |
| N26 | MOD-24 | P6 | Ein Blatt `x/name` mit Zeichen vor und hinter dem `/` ist ein Name mit Vorsatz und meint `name` aus dem Modul, das `:as x` in diesem Modul nennt. | `/` allein bleibt die Division. |
| N27 | MOD-25 | P6 | Einen Namen mit Vorsatz bindet kein `let`, kein Parameter und keine Definition; sonst meldet der Prüfer `E-NAME-04`. | |
| N28 | MOD-26 | P7 | Zwei Module dürfen einander benutzen, auch über weitere Module. | |
| N29 | MOD-27 | Z3 | Unter `module` und `use` ist ein Blatt mit Punkten der Name eines Moduls und kein Feldpfad. | |
| N30 | MOD-28 | Z4 | Fehlt ein Modul, meldet der Prüfer keinen Namen, der aus ihm kommen könnte. | |
| N31 | MOD-29 | P8 | `use` bringt nur Namen, die das benutzte Modul selbst definiert oder deklariert. | |
| N32 | MOD-30 | P9 | Eine `instance` und ein `derive` gelten im ganzen Programm, auch in Modulen, die ihr Modul nicht benutzen. | |
| N33 | MOD-31 | P10 | In einem Modul sind zwei Fälle desselben Namens, auch aus zwei Enums, und ein Fall, der wie ein Record, ein Enum oder ein Interface heißt, `E-NAME-02`. | |
| N34 | MOD-32 | P10 | Ein Record, ein Enum, ein Fall oder ein Interface, der wie einer der Bibliothek heißt, verdeckt ihn in seinem Modul. | |
| N35 | MOD-33 | P11 | Welche Datei welches Modul enthält und welches Modul das Wurzelmodul ist, sagt das Projekt. | |
| N36 | PORT-34 | P12, NR-58 | Heißen ein Ausgang einer Island und eine Deklaration gleich, meint ein `send` im Körper der Island den Ausgang. | |

Dazu kommt der Satz von T1 in ADR-0075, für `docs/conventions.md`: „Ein Beispiel aus mehreren Modulen steht in einem Block; eine Zeile `;; ---` trennt die Module, das erste ist das Wurzelmodul, und die Zeilen zählen durch den ganzen Block.“
