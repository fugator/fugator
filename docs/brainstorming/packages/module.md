# Module: Fragen zum Entscheiden

Paket Module, [Issue #209](https://github.com/fugator/fugator/issues/209). Stand vor der ersten Karte: 14.12.2026, geprüft an `main` bei 721360c und an den Zweigen der offenen Pakete Islands (Pull Request 165, bei 478ede1) und Typen, Records und `match` (Pull Request 191, bei 0b102a9); nach dem Review mit frischem Kontext überarbeitet. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Ein Programm in Fuga steht heute in einer Datei. Der Korpus schreibt aber schon Programme über mehrere Dateien: `korpus/projekt/` ist eine Show aus fünfzehn Dateien, von denen `show.fuga` mit sich selbst zwölf Module über `use` erreicht, und zehn der 41 nummerierten Programme holen ein anderes mit `use` herein. Dieses Paket klärt, was ein Modul von einem anderen sieht: ob jedes Modul seine eigenen Namen hat, ob es die Bibliothek ohne `use` sieht, was `(use m)` bringt, was gilt, wenn zwei Module denselben Namen tragen, ob es Namen mit Vorsatz gibt, wie ein Modul einen Namen für sich behält, was Ausdrücke auf oberster Ebene eines Moduls tun, das nicht das Wurzelmodul ist, und wohin `main` sendet. Das ist die Gruppe NH aus kern.md 10.3, soweit sie nicht schon entschieden ist: „NH: Module, Sichtbarkeit (`defop-`), `main` und implizite Ports (K11, K12, P.3). Aus NF Schritt 2: der Vorschlag, dass ein Operator nur lesen kann, was in seinem Modul sichtbar ist (`use`, wie in A2); A2.2 (ein `use` bringt eine Island und ein Gerät mit).“ Den Teil „Namen“ von NH hat das Paket Namen schon entschieden ([[ADR-0040]]); es hat dabei festgehalten: „Was andere Module sehen, bleibt beim dritten bei NH.“ Johannes hat dieses Dokument am 14.12.2026 gewollt (21:46:11 UTC „Brauchen wir auf jeden Fall beides“, Module und Speichern und Laden als Pakete nach Übergänge und Restfragen; 21:46:34 UTC „Ja“ dazu, die Dokumente noch in der Nacht vorzubereiten, ohne das Modell anzufassen, die Karten erst, wenn er bereit ist).

**Stand.** Das Modell kennt keine Module. Es liest jedes Programm als eine Datei und hält an jedem `(module …)` und jedem `(use …)` am Kasten `library` an („Form module“, „Form use“). Das trifft alle 161 Dateien in `korpus/` und `probe/v2/neu/`, denn jede beginnt mit `(module …)`, und die sieben Szenarien SZ-01 bis SZ-07. Kein Beispiel der Spezifikation schreibt `module`; zwei im Zweig von 165 schreiben `(use core show files)` ohne `(module …)`. Ein Name mit `/` ist heute ein gewöhnlicher Name: `(let [l/glow 1.5] l/glow)` ergibt 1.5. Die Werte unten habe ich aus den Sätzen der Antworten gerechnet und, wo es ging, mit `spec.py run` an einem Stellvertreter nachgerechnet: einem Programm aus einer Datei, das nach entschiedenen Regeln tut, was die Antwort für mehrere Module sagt; welche es waren, steht im Abschnitt „Belege“. Code trägt noch keine Datei.

**So liest du es.** Zwölf Punkte bekommen eine Karte: die drei Wurzeln F1 bis F3, die Konflikte F4, F6 und F11, die Zweifel F5 und F7 bis F10 und die Frage an die Werkzeuge T1; F1 und F7 sind zugleich Konflikte, F11 auch ein Zweifel. Die neun kleinen Fragen P1 bis P7, P9 und P10 (P8 ist die Karte F11 geworden) und die fünf Folgerungen Z1 bis Z5 beantwortet der Merge des Pull Requests dieses Pakets; die Entscheidung nennt jede einzeln mit ihren Sätzen (ADR-0047 Satz 4). Der Abschnitt „Einteilung“ sagt zu jedem Punkt, warum. Die Beispiele schreiben ein Programm aus mehreren Modulen so, wie T1 es vorschlägt: alle Module untereinander, getrennt durch eine Zeile `;; ---`, das erste ist das Wurzelmodul, und die Zeilen zählen durch alles hindurch. In Tabellen steht nur das Wurzelmodul, eine Form je Zeile; es heißt `haupt`. Die anderen Module stehen im Abschnitt „Die Module der Beispiele“. Wo ein Wert in Ticks steht, sind es die Ticks 1, 2, 3, 4; bei gleichem Wert in jedem Tick steht er einmal.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält unter jeder Empfehlung: Kein Wert hängt an der Reihenfolge der Module oder Dateien. Wo zwei Module denselben Namen bringen, wählt der Prüfer nicht, sondern meldet `E-NAME-06` (F3), und zwei Islands desselben Namens gibt es im Programm nicht (F4), sodass ISLAND-25 („Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen.“, im Zweig von 165) eine Ordnung bleibt. [[ZS-19]] (Nie im selben Tick) und ZS-25 (Islands, „Einmal und nie verloren“, im Zweig von 165) berühren nur F9 und F10: Ein Ausgang von `main` stellt zu wie jeder andere Ausgang, und F10 sagt nur, welches Ziel ein `send` meint. Die Gesetze [[ZS-20]] bis [[ZS-24]] umhüllen die Ausdrücke von `main`; `(module …)` und `(use …)` sind Definitionen (kern 1.1) und gehören nicht dazu ([[TICK-03]]), und die kleinen Programme, an denen die Gesetze geprüft werden, schreiben keine. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. F1 und F3 lesen Sätze aus [[ADR-0040]] für mehrere Module, F4 lässt ISLAND-16 über Module hinweg gelten, F6 liest [[TYPE-08]] und [[TYPE-09]] (Wortlaut aus [[ADR-0036]]) für Namen mit Vorsatz anders, und F11 antwortet für eingebaute Typen und Fälle anders, als Johannes in [[ADR-0040]] zu F3 für einen `defop` gewählt hat; deshalb haben sie Karten. Unter F1 A, F4 A, F7 A und F8 A bekommen Programme des Korpus Befunde, die sie nach [[ADR-0010]] Satz 3 nicht bekommen; der Abschnitt „Der Korpus unter den Empfehlungen“ nennt jeden, und jeder kommt unter `expects` ([[ADR-0037]]). Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine eigene Karte bekommen die Wurzelfragen, die Konflikte und, was zweifelhaft ist (ADR-0047 Satz 1 und 2). Die Karten kommen in der Reihenfolge der Tabelle, eine nach der anderen, und erst, wenn du sagst, dass du bereit bist, nach den Karten der Pakete Übergänge und Restfragen.

| Karte | Frage | Art | entschiedener Text, den sie berührt |
| --- | --- | --- | --- |
| 1 | F1 Hat jedes Modul seine eigenen Namen? | Wurzel und Konflikt: An der Antwort hängen F3 bis F6 und die meisten kleinen Fragen. Drei Sätze sagen von einem Namen, er gelte „im ganzen Programm“; die Empfehlung liest das als „in seinem Modul und dort, wohin `use` ihn bringt“. Drei Sätze melden zwei gleiche Namen mit `E-NAME-02`; die Empfehlung beschränkt das auf zwei Namen in einem Modul. Unter A bekommen `projekt/pult.fuga` und `projekt/tests/szenen.fuga` `E-NAME-07`, sobald das Modell die Formen kennt, unter denen die Namen stehen ([[ADR-0010]] Satz 3). | [[ADR-0040]] Satz 3 ([[DEFOP-07]]): „E1 meint Namen im Graph: Der Name eines `defop` gilt im ganzen Programm, auch vor seiner Definition.“; Satz 4 ([[DEFOP-08]]): „Heißt ein `defop` wie ein Name aus kern 1.3 oder der Bibliothek, meint dieser Name im ganzen Programm den `defop`.“; Satz 7 ([[DEFOP-11]]): „Zwei `defop` mit demselben Namen meldet der Prüfer mit `E-NAME-02` an der zweiten Definition.“; im Zweig von 191 REC-14, IFACE-10 und IFACE-13, alle `decided`; `nd-abschluss.md` N8 (das Segment „Operator“ der Stelle); [[ADR-0010]] Satz 3 |
| 2 | F2 Sieht jedes Modul die Bibliothek ohne `use`? | Wurzel und Zweifel: Davon hängt ab, was jedes Modul ohne `use` sieht, auch die Operatoren `+` und `*`, die nach [[20-expressions]] der Bibliothek gehören. Entschiedene Sätze sprechen von den Namen der Bibliothek, ohne ein Modul zu nennen; der Korpus schreibt in jeder Datei `(use core …)`. | [[DEFOP-08]] (oben); [[LET-08]] ([[ADR-0031]]): „Eine Bindung verdeckt im ganzen `let`, was derselbe Name ohne Bindung meint.“; kern 2 Nr. 7: „`(module name)`, danach `(use a b c)` (W10; `:only`, `:as`, Sichtbarkeit: NH).“ |
| 3 | F3 Was bringt `(use m)`, und was gilt bei gleichen Namen? | Wurzel: Jeder Name, den ein Modul nicht selbst definiert, hängt daran; kein entschiedener Text sagt es. Die Empfehlung liest [[DEFOP-08]] mit F1 A so, dass ein Name aus einem Modul des Projekts auch dort einen eingebauten Namen oder einen der Bibliothek verdeckt, wohin `use` ihn bringt. | kern 2 Nr. 7; W10 (entschieden): „`:only` und `:as` an `use`, Sichtbarkeit und Projektordner gehören zu NH (X2).“; [[DEFOP-08]] |
| 4 | F4 Gelten Namen von Islands und Deklarationen je Modul? | Konflikt: Entschiedene Sätze setzen voraus, dass ein solcher Name im Programm genau eine Island meint; P.5 im Korpus will dagegen Namen mit Modul. Unter A und C bekommt 38-ausfall `E-NAME-02`, weil es und das Modul aus 01-julia je eine Island `world` tragen ([[ADR-0010]] Satz 3); B vermeidet das, nimmt ISLAND-25 aber seine Ordnung. | ISLAND-16 („Zwei Islands mit demselben Namen meldet der Prüfer mit `E-NAME-02`.“) und ISLAND-25 im Zweig von 165, beide `decided`; [[ADR-0010]] Satz 3 |
| 5 | F5 Dürfen zwei Enums eines Moduls denselben Fall haben? | Zweifel: H8 fragt es, [[ADR-0040]] hat es NH gegeben, und zwei Antworten sind gleich gut begründet. | REC-14 im Zweig von 191 (unten), das zwei gleiche Fälle in einem Enum meldet; [[ADR-0040]] unter „Folgen“: „Offen bleibt, was zu NH gehört: welche Namen andere Module sehen, gleiche Fallnamen in zwei Enums und Methoden von Interfaces.“ |
| 6 | F6 Gibt es Namen mit Vorsatz, `(use m :as x)` und `x/name`? | Konflikt: Ein Name wie `fa/Farbe` beginnt klein und ist nach TYPE-08 an der Stelle eines Typs eine Typvariable; die Empfehlung zählt die Schreibung des Teils hinter dem `/`. | kern 2 Nr. 7 und W10 (oben); [[TYPE-08]] (Wortlaut aus [[ADR-0036]], auf `main` `proposed`, im Zweig von 191 `decided`): „Ein kleingeschriebener Name an der Stelle eines Typs ist in der Signatur eines `defop` oder Interfaces eine Typvariable, ein großgeschriebener ein Typ.“; [[TYPE-09]] (ebenso): „Ein unbekannter Typ ist ein Fehler, ebenso ein kleingeschriebener in `defrecord` und `defenum` (P3).“; kern 1.4 (unten); REC-13 im Zweig von 191 (`decided`): „Der Name eines Records, eines Enums, eines Falls und eines Interfaces beginnt mit einem Großbuchstaben; sonst ist es `E-NAME-04`.“ |
| 7 | F7 Was tun Ausdrücke auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist? | Konflikt und Zweifel: Der entschiedene Satz spricht nur vom Wurzelmodul. Die Empfehlung macht die anderen Ausdrücke zum Fehler; das trifft neun Programme des Korpus, mit F8 A, C oder D vier weitere in `korpus/projekt/`, die nach [[ADR-0010]] Satz 3 keinen Fehler bekommen, und SZ-07. | [[TICK-01]] (kern 7 Nr. 3): „Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main` im Bildtakt.“; [[ADR-0010]] Satz 3: „Ein Programm bekommt keinen Fehler, …“; [[ADR-0037]] (Einträge unter `expects`) |
| 8 | F8 Wie behält ein Modul einen Namen für sich? | Zweifel: kern 10.3 nennt in der Klammer `defop-`, und der Korpus schreibt es einmal; die Empfehlung nimmt stattdessen eine Liste am Kopf des Moduls. Unter A, C und D bekommt `(defop- weich-kante …)` in vier Programmen von `korpus/projekt/` `E-MODUL-03` (F7 A, [[ADR-0010]] Satz 3). | kern 10.3: „Sichtbarkeit (`defop-`)“; W6 (entschieden): „Über `defnative`, `defprocess` und `defop-` entscheiden NJ, NI und NH.“; W10 (entschieden): „Wo Korpus und Spezifikation v0.2 in der Schreibweise abweichen, gilt der Korpus“; [[ADR-0010]] Satz 3 |
| 9 | F9 Wohin sendet `main`, wenn das Ziel keine Deklaration ist? | Zweifel: K12 spricht von impliziten Ports; das Paket Islands hat die Frage ausdrücklich NH gegeben; 23 Beispiele halten daran. | [[ADR-0041]], Karte zu F2: „… und (when neu (for-each [x xs] (send x -> p))) geht.“; ADR-0056, Empfehlung zu F7 (im Zweig von 165): „Ob `main` Ports hat, die niemand deklariert, gehört zu NH“ |
| 10 | F10 Was meint ein `send`, wenn ein Ausgang und eine Deklaration gleich heißen? | Zweifel: Das ist NR-58 (im Zweig von 165, ohne Empfehlung). Antwort 1 liest wie F3 („das Eigene verdeckt“), Antwort 3 wie F4 („ein Name, ein Ding“); SZ-07 trifft die Frage unter F4 A in Zeile 56. | PORT-13 im Zweig von 165 (`decided`): „Hinter `->` steht der Name eines Ziels: im Körper einer Island ein eigener Ausgang, eine Deklaration, die Nachrichten annimmt, `show` oder `system`.“ |
| 11 | F11 Darf ein Typ, ein Fall oder ein Interface wie ein eingebauter Name oder einer der Bibliothek heißen? | Konflikt und Zweifel: Das Paket Typen hat es NH gegeben (Kasten `type-names`); für einen `defop` hat Johannes „B: ja, er verdeckt beide“ gewählt, und die Empfehlung antwortet für eingebaute Typen und Fälle anders. | [[DEFOP-08]] (oben); [[ADR-0040]], Wahl zu F3: „B: ja, er verdeckt beide“; ADR-0063 im Zweig von 191, P11: „… und Namen, die einen Namen der Bibliothek treffen, halten am neuen Kasten `type-names` in [[56-records]] an.“ |
| 12 | T1 Wie schreibt ein Beispiel ein Programm aus mehreren Modulen, und wie liest der Treiber den Korpus? | Werkzeug: Was geprüft wird, ändert sich; das ist ein Vorschlag wie eine Entscheidung (AGENTS.md Regel 18), wie [[ADR-0062]] im Paket Raster. | [[ADR-0037]] Satz 2: „Ein Eintrag unter `expects` lautet `<Datei> <Code>@<Zeile> [[<Regel>]]` …“; [[ADR-0010]] Satz 3 (was der Treiber des Korpus liest); `docs/conventions.md` (Kopfzeile eines Beispiels) |

Ohne Karte bleiben die kleinen Fragen und die Folgerungen. Bei jeder sagt entschiedener Text schon, welche Lesart gilt, oder die Empfehlung ergänzt ihn, wo er schweigt, ohne etwas Entschiedenes zu ändern:

| Punkt | Empfehlung, kurz | warum ohne Karte |
| --- | --- | --- |
| P1 | Ein Programm ohne `(module …)` ist ein Wurzelmodul ohne Namen und darf `use` haben | Kein Beispiel der Spezifikation ändert damit sein Urteil, auch nicht die beiden mit `(use core show files)` im Zweig von 165. |
| P2 | Das Programm ist das Wurzelmodul mit jedem Modul des Projekts, das es über `use` erreicht, jedes einmal | P.7: „Wer das Modul benutzt, bekommt die Island genau einmal, auch wenn drei Module es benutzen. Module sind keine Vorlagen (K11).“ |
| P3 | `(module name)` zuerst und einmal; der Name aus Teilen mit Punkten; zwei Module desselben Namens `E-NAME-02` | kern 2 Nr. 7 und W10 nennen die Reihenfolge; der Rest folgt dem Korpus. |
| P4 | `use` nur auf oberster Ebene, hinter `(module …)` an beliebiger Stelle, ein Modul höchstens einmal; ein fehlendes Modul `E-MODUL-01` | W10 setzt `use` als eigene Form „statt `use` im Kopf des Moduls“; 22-pga schreibt ein `use` hinter Definitionen; der Rest sind Fehler der Schreibweise. |
| P5 | Module dürfen einander benutzen, auch im Kreis | Der Name eines `defop` gilt auch vor seiner Definition ([[DEFOP-07]]); ein Kreis ändert keinen Wert. |
| P6 | `use` reicht nichts weiter und bringt nur, was ein Modul auf oberster Ebene definiert oder deklariert | A2.1 sagt es für einen Namen aus einem `let`; nur so sieht man an den `use` eines Moduls, woher seine Namen kommen. |
| P7 | `instance` und `derive` gelten im ganzen Programm; gleichnamige Typen zweier Module sind zwei Typen; zwei Instanzen in zwei Modulen `E-TYP-14` an beiden | [[IFACE-05]] (Wortlaut aus [[ADR-0036]]) sagt wörtlich „im Programm“; zwei Typen folgen aus F1 A; dass der Befund an beiden steht, folgt daraus, dass zwischen zwei Modulen keine Instanz die zweite ist ([[ZS-10]]), wie bei F4. |
| P9 | Welche Datei welches Modul ist und welches die Wurzel, sagt das Projekt | P.1: „braucht ein Projekt eine Datei ausserhalb der Sprache? Hier ja“; die Spezifikation braucht nur den Namen, und der Punkt wird kein Satz. |
| P10 | Unter `module` und `use` liest der Prüfer einen Feldpfad als Namen eines Moduls | [[ADR-0030]] verlangt genau das vom Kapitel: „Wenn diese Formen ins Modell kommen, muss ihr Kapitel sagen, wie es einen solchen Pfad liest.“ |
| Z1 bis Z5 | Folgerungen | Abschnitt „Folgerungen aus entschiedenem Text“ |

Ein Review mit frischem Kontext hat diese Einteilung geprüft, bevor die erste Karte kommt (ADR-0047 Satz 3); was es fand und wie es eingearbeitet ist, steht im Pull Request.

## Was schon gilt

Entschieden und auf `main`:

- kern 1.1, Tabelle der Kernformen: „Definitionen | `module`, `use`, `defop`, `defrecord`, `defenum`, `definterface`, `instance`, `defisland`“. Nach [[LET-10]] (Satz 1 von [[ADR-0040]]) bindet kein Programm die Namen `module` und `use`: `E-NAME-04`.
- kern 2 Nr. 7: „`(module name)`, danach `(use a b c)` (W10; `:only`, `:as`, Sichtbarkeit: NH).“ W10 in `korpus/befunde.md` ist entschieden: „`(module name)` und danach `(use a b c)` statt `use` im Kopf des Moduls.“ und „`:only` und `:as` an `use`, Sichtbarkeit und Projektordner gehören zu NH (X2).“
- kern 2 Nr. 2: „Angaben: `:where [(Lerp t)]`, `:pure`, `:gpu` (W3, W7).“ [[ADR-0068]] (Reinheit) hält dazu fest: „"Unbekannt" heißt: keine der drei Angaben, die kern 2 Nr. 2 nennt.“ kern 2 Nr. 3 nennt am Record nur „`:version n`“.
- W6 (entschieden): „Über `defnative`, `defprocess` und `defop-` entscheiden NJ, NI und NH.“
- kern 1.4: „Eine Deklaration ist ein Ausdruck auf oberster Ebene mit großgeschriebenem Kopf; der Kopf ist der Record-Typ (W6, D1).“
- [[TICK-01]] (kern 7 Nr. 3, `decided`): „Ausdrücke auf oberster Ebene des Wurzelmoduls bilden die Island `main` im Bildtakt.“ Ganz endet der Satz in kern.md mit „(E13; K11, K12, P.3: NH)“. [[TICK-03]] ([[ADR-0023]]): „Eine Definition auf oberster Ebene des Wurzelmoduls gehört nicht zu den Ausdrücken, die die Island `main` bilden.“ [[TICK-05]] sagt dasselbe für Deklarationen. Was „auf oberster Ebene“ heißt, legt [[ADR-0024]] fest: „Auf oberster Ebene steht eine Form, die in keiner anderen Form steht, wie die Formen, die der Leser für ein Programm liefert.“
- [[ADR-0040]], die zwölf Sätze über Namen. Für Module zählen Satz 3 „E1 meint Namen im Graph: Der Name eines `defop` gilt im ganzen Programm, auch vor seiner Definition.“, Satz 4 „Heißt ein `defop` wie ein Name aus kern 1.3 oder der Bibliothek, meint dieser Name im ganzen Programm den `defop`.“ und Satz 7 „Zwei `defop` mit demselben Namen meldet der Prüfer mit `E-NAME-02` an der zweiten Definition.“ Daneben: „Was andere Module sehen, bleibt beim dritten bei NH.“ Unter „Folgen“: „Offen bleibt, was zu NH gehört: welche Namen andere Module sehen, gleiche Fallnamen in zwei Enums und Methoden von Interfaces.“ Die Gegenposition zu F3 dort: „Haskell lässt einen Namen der Prelude zu, verlangt dann aber den Modulnamen oder ein Verbergen (Haskell 2010, 5.5.2 und 5.6.2); eine solche Angabe gehörte zu NH.“ Die Regeln aus diesen Sätzen ([[DEFOP-07]], [[DEFOP-08]], [[DEFOP-11]]) sind `proposed`, ihr Wortlaut ist entschieden.
- [[ADR-0030]] unter „Folgen“: „Nach [[READ-09]] sind auch Modulpfade Feldpfade, etwa `kopffarben.painting` in `(module kopffarben.painting)` in `korpus/01-julia` und in `(use kopffarben.painting)` in `korpus/35-speichern`. Heute ändert das nichts, denn unter `module` und `use` liest der Prüfer nichts (`library`). Wenn diese Formen ins Modell kommen, muss ihr Kapitel sagen, wie es einen solchen Pfad liest.“ [[READ-08]]: „`_` ist kein Name, und ein anderes Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt, auch nicht.“ [[READ-09]]: „Jedes andere Blatt ist ein Name, wenn es keinen Punkt enthält, und sonst ein Feldpfad.“ [[LET-07]] (`interpretation`): „Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt.“
- [[ADR-0041]], Karte zu F2 (Typ `Unit` für einen `for-each` über Wirkungen): „35-speichern bleibt, wie es ist, und (when neu (for-each [x xs] (send x -> p))) geht.“ Und: „Mit `warne` aus F4 und einem Port `p` sendet dieses Programm 1, dann 2, dann die Warnung:“ `(let [_ (send 1 -> p)] (send 2 -> p) (warne "x"))`.
- `ne-abschluss.md` 9 (Schritt 5, „entschieden am 03.12.2026“), Punkt 2: „Folgen. Was wegen der Ursache ohne Wert bleibt, steht in ihr und ist keine eigene Meldung.“ und „Dasselbe gilt für Diagnosen: Ein fehlendes Modul ist eine Diagnose mit allem, was daran hängt (6.1b).“

Entschieden in den Zweigen der offenen Pakete, auf `main`, sobald sie gemergt sind:

- Typen, Records und `match` (Pull Request 191, ADR-0063; Johannes hat die 39 Regeln am 14.12.2026 angenommen, sie sind dort `decided`): REC-13 „Der Name eines Records, eines Enums, eines Falls und eines Interfaces beginnt mit einem Großbuchstaben; sonst ist es `E-NAME-04`.“; REC-14 „Ein solcher Name gilt im ganzen Programm, auch vor seiner Definition; zwei Records, Enums oder Interfaces desselben Namens und zwei Fälle desselben Namens in einem Enum sind `E-NAME-02`.“; IFACE-05 „Steht `(instance Lerp Float …)` zweimal im Programm, oder `(derive Lerp Look)` neben `(instance Lerp Look …)`, ist die zweite ein Fehler; mit F3 A auch `(derive Eq Modus)` für ein Enum, das `=` schon hat.“; IFACE-10 „Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt.“; IFACE-13 „Ein `defop` und eine Methode desselben Namens sind `E-NAME-02`.“; TYPE-08 und TYPE-09 (oben). Der Kasten `type-names` dort: „Ein Fall, der wie ein Fall eines anderen Enums heißt (H8), oder wie ein Record, ein Enum oder ein Interface, und ein Name eines Typs oder Falls, der einen Namen der Bibliothek trifft, gehören zum Namensraum (NH, ADR-0063 P11). Dort hält das Modell an.“
- Islands (Pull Request 165, ADR-0056): ISLAND-09 „Der Kopf einer Island ist ihr Name und danach Paare aus einem Schlüsselwort und seinem Wert in beliebiger Folge; jedes Schlüsselwort steht höchstens einmal, und `:tick` muss dabei sein.“; ISLAND-14 „Ein anderes Schlüsselwort, ein Schlüsselwort zum zweiten Mal und ein fehlendes `:tick` meldet der Prüfer mit `E-FORM-03`.“; ISLAND-15 „Eine Island heißt nicht `main` oder `system`; sonst meldet der Prüfer `E-NAME-05`.“; ISLAND-16 „Zwei Islands mit demselben Namen meldet der Prüfer mit `E-NAME-02`.“; ISLAND-25 „Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen.“; PORT-13 (oben); PORT-14 „Ein Name aus einem `let`, ein Parameter oder ein Eingang verdeckt kein Ziel.“; PORT-15 „Ein Ziel im Körper einer Island, das es nicht gibt, meldet der Prüfer mit `E-PORT-04`.“; PORT-17 „Ein gesendeter Wert hat den Typ des Ports; gelesen wird der Typ des Ports, mit `:all` Events dieses Typs.“ Die Empfehlung zu F7 dort sagt: „Auf oberster Ebene, in `main`, sagt das Paket nicht, was ein Ziel ist: Ob `main` Ports hat, die niemand deklariert, gehört zu NH (kern 10.3: „`main` und implizite Ports (K11, K12, P.3)“). Dort hält ein Ziel, das keine Deklaration ist und nicht `show` oder `system`, am Kasten `main-ports`.“ Der Kasten `sources` dort nennt „Islands anderer Module“ und „ein Ziel, das von `use` kommen kann“. NR-58 gibt das Paket an NH.

Was vorliegt, ohne entschieden zu sein (`korpus/befunde.md` sagt im dritten Satz seiner Einleitung: „Nichts davon ist entschieden.“):

- K11: „Module mit Ausdrücken auf oberster Ebene (implizite Island `main` mit `output`) lassen sich nicht als Szene importieren. Regel: wiederverwendbar ist nur, was `defop` ist; `output` steht nur im Wurzel-Patch.“ K12: „Implizite Island braucht implizite Ports: `(port world strokes)` legt den Eingang an.“ NF Schritt 2 hat K12 „bestätigt für Operatoren; ob der Kopf einer Island vollständig sein muss, bleibt bei NG“. H8: „Gleiche Fallnamen in zwei Enums (`Pause`): Namensraum der Fälle klären.“
- Die Befunde P.1 bis P.21 aus `korpus/projekt/`, die das Paket braucht: P.2 „das Venue kommt nicht ueber use, sondern ueber die Projektdatei oder die Kommandozeile (--venue tour). Das Programm benutzt Namen (wand, julia), die jedes Venue liefern muss.“; P.3 „nur das Wurzelmodul hat einen Koerper auf oberster Ebene (die implizite Island main). Alle anderen Module duerfen nur definieren. Sonst gaebe es mehrere main.“; P.5 „Liegen sie bei der Szene, heissen sie malen.wobble und sturm.wobble: Namen mit Modul.“; P.6 „Ein Control, das nur eine Szene intern braucht, soll im Pult nicht auftauchen und von aussen nicht setzbar sein (:private).“; P.7 (oben); P.13 „Regel-Kandidat: ein Modul mit Island darf nur vom Wurzelmodul und von Szenen benutzt werden.“; P.15 „Ohne Sichtbarkeit ist jeder Operator eines Moduls oeffentlich und taucht in der Suche des Editors und im Vorschlag des LLM auf. (defop- …) oder :private.“; P.19 „(Send world cmd (Clear)) nennt die Island world, die dieses Modul nicht benutzt (kein use abend.welt). Verweise in Aktionen muessen genauso aufgeloest werden wie im Code.“
- A2.1 und A2.2 in `korpus/aenderungen/aufgaben.md`: „`kick` steht wörtlich schon in Korpus 04. Dort ist es ein Name in einem `let` und nicht benutzbar. Was ein anderes Modul braucht, muss ein Operator oder ein Port sein.“ und „`(use korpus.audio)` bringt die Island `ohr` und das Gerät `line-in` mit. Ein `use` hat also Wirkung nach außen (K11).“
- `nf-abschluss.md` 4 Punkt 4: „Dass ein Operator nur lesen kann, was in seinem Modul sichtbar ist (`use`, wie in A2), ist ein Vorschlag an NH.“
- Spezifikation v0.2 (`spec-v0.2.md`), vom Korpus in der Schreibweise abgelöst (W10): `use` im Kopf des Moduls mit `:only` und `:as`, „Privat ist Standard, `:pub` exportiert. Referenzen zwischen Dateien über Namen (`br/soft-brush`).“ `abgleich.md` 2.3 hält fest, dass der Korpus anders schreibt: „Privat ist Standard, `:pub` exportiert“ gegen „Korpus: alles öffentlich, privat mit `defop-` (1-mal), P.15. `:pub` 0-mal.“

## Die Module der Beispiele

Die Beispiele unter den Karten benutzen diese Module. Das hier ist eine Auflistung, kein Programm: Jeder Block ist ein Modul. Ein Programm ist das Wurzelmodul `haupt` in der Tabelle, darunter jedes Modul, das es erreicht, getrennt durch `;; ---` (T1). Gezählt wird eine Form je Zeile.

```fuga
(module fx)
(defop helfer [(x Float)] -> Float (* x 10.0))
(defop glow [(x Float)] -> Float (* (helfer x) 0.5))
```

```fuga
(module licht)
(defop glow [(x Float)] -> Float (+ x 0.5))
```

```fuga
(module stat)
(defop sum [(xs (List Int))] -> Int 0)
```

```fuga
(module mitte)
(use stat)
(defop drei [] -> Int (sum [1 1 1]))
```

```fuga
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga
(module anzeige)
(use takt)
(defop stand [] -> Int (port zaehl n))
```

```fuga
(module deko)
(defop hell [] -> Float 0.5)
(* (hell) 2.0)
```

```fuga
(module farben)
(defenum Farbe (Rot) (Blau))
```

`(glow 1.0)` aus `fx` ergibt 5.0, aus `licht` 1.5. `sum` aus `stat` gibt immer 0, das eingebaute `sum` aus kern 1.3 summiert. `(port zaehl n)` ergibt Tick für Tick 0, 1, 1, 1. Die Module rechnen mit `*` und `+`; dass sie diese Operatoren ohne `use` sehen, ist Empfehlung A von F2. Unter F2 B schriebe jedes von ihnen `(use core)` oder das Modul, das NM für die Operatoren nennt.

## Die Fragen mit Karte

### F1 Hat jedes Modul seine eigenen Namen? (Karte 1)

**Die Frage.** Definieren zwei Module denselben Namen, ist das ein Fehler, oder hat jedes Modul seinen eigenen? Und wo gilt ein Name, den ein Modul definiert: in seinem Modul, in jedem Modul, das es benutzt, oder im ganzen Programm? [[ADR-0040]] hat für den Namen eines `defop` „im ganzen Programm“ gesagt (Satz 3 und 4) und zwei `defop` desselben Namens zum Fehler gemacht (Satz 7), als ein Programm noch eine Datei war, und das Andere an NH gegeben: „Was andere Module sehen, bleibt beim dritten bei NH.“ Für Records, Enums, Fälle und Interfaces sagt REC-14 im Zweig von 191 beides, „im ganzen Programm“ und `E-NAME-02`; für Methoden gilt nach IFACE-10, was für einen `defop` gilt, und IFACE-13 macht einen `defop` und eine Methode desselben Namens zum Fehler.

**Antworten.**

- **A: Jedes Modul hat seine eigenen Namen.** Der Name eines `defop`, eines Records, eines Enums, eines Falls, eines Interfaces und einer Methode gilt in seinem Modul, dort auch vor seiner Definition, und in jedem Modul, in das `use` ihn bringt (wie, sagt F3). „Im ganzen Programm“ in [[DEFOP-07]], [[DEFOP-08]] und REC-14 heißt dann: in diesen Modulen. `E-NAME-02` nach [[DEFOP-11]], REC-14 und IFACE-13 gilt für zwei Definitionen in einem Modul; zwei Module dürfen denselben Namen definieren, und zwei Records, Enums oder Interfaces desselben Namens in zwei Modulen sind zwei verschiedene Typen und Interfaces. Islands und Deklarationen nimmt F4 aus.
- **B: Ein Namensraum für das ganze Programm.** Die Sätze gelten wörtlich: Jeder Name gilt in allen Modulen des Programms, zwei Module mit demselben Namen sind `E-NAME-02`, und ein `defop`, der wie ein Name der Bibliothek oder aus kern 1.3 heißt, verdeckt ihn in jedem Modul. `use` holt dann nur Module ins Programm; welche Namen ein Modul sieht, entscheidet es nicht.

**Empfehlung A.** Mit B hängt, was ein Name in einem Modul meint, an jedem anderen Modul des Programms, auch an einem, das man nie geöffnet hat. Das ist genau der Fall, den [[ADR-0040]] unter B von F3 schon im Korpus fand: „27-bloom definiert einen eigenen `bloom`, den 02-partikel aus der Bibliothek ruft. Unter B und C ist 27 richtig; kern 10.4 schickt die gleichen Namen mit zwei Bedeutungen an NH, NI und NM.“ Unter B ruft jedes Programm, zu dem 27 und 02 gehören, in 02 den `bloom` aus 27, ohne dass sich in 02 etwas ändert; unter A ruft 02 weiter den der Bibliothek, solange es 27 nicht benutzt. In VL (vvvv gamma) gilt dasselbe wie unter A: „Each document can only see the nodes that can be found in the list of its dependecies“, und zwei Dokumente, die einander nicht nennen, dürfen gleiche Namen tragen. A ändert keinen versiegelten Text. Es liest aber „im ganzen Programm“ in drei Sätzen enger ([[DEFOP-07]] und [[DEFOP-08]], deren Wortlaut aus [[ADR-0040]] entschieden ist, und REC-14, das entschieden ist; IFACE-10 trägt es auf Methoden), und es beschränkt `E-NAME-02` in drei Sätzen auf ein Modul ([[DEFOP-11]], REC-14, IFACE-13); deshalb ist es eine Karte.

**Beispiele.** Die Werte gelten unter A in jedem Tick; unter B steht der Befund nach [[DEFOP-11]] oder REC-14. Die Module `a` und `b` stehen unter der Tabelle.

| Wurzelmodul | A | B |
| --- | --- | --- |
| `(module haupt)` `(use fx)` `(defop helfer [(x Float)] -> Float (+ x 1.0))` `(glow 1.0)` | 5.0: `glow` aus `fx` ruft `helfer` aus `fx` | `E-NAME-02`: zwei `defop` namens `helfer` |
| `(module haupt)` `(use fx)` `(defop helfer [(x Float)] -> Float (+ x 1.0))` `(helfer 1.0)` | 2.0: der eigene `helfer` (F3) | `E-NAME-02` |
| `(module haupt)` `(use mitte)` `(+ (sum [1 2 3]) (drei))` | 6: `haupt` sieht das eingebaute `sum`; nur `mitte` sieht das aus `stat`, und `(drei)` ist 0 | 0: Der `sum` aus `stat` meint nach [[DEFOP-08]] im ganzen Programm den `defop` |
| `(module haupt)` `(use a b)` `(+ (fa) (fb))` | 1.5; `P` meint in `a` und in `b` je das eigene, und es sind zwei Typen | `E-NAME-02` nach REC-14 |
| `(module haupt)` `(use a b)` `(let [p (P :x 1.0)] p.x)` | `E-NAME-06` in Zeile 3: `P` kommt aus `a` und aus `b` (F3) | `E-NAME-02` nach REC-14 |

In `a` steht `(defrecord P (x Float))` und `(defop fa [] -> Float (let [p (P :x 0.5)] p.x))`, in `b` `(defrecord P (x Float) (y Float))` und `(defop fb [] -> Float (let [p (P :x 0.25 :y 1.0)] p.y))`.

**Gegenposition.** B ist einfacher zu erklären und zu bauen: ein Name, eine Bedeutung, wie heute in einer Datei. Wer ein Programm liest, muss unter B nie fragen, aus welchem Modul ein Name kommt. Die Fälle, in denen A hilft, sind unter B Fehler, die der Prüfer meldet (zwei `defop` gleichen Namens), bis auf einen: dass ein eigener `defop` einen Namen der Bibliothek in einem Modul verdeckt, das ihn nie benutzt. Den meldet B nicht, und deshalb empfehle ich A.

**Folgen unter A, die du nicht einzeln entscheidest.**

- Die Stelle nach ND N8 nennt den Operator beim Namen: „Eine Stelle ist ein Vektor von Segmenten in dieser Reihenfolge: Island, Bindung, Operator (mit Nummer, wo nötig), Element-Schlüssel, Zweig, Schritt, Name.“ Tragen zwei Module denselben Namen, muss das Segment „Operator“ auch das Modul nennen. N8 lässt die Schreibweise offen („Die endgültige Zeichenfolge legt Stufe 0 am Testkorpus aus Fassungspaaren fest.“); ein neues Segment kommt nicht dazu. Wie das Segment das Modul schreibt, gehört mit dem Kasten `hints` zu einem späteren Paket „Ablauf eines Swaps“; was ein Swap als neuen Code zählt, wenn ein `defop` von einem Modul in ein anderes wandert, zum Paket Speichern und Laden (Pull Request 211).
- Für Methoden gilt es durch IFACE-10 von selbst.
- [[DEFOP-09]] (eine Bindung verdeckt einen `defop`) und [[DEFOP-13]] gelten unverändert; sie sprechen von dem Namen, den das Modul sieht.
- Im Korpus schreibt `projekt/pult.fuga` in Zeile 13 `(Clear)` aus `abend.welt`, ohne es zu benutzen, und `projekt/tests/szenen.fuga` in Zeile 17 `(Beat :strength 1.0)` aus `abend.klang`, das es nur über `abend.szenen.sturm` erreicht (P6). Unter A ist beides `E-NAME-07`, gegen [[ADR-0010]] Satz 3. Beide Zeilen stehen unter Formen der Bibliothek (`Row` und `Button`, `Test`), unter denen das Modell nicht urteilt ([[ADR-0010]] Satz 1); die Einträge unter `expects` kommen mit dem Paket, das diese Formen bringt (Abschnitt „Der Korpus unter den Empfehlungen“).

**Neue Sätze.** N1 bis N4 im Abschnitt „Wortlaut“.

### F2 Sieht jedes Modul die Bibliothek ohne `use`? (Karte 2)

**Die Frage.** Die Bibliothek hat Module: Der Korpus schreibt `(use core)` in allen 82 Dateien von `korpus/`, dazu `gpu`, `show`, `stage`, `files` und andere. Welches Modul der Bibliothek welchen Namen trägt, sagt NM, und das ist offen. Muss ein Modul ein Modul der Bibliothek mit `use` holen, bevor es dessen Namen schreiben darf? Das betrifft auch die Operatoren: „Die Operatoren gehören der Bibliothek, nicht dem Kern.“ ([[20-expressions]], Abschnitt „Operatoren“), und kern 1.3 nennt `+` oder `*` nicht. Entschiedener Text spricht von den Namen der Bibliothek, ohne ein Modul zu nennen ([[DEFOP-08]]).

**Antworten.**

- **A: Die ganze Bibliothek ist sichtbar.** Jedes Modul sieht ohne `use` die Kernformen, die Köpfe der Umschreibungen, jeden eingebauten Namen (die Namen aus kern 1.3, die Fälle `Ok`, `Err`, `Some` und `None`, die eingebauten Typen) und jeden Namen der Bibliothek. Ein `use` eines Moduls der Bibliothek ist erlaubt und bringt ohne `:as` (F6) nichts dazu; die Module der Bibliothek ordnen ihre Namen, verstecken sie aber nicht.
- **B: Die Bibliothek nur über `use`.** Ohne `use` sieht ein Modul die Kernformen, die Köpfe der Umschreibungen, die eingebauten Namen und das Eigene; einen Namen der Bibliothek erst, wenn es dessen Modul benutzt. Bis NM die Module nennt, hält das Modell an jedem Namen der Bibliothek in einem Modul an, auch an `*`, am Kasten `library-modules`. Einen Namen der Bibliothek ohne `use` meldete der Prüfer danach mit `E-NAME-07`; dessen Satz (N13) spricht nur von Modulen des Programms und wüchse dafür um die Module der Bibliothek.
- **C: Ein Modul der Bibliothek ist immer sichtbar, die anderen über `use`.** Wie die Prelude in Haskell oder `clojure.core`: `core` bringt jedes Modul von selbst mit, `gpu`, `show` und die anderen erst mit `use`. Welche Namen in `core` stehen, sagt NM; bis dahin hält das Modell wie unter B an.

**Empfehlung A.** Was entschieden ist, behandelt die Bibliothek als eine Menge von Namen: [[DEFOP-08]] sagt „wie ein Name aus kern 1.3 oder der Bibliothek“, ohne ein Modul, und [[LET-08]] verdeckt, „was derselbe Name ohne Bindung meint“; die Erklärung dort zählt dazu „die Namen der Bibliothek“, ohne ein Modul. A braucht keine Antwort von NM, damit ein Modul rechnet, und die Beispiele dieses Pakets rechnen mit dem Bau. Unter B und C hinge jedes Modul, das `+` schreibt, an einer Liste, die es noch nicht gibt, und bis dahin rechnete kein Beispiel aus mehreren Modulen. Ein Name der Bibliothek kann unter A nie einen Namen des Projekts stören: Den eigenen verdeckt er nach [[DEFOP-08]] nicht, und den aus einem benutzten Modul nach F3 A auch nicht. Weil der Korpus überall `(use core …)` schreibt und B das so liest, wie es dasteht, ist es ein Zweifel.

**Beispiele.** Unter B und C steht der Wert, den das Modell nennt, sobald NM die Module kennt und `*` in `core` steht; bis dahin ist es nicht bestimmt.

| Wurzelmodul | A | B | C |
| --- | --- | --- | --- |
| `(module haupt)` `(* 2.0 3.0)` | 6.0 | `E-NAME-07` in Zeile 2, mit dem Vorschlag `(use core)` | 6.0 |
| `(module haupt)` `(use core)` `(* 2.0 3.0)` | nicht bestimmt (`library-modules`, P4), bis NM die Module der Bibliothek nennt; dann 6.0 | ebenso | ebenso |
| `(module haupt)` `(sum [1 2 3])` | 6: `sum` ist eingebaut (kern 1.3) | 6 | 6 |
| `(module haupt)` `(use fx)` `(glow 1.0)`, `fx` wie oben ohne `use` | 5.0 | `E-NAME-07` in `fx` an `*` | 5.0 |
| ein Programm ohne `(module …)`: `(* 2.0 3.0)` | 6.0 | 6.0 (P1) | 6.0 |

**Gegenposition.** B nimmt den Korpus beim Wort: Jede Datei sagt mit ihren `use`, aus welchen Teilen der Bibliothek sie schöpft, und der Editor und ein Sprachmodell schlagen nur vor, was ein Modul benutzt (P.15 sagt das für Operatoren des Projekts). Unter A ist `(use core)` in allen 82 Dateien überflüssig, und sobald die Bibliothek wächst, sieht jedes Modul alle ihre Namen. C liegt dazwischen und folgt den meisten Sprachen; es braucht von NM eine Liste für `core`. Für die Sprache wiegt B oder C schwerer als für das Modell; nur kann das Modell unter beiden erst nach NM rechnen.

**Folgen unter A.** P1 braucht keine eigene Regel für die Bibliothek mehr. Ein `use` eines Moduls, das nicht im Programm steht, kann ein Modul der Bibliothek oder ein fehlendes sein; bis NM die Module der Bibliothek nennt, hält das Modell dort am neuen Kasten `library-modules` an (P4). Das trifft jede Datei des Korpus an `(use core …)`, wie sie heute schon an `library` anhält.

**Neue Sätze.** N5 und N6.

### F3 Was bringt `(use m)`, und was gilt bei gleichen Namen? (Karte 3)

**Die Frage.** Nur unter F1 A. Holt `(use fx)` die Namen von `fx` ohne Vorsatz herein, sodass `(glow 1.0)` geht, oder nur mit Vorsatz? Was gilt, wenn zwei benutzte Module denselben Namen bringen, wenn das Modul ihn selbst definiert, und wenn er wie ein eingebauter Name oder einer der Bibliothek heißt? kern 2 Nr. 7 und W10 nennen `:only` und `:as` und geben sie an NH; `:as` hat eine eigene Karte (F6).

**Antworten.**

- **A: ohne Vorsatz; das Eigene verdeckt; gleiche Namen erst beim Gebrauch ein Fehler.** `(use m)` bringt jeden öffentlichen Namen von `m` ohne Vorsatz, `(use m :only [a b])` nur `a` und `b`. Ein eigener `defop`, Record, Enum, Fall, ein eigenes Interface oder eine eigene Methode verdeckt im ganzen Modul einen Namen, den `use` bringt, wie [[DEFOP-08]] es für einen Namen der Bibliothek sagt. Ein Name, den `use` aus einem Modul des Projekts bringt, verdeckt einen gleichen eingebauten Namen oder einen der Bibliothek; das ist [[DEFOP-08]], gelesen mit F1 A. Bringen zwei `use` denselben Namen ohne Vorsatz, ist jeder Gebrauch dieses Namens ohne Vorsatz `E-NAME-06`, an der Stelle des Gebrauchs. Ein Name, den ein Modul des Programms trägt, den dieses Modul aber nicht sieht, ist `E-NAME-07`, mit dem `use` als Vorschlag.
- **B: Namen aus dem Projekt nur mit Vorsatz.** Ein Modul des Projekts bringt seine Namen nur als `x/name`; `x` ist der letzte Teil des Modulnamens (`fx/glow`, `pinsel/zeichne-striche`). Zwei gleiche Namen können nicht zusammenstoßen.
- **C: wie A, aber der Fehler steht am `use`.** Bringen zwei `use` denselben Namen ohne Vorsatz, ist das zweite `use` `E-NAME-06`, auch wenn das Modul den Namen nie gebraucht, außer es definiert ihn selbst.
- **D: wie A, aber ein Name aus dem Projekt verdeckt keinen der Bibliothek.** Trifft ein Name, den `use` aus einem Modul des Projekts bringt, einen eingebauten Namen oder einen der Bibliothek, ist jeder Gebrauch ohne Vorsatz `E-NAME-06`. Nur im eigenen Modul verdeckt ein `defop` den Namen der Bibliothek ([[DEFOP-08]]).

**Empfehlung A.** Der Korpus ruft Namen aus anderen Modulen durchweg ohne Vorsatz: `show.fuga` ruft `(malen)`, `(sturm)` und `(finale)` aus drei Modulen, `malen.fuga` ruft `zeichne-striche` aus `abend.lib.pinsel`, 07-szenen `(partikel-szene)`; kein `use` im Korpus hat `:only` oder `:as`. B verlangt an jeder dieser Stellen einen Vorsatz. Zwischen A und C entscheidet, ob ein Zusammenstoß, den niemand benutzt, ein Fehler ist: Unter C macht ein neuer Name in einem Modul jedes Modul falsch, das dieses und ein anderes Modul mit demselben Namen benutzt, auch wo der Name nie vorkommt. Unter A trifft es nur, wer den Namen ohne Vorsatz schreibt, und die Meldung sagt, welche zwei Module ihn bringen. So hält es auch Haskell 2010 (5.5.2: ein Name, der aus zwei Modulen kommt, ist erst beim Gebrauch mehrdeutig), und die Anleitung „How to ns“ für Clojure rät, Namen anderer Namensräume mit einem Kürzel zu schreiben statt sie alle hereinzuholen; das erlaubt F6 A, ohne es zu verlangen. Zwischen A und D entscheidet [[DEFOP-08]]: Es sagt, dass ein Name des Projekts einen der Bibliothek verdeckt, und F1 A liest „im ganzen Programm“ dort wie in [[DEFOP-07]] als „in seinem Modul und dort, wohin `use` ihn bringt“. D läse denselben Satz für das eigene Modul anders als für die benutzenden. Und unter D trifft jeder neue Name der Bibliothek, den ein Modul des Projekts schon hat, jedes Modul, das jenes benutzt, mit `E-NAME-06`; unter A ändert eine neue Fassung der Bibliothek nichts an einem Programm, das sie nicht ruft.

**Beispiele.** Die Module stehen oben; `E-NAME-07` nennt das `use`, das fehlt, unter B den Vorsatz.

| Wurzelmodul | A | B | C | D |
| --- | --- | --- | --- | --- |
| `(module haupt)` `(use fx)` `(glow 1.0)` | 5.0 | `E-NAME-07` in Zeile 3; `(fx/glow 1.0)` ergibt 5.0 | 5.0 | 5.0 |
| `(module haupt)` `(use fx licht)` `(glow 1.0)` | `E-NAME-06` in Zeile 3: `glow` kommt aus `fx` und aus `licht` | `E-NAME-07` in Zeile 3 | `E-NAME-06` in Zeile 2 | wie A |
| `(module haupt)` `(use fx licht)` `(helfer 1.0)` | 10.0 | `E-NAME-07` in Zeile 3 | `E-NAME-06` in Zeile 2, obwohl `glow` nie vorkommt | 10.0 |
| `(module haupt)` `(use fx licht)` `(defop glow [(x Float)] -> Float x)` `(glow 1.0)` | 1.0: der eigene `glow` | 1.0 | 1.0 | 1.0 |
| `(module haupt)` `(use fx :only [glow])` `(helfer 1.0)` | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 |
| `(module haupt)` `(use fx :only [weich])` `1` | `E-NAME-07` in Zeile 2: `fx` hat keinen Namen `weich` | ebenso | ebenso | ebenso |
| `(module haupt)` `(use stat)` `(sum [1 2 3])` | 0: `sum` aus `stat` verdeckt den eingebauten | 6; `(stat/sum [1 2 3])` ergibt 0 | 0 | `E-NAME-06` in Zeile 3 |
| SZ-07 mit SZ-06 in Fassung B, `(smooth licht 0.05)` in Zeile 56 des Programms | der `smooth` aus SZ-06, „gedacht für etwas anderes“ | der `smooth` der Bibliothek | wie A | `E-NAME-06` in Zeile 56 |

**Gegenposition.** B macht jeden Namen eindeutig, ohne dass der Prüfer je über einen Zusammenstoß urteilen muss, und ein Leser sieht an jedem Aufruf, woher er kommt. Das hat Gewicht für die Suche im Editor und für ein Sprachmodell, das Code vorschlägt (P.15). Der Preis ist jede Zeile des Korpus, die heute einen Namen aus einem anderen Modul ruft. C meldet früh, aber auch, was nie stört. D fängt die letzte Zeile der Tabelle: Unter A ruft SZ-07 nach Änderung 2 von SZ-06 still einen anderen `smooth`, ohne dass sich in SZ-07 etwas ändert; SZ-06 erwartet zu dieser Änderung nur für sich selbst „nichts ändert sich“. Unter D meldet der Prüfer es in SZ-07.

**Folgen unter A, die du nicht einzeln entscheidest.**

- [[LET-08]], [[DEFOP-09]] und [[DEFOP-13]] gelten für einen Namen aus `use` wie für jeden Namen ohne Bindung: Ein `let` oder ein Parameter verdeckt ihn.
- Ein Kopf einer Umschreibung (kern 1.2, `try`, `frame`) ist nach [[LET-11]] ein Name „wie die der Bibliothek“; für einen gleichnamigen Namen aus `use` gilt daher, was A für Namen der Bibliothek sagt. Satz 8 von [[ADR-0040]] bleibt: „Ein Name, den eine Umschreibung einsetzt, meint immer den Operator des Kerns oder der Bibliothek, auch wo das Programm denselben Namen bindet oder definiert.“
- Islands und Deklarationen verdeckt ein eigener Name nicht; für sie gilt F4.
- `E-NAME-06` und `E-NAME-07` sind neue Codes.

**Neue Sätze.** N7 bis N13.

### F4 Gelten Namen von Islands und Deklarationen je Modul? (Karte 4)

**Die Frage.** Eine Island (`defisland`) und eine Deklaration (`Control`, `Camera`, `OscOut`, `Cues`, `Stored` …) haben einen Namen, den andere lesen: `(port world strokes)`, `(control wobble)`, `:from pult`, ein `send` an `qlab`. Sieht ein Modul diese Namen nur über `use`, wie die Namen aus F1? Und dürfen zwei Module eine Island oder eine Deklaration gleichen Namens haben?

**Antworten.**

- **A: sichtbar über `use`, eindeutig im Programm.** Ein Modul sieht eine Island oder Deklaration, wenn es sie selbst hat oder ein Modul benutzt, das sie hat; F3 gilt für sie wie für jeden Namen, nur verdeckt ein eigener Name sie nicht. Zwei Islands, zwei Deklarationen oder eine Island und eine Deklaration desselben Namens sind `E-NAME-02`, auch in verschiedenen Modulen; dann steht der Befund an beiden.
- **B: je Modul, wie ein `defop`.** Zwei Module dürfen beide eine Island `klang` oder ein Control `wobble` haben; jedes meint das eigene, andere Module schreiben `x/wobble`. Die Ordnung der Islands, das Journal und das Pult brauchen dann das Modul im Namen.
- **C: im ganzen Programm sichtbar, ohne `use`, und eindeutig.** Wie A, aber jedes Modul sieht jede Island und jede Deklaration des Programms.

**Empfehlung A.** B widerspricht entschiedenen Sätzen aus dem Paket Islands: ISLAND-25 ordnet Islands „nach ihrem Namen“, und das ist nur eine Ordnung, wenn kein Name zweimal vorkommt; ISLAND-16 meldet zwei Islands desselben Namens. Die Stelle nach ND N8 entscheidet dagegen nichts: Unter B müsste das Segment „Island“ das Modul nennen, so wie unter F1 A das Segment „Operator“, und N8 lässt die Schreibweise beider offen. Unter A bleiben ISLAND-16 und ISLAND-25, wie sie sind, und ein Journal, ein Pult oder ein `Stored` nennt eine Island oder ein Control ohne Modul. Zwischen A und C entscheidet der Vorschlag aus `nf-abschluss.md` 4 Punkt 4: „Dass ein Operator nur lesen kann, was in seinem Modul sichtbar ist (`use`, wie in A2), ist ein Vorschlag an NH.“ A nimmt ihn an. Dann sieht man an den `use` eines Moduls, welche Islands und Controls es lesen kann, und P.19 bekommt die Antwort, die es selbst fordert: „Verweise in Aktionen muessen genauso aufgeloest werden wie im Code.“ Im Korpus trifft das `projekt/pult.fuga`: Es braucht ein `(use abend.welt)`, unter A für `world` und `Clear`, unter C für `Clear` (F1). Die Namen, die das Venue liefert (`wand` und `julia` in `show.fuga` Zeile 18 und 19, `huion` in `show.fuga` Zeile 19 und `welt.fuga` Zeile 14, `par` in `licht.fuga`), kommen nach P.2 nicht über `use`, sondern über das Projekt; was ein Modul vom Venue sieht, sagt dieses Paket nicht (Abschnitt „Nicht in diesem Paket“). Was A kostet, zeigt P.5: zwei Szenen können nicht je ein eigenes Control `wobble` haben; sie heißen dann `malen-wobble` und `sturm-wobble`. Unter A und C bekommt 38-ausfall einen Befund, den es nach [[ADR-0010]] Satz 3 nicht bekommt: Es trägt eine Island `world`, und das Modul aus 01-julia, das es in Zeile 8 benutzt, auch.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(module haupt)` `(use takt)` `(port zaehl n)` | 0, 1, 1, 1 | 0, 1, 1, 1 | 0, 1, 1, 1 |
| `(module haupt)` `(use anzeige)` `(port zaehl n)`; `anzeige` benutzt `takt` | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | 0, 1, 1, 1 |
| `(module haupt)` `(use anzeige)` `(stand)` | 0, 1, 1, 1: `anzeige` sieht `zaehl` | ebenso | ebenso |
| `(module haupt)` `(use takt)` `(defisland zaehl :tick 60 :out [(n Int :init 5)] (send 2 -> n))` `(port zaehl n)` | `E-NAME-02` in Zeile 3 und an der Island in `takt` | 5, 2, 2, 2: die eigene Island; beide laufen | `E-NAME-02` wie A |
| SZ-07 benutzt `szenario.rueckkopplung` (SZ-04); beide haben `(Camera kamera :device 0)` | `E-NAME-02` in SZ-07 Zeile 9 und SZ-04 Zeile 4 | zwei Kameras am Gerät 0; `kamera` meint in SZ-07 die eigene | `E-NAME-02` wie A |
| 38-ausfall (Zeile 28) und 01-julia (Zeile 31) haben je `(defisland world …)`; 38-ausfall benutzt 01-julia in Zeile 8 | `E-NAME-02` an beiden; der Treiber meldet `38-ausfall E-NAME-02@28` und `38-ausfall E-NAME-02@8` (T1) | zwei Islands `world`; jedes Modul meint die eigene | wie A |
| `projekt/pult.fuga` Zeile 13: `(Send world cmd (Clear))`, ohne `use abend.welt` | `E-NAME-07` in Zeile 13, für `world` und für `Clear`, sobald das Modell `Row`, `Button` und `Send` kennt; bis dahin urteilt es darunter nicht ([[ADR-0010]] Satz 1) | ebenso | ebenso, nur für `Clear` |
| ein `(Control wobble …)` in `abend.szenen.malen` und eines in `abend.szenen.sturm` (P.5) | `E-NAME-02` an beiden | zwei Controls; das Pult schreibt `m/wobble` und `s/wobble` | `E-NAME-02` an beiden |

In der vierten Zeile steht der Befund unter A an beiden Islands, weil zwischen zwei Modulen keine die zweite ist; in einem Modul steht er an der zweiten, wie [[DEFOP-11]] es sagt und wie das Modell im Zweig von 165 zwei Islands meldet (Zeile 2); ISLAND-16 selbst nennt keine Stelle. Die Zeilen mit Deklarationen kann das Modell erst rechnen, wenn es Deklarationen kennt (NG, NK); bis dahin hält es an ihnen am Kasten `library` an.

**Gegenposition.** P.5 sagt selbst, wofür B gut wäre: Szenen, die ihre Controls mitbringen, ohne sich um die Namen anderer Szenen zu kümmern, wie Module mit eigenen `defop`. Unter A muss, wer zwei fertige Module zusammen benutzt, sie umbenennen, wenn beide ein Control `tempo` haben. C wäre am nächsten an P.5s „globale Variablen der Show“ und braucht für Controls kein `use`, verliert aber, was der Vorschlag aus NF will: am Kopf eines Moduls zu sehen, was es liest. B vermeidet auch den Befund in 38-ausfall.

**Folgen unter A.** A2.2 gilt: Ein `use` bringt Islands und Geräte ins Programm, und jede gibt es nach P2 einmal. Ein `Stored` ist eine Deklaration; sein Name ist im Programm eindeutig und braucht kein Modul. Der Kasten `sources` aus 165 nennt „Islands anderer Module“ und „ein Ziel, das von `use` kommen kann“; was ein Programm von einer Island eines anderen Moduls liest, rechnet das Modell nach dem Bau wie das einer eigenen, und an Deklarationen hält es weiter an (NG).

**Neue Sätze.** N14 bis N16.

### F5 Dürfen zwei Enums eines Moduls denselben Fall haben? (Karte 5)

**Die Frage.** H8: „Gleiche Fallnamen in zwei Enums (`Pause`): Namensraum der Fälle klären.“ REC-14 meldet zwei Fälle desselben Namens in einem Enum und zwei Records, Enums oder Interfaces desselben Namens; von zwei Enums mit demselben Fall sagt es nichts, und von einem Fall, der wie ein Record heißt, auch nicht. Dort hält das Modell im Zweig von 191 am Kasten `type-names` an. 16-abend hat den Fall umgangen: „(Pause) als Fall in OpCmd und in Betrieb waere ein Namenskonflikt.“ und schreibt `(Anhalten)`; SZ-07 übernimmt das.

**Antworten.**

- **A: Ein Namensraum je Modul.** In einem Modul sind zwei Fälle desselben Namens, auch aus zwei Enums, `E-NAME-02`, ebenso ein Fall, der wie ein Record, ein Enum oder ein Interface heißt. Zwischen zwei Modulen gilt F3.
- **B: Der erwartete Typ wählt den Fall.** `(Pause)` meint den Fall des Enums, das die Stelle erwartet, und ein Muster `((Pause) …)` den des Enums, über das der `match` geht. Erwartet die Stelle keines der beiden Enums, ist es `E-NAME-06`. Ein Fall, der wie ein Record, ein Enum oder ein Interface heißt, bleibt `E-NAME-02`.

**Empfehlung A.** So hat der Korpus gedacht, als er `(Anhalten)` schrieb, und so liest man einen Fall ohne Typen: `(Pause)` meint in einem Modul immer dasselbe. Unter B hängt, was ein Muster meint, am Typ des Werts, über den der `match` geht, und ein Leser braucht den Prüfer, um es zu wissen. A ist auch die kleinere Regel: REC-14 meldet gleiche Namen schon für Typen und für Fälle in einem Enum; A dehnt das auf alle großgeschriebenen Namen eines Moduls. Weil [[ADR-0040]] die Frage ausdrücklich NH gegeben hat und B gut begründet ist (16-abend ginge mit `(Pause)` in beiden Enums), ist es ein Zweifel.

**Beispiele.** In einem Modul, ohne `(module …)`.

| Programm | A | B |
| --- | --- | --- |
| `(defenum OpCmd (Go) (Pause))` `(defenum Betrieb (Aus) (Pause))` `(match (Go) ((Go) 1) (_ 2))` | `E-NAME-02` in Zeile 2 | 1 |
| `(defenum OpCmd (Go) (Pause))` `(defenum Betrieb (Aus) (Pause))` `(match (Pause) ((Pause) 1) (_ 2))` | `E-NAME-02` in Zeile 2 | `E-NAME-06` in Zeile 3: keine Stelle erwartet eines der Enums |
| `(defrecord Rot (x Float))` `(defenum Ampel (Rot) (Gruen))` `1` | `E-NAME-02` in Zeile 2 | `E-NAME-02` in Zeile 2 |
| zwei Module mit je einem Enum mit `(Pause)`; `haupt` benutzt beide und schreibt `(match (Pause) ((Pause) 1) (_ 2))` | `E-NAME-06` (F3) | `E-NAME-06`: kein Typ wählt |

**Gegenposition.** B erspart Namen wie `(Anhalten)`, wo zwei Automaten denselben Zustand haben, und SZ-07 könnte `(Pause)` für das Kommando und für den Betrieb schreiben. A zwingt, einen der beiden umzubenennen, auch wo der Typ es eindeutig machte.

**Folge.** Mit F5 und F11 fällt der Kasten `type-names` aus 191.

**Neue Sätze.** N17 und N18.

### F6 Gibt es Namen mit Vorsatz, `(use m :as x)` und `x/name`? (Karte 6)

**Die Frage.** Nur unter F3 A, C oder D. kern 2 Nr. 7 und W10 nennen `:as` an `use` und geben es NH. Gibt es Namen mit Vorsatz, und wie liest der Prüfer sie? Mit einem Punkt ginge es nicht: [[READ-09]] macht aus `l.glow` einen Feldpfad, das Feld `glow` des Namens `l`. Spezifikation v0.2 schrieb Namen zwischen Dateien mit `/` (`br/soft-brush`). Heute ist `l/glow` ein gewöhnlicher Name ([[READ-09]]), und `2/60` in `korpus/11-zwei-rechner` Zeile 15 ist nach [[READ-08]] kein Name, weil es mit einer Ziffer beginnt; was es ist, fragt [[NR-43]] (Paket Restfragen, Karte 6).

**Antworten.**

- **A: ja, `x/name`.** `(use m :as x)` bringt jeden öffentlichen Namen von `m` als `x/name` und keinen ohne Vorsatz. Ein Name, in dem zwischen zwei Zeichen ein `/` steht, ist ein Name mit Vorsatz und meint `name` aus dem Modul, das ein `use` dieses Moduls mit `:as x` nennt. Ob er groß- oder kleingeschrieben ist, zählt nach dem Teil hinter dem `/`: `fa/Farbe` ist an der Stelle eines Typs ein Typ, `(fa/Rot)` ein Fall. Einen Namen mit Vorsatz bindet kein `let`, kein Parameter und keine Definition (`E-NAME-04`). Ohne passendes `:as`, oder wenn das Modul den Namen nicht öffentlich trägt, ist es `E-NAME-07`.
- **B: kein `:as`.** `use` kennt nur `:only`; `:as` ist `E-MODUL-02`. `l/glow` bleibt ein gewöhnlicher Name. Zwei gleiche Namen aus zwei Modulen löst man mit `:only` oder mit einem eigenen Namen.

**Empfehlung A.** kern 2 Nr. 7 und W10 nennen `:as` als Teil von `use`, dessen Bedeutung NH gibt. Unter F3 A ist ein Zusammenstoß ein Fehler beim Gebrauch, und ohne `:as` kann ein Modul `glow` aus `fx` und aus `licht` nur über ein drittes Modul zugleich rufen. Ein Feldpfad mit Vorsatz geht unter A wie jeder andere: `f/p.x` ist das Feld `x` des Namens `f/p` ([[READ-09]], [[LET-07]]). Der Konflikt liegt bei [[TYPE-08]] und [[TYPE-09]], deren Wortlaut [[ADR-0036]] entschieden hat: Sie lesen einen Namen nach seinem ersten Zeichen, und `fa/Farbe` beginnt klein; A zählt stattdessen den Teil hinter dem `/`. Dasselbe gilt für den großgeschriebenen Kopf einer Deklaration (kern 1.4) und für REC-13. Deshalb ist es eine Karte.

**Beispiele.** `fx`, `licht` und `farben` stehen oben.

| Wurzelmodul | A | B |
| --- | --- | --- |
| `(module haupt)` `(use fx :as f)` `(f/glow 1.0)` | 5.0 | `E-MODUL-02` in Zeile 2 |
| `(module haupt)` `(use fx)` `(use licht :as l)` `(+ (glow 1.0) (l/glow 1.0))` | 6.5 | `E-MODUL-02` in Zeile 3 |
| `(module haupt)` `(use fx :as f)` `(glow 1.0)` | `E-NAME-07` in Zeile 3: `glow` kommt nur als `f/glow` | `E-MODUL-02` in Zeile 2 |
| `(module haupt)` `(use fx)` `(fx/glow 1.0)` | `E-NAME-07` in Zeile 3: kein `:as fx` | nicht bestimmt: `fx/glow` ist ein Name, den niemand definiert (`library`) |
| `(module haupt)` `(use fx :as f)` `(f/nichts 1.0)` | `E-NAME-07` in Zeile 3 | `E-MODUL-02` in Zeile 2 |
| `(module haupt)` `(use farben :as fa)` `(defrecord Lampe (c fa/Farbe))` `(let [l (Lampe :c (fa/Rot))] 1)` | 1 | `E-MODUL-02` in Zeile 2; nach TYPE-09 wörtlich wäre `fa/Farbe` ein kleingeschriebener Typ, `E-TYP-03` |
| `(let [l/glow 1.5] l/glow)`, ohne `(module …)` | `E-NAME-04` in Zeile 1 | 1.5, wie heute |
| `(module haupt)` `(use stat :as s)` `(sum [1 2 3])` | 6: `stat` bringt nur `s/sum`, also meint `sum` das eingebaute | `E-MODUL-02` in Zeile 2 |

**Gegenposition.** B ist die kleinste Antwort: Kein entschiedener Satz liest einen Namen anders, kein Name wird verboten, und der Korpus braucht `:as` nirgends. Wer zwei gleiche Namen braucht, schreibt einen eigenen Namen dafür. A bringt dafür vier Sätze und eine neue Lesart für Groß- und Kleinschreibung.

**Neue Sätze.** N19 bis N24.

### F7 Was tun Ausdrücke auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist? (Karte 7)

**Die Frage.** [[TICK-01]] sagt, die Ausdrücke auf oberster Ebene des Wurzelmoduls bilden `main`. Von den anderen Modulen sagt kein entschiedener Text etwas. Neun Programme des Korpus benutzen ein Modul, das selbst Ausdrücke auf oberster Ebene hat: 07-szenen und 11-zwei-rechner benutzen `korpus.partikel` (02-partikel, Zeile 14), 07-szenen und 37-last `korpus.raymarch` (05, Zeile 38), 10-video, 21-ablauf und 30-playbacks `korpus.licht` (09, Zeile 34), 21-ablauf auch `korpus.audio` (04, Zeile 24), 28-ledraum `korpus.szene3d` (25, Zeile 18), 35-speichern und 38-ausfall `kopffarben.painting` (01-julia, Zeile 52). Ebenso SZ-07, das die Szenarien SZ-01, SZ-03, SZ-04 und SZ-06 benutzt; jedes endet mit einem `output`. Das Projekt in `korpus/projekt/` hält sich an P.3: Nur `show.fuga` hat Ausdrücke auf oberster Ebene, bis auf `(defop- weich-kante …)` in `lib/fx.fuga` Zeile 9, das unter F8 A, C und D kein Kopf einer Definition ist.

**Antworten.**

- **A: ein Fehler.** Auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist, stehen nur `module`, `use`, Definitionen und Deklarationen; jeden anderen Ausdruck dort meldet der Prüfer mit `E-MODUL-03`. Dasselbe Modul als Wurzelmodul eines eigenen Programms ist richtig.
- **B: erlaubt, aber nicht gerechnet.** Die Ausdrücke laufen nur, wenn das Modul das Wurzelmodul ist; als benutztes Modul gibt es einen Hinweis und rechnet sie nicht.
- **C: sie gehören auch zu `main`.** Jedes Modul im Programm trägt seine Ausdrücke zu `main` bei.

**Empfehlung A.** So sagen es K11 („Regel: wiederverwendbar ist nur, was `defop` ist; `output` steht nur im Wurzel-Patch.“) und P.3 („Alle anderen Module duerfen nur definieren. Sonst gaebe es mehrere main.“), und so ist das Projekt geschrieben. C widerspricht P.3, und welcher Ausdruck zuletzt steht und damit der Wert von `main` ist (kern 2 Nr. 12), hinge an einer Reihenfolge der Module, die kein Text kennt. B ist bequem: Eine Datei wie SZ-03 liefe für sich und gäbe zugleich Operatoren an SZ-07. Aber unter B steht in einer Datei Code, der nicht läuft, je nachdem, wer sie benutzt; der Kern sagt „Die Datei ist die Wahrheit“ (kern 2 Nr. 10), und unter A sagt der Prüfer an der Stelle, was nicht läuft. Weil der entschiedene Satz nur vom Wurzelmodul spricht, ist es ein Zweifel; weil A neun Programmen des Korpus einen Fehler gibt, mit F8 A, C oder D dreizehn, die nach [[ADR-0010]] Satz 3 keinen bekommen, auch ein Konflikt.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(module haupt)` `(use deko)` `(hell)`, darunter `deko` in den Zeilen 5 bis 7 | `E-MODUL-03` in Zeile 7, an `(* (hell) 2.0)` | 0.5, mit einem Hinweis in Zeile 7 | nicht bestimmt: `main` hätte Ausdrücke aus zwei Modulen, und kein Text sagt, welcher zuletzt steht |
| `deko` allein, als Wurzelmodul | 1.0 | 1.0 | 1.0 |
| 07-szenen (`(use korpus.partikel korpus.raymarch)` in Zeile 6) | `E-MODUL-03` in 02-partikel Zeile 14 und in 05-raymarch Zeile 38; der Treiber rechnet beide 07-szenen in Zeile 6 zu (T1) | zwei Hinweise; `(partikel-szene)` und `(raymarch-szene)` gibt es in keinem Modul | drei Ausdrücke in `main`, Reihenfolge offen |
| SZ-07 | `E-MODUL-03` in SZ-01, SZ-03, SZ-04 und SZ-06, je am ersten Ausdruck auf oberster Ebene, der keine Definition oder Deklaration ist | vier Hinweise; die Akte `glut-akt`, `malen-akt` und `ringe-akt` gibt es noch nicht („auf keiner Seite ausgeschrieben“) | fünf `main`-Körper in einem |
| `korpus/projekt/` mit `show.fuga` als Wurzel | unter F8 B kein Befund; unter F8 A, C und D `E-MODUL-03` an `lib/fx.fuga` Zeile 9, den der Treiber `show.fuga` in Zeile 5 zurechnet (T1) | unter F8 A, C und D ein Hinweis an `lib/fx.fuga` Zeile 9 | `(defop- weich-kante …)` gehört zu `main` und ist nicht bestimmt (`library`) |

**Gegenposition.** Unter A braucht jedes Szenario, das SZ-07 benutzen soll, zwei Dateien: ein Modul mit dem Akt als `defop` und ein Wurzelmodul, das ihn zeigt. Für das Live-Coding ist B näher an dem, was man tut: eine Szene für sich bauen und sie später in die Show holen, ohne die Datei zu teilen. Der Hinweis unter B sagte dann, dass ihr `main` in der Show nicht läuft.

**Folgen unter A.** Die neun Programme des Korpus bekommen den Befund unter `expects` ([[ADR-0037]]), wie das Paket Islands es mit `E-PORT-02` an sieben Programmen getan hat; nach T1 steht er in der Zeile des `use`, das das Modul hereinholt: `korpus/07-szenen` Zeile 6, `korpus/11-zwei-rechner` Zeile 6, `korpus/37-last` Zeile 8, `korpus/10-video` Zeile 6, `korpus/21-ablauf` Zeile 7, `korpus/30-playbacks` Zeile 8, `korpus/28-ledraum` Zeile 8, `korpus/35-speichern` Zeile 9 und `korpus/38-ausfall` Zeile 8. Unter F8 A, C oder D kommen vier dazu, alle aus `lib/fx.fuga` Zeile 9: `projekt/szenen/finale.fuga` Zeile 3, `projekt/szenen/sturm.fuga` Zeile 3, `projekt/show.fuga` Zeile 5 und `projekt/tests/szenen.fuga` Zeile 3; `lib/fx.fuga`, für sich gelesen, ist das Wurzelmodul und bekommt keinen. [[ADR-0037]] Satz 4 tritt für diese Dateien an die Stelle von [[ADR-0010]] Satz 3; der Text des Korpus ändert sich nicht. SZ-07 meldet den Befund, bis das Paket der Szenarien die Akte als Operatoren schreibt; das betrifft den Thread, der die Szenarien durch das Modell führt.

**Neuer Satz.** N25.

### F8 Wie behält ein Modul einen Namen für sich? (Karte 8)

**Die Frage.** P.15: „Ohne Sichtbarkeit ist jeder Operator eines Moduls oeffentlich und taucht in der Suche des Editors und im Vorschlag des LLM auf. (defop- …) oder :private.“ `projekt/lib/fx.fuga` schreibt `(defop- weich-kante [(x Float)] -> Float (smoothstep 0.0 0.1 x))`, das einzige `defop-` im Korpus. kern 10.3 nennt NH „Sichtbarkeit (`defop-`)“, und W6 gibt `defop-` an NH. Spezifikation v0.2 hatte es andersherum: „Privat ist Standard, `:pub` exportiert.“ W10 sagt: „Wo Korpus und Spezifikation v0.2 in der Schreibweise abweichen, gilt der Korpus“; das spräche für `defop-`, doch W6 gibt gerade `defop-` an NH, und so entscheidet W10 es nicht.

**Antworten.**

- **A: öffentlich ist Standard; eine Liste am Kopf des Moduls.** `(module fx :private [helfer])`: Einen Namen in dieser Liste sieht nur `fx`. In der Liste steht ein Name, den das Modul selbst definiert oder deklariert; ein privates Enum nimmt seine Fälle mit, ein privates Interface seine Methoden. Ein Name, den ein anderes Modul so nicht sieht, ist dort `E-NAME-07`.
- **B: `defop-`.** Ein eigener Kopf, nur für `defop`, wie im Korpus und in Clojure (`defn-`). Für Records, Enums und Islands gäbe es nichts oder weitere Köpfe (`defrecord-` …).
- **C: `:private` an jeder Definition.** Beim `defop` unter den Angaben hinter dem Typ des Ergebnisses, wie `:pure`; bei `defrecord`, `defenum`, `definterface` und `defisland` hinter dem Namen.
- **D: keine Sichtbarkeit.** Alles ist öffentlich.

**Empfehlung A.** A berührt keinen entschiedenen Satz: kern 2 Nr. 7 gibt die Sichtbarkeit an NH, und der Kopf `(module name)` hat noch keine Angaben. C dagegen erweitert vier geschlossene Listen: Die Angaben eines `defop` nennt kern 2 Nr. 2, und [[ADR-0068]] hält fest: „"Unbekannt" heißt: keine der drei Angaben, die kern 2 Nr. 2 nennt.“; am Record nennt kern 2 Nr. 3 (REC-06 im Zweig von 191) nur `:version n`; den Kopf einer Island schließen ISLAND-09, ISLAND-12 und ISLAND-14, und `(defisland zaehl :private :tick 60 …)` meldet im Zweig von 165 heute `E-FORM-03` („:private gehört nicht zum Kopf einer Island“); die Form eines Interfaces gibt IFACE-06. B wäre ein neuer Kopf, also eine achtzehnte Kernform oder eine Umschreibung, [[DEFOP-12]] („Der Name eines `defop` beginnt mit einem Kleinbuchstaben und nicht mit `def`“) und [[LET-10]] müssten ihn mitzählen, und er gälte nur für `defop`. Unter A steht an einer Stelle, was ein Modul für sich behält, und dort lesen es auch der Editor und ein Sprachmodell (P.15). „Privat ist Standard“ wie in v0.2 drehte um, was der Korpus schreibt: Jeder `defop`, den ein anderes Modul ruft, bräuchte eine Angabe, in `korpus/projekt/` jeder außer `weich-kante`. Unter A, C und D bekommt `(defop- weich-kante …)` im Korpus einen Befund, den es nach [[ADR-0010]] Satz 3 nicht bekommt (F7 A, Abschnitt „Der Korpus unter den Empfehlungen“); unter B keinen. Weil kern 10.3 `defop-` in der Klammer nennt, W10 den Korpus über v0.2 stellt und A ein anderes Mittel wählt, ist es ein Zweifel.

**Beispiele.** `fx` hier mit `(module fx :private [helfer])`; unter B steht `(defop- helfer …)`, unter C `(defop helfer [(x Float)] -> Float :private (* x 10.0))`, unter D nichts davon.

| Programm | A | B | C | D |
| --- | --- | --- | --- | --- |
| `(module haupt)` `(use fx)` `(glow 1.0)` | 5.0: `glow` ruft `helfer` in seinem eigenen Modul | 5.0 | 5.0 | 5.0 |
| `(module haupt)` `(use fx)` `(helfer 1.0)` | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | `E-NAME-07` in Zeile 3 | 10.0 |
| `(module haupt)` `(use fx :only [helfer])` `1` | `E-NAME-07` in Zeile 2 | `E-NAME-07` in Zeile 2 | `E-NAME-07` in Zeile 2 | 1 |
| `(module fx :private [helfer helfer])` oder `(module fx :private [weich])` | `E-MODUL-02` in Zeile 1 | `E-MODUL-02`: `module` kennt keine Angabe | ebenso | ebenso |
| `(defisland zaehl :private :tick 60 :out [(n Int :init 0)] (send 1 -> n))` | `E-FORM-03` (ISLAND-14 im Zweig von 165), wie heute | ebenso | eine private Island | `E-FORM-03` |
| `(module haupt)` `(use farben)` `(Rot)`, mit `(module farben :private [Farbe])` | `E-NAME-07` in Zeile 3: Mit dem Enum ist sein Fall privat | `(Rot)`: Für ein Enum gibt es kein Zeichen | wie A, mit `(defenum Farbe :private (Rot) (Blau))` | `(Rot)` |
| `(module farben :private [Rot])` | `E-MODUL-02` in Zeile 1: Ein Fall ist nur mit seinem Enum privat | `E-MODUL-02` | `E-MODUL-02`; an einem Fall gibt es keine Angabe | `E-MODUL-02` |
| `(module haupt)` `(use masse)` `(defrecord Q (x Float))` `(instance Groesse Q (groesse [a] a.x))` `(groesse (Q :x 0.5))`, mit `masse` wie in P7 und `(module masse :private [Groesse])` | `E-NAME-07` in Zeile 4 und 5: Mit dem Interface ist seine Methode privat | 0.5 | wie A, mit `:private` am Interface | 0.5 |
| `projekt/lib/fx.fuga` Zeile 9, `(defop- weich-kante …)`; der Text des Korpus bleibt, wie er ist | `defop-` ist kein Kopf einer Definition: unter F7 A `E-MODUL-03` in jedem Programm, das `fx` erreicht, am `use` (Abschnitt „Der Korpus unter den Empfehlungen“) | ein privater `defop`; kein Befund | wie A | wie A |

**Gegenposition.** `defop-` steht im Korpus und in kern 10.3, ist kürzer und fällt beim Lesen am Kopf der Definition auf; unter A steht das Zeichen fern von der Definition, und wer einen privaten `defop` umbenennt, muss die Liste mitändern (sonst meldet der Prüfer `E-MODUL-02`). C hält das Zeichen an der Definition und gilt für alle Arten, verlangt aber neue Wörter in vier Listen, die entschieden sind.

**Folgen unter A.** Ein öffentlicher `defop` darf in seiner Signatur einen privaten Typ tragen; ein anderes Modul kann den Wert weitergeben, den Namen des Typs aber nicht schreiben. Eine private Island läuft wie jede andere (P2); nur ihren Namen sieht kein anderes Modul. Was `:private` an einem `Control` darüber hinaus heißt (P.6: nicht im Pult, nicht von außen setzbar), gehört zu NK, das die Angaben der Deklarationen festlegt.

**Neue Sätze.** N26 bis N29.

### F9 Wohin sendet `main`, wenn das Ziel keine Deklaration ist? (Karte 9)

**Die Frage.** Im Körper einer Island ist ein Ziel ein eigener Ausgang, eine Deklaration, `show` oder `system` (PORT-13), und jedes andere `E-PORT-04` (PORT-15). `main` hat keinen Kopf und damit keinen deklarierten Ausgang. Was ist `(send 1 -> p)` in einem Ausdruck von `main`, wenn `p` keine Deklaration ist? kern 10.3 gibt das NH: „`main` und implizite Ports (K11, K12, P.3)“. 23 Beispiele auf `main` halten daran am Kasten `main-ports`, im Zweig von 165 sind es 24, darunter Beispiele von [[EFFECT-03]], [[EFFECT-05]], [[EFFECT-08]], [[EFFECT-14]], [[TICK-06]] und [[LET-12]] bis [[LET-14]]; ihre Texte sagen „sendet das Programm in jedem Tick 1 an `p`“, und [[LET-14]] schreibt dazu: „Ob `main` einen Port `p` hat, …“.

**Antworten.**

- **A: ein Ausgang von `main`.** In einem Ausdruck der Island `main`, außerhalb des Körpers eines `defop`, ist ein Ziel, das kein Modul des Programms als Island oder Deklaration trägt und das nicht `show` oder `system` ist, ein Ausgang der Island `main`. Er hat den Typ, den seine `send` liefern; eine andere Island liest ihn mit `:from main`, mit `:init` am Leser. Nennt das Ziel eine Island oder eine Deklaration, die keine Nachrichten annimmt, ist es `E-PORT-04`, wie im Körper einer Island (PORT-13, PORT-15).
- **B: `E-PORT-04`, wie im Körper einer Island.** `main` sendet nur an Deklarationen, `show` und `system`.
- **C: offen lassen.** Der Kasten `main-ports` bleibt.

**Empfehlung A.** K12 sagt es für die Eingänge: „Implizite Island braucht implizite Ports: `(port world strokes)` legt den Eingang an.“ A sagt dasselbe für die Ausgänge. Die entschiedene Karte zu F2 von [[ADR-0041]] sagt von `(when neu (for-each [x xs] (send x -> p)))` „geht“, und das Beispiel dort spricht von „einem Port `p`“; unter A stimmt beides wörtlich. 20 der 23 Beispiele rechnen dann, wie ihre Texte es sagen (im Zweig von 165 21 von 24); die drei anderen halten noch woanders an ([[EFFECT-01]] an den Kästen `library`, `outputs`, `emit-hint` und `builtin-targets`, [[EFFECT-14]] an `library`, `emit-hint` und `builtin-targets`, ein Beispiel in [[62-effects]] mit einem `send` in einem `fn` am Kasten `effect-purity`). Unter B würden sie `E-PORT-04` und müssten in eine Island umziehen. Im Korpus sendet `main` nirgends an ein solches Ziel, und keine Island liest `:from main`; der Korpus entscheidet also nicht. Weil B die Regel der Islands wörtlich auf `main` überträgt und damit genauso gut begründet ist, ist es ein Zweifel.

**Beispiele.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(send 1 -> p)` | in jedem Tick die Nachricht 1 an den Ausgang `p` von `main`; Wert `()` | `E-PORT-04` in Zeile 1 | nicht bestimmt (`main-ports`) |
| `(let [an false]` / `(if an (send 1 -> p) (nothing)))`, aus [[EFFECT-03]] | keine Nachricht; Wert `()` | `E-PORT-04` in Zeile 2: Ein Ziel prüft der Prüfer, bevor gerechnet wird | nicht bestimmt |
| `(let [n (+ (prev n 0) 1)]` / `(send n -> p)` / `n)`, aus [[EFFECT-13]] | Werte 1, 2, 3, 4 und je dieselbe Zahl an `p` | `E-PORT-04` in Zeile 2 | nicht bestimmt |
| `(OscOut qlab :address "10.0.0.5" :port 53000)` und `(send 1.0 -> qlb)`, vertippt | nicht bestimmt (`library`), bis das Modell Deklarationen kennt (NK); dann ein Ausgang `qlb` von `main`, den niemand liest | ebenso; dann `E-PORT-04` in Zeile 2 | nicht bestimmt |
| `(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))` und `(send 1 -> zaehl)` | `E-PORT-04` in Zeile 2: `zaehl` ist eine Island | `E-PORT-04` in Zeile 2 | nicht bestimmt (`main-ports`) |
| `(send 1 -> p)` und `(send true -> p)` | `E-TYP-09` in Zeile 2: ein anderer Typ als in Zeile 1 | `E-PORT-04` an beiden | nicht bestimmt |

**Gegenposition.** Unter A wird ein Tippfehler im Ziel still zu einem Ausgang, den niemand liest; unter B meldet ihn der Prüfer, wie im Körper jeder Island. Werkzeuge können das unter A auffangen (kern 10.3 unter „Einzeln“, für die Werkzeuge: „`check` kann Controls und Ports nennen, die niemand liest“), aber das ist ein Hinweis, kein Fehler. Unter A ändert sich auch, was ein `send` meint, wenn man ihn aus `main` in einen `defop` zieht: Im Körper eines `defop` ist ein Ziel, das es nicht gibt, nach der Empfehlung zu [[NR-65]] (Paket Restfragen, Karte 5) `E-PORT-04`; unter B gilt überall dasselbe. Und B macht `main` zu einer Island wie jede andere, nur ohne Kopf.

**Folgen unter A.** [[62-effects]] sagt unter „Kleine Programme“, `send` bekomme noch keine Muster, weil das Modell an `main-ports` anhält; unter A braucht der Satz einen anderen Grund. Der Bau gibt den kleinen Programmen keine Muster mit `send`; das wäre ein eigener Vorschlag an die Werkzeuge nach [[ADR-0061]]. Die Gesetze [[ZS-20]] bis [[ZS-24]] prüfen an den kleinen Programmen also nichts Neues, und was sie heute halten, bleibt.

**Neue Sätze.** N30 bis N33, in 61-ports.

### F10 Was meint ein `send`, wenn ein Ausgang und eine Deklaration gleich heißen? (Karte 10)

**Die Frage.** Das ist NR-58 aus dem Paket Islands: „Heißen ein Ausgang einer Island und eine Deklaration, die Nachrichten annimmt, gleich, sagt kein entschiedener Text, welches von beiden ein `send` im Körper der Island mit diesem Namen meint.“ In `34-protokolle` heißen die Deklaration `(Http wetter …)` und ein Ausgang der Island `welt` beide `wetter`; die Frage sagt dazu: „gemeint ist wohl der Ausgang“. Mit Modulen kommt ein zweiter Fall dazu: SZ-07 benutzt `szenario.rueckkopplung` (SZ-04), und dort steht `(DmxOut licht :universe 1)`; die Island `ablauf` in SZ-07 hat einen Ausgang `licht` und sendet in Zeile 56 `(send (smooth licht 0.05) -> licht)`. Unter F4 A sieht SZ-07 die Deklaration aus SZ-04.

**Antworten,** wie NR-58 sie nennt.

- **1: Der eigene Ausgang geht vor.**
- **2: Die Deklaration geht vor.**
- **3: Derselbe Name ist ein Fehler beim Übersetzen,** `E-NAME-02` am Ausgang.

**Empfehlung 1.** Ein Ausgang gehört der Island und gilt nur in ihrem Körper; er ist für den Körper das Eigene, die Deklaration kommt von außen. Das ist dieselbe Lesart wie unter F3 A, wo das Eigene verdeckt, was `use` bringt, und wie [[LET-08]] für Bindungen. Unter 3 macht eine neue Deklaration in einem benutzten Modul einen Ausgang in einem anderen Modul falsch: SZ-07 bekäme `E-NAME-02` an seinem Ausgang `licht`, weil SZ-04 ein Gerät so nennt. Unter 2 sendete SZ-07 das geglättete Saallicht an das DMX-Gerät von SZ-04, und sein Ausgang bekäme nie einen Wert, den Zeile 84 liest. Weil NR-58 keine Antwort empfiehlt und 3 so streng ist wie F4 A für Islands und Deklarationen, ist es ein Zweifel.

**Beispiele.**

| Programm | 1 | 2 | 3 |
| --- | --- | --- | --- |
| `(Http wetter)` / `(defisland welt :tick 60 :out [(wetter Int :init 0)] (send 1 -> wetter))` / `(port welt wetter)`, aus NR-58 | 0, 1, 1, 1 | 0, 0, 0, 0: die Nachricht geht an die Deklaration | `E-NAME-02` in Zeile 2, am Ausgang |
| SZ-07 Zeile 56 mit SZ-04 | an den Ausgang `licht` von `ablauf`, den Zeile 84 liest | an das DMX-Gerät aus SZ-04 | `E-NAME-02` in SZ-07 Zeile 45, am Ausgang |

Die erste Zeile rechnet das Modell erst, wenn es Deklarationen kennt; bis dahin hält es an `(Http wetter)` am Kasten `library` an. Ohne die Deklaration ergibt das Programm 0, 1, 1, 1.

**Gegenposition.** Unter 1 lenkt, wer einer Island einen Ausgang gibt, der wie eine Deklaration heißt, alle `send` an diese Deklaration im Körper um, ohne dass sich dort etwas ändert (NR-58 nennt das als Preis). 3 schließt das aus und sagt es dem, der schreibt.

**Neuer Satz.** N34, in 61-ports; NR-58 bekommt damit seine Antwort.

### F11 Darf ein Typ, ein Fall oder ein Interface wie ein eingebauter Name oder einer der Bibliothek heißen? (Karte 11)

**Die Frage.** Für einen `defop` ist es entschieden. [[DEFOP-08]]: „Heißt ein `defop` wie ein Name aus kern 1.3 oder der Bibliothek, meint dieser Name im ganzen Programm den `defop`.“ Johannes hat dazu „B: ja, er verdeckt beide“ gewählt; die andere Antwort war „C: nur Namen der Bibliothek“ ([[ADR-0040]], F3). Für Records, Enums, Fälle und Interfaces hat das Paket Typen es NH gegeben: Im Zweig von 191 hält ein solcher Name am Kasten `type-names` an, so `(defenum Wahl (Some) (Keins))` und `(definterface Eq [t] (gleich [(a t) (b t)] -> Bool))` in den Beispielen von REC-14. Eingebaut sind die Typen wie `Int`, `Float` und `Bool` und die Fälle `Ok`, `Err`, `Some` und `None` (kern 2 Nr. 4); `Eq` gibt K5 der Bibliothek (IFACE-07 im Zweig von 191).

**Antworten.**

- **A: Namen der Bibliothek ja, eingebaute nein.** Ein Record, Enum, Fall oder Interface, das wie ein Name der Bibliothek heißt, verdeckt ihn in seinem Modul und dort, wohin `use` es bringt, wie [[DEFOP-08]] es für einen `defop` sagt. Heißt es wie ein eingebauter Typ oder einer der vier eingebauten Fälle, meldet der Prüfer `E-NAME-02`.
- **B: beide, wie ein `defop`.** Auch einen eingebauten Typ oder Fall verdeckt es. So stand es bis zum zweiten Review als P8 in diesem Dokument.
- **C: keines.** Jeder Name eines Typs, Falls oder Interfaces, den der Kern oder die Bibliothek schon trägt, ist `E-NAME-02`.

**Empfehlung A.** Einen eingebauten Typ oder Fall ruft nicht nur das Programm; der Kern selbst macht Werte davon: `1.5` ist ein `Float`, `(< 1 2)` ein `Bool`, und was ein `try` einsetzt, meint nach Satz 8 von [[ADR-0040]] immer den Fall des Kerns. Unter B meinte `Float` in einem Modul mit `(defrecord Float (x Int))` den Record, und `(f 1.5)` an einem Parameter `Float` wäre `E-TYP-09`, obwohl dort nichts falsch geschrieben ist; ein eigenes `(Some)` stünde neben dem `Some`, das ein `try` einsetzt, ein Name für zwei Fälle. Einen `defop` dagegen gibt es nur dort, wo das Programm ihn ruft; darum trägt der Grund für B aus [[ADR-0040]] hier nicht. Für Namen der Bibliothek gilt, was F3 A sagt: Eine neue Fassung der Bibliothek soll kein Programm falsch machen, das einen ihrer neuen Namen schon trägt. C täte das, und das Modell könnte C für einen Namen der Bibliothek erst prüfen, wenn NM die Namen nennt. Weil A für eingebaute Namen anders antwortet, als Johannes es für einen `defop` gewählt hat, ist es ein Konflikt; weil B die einfachere Regel ist, auch ein Zweifel.

**Beispiele.** In einem Modul, ohne `(module …)`.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(defenum Wahl (Some) (Keins))` `(match (Some) ((Some) 1) (_ 2))` | `E-NAME-02` in Zeile 1 | 1: `Some` meint den Fall von `Wahl` | `E-NAME-02` in Zeile 1 |
| `(defrecord Float (x Int))` `(defop f [(x Float)] -> Float x)` `(f 1.5)` | `E-NAME-02` in Zeile 1 | `E-TYP-09` in Zeile 3: `1.5` ist kein Record `Float` | `E-NAME-02` in Zeile 1 |
| `(definterface Eq [t] (gleich [(a t) (b t)] -> Bool))` `1` | 1: Das eigene `Eq` verdeckt das der Bibliothek in diesem Modul | 1 | `E-NAME-02` in Zeile 1 |

**Gegenposition.** B ist eine Regel für alle Definitionen, wie [[DEFOP-08]] sie für einen `defop` hat, und Johannes hat sie dort gewählt. Unter A muss man wissen, welche Typen und Fälle eingebaut sind und welche der Bibliothek gehören: `Some` ist vergeben, `Eq` nicht. Was A verhindert, meldet der Prüfer unter B meist auch, nur an einer anderen Stelle und mit einer Meldung, die den Grund nicht nennt.

**Folge.** Mit F5 und F11 fällt der Kasten `type-names` aus 191.

**Neue Sätze.** N35 und N36.

### T1 Wie schreibt ein Beispiel ein Programm aus mehreren Modulen, und wie liest der Treiber den Korpus? (Karte 12)

**Die Frage.** Ein Beispiel der Spezifikation ist heute ein Block ` ```fuga ` mit einem Programm aus einer Datei; seine Kopfzeile nennt Befunde mit Zeile (`finding=E-NAME-02@2`) oder Werte. Die Regeln dieses Pakets brauchen Beispiele aus mehreren Modulen. Der Treiber des Korpus liest jede Datei für sich, auch die Module von `korpus/projekt/`, und ein Eintrag unter `expects` nennt eine Datei und eine Zeile ([[ADR-0037]] Satz 2). Unter F7 A steht ein Befund aber in einer anderen Datei als der, die als Programm gelesen wird: 07-szenen bekommt `E-MODUL-03` in 02-partikel.

**Antworten.**

- **A: ein Block, eine Trennzeile; Befunde anderer Dateien am `use`.** Ein Beispiel aus mehreren Modulen steht in einem Block; eine Zeile `;; ---` trennt die Module, das erste ist das Wurzelmodul, und die Zeilen zählen durch den ganzen Block, die Trennzeilen mit. Der Treiber des Korpus liest jede Datei als Wurzelmodul eines Programms mit jedem Modul, das sie über `use` erreicht, und findet ein Modul unter den Dateien des Korpus nach dem Namen in ihrem `(module …)`. Einen Befund in einer anderen Datei des Programms rechnet er der Datei zu, die er als Programm liest, in der Zeile ihres `use`, über das sie jene Datei erreicht, wenn der Befund nicht schon kommt, wenn jene Datei selbst als Programm gelesen wird. Erreicht sie jene Datei über mehrere `use`, zählt das erste, und ein `use` über mehrere Zeilen zählt in der Zeile, in der es beginnt. So bleibt ein Eintrag unter `expects`, wie [[ADR-0037]] Satz 2 ihn schreibt.
- **B: ein Block je Modul.** Jeder Block nennt sein Modul in der Kopfzeile (`module=fx`), die Erwartung steht am Block des Wurzelmoduls; Zeilen zählen je Block. Im Korpus nennt ein Befund Datei und Zeile, wo er steht, und ein Eintrag unter `expects` bekommt dafür eine zweite Datei.
- **C: keine Beispiele aus mehreren Modulen.** Die Regeln zeigen nur, was in einer Datei geht; das Übrige prüft ein Treiber über `korpus/projekt/` und die Szenarien.

**Empfehlung A.** Ein Block bleibt ein Programm, wie heute, und die Kopfzeile bleibt, wie sie ist. Eine Zeile `;; ---` ist für Fuga ein Kommentar, also liest ein Werkzeug, das sie nicht kennt, ein falsches, aber kein kaputtes Programm. Im Korpus bleibt jede Datei ein Programm, wie [[ADR-0010]] Satz 3 sie liest, und ein Eintrag unter `expects` bleibt in der Form von [[ADR-0037]] Satz 2: Für 07-szenen steht `korpus/07-szenen E-MODUL-03@6`, und 02-partikel, für sich gelesen, bekommt keinen Befund aus F7. Ein Fehler, den eine Entscheidung schon in 02-partikel erwartet, kommt in 07-szenen nicht noch einmal, weil er auch kommt, wenn 02-partikel selbst gelesen wird. Den Ordner `korpus/projekt/` liest der Treiber dann ohne eigene Regel: `show.fuga` ist ein Programm aus zwölf Modulen. Unter B hinge an einer Kopfzeile, welche Blöcke zusammengehören, und [[ADR-0037]] bräuchte eine neue Form. C ließe die Sätze aus F1 bis F8 ohne eigene Beispiele, gegen AGENTS.md Regel 9 („Sentence first, then examples, then code.“).

**Beispiel unter A.** Der Block hat 11 Zeilen; ein Befund in `licht` stünde in Zeile 10 oder 11:

```fuga
(module haupt)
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

Ergibt 6.5 in jedem Tick, unter F6 A.

**Gegenposition.** Mit B sieht jedes Modul aus wie eine eigene Datei, auch in den Zeilen, und ein Befund nennt die Zeile so, wie der Prüfer sie in der Datei melden wird. Unter A steht ein Befund des Korpus am `use`, nicht dort, wo er entsteht; der Treiber nennt die andere Datei in seiner Meldung, der Eintrag aber nicht.

**Folge.** T1 ist ein Vorschlag an die Werkzeuge (Bereich `tooling`); er wird ADR-0075 und im Pull Request dieses Pakets eingetragen, wie [[ADR-0062]] im Paket Raster. Ein neuer Prüfschritt bekommt einen Fehler in `model/selftest.py`, den er melden muss (AGENTS.md Regel 18): ein Beispiel, dessen zweites Stück nicht mit `(module …)` beginnt, und ein Befund in einem benutzten Modul des Korpus, den der Treiber nicht am `use` meldet.

## Der Korpus unter den Empfehlungen

[[ADR-0010]] Satz 3 sagt vom Treiber des Korpus: „Ein Programm bekommt keinen Fehler, ein Fehlerfall bekommt seinen Code oder "nicht bestimmt".“ Unter den Empfehlungen bekommen Programme des Korpus Befunde. Jeder kommt unter `expects` ([[ADR-0037]]), in der Zeile, die T1 A nennt: am ersten `use` der gelesenen Datei, über das sie die andere Datei erreicht, und gar nicht, wenn die andere Datei, für sich gelesen, ihn selbst bekommt. Gelesen habe ich das aus den `use` aller Dateien in `korpus/` und `korpus/projekt/`, aus ihren Formen auf oberster Ebene und aus den Namen, die eine Datei braucht, ohne sie zu definieren oder ein Modul zu benutzen, das sie trägt; gerechnet ist es nicht, das tut der Bau.

| Karte | wo es entsteht | Befund | Einträge unter `expects` | nicht unter |
| --- | --- | --- | --- | --- |
| F7 A | die Ausdrücke auf oberster Ebene von 02-partikel, 04-audio, 05-raymarch, 09-licht, 25-szene3d und 01-julia (F7) | `E-MODUL-03` | 07-szenen@6, 11-zwei-rechner@6, 37-last@8, 10-video@6, 21-ablauf@7, 30-playbacks@8, 28-ledraum@8, 35-speichern@9, 38-ausfall@8 | F7 B, C |
| F7 A mit F8 A, C oder D | `projekt/lib/fx.fuga` Zeile 9, `(defop- weich-kante …)`: `defop-` ist dann kein Kopf einer Definition | `E-MODUL-03` | `projekt/szenen/finale.fuga`@3, `projekt/szenen/sturm.fuga`@3, `projekt/show.fuga`@5, `projekt/tests/szenen.fuga`@3 | F7 B, C; F8 B |
| F4 A | 38-ausfall Zeile 28 und 01-julia Zeile 31, je `(defisland world …)` | `E-NAME-02` an beiden (N16) | 38-ausfall@28, 38-ausfall@8 | F4 B |
| F1 A, F4 A | `projekt/pult.fuga` Zeile 13, `(Send world cmd (Clear))`; `pult` benutzt `abend.welt` nicht | `E-NAME-07` für `world` (F4) und `Clear` (F1) | noch keiner: Die Zeile steht unter `Row` und `Button`, Formen der Bibliothek `ui`, unter denen das Modell nicht urteilt ([[ADR-0010]] Satz 1); der Eintrag `projekt/pult.fuga`@13 kommt mit dem Paket, das sie bringt | F1 B und F4 C zusammen |
| F1 A, F4 A | `projekt/tests/szenen.fuga` Zeile 17, `(port ohr beat)` und `(Beat :strength 1.0)`; `ohr` und `Beat` stehen in `klang.fuga` Zeile 6 und 4, das die Datei nur über `abend.szenen.sturm` erreicht (P6) | `E-NAME-07` | noch keiner: unter `Test` aus der Bibliothek `test`; der Eintrag `projekt/tests/szenen.fuga`@17 kommt mit dem Paket, das `Test` bringt | F1 B und F4 C zusammen |

Zwei Kandidaten habe ich verworfen: `wobble`, `hue` und `dissolve` in `lib/pinsel.fuga` Zeile 15 und 16 sind Parameter von `zeichne-striche`, und `sturm` in `ablauf.fuga` Zeile 7 und 12 ist ein Preset, dessen Namensraum NK klärt (P.18, Abschnitt „Nicht in diesem Paket“). Zwei Islands desselben Namens in zwei Dateien gibt es sonst nur in Dateien, von denen keine die andere erreicht (`welt` in 03-foyer, 15-strich-leben und 34-protokolle; `bild` in 11-zwei-rechner und 38-ausfall).

## Kleine Fragen ohne Karte

Jede mit Empfehlung, Beispielen und den anderen Antworten. Sie gelten unter F1 A, F2 A und F3 A; mit einer anderen Antwort dort ändert sich, was beim Punkt steht.

**P1 Ein Programm ohne `(module …)`.** Empfehlung: Es ist ein Wurzelmodul ohne Namen. Es darf `use` haben, und kein anderes Modul kann es benutzen. So bleibt jedes Beispiel der Spezifikation, wie es ist, und eine Zeile im Editor oder in `spec.py run` ist ein Programm. Beispiele: `(+ 1 2)` ergibt 3, wie heute; der Block `(use fx)` `(glow 1.0)` `;; ---` und darunter `fx` ergibt 5.0; die beiden Beispiele mit `(use core show files)` im Zweig von 165 (`61-ports` und [[EFFECT-04]]) halten weiter an, wo sie heute anhalten, und dazu am `use` am Kasten `library-modules` (P4). Unter F2 B sähe ein solches Programm zusätzlich jeden Namen der Bibliothek, damit kein Beispiel `(use core)` braucht. Andere Antwort: `E-MODUL-02`; dann müsste jedes der rund 2500 Beispiele mit `(module …)` beginnen.

**P2 Was zum Programm gehört.** Empfehlung: das Wurzelmodul und jedes Modul des Projekts, das von ihm aus über `use` zu erreichen ist, jedes genau einmal, wie viele Module es auch benutzen (P.7). Ein Modul im Projekt, das niemand benutzt, gehört nicht dazu; seine Islands laufen nicht. Ein Modul der Bibliothek gehört nicht dazu; seine Namen sieht jedes Modul nach F2 A. Was das Projekt sonst dazunimmt, etwa das Venue (P.2), gehört nicht zu diesem Paket. Beispiel: `(module haupt)` `(use takt anzeige)` `(+ (port zaehl n) (stand))` ergibt 0, 2, 2, 2: `anzeige` benutzt `takt` auch, und `zaehl` gibt es einmal, ohne `E-NAME-02` nach ISLAND-16. Andere Antwort: jedes Modul im Projektordner; dann liefe `tests/szenen.fuga` in der Show mit, und `venue-studio.fuga` und `venue-tour.fuga` trügen beide eine Ausgabe `julia`.

**P3 Die Form `module`.** Empfehlung: Steht `(module …)` in einem Modul, ist es dessen erste Form und steht dort genau einmal; sonst `E-MODUL-02`. Der Name besteht aus Teilen, die durch Punkte getrennt sind; jeder Teil ist ein Name, der mit einem Kleinbuchstaben beginnt und kein `/` enthält (`abend.szenen.malen`, `korpus.pga-gen`); sonst `E-MODUL-02`. Hinter dem Namen kennt `module` nur die Angabe `:private` mit einem Vektor von Namen (F8 A), und `use` nur `:only` mit einem Vektor von Namen und `:as` mit einem Namen ohne Punkt und ohne `/`, der mit einem Kleinbuchstaben beginnt (F6 A); jede Angabe steht höchstens einmal, und in ihrem Vektor jeder Name auch; sonst `E-MODUL-02`. Zwei Module desselben Namens in einem Programm sind `E-NAME-02`, an beiden. Beispiele: `(use fx)` `(module haupt)` meldet `E-MODUL-02` in Zeile 2; `(module haupt)` `(module zwei)` ebenso; `(module Haupt)` meldet `E-MODUL-02` in Zeile 1, `(module haupt :farbe 1)` und `(module fx :private [helfer] :private [glow])` auch; der Block `(module haupt)` `(use fx)` `1` `;; ---` `(module fx)` `(defop f [] -> Int 1)` `;; ---` `(module fx)` `(defop g [] -> Int 2)` meldet `E-NAME-02` in Zeile 5 und Zeile 8. Die beiden Dateien `20a-hotswap-vorher` und `20b-hotswap-nachher` im Korpus heißen beide `korpus.hotswap`; sie sind zwei Fassungen eines Moduls vor und nach einem Swap, und kein `use` nennt sie. Andere Antwort: Ein Modul ohne `(module …)` heißt wie seine Datei.

**P4 Die Form `use`.** Empfehlung: `module` und `use` stehen nur auf oberster Ebene, sonst `E-FORM-04`, wie ein `defop` ([[DEFOP-06]]). Ein `use` darf überall auf oberster Ebene hinter `(module …)` stehen. W10 setzt `use` als eigene Form „statt `use` im Kopf des Moduls“, und so lese ich „danach“ in kern 2 Nr. 7: nicht im Kopf, sondern dahinter; 22-pga schreibt `(use korpus.pga-gen)` in Zeile 25, hinter drei Records und einem Interface. Die Reihenfolge der `use` bedeutet nichts, wie die der Definitionen ([[DEFOP-07]]). Ein Modul nennt ein anderes in seinen `use` höchstens einmal und sich selbst nie; `:only` und `:as` stehen nur an einem `use` mit genau einem Modul; sonst `E-MODUL-02`. Nennt ein `use` ein Modul, das es nicht gibt, meldet der Prüfer `E-MODUL-01` am `use`. Ob ein Modul fehlt oder zur Bibliothek gehört, weiß der Prüfer erst, wenn NM die Module der Bibliothek nennt; bis dahin hält das Modell an einem `use` eines Moduls, das nicht im Programm steht, am neuen Kasten `library-modules` an. `korpus.pga-gen` in 22-pga ist so ein Fall: Die Datei wird nach ihrem Kommentar „erzeugt und eingebunden“ und liegt nicht im Korpus. Beispiele: `(module haupt)` `(use fx licht :as l)` meldet `E-MODUL-02` in Zeile 2; `(module haupt)` `(use fx)` `(use fx)` meldet `E-MODUL-02` in Zeile 3; `(module haupt)` `(use haupt)` meldet `E-MODUL-02` in Zeile 2; `(module haupt)` `(use fx :as F)` meldet `E-MODUL-02` in Zeile 2; `(let [a (use fx)] a)` meldet `E-FORM-04` in Zeile 1; `(module haupt)` `(use fehlt)` `1` ist nicht bestimmt (`library-modules`) und wird `E-MODUL-01` in Zeile 2, sobald NM die Module der Bibliothek nennt. Andere Antworten: ein doppeltes `use` ist harmlos; oder die `use` stehen alle gleich hinter `(module …)` (dann meldete 22-pga Zeile 25 `E-MODUL-02`, gegen [[ADR-0010]] Satz 3; deshalb ergänzt die Empfehlung, wo „danach“ schweigt, statt es eng zu lesen).

**P5 Module im Kreis.** Empfehlung: Zwei Module dürfen einander benutzen, auch über weitere. Da nach F7 nur das Wurzelmodul Ausdrücke hat und der Name eines `defop` auch vor seiner Definition gilt, ändert ein Kreis keinen Wert; ruft ein `defop` über den Kreis sich selbst, ist das Rekursion nach kern 3 Nr. 6, wie unter [[DEFOP-07]]. Beispiel: `a` benutzt `b` und definiert `(defop f [] -> Float (+ (g) 1.0))`, `b` benutzt `a` und definiert `(defop g [] -> Float 2.0)`; `(f)` im Wurzelmodul `a` ergibt 3.0. Andere Antwort: `E-MODUL-02` an einem `use`, das einen Kreis schließt.

**P6 `use` reicht nichts weiter.** Empfehlung: `use` bringt nur Namen, die das benutzte Modul selbst auf oberster Ebene definiert oder deklariert, nicht die, die es selbst mit `use` holt, und nie einen Namen aus einem `let` oder einen Parameter. A2.1 sagt das für Korpus 04: „Dort ist es ein Name in einem `let` und nicht benutzbar. Was ein anderes Modul braucht, muss ein Operator oder ein Port sein.“ Beispiel: `(module haupt)` `(use mitte)` `(sum [1 2 3])` ergibt 6, weil `mitte` den `sum` aus `stat` nicht weiterreicht. Andere Antwort: alles weiterreichen (dann hinge, was `haupt` sieht, an jedem `use` jedes Moduls darunter), oder ein Weiterreichen auf Wunsch (eine Angabe, die heute niemand braucht).

**P7 `instance` und `derive`.** Empfehlung: Sie gelten im ganzen Programm, auch in Modulen, die ihr Modul nicht benutzen. Das sagt [[IFACE-05]] schon (Wortlaut aus [[ADR-0036]]: „Steht `(instance Lerp Float …)` zweimal im Programm, … ist die zweite ein Fehler“, `E-TYP-14`), und eine Methode wählt ihre Instanz nach dem Typ. Ein Modul, das eine Instanz für einen Typ eines anderen Moduls schreibt, ist erlaubt. Tragen zwei Module je einen Typ `P`, sind es nach F1 A zwei Typen, und eine Instanz für den einen ist keine für den anderen. Beispiel: `formen` hat `(defrecord P (x Float))`, `masse` hat `(definterface Groesse [t] (groesse [(a t)] -> Float))`, `extra` benutzt beide und hat `(instance Groesse P (groesse [a] a.x))`, `wiegen` benutzt alle drei und hat `(defop wiege [] -> Float (groesse (P :x 0.5)))`; `(module haupt)` `(use formen masse wiegen)` `(+ (wiege) (groesse (P :x 0.25)))` ergibt 0.75, obwohl `haupt` `extra` nicht benutzt. Steht eine zweite `(instance Groesse P …)` in einem weiteren Modul des Programms, ist es `E-TYP-14`, auch wenn kein Modul beide benutzt, und zwar an beiden Instanzen: [[IFACE-05]] meldet „die zweite“, und zwischen zwei Modulen ist keine die zweite, weil kein Wert an der Reihenfolge der Module hängt ([[ZS-10]]); so hält es auch F4 A für Islands. In einem Modul bleibt es die zweite. Andere Antwort: die Regel aus v0.2, „genau eine Instanz pro Interface und Typ im Projekt, im Modul des Interfaces oder des Typs“.

**P8** ist die Karte F11 geworden.

**P9 Das Projekt.** Empfehlung: Welche Datei welches Modul enthält und welches Modul das Wurzelmodul ist, sagt das Projekt, nicht die Sprache (P.1; `korpus/projekt/fugator.toml` nennt `root = "show.fuga"`). Die Spezifikation verlangt nur, dass zu jedem Namen hinter `use` höchstens ein Modul gehört (P3). Daraus wird kein Satz; die Entscheidung hält es fest. Andere Antwort: Der Name eines Moduls sagt den Pfad seiner Datei (`abend.szenen.malen` liegt in `abend/szenen/malen.fuga`); das Projekt schreibt es anders (`szenen/malen.fuga`).

**P10 Ein Modulpfad.** Empfehlung: Unter `module` und `use` liest der Prüfer einen Feldpfad als Namen eines Moduls, mit allen seinen Teilen; er verweist auf keinen Namen, anders als ein Feldpfad im Ausdruck ([[LET-07]], `interpretation`). Das verlangt [[ADR-0030]] unter „Folgen“: „Wenn diese Formen ins Modell kommen, muss ihr Kapitel sagen, wie es einen solchen Pfad liest.“ Beispiel: `(module a.b)` `(let [a 1] a)` ergibt 1, und `a.b` zeigt nicht auf den Namen `a`. Andere Antwort: Der Pfad bleibt ein Feldpfad im Sinn von [[LET-07]]; dann zeigte `kopffarben.painting` auf einen Namen `kopffarben`, den niemand bindet.

## Folgerungen aus entschiedenem Text

Jede folgt aus einem entschiedenen Satz und braucht deine Wahl nicht; der Merge bestätigt sie.

| Nr | Folgerung | aus |
| --- | --- | --- |
| Z1 | Nur das Wurzelmodul bildet `main`. [[TICK-03]], [[TICK-04]] und [[TICK-05]] gelten für das Wurzelmodul, wie sie sagen; Definitionen und Deklarationen anderer Module gehören ebenso wenig zu `main`. Kein neuer Satz. | [[TICK-01]] |
| Z2 | `module` und `use` sind vergeben: `(let [use 1] use)` ist `E-NAME-04` an der Bindung. Kein neuer Satz. | [[LET-10]], Satz 1 von [[ADR-0040]] |
| Z3 | Ein fehlendes Modul ist ein Befund mit allem, was daran hängt: `E-MODUL-01` am `use`, und kein Name in diesem Modul wird dazu mit `E-NAME-07` gemeldet. Beispiel: `(module haupt)` `(use fehlt)` `(use anzeige)` `(port zaehl n)` meldet, sobald NM die Module der Bibliothek nennt, nur `E-MODUL-01` in Zeile 2 und an `zaehl` in Zeile 4 kein `E-NAME-07`; bis dahin ist es nicht bestimmt (`library-modules`). Neuer Satz N57. | `ne-abschluss.md` 9 (entschieden am 03.12.2026), Punkt 2: „Dasselbe gilt für Diagnosen: Ein fehlendes Modul ist eine Diagnose mit allem, was daran hängt (6.1b).“ und „Folgen. Was wegen der Ursache ohne Wert bleibt, steht in ihr und ist keine eigene Meldung.“; ebenso `abgleich.md` 3.4: „ein fehlendes Modul ist eine Diagnose mit allem, was daran hängt“ |
| Z4 | Was eine Geste im Live-Betrieb mit einem fehlenden Modul tut, sagt ND schon: „Was sich gar nicht vorbereiten lässt (Speicher, Pipeline, fehlendes Modul, gesperrter Kernel), ist eine Baustelle statt einer Ablehnung.“ Dieses Paket ändert daran nichts; das Modell kennt keine Gesten. | `nd-abschluss.md`, Nachtrag vom 02.12.2026, Punkt 8 |
| Z5 | Ein Operator, der den Port einer Island eines anderen Moduls liest, liest ihn wie den einer eigenen; das Lesen ist in jedem Operator erlaubt. Ob das Modul die Island sieht, sagt F4. Kein neuer Satz. | kern 1.3, Nachtrag vom 03.12.2026: „Lesen darf das jeder Operator (3 Nummer 8).“ |

## Neue Codes

| Code | wann | Punkt |
| --- | --- | --- |
| `E-MODUL-01` | ein `use` nennt ein Modul, das es nicht gibt | P4, Z3 |
| `E-MODUL-02` | `module` oder `use` falsch geschrieben: `module` nicht zuerst oder zweimal, ein Modulname nicht aus Teilen mit Kleinbuchstaben, eine Angabe, die die Form nicht kennt oder zweimal, ein Name zweimal in ihrem Vektor, ein Name hinter `:private`, den das Modul nicht hat oder der ein Fall ist, ein Modul zweimal oder sich selbst im `use`, `:only` oder `:as` an einem `use` mit mehreren Modulen | P3, P4, F8 |
| `E-MODUL-03` | ein Ausdruck auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist | F7 A |
| `E-NAME-06` | ein Name ohne Vorsatz, den zwei `use` bringen | F3 A, F5 |
| `E-NAME-07` | ein Name, den ein Modul des Programms trägt, den dieses Modul aber nicht sieht; ein Name hinter `:only`, den das Modul nicht öffentlich trägt; ein Name mit Vorsatz ohne passendes `:as` | F3, F4, F6, F8 |

Wo ein bestehender Code passt, nimmt das Paket ihn: `E-NAME-02` für doppelte Namen, `E-NAME-04` für einen Namen, den man nicht binden darf, `E-FORM-04` für eine Definition, die nicht auf oberster Ebene steht, `E-TYP-09` für einen Wert, dessen Typ nicht passt, `E-TYP-14` für zwei Instanzen (P7), `E-PORT-04` unter F9 B für jedes solche Ziel und unter F9 A für eine Island oder eine Deklaration ohne Nachrichten als Ziel in `main`. `E-NAME-02` meldet unter F11 A auch einen Typ, Fall oder ein Interface mit eingebautem Namen. Einen neuen Hinweis braucht nur F7 B; dann nähme das Paket den nächsten freien nach den Paketen Übergänge und Restfragen.

## Nicht in diesem Paket

| Punkt | warum nicht hier |
| --- | --- |
| Das Venue als Schnittstelle des Programms: P.2, P.4, P.8, P.16, `requires-venue`, und was ein Modul von den Namen sieht, die das Venue liefert (`wand`, `julia`, `huion`, `par`) | Was ein Venue ist und was es liefern muss, gehört zu den Geräten und Deklarationen (NK) und zum Cluster (NL). Unter F4 A kommen seine Namen nicht über `use`; das Modell hält an ihnen weiter an (`library`, `sources`). Die Gruppe NH nannte das Venue „neu und wichtig“; es braucht ein eigenes Paket. |
| K24, `main` im Cluster | NL |
| P.17, P.18, Presets und ihr Namensraum | Presets und Cues sind Deklarationen der Abläufe (NK); P.18 fragt, ob Presets, Fälle und Operatoren einen Namensraum teilen, und hängt an der Schreibweise der Presets |
| P.14, benannte Parameter in der Signatur | gehört zu K1 und den Signaturen; das Paket Typen (191) nennt Standardwerte als NR-87 |
| P.20, P.21, Tests mit `:with` | NK und NI (Abläufe, Tests); dass ein Test ein eigenes Wurzelmodul ist, sagt P2 |
| N31.6 (`{}` als Map), N31.7 (Paare zerlegen im Binder, Kasten `destructuring` in [[48-for-each]]), N25.6 (Feldzugriff über zwei Stufen), N21.1, N21.8 | Die Gruppe NH in `korpus/befunde.md` führt sie, sie handeln aber von Namen und Schreibweise, nicht von Modulen. N31.7 könnte vor der ersten Karte dazukommen, wenn du willst. |
| `defnative`, `defprocess` | NJ und NI (W6) |
| A3.3, Umbenennen über das ganze Projekt | ein Werkzeug; unter F1 A und F4 A weiß es, welche Module es treffen muss |
| Wie das Segment „Operator“ einer Stelle das Modul schreibt (F1) | mit dem Kasten `hints` ein späteres Paket „Ablauf eines Swaps“; N8 lässt die Zeichenfolge offen. |
| Was ein Swap als neuen Code zählt, wenn sich eine Datei ändert, die `use` einbindet | Paket Speichern und Laden (Pull Request 211); es geht um die Zuordnung über einen Swap. Ob der Name eines `Stored` ein Modul trägt, beantwortet dagegen F4 A hier: nein, er ist im Programm eindeutig. |
| P.13, der Regel-Kandidat „ein Modul mit Island darf nur vom Wurzelmodul und von Szenen benutzt werden“ | „Szene“ ist kein Begriff der Sprache; P2 und F4 A reichen: Die Island gibt es einmal, wer sie benutzt. Ein Hinweis dafür wäre ein Werkzeug. |

## Überschneidungen

| mit | was |
| --- | --- |
| Islands (Pull Request 165) | F4 (ISLAND-16, ISLAND-25), F8 (ISLAND-09, ISLAND-12, ISLAND-14 unter C), F9 (Kasten `main-ports`, PORT-13, PORT-15, PORT-17), F10 (NR-58); der Kasten `sources` nennt „Islands anderer Module“ und „ein Ziel, das von `use` kommen kann“; zwei Beispiele mit `(use core show files)` (P1) |
| Typen, Records und `match` (Pull Request 191) | F1 (REC-14, IFACE-10, IFACE-13), F5 (REC-14, Kasten `type-names`), F6 (TYPE-08, TYPE-09, REC-13), F8 (REC-06, IFACE-06 unter C), F11 (Kasten `type-names`, REC-14), P7 (IFACE-05) |
| Namen ([[ADR-0040]], auf `main`) | F1 liest Satz 3, 4 und 7 für mehrere Module; F3 baut auf Satz 4 und Satz 8; F11 antwortet für eingebaute Typen und Fälle anders als die Wahl zu F3 |
| Reinheit ([[ADR-0068]], auf `main`) | F8 C erweiterte die drei Angaben eines `defop`, die [[ADR-0068]] als die bekannten zählt |
| Wirkungen ([[ADR-0041]]) | F9 |
| Restfragen (Pull Request 206) | [[NR-65]] dort fragt, was gilt, wenn ein Operator an ein Ziel sendet, das es für ihn nicht gibt, und empfiehlt `E-PORT-04`; F9 hier fragt dasselbe für `main`. Ein Operator, den `main` ruft, ist nicht `main`: F9 A gilt nicht im Körper eines `defop`. [[NR-43]] dort fragt, was `2/60` ist; F6 A lässt es, wie es ist. |
| Speichern und Laden (parallel, Pull Request 211) | Swap über Module (dort), Namen von `Stored` (hier, F4) |
| die Szenarien (Pull Request 144) und der Thread, der sie nach 165, 181 und 191 durchs Modell führt | SZ-07 ist das einzige Szenario aus mehreren Modulen; unter F7 A meldet es `E-MODUL-03` viermal, unter F4 A `E-NAME-02` an `kamera`; F3 entscheidet, welchen `smooth` es ruft, F10, wohin es `licht` sendet |

Gebaut wird, wenn 165 und 191 auf `main` sind: F4, F8, F9 und F10 hängen an Regeln von 165, F1, F5, F6, F11 und P7 an Regeln von 191. Bis dahin bleibt das Modell unberührt.

## Was der Bau rechnet

Nach dem Bau liest das Modell `module` und `use`. Jede der 161 Dateien in `korpus/` und `probe/v2/neu/` wird als Programm mit den Modulen gelesen, die sie über `use` erreicht (T1); an ihren `use` von Modulen der Bibliothek hält das Modell am neuen Kasten `library-modules` an, wie es heute an `library` anhält. Was dabei neu als Befund herauskommt, trägt der Bau unter `expects` ein ([[ADR-0037]]): unter den Empfehlungen die 15 Einträge aus dem Abschnitt „Der Korpus unter den Empfehlungen“ (neun `E-MODUL-03` aus F7, vier aus `lib/fx.fuga` mit F8, zwei `E-NAME-02` in 38-ausfall aus F4), und der Pull Request wird Klasse C. `show.fuga` in `korpus/projekt/` wird ein Programm aus zwölf Modulen; die Namen, die das Venue liefert, bleiben am Kasten `library` oder `sources`, und `tests/szenen.fuga` ist ein Programm für sich. Unter F9 A kommen die 23 Beispiele am Kasten `main-ports` daran vorbei; 20 von ihnen rechnen dann, wie ihre Texte sagen (im Zweig von 165 21 von 24), und drei halten weiter an anderen Kästen an (F9). Die beiden Beispiele mit `(use core show files)` im Zweig von 165 halten zusätzlich am Kasten `library-modules` an (P1). Die vier Beispiele von REC-14 im Zweig von 191, die am Kasten `type-names` anhalten, bekommen ein Urteil: zwei Enums mit dem Fall `Rot` `E-NAME-02` in Zeile 2 (F5 A), `Rot` als Record und als Fall `E-NAME-02` in Zeile 2 (N18), `(defenum Wahl (Some) (Keins))` `E-NAME-02` in Zeile 1 (F11 A) und das eigene `Eq` keinen Befund (F11 A); der Kasten fällt weg. Ein anderes Beispiel, dessen Urteil sich ändert, habe ich nicht gefunden; der Bau rechnet es nach (`risk`). Nicht bestimmt bleiben: ein `use` eines Moduls, das nicht im Programm steht (`library-modules`, bis NM die Module der Bibliothek nennt), jeder Name der Bibliothek, den das Modell nicht kennt (`library`), Deklarationen und Geräte als Quellen und Ziele (`sources`, NG). `model/selftest.py` hat einen Fehler, der am Kopf `module` ansetzt; der Bau passt ihn an, und T1 bringt zwei neue.

## Belege

- Gelesen: `kern.md` 1.1 bis 1.4 mit den Nachträgen, 2 Nr. 2, 3, 7, 10 und 12, 7 Nr. 3, 10.3; `korpus/befunde.md` W6, W10, K11, K12, H8, P.1 bis P.21, die Gruppe NH, NF Schritt 2; `korpus/aenderungen/aufgaben.md` A2.1, A2.2, A3.3; `nf-abschluss.md` 4 Punkt 4; `nd-abschluss.md` N8 und den Nachtrag vom 02.12.2026; `ne-abschluss.md` 9 Punkt 2 und G3; `abgleich.md` 2.3 und 3.4; `spec-v0.2.md` (Module); [[ADR-0010]], [[ADR-0023]], [[ADR-0024]], [[ADR-0030]], [[ADR-0031]], [[ADR-0037]], [[ADR-0040]], [[ADR-0041]], [[ADR-0047]], [[ADR-0068]]; [[TICK-01]], [[TICK-03]], [[TICK-05]], [[LET-07]], [[LET-08]], [[LET-10]], [[LET-11]], [[READ-08]], [[READ-09]], [[DEFOP-06]] bis [[DEFOP-13]], [[DEFOP-21]], der Kasten `main-ports` in [[62-effects]], der Abschnitt „Operatoren“ in [[20-expressions]]; im Zweig von 165 ADR-0056 (F7), ISLAND-09, ISLAND-12, ISLAND-14, ISLAND-15, ISLAND-16, ISLAND-25, PORT-13 bis PORT-17, NR-58, der Kasten `sources`; im Zweig von 191 ADR-0063 (P11), TYPE-08, TYPE-09, REC-06, REC-13, REC-14, IFACE-05, IFACE-06, IFACE-10, IFACE-13, der Kasten `type-names`; im Zweig von Speichern und Laden das Dokument `speichern-und-laden.md`; alle Dateien in `korpus/projekt/`, die ersten Zeilen aller Dateien in `korpus/`; die Szenarien SZ-01 bis SZ-07.
- Mit `spec.py run` auf `main` bei 721360c: `(module show) 1` hält an „Form module“, `(use core) 1` an „Form use“, 01-julia an beiden und weiter; `(let [l/glow 1.5] l/glow)` ergibt 1.5; `(sum [1 2 3])` ergibt 6. Die 23 Beispiele mit `open=main-ports` einzeln: 20 halten nur dort an, [[EFFECT-01]] auch an `library`, `outputs`, `emit-hint` und `builtin-targets`, [[EFFECT-14]] an `library`, `emit-hint` und `builtin-targets`, das Beispiel mit `fn` in [[62-effects]] an `effect-purity`; im Zweig von 165 kommt PORT-13 dazu, das nur dort anhält.
- Im Zweig von 191 (bei 0b102a9), als Stellvertreter für mehrere Module: `(defop helfer [(x Float)] -> Float (* x 10.0)) (defop glow [(x Float)] -> Float (* (helfer x) 0.5)) (glow 1.0)` ergibt 5.0 (F1, F3, F8); mit einem zweiten `helfer` `E-NAME-02` (F1 B); `(defop glow [(x Float)] -> Float (* x 5.0)) (defop lglow [(x Float)] -> Float (+ x 0.5)) (+ (glow 1.0) (lglow 1.0))` ergibt 6.5 (F6, T1); `(defop drei [] -> Int 0) (+ (sum [1 2 3]) (drei))` ergibt 6 und mit einem eigenen `sum`, der 0 gibt, 0 (F1); zwei Records `P` und `Q` an der Stelle der beiden `P` ergeben 1.5 (F1); `(defop glow [(x Float)] -> Float x) (glow 1.0)` 1.0 (F3); `(defop g [] -> Float 2.0) (defop f [] -> Float (+ (g) 1.0)) (f)` 3.0 (P5); `(defenum Farbe (Rot) (Blau)) (defrecord Lampe (c Farbe)) (let [l (Lampe :c (Rot))] 1)` 1 und `(defrecord Lampe (c farbe))` `E-TYP-03` (F6); die zwei Enums mit `Pause`, `Rot` als Record und Fall und `Some` als Fall halten am Kasten `type-names`, mit anderen Namen ergibt der `match` 1 (F5, F11); Interface, Record, Instanz und `wiege` in einer Datei ergeben 0.75, mit einer zweiten Instanz `E-TYP-14` „(Groesse P) hat schon eine Instanz“ (P7); `(let [a 1] a)` 1 (P10).
- Im Zweig von 165 (bei 478ede1): `(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n)) (port zaehl n)` ergibt 0, 1, 1, 1, ebenso über `(defop stand [] -> Int (port zaehl n))` (F4), und beides addiert 0, 2, 2, 2 (P2); mit `:init 5` und `(send 2 -> n)` 5, 2, 2, 2 (F4 B); zwei Islands `zaehl` melden `E-NAME-02` in Zeile 2 (F4 A); `(defisland welt :tick 60 :out [(wetter Int :init 0)] (send 1 -> wetter)) (port welt wetter)` ergibt 0, 1, 1, 1 (F10); `(defop hell [] -> Float 0.5) (* (hell) 2.0)` ergibt 1.0 (F7); `(defisland zaehl :private :tick 60 …)` meldet `E-FORM-03` (F8); ein `true` an einen Ausgang `Int` hält am Kasten `signatures` an (F9: den Code bringt erst das Zusammenspiel von 165 und 191; ich nehme `E-TYP-09`, den Code eines Werts, dessen Typ nicht passt, im Zweig von 191).
- Gezählt mit `git grep` an 721360c: 161 Dateien `*.fuga` unter `docs/brainstorming/` (82 in `korpus/`, 79 in `probe/v2/neu/`), jede beginnt mit `(module …)`, nur `korpus.hotswap` kommt zweimal vor; alle 82 in `korpus/` benutzen `core`; `:only` und `:as` stehen an keinem `use`; ein einziges `use` steht hinter einer anderen Form (22-pga Zeile 25); ein einziges Blatt mit `/` zwischen zwei Zeichen außerhalb von Kommentaren und Zeichenketten, `2/60` in 11-zwei-rechner Zeile 15; 23 Beispiele mit `open=main-ports` (im Zweig von 165 24); kein Block der Spezifikation mit `(module`, zwei im Zweig von 165 mit `(use`. Die neun Programme unter F7 und ihre Zeilen habe ich aus den Formen auf oberster Ebene der benutzten Dateien gelesen (eine Form, deren Kopf weder eine Definition noch großgeschrieben ist), die Zeilen ihrer `use` aus den Dateien selbst; ebenso, über alle `use` von `korpus/` und `korpus/projekt/` hinweg, die übrigen Zeilen im Abschnitt „Der Korpus unter den Empfehlungen“ (welche Datei welche erreicht, welche Islands zweimal vorkommen, welche Namen eine Datei braucht, ohne das Modul zu benutzen, das sie trägt).
- VL (vvvv gamma), The Gray Book, „Documents and scope“ (thegraybook.vvvv.org, gelesen am 14.12.2026): „Each document can only see the nodes that can be found in the list of its dependecies“. Clojure: die Anleitung „How to ns“ von Stuart Sierra (stuartsierra.com, 2016) und die Referenz zu Namensräumen auf clojure.org, gelesen am 14.12.2026. Haskell 2010, Abschnitte 5.5.2 und 5.6.2, wie [[ADR-0040]] sie nennt.
- Die Nummern sind in der Planung des Projekts reserviert: ADR-0073 für die Entscheidung, ADR-0075 für T1, Fragen NR-100 bis NR-109 (gebraucht hat das Dokument keine; sie bleiben für den Bau, ungenutzte gehen zurück), das Kapitel 70-modules mit dem Präfix MOD, die Codes `E-MODUL-01` bis `E-MODUL-03`, `E-NAME-06` und `E-NAME-07` (in keinem Zweig vergeben). PORT-32 bis PORT-36 sind die nächsten freien nach dem Paket Islands; zählt 165 bis zum Bau weiter, nimmt der Bau die nächsten freien.

## Was danach passiert

Die Karten kommen erst, wenn du sagst, dass du bereit bist, nach den Karten der Übergänge und der Restfragen: zwölf, eine nach der anderen in der Reihenfolge der Einteilung, jede mit einer Nachricht, die ihre Beispiele mit Werten nennt. Jede Wahl schreibe ich sofort mit Datum und Uhrzeit in den Text des Pull Requests. Ab der ersten Karte ändert sich dieses Dokument nur noch durch Nachträge am Ende.

Gebaut wird, wenn Islands (165) und Typen (191) auf `main` sind. Dann bringt derselbe Pull Request alles Übrige (ADR-0043 Satz 6): die Entscheidung ADR-0073 mit deinen Antworten, jedem Satz, der eine Regel wird, und jedem Punkt ohne Karte; ADR-0075 für T1; das Kapitel 70-modules mit seinen Regeln und Beispielen; die neuen Regeln in 61-ports; den Code im Modell; die Einträge unter `expects` im Korpus. Davor prüft ein Review mit frischem Kontext den ganzen Pull Request. Gemergt wird nur auf dein „merge PR n“.

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2). Hängt ein Satz an einer Karte, steht sie in der Spalte „zu“; mit einer anderen Antwort ändert sich sein Wortlaut oder er fällt weg. Seine Beispiele stehen bei dem Punkt, zu dem er gehört. Die Regeln in 70-modules zählen von MOD-01 an; die in 61-ports nehmen die nächsten freien Nummern. „Eingebaut“ sind die Namen aus kern 1.3, die Fälle `Ok`, `Err`, `Some` und `None` (kern 2 Nr. 4) und die eingebauten Typen; „ein Modul des Projekts“ ist jedes Modul, das kein Modul der Bibliothek ist.

| Nr | Regel | zu | Satz | mehr als in der Empfehlung |
| --- | --- | --- | --- | --- |
| N1 | MOD-01 | F1, Karte 1 | Der Name eines `defop`, eines Records, eines Enums, eines Falls, eines Interfaces und einer Methode gilt in dem Modul, das ihn definiert, dort auch vor seiner Definition, und in jedem Modul, in das `use` ihn bringt. |  |
| N2 | MOD-02 | F1, Karte 1 | „Im ganzen Programm“ heißt in [[DEFOP-07]], [[DEFOP-08]] und REC-14 für einen solchen Namen: in diesen Modulen. |  |
| N3 | MOD-03 | F1, Karte 1 | Was [[DEFOP-11]], REC-14 und IFACE-13 mit `E-NAME-02` melden, melden sie nur für zwei Definitionen in einem Modul. |  |
| N4 | MOD-04 | F1, Karte 1 | Zwei Records, Enums oder Interfaces desselben Namens in zwei Modulen sind zwei verschiedene Typen oder Interfaces. |  |
| N5 | MOD-05 | F2, Karte 2 | Jedes Modul sieht ohne `use` die Kernformen, die Köpfe der Umschreibungen, jeden eingebauten Namen und jeden Namen der Bibliothek. |  |
| N6 | MOD-06 | F2, Karte 2 | Ein `use` eines Moduls der Bibliothek bringt ohne `:as` keinen Namen dazu. |  |
| N7 | MOD-07 | F3, Karte 3 | `(use m)` bringt jeden öffentlichen Namen von `m` ohne Vorsatz in das Modul. |  |
| N8 | MOD-08 | F3, Karte 3 | `(use m :only [a b])` bringt von den Namen von `m` nur `a` und `b`. |  |
| N9 | MOD-09 | F3, Karte 3 | Steht hinter `:only` ein Name, den `m` nicht öffentlich trägt, meldet der Prüfer `E-NAME-07`. | Den Code nennt die Empfehlung nur im Beispiel mit `weich`. |
| N10 | MOD-10 | F3, Karte 3 | Ein eigener `defop`, Record, Enum, Fall, ein eigenes Interface oder eine eigene Methode verdeckt im ganzen Modul einen gleichen Namen, den `use` bringt. | Islands und Deklarationen sind ausgenommen (F4). |
| N11 | MOD-11 | F3, Karte 3 | Ein Name, den `use` aus einem Modul des Projekts bringt, verdeckt einen gleichen eingebauten Namen oder einen Namen der Bibliothek. |  |
| N12 | MOD-12 | F3, Karte 3 | Bringen zwei `use` denselben Namen ohne Vorsatz, und definiert das Modul ihn nicht selbst, meldet der Prüfer jeden Gebrauch dieses Namens ohne Vorsatz mit `E-NAME-06`. |  |
| N13 | MOD-13 | F3, Karte 3 | Einen Namen, den ein anderes Modul des Programms trägt, den dieses Modul aber nicht sieht, meldet der Prüfer mit `E-NAME-07`. | gilt auch für einen privaten Namen (F8) und für eine Island oder Deklaration (F4) |
| N14 | MOD-14 | F4, Karte 4 | Der Name einer Island oder einer Deklaration gilt in ihrem Modul und in jedem Modul, in das `use` ihn bringt. |  |
| N15 | MOD-15 | F4, Karte 4 | Zwei Islands, zwei Deklarationen oder eine Island und eine Deklaration desselben Namens sind `E-NAME-02`, auch in verschiedenen Modulen. | Eine Island und eine Deklaration gleichen Namens nennt die Empfehlung nicht eigens; `:from` kann beide meinen. Gezählt wird nur eine Deklaration, die einen Namen trägt; ob etwa `(OscRoutes …)` in 34-protokolle einen trägt, sagt NK. |
| N16 | MOD-16 | F4, Karte 4 | Stehen die beiden in verschiedenen Modulen, meldet der Prüfer den Befund an beiden. |  |
| N17 | MOD-17 | F5, Karte 5 | In einem Modul sind zwei Fälle desselben Namens `E-NAME-02`, auch wenn sie zu zwei Enums gehören. |  |
| N18 | MOD-18 | F5, Karte 5 | Ein Fall, der in seinem Modul wie ein Record, ein Enum oder ein Interface heißt, ist `E-NAME-02`. | gilt auch unter F5 B |
| N19 | MOD-19 | F6, Karte 6 | `(use m :as x)` bringt jeden öffentlichen Namen von `m` als `x/name` und keinen ohne Vorsatz. |  |
| N20 | MOD-20 | F6, Karte 6 | Ein Name, in dem zwischen zwei Zeichen ein `/` steht, ist ein Name mit Vorsatz `x/name`. | Ein Blatt, das mit einer Ziffer beginnt, wie `2/60`, ist nach [[READ-08]] kein Name und bleibt, wie es ist. |
| N21 | MOD-21 | F6, Karte 6 | Ein Name mit Vorsatz `x/name` meint `name` aus dem Modul, das ein `use` dieses Moduls mit `:as x` nennt. |  |
| N22 | MOD-22 | F6, Karte 6 | Ob ein Name mit Vorsatz groß- oder kleingeschrieben ist, zählt nach dem Teil hinter dem `/`. |  |
| N23 | MOD-23 | F6, Karte 6 | Nennt kein `use` dieses Moduls `:as x`, oder trägt das Modul mit `:as x` keinen öffentlichen Namen `name`, meldet der Prüfer `E-NAME-07`. |  |
| N24 | MOD-24 | F6, Karte 6 | Einen Namen mit Vorsatz bindet kein `let`, kein Parameter und keine Definition; sonst meldet der Prüfer `E-NAME-04`. |  |
| N25 | MOD-25 | F7, Karte 7 | Einen Ausdruck auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist, meldet der Prüfer mit `E-MODUL-03`, außer er ist `module`, `use`, eine Definition oder eine Deklaration. |  |
| N26 | MOD-26 | F8, Karte 8 | Einen Namen, den `(module m :private [a …])` nennt, sieht nur das Modul `m`. |  |
| N27 | MOD-27 | F8, Karte 8 | Hinter `:private` steht nur ein Name, den das Modul selbst definiert oder deklariert und der kein Fall ist; sonst meldet der Prüfer `E-MODUL-02`. | Dass der Name kein Fall sein darf, sagt die Empfehlung nicht; ein Fall ist privat, wenn sein Enum es ist. |
| N28 | MOD-28 | F8, Karte 8 | Ist ein Enum privat, sind es auch seine Fälle. |  |
| N29 | MOD-29 | F8, Karte 8 | Ist ein Interface privat, sind es auch seine Methoden. |  |
| N30 | PORT-32 | F9, Karte 9 | In einem Ausdruck der Island `main`, außerhalb des Körpers eines `defop`, ist ein Ziel, das kein Modul des Programms als Island oder Deklaration trägt und das nicht `show` oder `system` ist, ein Ausgang der Island `main`. | Die Worte „außerhalb des Körpers eines `defop`“ stehen in der Empfehlung, weil ein `send` dort [[NR-65]] gehört. |
| N31 | PORT-33 | F9, Karte 9 | Nennt dort ein Ziel eine Island oder eine Deklaration, die keine Nachrichten annimmt, meldet der Prüfer `E-PORT-04`. | Die Empfehlung nennt diesen Fall nicht; im Körper einer Island lässt PORT-13 nur Deklarationen zu, die Nachrichten annehmen. |
| N32 | PORT-34 | F9, Karte 9 | Ein solcher Ausgang hat den Typ, den die `send` an ihn liefern. | Ein Leser ohne `:init` ist `E-PORT-02` (PORT-07 im Zweig von 165). |
| N33 | PORT-35 | F9, Karte 9 | Liefert ein `send` an einen Ausgang von `main` einen anderen Typ als ein `send` vor ihm, meldet der Prüfer `E-TYP-09`. | Den Code nennt die Empfehlung nur im Beispiel; `E-TYP-09` ist im Zweig von 191 der Code eines Werts, dessen Typ nicht passt. |
| N34 | PORT-36 | F10, Karte 10 | Heißen ein Ausgang einer Island und eine Deklaration gleich, meint ein `send` im Körper der Island den Ausgang. | beantwortet NR-58 |
| N35 | MOD-30 | F11, Karte 11 | Ein Record, ein Enum, ein Fall oder ein Interface, das wie ein Name der Bibliothek heißt, verdeckt diesen in seinem Modul und dort, wohin `use` es bringt. |  |
| N36 | MOD-31 | F11, Karte 11 | Ein Record, ein Enum, ein Fall oder ein Interface, das wie ein eingebauter Typ oder wie `Ok`, `Err`, `Some` oder `None` heißt, meldet der Prüfer mit `E-NAME-02`. |  |
| N37 | MOD-32 | P1 | Ein Programm ohne `(module …)` ist ein Wurzelmodul ohne Namen. |  |
| N38 | MOD-33 | P2 | Das Programm ist das Wurzelmodul mit jedem Modul des Projekts, das von ihm aus über `use` zu erreichen ist, jedes genau einmal. |  |
| N39 | MOD-34 | P3 | Steht `(module …)` in einem Modul, ist es seine erste Form; sonst meldet der Prüfer `E-MODUL-02`. |  |
| N40 | MOD-35 | P3 | Ein zweites `(module …)` in einem Modul meldet der Prüfer mit `E-MODUL-02`. |  |
| N41 | MOD-36 | P3 | Der Name eines Moduls besteht aus Teilen, die durch Punkte getrennt sind, und jeder Teil ist ein Name, der mit einem Kleinbuchstaben beginnt und kein `/` enthält; sonst meldet der Prüfer `E-MODUL-02`. |  |
| N42 | MOD-37 | P3 | Hinter seinem Namen kennt `module` nur `:private` mit einem Vektor von Namen; sonst meldet der Prüfer `E-MODUL-02`. | Unter F8 B bis D fällt der Satz weg. |
| N43 | MOD-38 | P3 | Hinter seinen Modulen kennt `use` nur `:only` mit einem Vektor von Namen und `:as` mit einem Namen, der mit einem Kleinbuchstaben beginnt und weder Punkt noch `/` enthält; sonst meldet der Prüfer `E-MODUL-02`. | Unter F6 B fällt `:as` weg. |
| N44 | MOD-39 | P3 | Eine Angabe an `module` oder `use` steht höchstens einmal; sonst meldet der Prüfer `E-MODUL-02`. |  |
| N45 | MOD-40 | P3 | Im Vektor einer Angabe steht jeder Name höchstens einmal; sonst meldet der Prüfer `E-MODUL-02`. |  |
| N46 | MOD-41 | P3 | Zwei Module desselben Namens in einem Programm meldet der Prüfer mit `E-NAME-02`, an beiden. |  |
| N47 | MOD-42 | P4 | `module` und `use` stehen nur auf oberster Ebene; sonst meldet der Prüfer `E-FORM-04`. |  |
| N48 | MOD-43 | P4 | Ein Modul nennt ein anderes in seinen `use` höchstens einmal; sonst meldet der Prüfer `E-MODUL-02`. |  |
| N49 | MOD-44 | P4 | Ein Modul nennt sich selbst in keinem `use`; sonst meldet der Prüfer `E-MODUL-02`. |  |
| N50 | MOD-45 | P4 | `:only` und `:as` stehen nur an einem `use` mit genau einem Modul; sonst meldet der Prüfer `E-MODUL-02`. |  |
| N51 | MOD-46 | P4 | Nennt ein `use` ein Modul, das es nicht gibt, meldet der Prüfer `E-MODUL-01` am `use`. |  |
| N52 | MOD-47 | P5 | Zwei Module dürfen einander benutzen, auch über weitere Module. |  |
| N53 | MOD-48 | P6 | `use` bringt nur Namen, die das benutzte Modul selbst auf oberster Ebene definiert oder deklariert. |  |
| N54 | MOD-49 | P7 | Eine `instance` und ein `derive` gelten im ganzen Programm, auch in Modulen, die ihr Modul nicht benutzen. |  |
| N55 | MOD-50 | P7 | Stehen zwei Instanzen eines Interfaces für denselben Typ in verschiedenen Modulen, meldet der Prüfer `E-TYP-14` an beiden. | IFACE-05 sagt „die zweite“; zwischen zwei Modulen ist keine die zweite (wie N16). |
| N56 | MOD-51 | P10 | Unter `module` und `use` ist ein Feldpfad der Name eines Moduls und verweist auf keinen Namen. |  |
| N57 | MOD-52 | Z3 | Nennt ein Modul ein `use`, dessen Modul es nicht gibt, meldet der Prüfer in diesem Modul keinen Namen mit `E-NAME-07`. |  |

Dazu kommen die vier Sätze von T1 in ADR-0075: „Ein Beispiel aus mehreren Modulen steht in einem Block; eine Zeile `;; ---` trennt die Module, das erste ist das Wurzelmodul, und die Zeilen zählen durch den ganzen Block.“, „Der Treiber des Korpus liest jede Datei als Wurzelmodul eines Programms mit jedem Modul, das sie über `use` erreicht, und findet ein Modul unter den Dateien des Korpus nach dem Namen in ihrem `(module …)`.“, „Einen Befund in einer anderen Datei des Programms rechnet der Treiber der Datei zu, die er als Programm liest, in der Zeile ihres `use`, über das sie jene Datei erreicht, außer der Befund kommt auch, wenn jene Datei selbst als Programm gelesen wird.“ und „Erreicht die Datei jene über mehrere `use`, zählt das erste davon, und ein `use`, das über mehrere Zeilen geht, in der Zeile, in der es beginnt.“

Ein Beispiel mit dem Code haben bis zu NM nicht: N6, N51 und N57, deren Beispiele den Kasten `library-modules` zeigen, und bis zu NG und NK die Teile von N14 bis N16, N31 und N34, die Deklarationen betreffen; ihre Beispiele zeigen den Kasten `library`. Alle anderen Sätze haben Beispiele mit Wert oder Code bei ihrem Punkt.
