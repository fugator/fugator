# Mehrere Fälle mit `cond`: Fragen zum Entscheiden

Paket Mehrere Fälle, [Issue #418](https://github.com/fugator/fugator/issues/418). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 83a459c. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. `cond` ist eine kleine Form für mehrere Fälle untereinander. Sie steht für die Treppe aus `if`, die man heute schreibt, und bringt keine neue Art zu rechnen. Im Graphen ist sie ein Kasten statt einer Kette von Kästen.
2. **Drei Karten** sind offen: wie der letzte Fall geschrieben wird (K1), ob er immer dastehen muss (K2) und ob ein Fall neu beginnt, wenn er nach einem anderen wieder drankommt (K3). Sie hängen nicht voneinander ab.
3. Alles Übrige folgt aus dem, was für `if` und `match` schon gilt, und bekommt keine Karte.
4. Gebaut wird erst, wenn du es auf einer eigenen Karte sagst.

So sieht es unter den Empfehlungen aus, am Saallicht aus SZ-07:

```
heute     (if (= saal 1) 1.0 (if (= b 2) 0.0 (if (= b 3) 0.3 (if (= b 4) 1.0 0.8))))

mit cond  (cond ((= saal 1) 1.0)     ; Putzlicht
                ((= b 2)    0.0)     ; Show
                ((= b 3)    0.3)     ; Pause
                ((= b 4)    1.0)     ; Notfall
                :else       0.8)     ; sonst
```

Beide geben über die 26 Ticks von SZ-07 dasselbe Licht: 0.8, 0.8, 1.0, 0.8, dann fünfmal 0.0, dreimal 0.3, und so weiter.

## Auf einen Blick

| | Punkt | Empfehlung | Karte |
| --- | --- | --- | --- |
| K1 | Wie der letzte Fall geschrieben wird | `:else 0.8` | **ja** |
| K2 | Muss der letzte Fall dastehen? | ja, immer; sonst ein Fehler | **ja** |
| K3 | Beginnt ein Fall neu, der nach einem anderen wieder drankommt? | ja, wie bei `match` und `xfade` | **ja** |
| P1 | Welcher Fall gilt und was läuft | der erste, dessen Bedingung wahr ist; alles andere ruht wie bei `if` | keine |
| P2 | Wie ein Fall geschrieben wird | ein Paar in Klammern, `(bedingung wert)`, wie ein Zweig von `match` | keine |
| P3 | Welche Zeile ein Fehler nennt | die Zeile des Falls, der falsch ist | keine |
| P4 | Typ der Fälle | alle zusammen, wie die Zweige eines `match` | keine |
| P5 | Stellen beim Ändern während der Show | dieselben wie in der Treppe | keine |
| P6 | `cond` als Name | wie `when`: ein eigener Name `cond` verdeckt es | keine |
| P7 | Der Graph | ein Kasten mit einer Reihe je Fall; bestehende Treppen bleiben Treppen | keine |

## Worum es geht

**Umfang.** Du hast am 22.12.2026 um 19:22 UTC auf die Karte „Sollen wir diese vier Lücken jetzt angehen?“ geantwortet: „Ja, alle vier“. Auf der Karte stand dazu: „Für mehrere Fälle käme eine kleine Form dazu: (cond ((= w 'geh') 1) ((= w 'nimm') 2) (else 0)).“ und „Wie sie genau aussehen, entscheidest du danach auf Karten.“ Die Schreibweise dort war der Wunsch aus dem Bericht „Was Fuga noch nicht ausdrücken kann“, Punkt 3, und legt nichts fest.

**Wie oft es vorkommt.** Eine Treppe heißt hier: Im letzten Zweig eines `if` steht wieder ein `if`. Gezählt nach dem Text:

| Quelle | Programme mit Treppe | Treppen | längste |
| --- | --- | --- | --- |
| Programme aus dem Bericht | 19 von 96 | 22 | 5 Bedingungen |
| Korpus | 6 von 113 Dateien | 6 | 4 (SZ-11, `teil-bei`) |
| Seiten der Szenarien | 7 | 18 | 10 (SZ-07) |

Bei 7 der 22 Treppen aus dem Bericht vergleicht jede Bedingung denselben Wert mit einer festen Zahl oder einem festen Text; bei den übrigen sind die Bedingungen verschieden. Deshalb hilft eine Form über Bedingungen allen, ein `match` über Zahlen und Texte nur einem Drittel.

**Stand.** Das Modell kennt `cond` nicht und hält daran an. Was ein `cond` gibt, das für eine Treppe steht, habe ich an der Treppe mit `python model/spec.py run` gerechnet. Wo K3 davon abweicht, habe ich es an einem Programm mit einem eigenen `if` je Fall gerechnet („Belege“). Was der Prüfer zu einem `cond` meldet, ist von Hand aus den Sätzen gerechnet.

**So liest du es.** Entschiedenen Text zitiere ich wörtlich. Die Sätze, die Regeln würden, heißen S1 bis S8; ihre Nummern vergibt der Bau im neuen Kapitel `36-cond`. Außer bei K1 schreiben alle Beispiele den letzten Fall mit `:else`.

**Zusagen.** [[ZS-10]] hält: Welcher Fall gilt, folgt aus den Bedingungen dieses Ticks und sonst aus nichts. [[ZS-20]] bis [[ZS-24]] halten, wie sie für `if` halten; der Bau nimmt `cond` in die kleinen Programme auf, an denen ihre Treiber rechnen. [[ZS-26]] bis [[ZS-28]] halten, weil ein `cond` dieselben Stellen hat wie seine Treppe (S7). [[ZS-30]] hält, weil Bedingungen und Fälle gewöhnliche Ausdrücke in ihrem Zweig bleiben. Eine neue Zusage braucht es nicht.

Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt. Die Klasse des Baus rechnet `risk`, wenn er da ist.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | warum |
| --- | --- | --- |
| K1 letzter Fall, Schreibweise | ja | Jedes `cond` sieht danach anders aus, zuerst das Saallicht aus SZ-07 ([[ADR-0079]] Satz 1); „wie sie genau aussehen“ wolltest du auf Karten (Satz 5) |
| K2 letzter Fall, Pflicht | ja | Das Saallicht ohne sein `0.8` ist unter A ein Fehler, unter C nicht (Satz 1) |
| K3 Beginn eines Falls | ja | In SZ-07 beginnt Malen nach der Pause neu oder nicht (Satz 1) |
| P1 bis P6 | keine | Eine andere sinnvolle Antwort macht aus keinem Programm eines Szenarios oder des Korpus etwas anderes, oder sie widerspräche dem, was für `if` und `match` gilt (Satz 4) |
| P7 Graph | keine | Es ändert keinen Wert und keinen Fehler (Satz 1) |

## Wurzeln und Konflikte

Die Wurzel ist K3: Unter A stehen die Fälle nebeneinander wie bei `match`, unter B liegen sie ineinander wie bei `if`. Vier Stellen im entschiedenen Text berührt das Paket:

- **W1, kern 1.2 (K3, Antwort A).** „Eine Umschreibung hat keine eigene Bedeutung; sie steht für Kernformen und Operatoren.“ Unter A stimmt `cond` in allem mit der Treppe überein, nur nicht in dem, was `(entered?)` liest; S3 sagt es dafür. Das Vorbild ist `xfade`: Es steht in derselben Tabelle, und auch dort sagt ein eigener Satz, dass jeder Zweig ein Kontext ist ([[FADE-27]]). Unter B gäbe es die Ausnahme nicht.
- **W2, [[ENTER-02]] (K3, Antwort A).** „Kontext ist der nächste umgebende Zweig von `if` oder `match` oder der Element-Körper; …“ nennt `cond` nicht. S3 ergänzt es, wie [[FADE-27]] es für `xfade` tut; der Satz selbst bleibt.
- **W3, [[MATCH-11]].** „Auswahl ohne Blende ist `match`, mit Blende `xfade`.“ Der Satz kommt aus kern 10.2, wo er die Form `switch` ersetzt. Ich lese ihn als Auswahl nach dem Fall eines Werts. `cond` wählt nach Bedingungen, wie `if` es heute schon tut. Der Satz bleibt.
- **W4, [[LET-11]] und [[REWRITE-02]].** Beide zählen die Umschreibungen auf, die es gab. S8 und S7 sagen dasselbe für `cond`.

## K1 Wie wird der letzte Fall geschrieben?

**Frage.** Der letzte Fall gilt, wenn keine Bedingung wahr ist. Er hat selbst keine Bedingung. Was steht an ihrer Stelle?

| Antwort | so sieht es aus |
| --- | --- |
| **A: `:else`, ohne Klammern** | `(cond ((= saal 1) 1.0) ((= b 2) 0.0) :else 0.8)` |
| B: `else` in Klammern | `(cond ((= saal 1) 1.0) ((= b 2) 0.0) (else 0.8))` |
| C: `_` in Klammern | `(cond ((= saal 1) 1.0) ((= b 2) 0.0) (_ 0.8))` |

**Was dafür und dagegen spricht.**

- **A** nimmt das Wort, das Fuga für „sonst“ schon hat: `(mean xs :else 0)`, `(try (parse zeile) :else 0)`, ein Feld mit `:else`, ein `Stored` mit `:else`. Ein Wort mit Doppelpunkt kann kein Name sein, also kann es nichts verdecken. Der letzte Fall sieht dafür anders aus als die übrigen.
- **B** steht so in Racket und Scheme und auf deiner Karte. Jede Reihe ist ein Paar. Vier Programme des Berichts schrieben in ihrer ersten Fassung ein `cond`, bevor klar war, dass es fehlt, und alle vier mit `(else …)` (8, 18, 20 und 60): Wer es aus einer anderen Sprache kennt, schreibt es so von selbst. Dafür wird `else` ein besonderes Wort: `(let [else 1] else)` läuft heute und gibt 1, und ein eigener Regler namens `else` wäre in einem `cond` nicht mehr zu lesen.
- **C** sieht aus wie der letzte Zweig von `match`. Dort steht `_` aber in einem Muster; an der Stelle einer Bedingung steht ein Ausdruck, und da heißt es etwas anderes: „`_` ist ein Loch, wo ein Ausdruck oder das Feld einer Deklaration stehen müsste: "fehlt noch". In einem Muster heißt `_` "egal"“ (kern 2 Nr. 13).

**Empfehlung: A.** Ein Wort für „sonst“ in der ganzen Sprache, und kein neuer besonderer Name. Wer aus Gewohnheit `(else 0.8)` schreibt, bekommt einen Fehler in dieser Zeile, der `:else 0.8` nennt.

> S1: Ein `cond` ist `(cond (bedingung wert) … :else wert)`: mindestens ein Fall als Paar aus Bedingung und Wert, danach der letzte Fall.

Unter B hieße es darin `(else wert)`, unter C `(_ wert)`.

## K2 Muss der letzte Fall dastehen?

**Frage.** Du schreibst das Saallicht und vergisst das „sonst“. Was ist, wenn keine Bedingung wahr ist?

```
(cond ((= saal 1) 1.0)
      ((= b 2)    0.0)
      ((= b 3)    0.3)
      ((= b 4)    1.0))        ; und im Standby?
```

| Antwort | was daraus wird |
| --- | --- |
| **A: Er steht immer da** | Ein Fehler, `E-FORM-03` in der Zeile des `cond`. Auch wo nur gesendet wird, steht `:else (nothing)`. |
| B: Er darf fehlen, wo nur gesendet wird | Das Saallicht ist derselbe Fehler wie unter A. `(cond ((= t 1) (send 1.0 -> licht)) ((= t 2) (send 0.5 -> licht)))` geht und sendet sonst nichts, wie `when`. |
| C: Er darf immer fehlen | Kein Fehler. Im Standby hat das Licht keinen Wert, wie bei einem `match`, dem ein Fall fehlt ([[MATCH-07]]). Weil der Prüfer nicht wissen kann, ob die Bedingungen reichen, gilt jedes `cond` ohne letzten Fall als unfertig und darf außer in `:develop` an keinem Ausgang hängen ([[MATCH-08]]). |

**Was dafür und dagegen spricht.** Bei `if` ist es entschieden: „`if` hat zwei Zweige gleichen Typs.“ ([[IF-01]]), `(if true 1)` ist ein Fehler. Bei `match` darf ein Fall fehlen, weil der Prüfer die fehlenden aufzählen kann; bei Bedingungen kann er das nicht. In keiner der 22 Treppen aus dem Bericht und in keiner des Korpus oder der Szenarien steht am Ende „nichts“: Jede hat einen echten letzten Wert. Für B sprechen drei Stellen im Bericht, an denen zwei `when` nebeneinander stehen (Programme 32, 48 und 50); sie gehen auch weiter als zwei `when`. Wer unter A absichtlich etwas offen lassen will, schreibt `:else _`.

**Empfehlung: A.** Es ist dieselbe Regel wie bei `if`, und sie fängt das vergessene „sonst“ beim Schreiben. A lässt sich später zu B lockern, ohne dass ein Programm sich ändert; umgekehrt nicht.

> S2: Der letzte Fall eines `cond` steht immer da.

Unter B käme dazu: „Er darf fehlen, wo eine Wirkung stehen darf; dann ist er `(nothing)`.“ Unter C hieße S2: „Fehlt der letzte Fall und ist keine Bedingung wahr, hat das `cond` in diesem Tick keinen Wert, und `check` führt den fehlenden Fall als unfertig.“

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(cond (true 1))` | `E-FORM-03` | `E-FORM-03` | 1, unfertig |
| `(cond (false 1) (true 2))` | `E-FORM-03`: `(true 2)` ist ein Fall und nicht der letzte | `E-FORM-03` | 2, unfertig |
| `(cond ((= t 1) (send 1.0 -> a)))` | `E-FORM-03` | sendet im ersten Tick | sendet im ersten Tick, unfertig |
| `(cond ((= t 1) (send 1.0 -> a)) :else (nothing))` | sendet im ersten Tick | ebenso | ebenso |

## K3 Beginnt ein Fall neu, wenn er wieder drankommt?

**Frage.** Zustand in einem Fall ruht, solange ein anderer Fall dran ist, und läuft danach weiter; das ist wie bei `if` und `match` und steht nicht zur Wahl. Offen ist `(entered?)`: das Zeichen „hier beginnt es gerade“, an dem ein Film oder ein Zähler von vorn startet. Ist es wahr, wenn ein Fall nach einem anderen wieder drankommt?

Bei `match` stehen die Zweige nebeneinander, und es ist jedes Mal wahr. Bei einer Treppe aus `if` liegt jeder Fall im letzten Zweig des Falls darüber. „`(entered?)` ist ein im Tick fester Wert: wahr bei der ersten Aktivierung eines Kontexts, wenn er bei der vorigen Aktivierung des umgebenden Kontexts nicht aktiv war.“ ([[ENTER-01]]) Ein Fall weiter oben hält also alle Fälle darunter an, und ein Fall weiter unten nicht.

**An drei Szenen.** Szene 2 zählt ihre Bilder und beginnt bei `(entered?)` mit 1. Die Show springt 2, 2, 1, 2, 3, 2:

```
(cond ((= szene 1) 10)
      ((= szene 2) (let [n (if (entered?) 1 (+ (prev n 0) 1))] n))
      :else        30)
```

| Antwort | Werte | |
| --- | --- | --- |
| **A: Jeder Fall beginnt neu** | 1, 2, 10, **1**, 30, **1** | nach Szene 1 und nach Szene 3 neu |
| B: Wie in der Treppe | 1, 2, 10, **3**, 30, **1** | nach Szene 1 weiter, nach Szene 3 neu |

**An SZ-07.** Um 20:05 drückst du „Weiter“, und die Seite verlangt: „Malen läuft dort weiter, wo es stand“. Dort ist `e-akt`, der Eintritt in den Akt Malen, `(if laeuft (if (= a 1) (entered?) false) false)`. Als `cond` steht die Pause als erster Fall darüber:

```
(cond ((not laeuft) false)
      ((= a 1)      (entered?))
      :else         false)
```

| Antwort | `e-akt` ist wahr in Tick | Malen nach der Pause |
| --- | --- | --- |
| **A: Jeder Fall beginnt neu** | 8, **13**, 20 | beginnt neu, wenn etwas darin an `(entered?)` hängt |
| B: Wie in der Treppe | 8, 20 | läuft weiter |

Soll Malen unter A weiterlaufen, schreibst du die Pause um das `cond` herum, wie die Seite es heute tut: `(if laeuft (cond ((= a 1) (entered?)) :else false) false)` gibt 8 und 20.

**Was dafür und dagegen spricht.** Unter A sagt ein Satz alles: „Kommt ein Fall dran, der gerade nicht dran war, beginnt er.“ Die Reihenfolge der Fälle ist dafür gleichgültig, und wer von `match` zu `cond` wechselt, bekommt dasselbe. Der Preis: Eine Pause oder ein Notfall als erster Fall startet die Szenen neu, und eine Treppe, deren Fälle `(entered?)` lesen, wird nicht durch bloßes Umschreiben zu einem gleichen `cond`. Unter B ist `cond` ohne jede Ausnahme die Treppe, und eine Pause oben tut das Erwartete. Der Preis: Schiebst du Szene 3 vor Szene 2, ändert sich, wann Szene 2 neu beginnt, und im Graphen, wo die Fälle nebeneinander in einem Kasten stehen, sieht man das nicht.

In keiner Treppe des Berichts, des Korpus oder der Szenarien steht heute `(entered?)` in einem Fall. SZ-07 fragt danach an zwei `if`, die ineinander liegen und die man als `cond` so schriebe wie oben; in SZ-01 lässt es einen Zweig von `xfade` neu beginnen, den Drop.

**Empfehlung: A.** Man sieht mehrere Fälle nebeneinander, also sollen sie sich so verhalten. Wer eine Pause meint, schreibt sie als Pause außen herum.

> S3: Jeder Fall eines `cond`, auch der letzte, ist ein Kontext für `(entered?)`; sein umgebender Kontext ist der, in dem das `cond` steht, und dort stehen auch die Bedingungen.

Unter B entfällt S3. Der letzte Halbsatz trennt so: `(cond ((= t 1) 10) ((entered?) 20) :else 30)` auf oberster Ebene gibt unter A 10, 30, 30, unter B 10, 20, 30.

## Ohne Karte

### P1 Welcher Fall gilt und was läuft

> S4: `(cond (a x) (b y) … :else z)` steht für `(if a x (if b y … z))`: Der erste Fall, dessen Bedingung wahr ist, gibt den Wert, und wenn keine wahr ist, der letzte.

Daraus folgt ohne eigenen Satz, was für `if` entschieden ist: Eine Bedingung ist ein `Bool` ([[IF-04]]). Gerechnet werden nur die Bedingungen bis zur ersten wahren und nur der Fall, der gilt ([[IF-02]]); was nicht läuft, ruht mit seinem Zustand. Der Prüfer liest trotzdem jeden Fall ([[IF-03]]). Ein `cond` darf stehen, wo die Treppe stehen darf: in einem GPU-Körper, und mit Wirkungen in den Fällen, wo Wirkungen stehen dürfen. Eine Bedingung, die ein Raster ist, ist derselbe Fehler wie bei `if` ([[GPU-30]]).

| Programm, `t` zählt die Ticks ab 1 | Werte |
| --- | --- |
| `(cond ((= t 2) 1.0) ((< t 4) 0.5) :else 0.0)` | 0.5, 1.0, 0.5, 0.0 |
| `(cond ((< t 3) 1) ((< t 5) 2) :else 3)`: in Tick 1 sind beide Bedingungen wahr, die erste gilt | 1, 1, 2, 2, 3 |
| `(cond ((= t 3) 10) :else (let [n (+ (prev n 0) 1)] n))`: der Zähler ruht in Tick 3 | 1, 2, 10, 3, 4 |
| `(cond ((= t 2) 10) ((< 2 (let [n (+ (prev n 0) 1)] n)) 20) :else 30)`: auch ein Zähler in einer Bedingung ruht, wenn ein Fall darüber gilt | 30, 10, 30, 20 |

**Warum keine Karte.** Alle Bedingungen immer zu rechnen, wäre die andere Antwort. Dann schützte eine Bedingung die nächste nicht mehr, und `cond` wäre die einzige Form, die mehr rechnet, als sie braucht.

### P2 Wie ein Fall geschrieben wird

S1 sagt es: ein Paar in Klammern, wie „`(match wert ((Show l) ausdruck) (_ ausdruck))`: Zweige sind Paare (W10).“ ([[MATCH-09]]). Braucht ein Fall mehrere Ausdrücke, stehen sie in einem `do`.

**Warum keine Karte.** Clojure schreibt die Paare ohne Klammern: `(cond (= b 2) 0.0 (= b 3) 0.3 …)`. In Fuga stehen Zweige überall in Klammern, bei `match` und bei `xfade`, und eine vergessene Bedingung verschiebt dann nicht alles dahinter.

### P3 Welche Zeile ein Fehler nennt

> S5: Was nicht so geschrieben ist, ist `E-FORM-03`: in der Zeile des Falls, der kein Paar ist, und sonst in der Zeile des `cond`.

Ein Fehler in einer Bedingung oder einem Wert steht wie überall dort, wo er im Text steht. Das folgt aus der Umschreibung (die Beispiele von [[REWRITE-02]]) und passt zu dem Satz, der mit PR 366 kommt: „Wo eine Regel nichts anderes sagt, steht ein Befund in der Zeile, in der beginnt, was falsch ist“.

| Programm, jeder Fall in einer eigenen Zeile, `(cond` in Zeile 1 mit dem ersten Fall | Befund |
| --- | --- |
| `(cond ((= t 1) 1.0)` / `((= t 2) 0.5 0.3)` / `:else 0.0)` | `E-FORM-03` in Zeile 2: drei Teile |
| `(cond ((= t 1) 1.0)` / `0.5` / `:else 0.0)` | `E-FORM-03` in Zeile 2: kein Paar |
| `(cond ((= t 1) 1.0)` / `:else 0.0` / `((= t 2) 0.5))` | `E-FORM-03` in Zeile 3: nach dem letzten Fall kommt nichts mehr |
| `(cond :else 0.0)` | `E-FORM-03` in Zeile 1: kein Fall |
| `(cond ((= t 1) 1.0)` / `(t 0.5)` / `:else 0.0)` | `E-TYP-09` in Zeile 2: `t` ist kein `Bool` ([[IF-04]]) |

Die Meldung nennt den Fall und sagt, wie er heißen müsste. `(hell 0.5)` in einem `cond` liest der Prüfer als Paar aus der Bedingung `hell` und dem Wert `0.5`, nicht als Aufruf von `hell`; so ist es bei `match` auch.

### P4 Typ der Fälle

> S6: Die Fälle eines `cond` bekommen ihren Typ mit dem Ausdruck, wie die Zweige eines `match`.

Das ist [[TYPE-04]] für `cond`. `(cond (true 1) :else 0.5)` ist ein `Float`, der Wert ist 1.0. Passt ein Fall nicht zu den übrigen, gibt es einen Befund in seiner Zeile: In `(cond (true 1)` / `(false "a")` / `:else 0)` ist es `E-TYP-09` in Zeile 2. Die Treppe gibt dort heute zwei Befunde, in der Zeile von `"a"` und in der von `0`; der zweite führt in die Irre.

### P5 Stellen beim Ändern während der Show

> S7: Stellen und Aufrufstellen in einem `cond` sind die der Treppe, für die es steht.

Das ist [[REWRITE-02]] für `cond`. Schreibst du während der Show eine Treppe in ein `cond` um, behält jede Zelle ihren Wert, und kein Fall gilt als neu begonnen ([[ENTER-13]]). Fügst du oben einen Fall ein, rücken die Stellen darunter, wie heute bei der Treppe; einen Zähler, dessen Name im Körper nur einmal vorkommt, findet der Swap trotzdem ([[SWAP-10]]), und `random` in einem Fall darunter zieht andere Zahlen ([[RAND-02]]).

**Warum keine Karte.** Eine Nummer je Fall als Stelle rückte beim Einfügen genauso, und das Umschreiben einer Treppe wäre ein Verlust. Kein Programm eines Szenarios oder des Korpus trennt die beiden.

### P6 `cond` als Name

> S8: Der Kopf `cond` ist ein Name wie die der Bibliothek: Eine Bindung verdeckt ihn.

Das ist [[LET-11]] für `cond`. Eine achtzehnte Kernform wird es nicht; „eine der siebzehn Kernformen“ ([[LET-10]]) bleibt richtig. Jedes Modul sieht `cond` ohne `use` ([[MOD-05]]). Kein Programm des Korpus und des Berichts bindet den Namen.

### P7 Der Graph

Ein `cond` ist ein Kasten. Er hat eine Reihe je Fall mit zwei Eingängen, links die Bedingung, rechts der Wert, unten den letzten Fall und einen Ausgang. Das Saallicht wird so ein Kasten statt vier. Das ist eine Vorgabe für den Editor, kein Satz der Sprache. Eine Treppe, die im Text als Treppe steht, bleibt im Graphen eine Treppe: Die Datei ist die Wahrheit (kern 2 Nr. 10), und nichts schreibt sie still um. Ein Knopf im Editor, der sie umschreibt, wäre eine eigene Sache.

## Geprüft und nicht vorgeschlagen

- **Zahlen und Texte als Muster in `match`.** Das ist entschieden: „Ein Muster ist ein Fall mit je einem Muster für jedes Feld seines Payloads, ein Name oder `_`.“ ([[MATCH-01]]). Es hülfe 7 der 22 Treppen.
- **Eine Form, die einen Wert mit festen Werten vergleicht**, wie `case` in anderen Sprachen. Sie sparte in diesen 7 Treppen das `(= w …)`, wäre aber eine zweite Form neben `cond`.
- **Namen zwischen den Fällen**, etwa ein `let` nach dem zweiten Fall. Ein `let` um das `cond` oder in einem Fall reicht in allen 22 Treppen.
- **Ein Hinweis für Fälle, die nie drankommen**, etwa nach einer Bedingung `true`. `if` hat auch keinen.

## Was der Bau bringt

Die Entscheidung ADR-0135, das Kapitel `36-cond` mit den Regeln S1 bis S8 und ihren Beispielen, und den Code. Das Modell schreibt ein `cond` am besten vor dem Prüfen in seine Treppe um und merkt sich an ihr, dass die Fälle nebeneinander stehen (S3) und zusammen einen Typ haben (S6). An rund zehn Stellen fragt der Code des Modells heute nach `if`, etwa für Zweige, Wirkungen, GPU-Körper, Swap und Aufrufstellen; mit der Umschreibung bleiben sie, wie sie sind. Die Meldung zu [[MATCH-01]], „dafür schreibt man if“, nennt dann auch `cond`. Offen bleibt keine Frage; NR-196 bis NR-199 gehen zurück, wenn der Bau keine findet.

## Belege

Alles mit `python model/spec.py run` auf `main` bei 83a459c.

- **Saallicht:** das Zahlenprogramm der Seite SZ-07 über 26 Ticks mit `licht` als letztem Ausdruck.
- **K3, drei Szenen, B:** die Treppe `(if (= szene 1) 10 (if (= szene 2) (let [n …] n) 30))` mit `szene` = 2, 2, 1, 2, 3, 2 gibt 1, 2, 10, 3, 30, 1. **A:** Erst die Nummer des Falls, dann ein eigenes `if` je Fall, damit die Zweige nebeneinander liegen; die Summe gibt 1, 2, 10, 1, 30, 1.
- **K3, SZ-07:** dasselbe Zahlenprogramm mit `e-akt` als letztem Ausdruck. Wie es auf der Seite steht: wahr in Tick 8 und 20. Als Treppe mit `(not laeuft)` als erster Bedingung: 8 und 20. Mit einem eigenen `if` je Fall: 8, 13 und 20.
- **P1, P4:** jede Zeile an ihrer Treppe; die zwei Befunde an `(if true 1 (if false "a" 0))`, über mehrere Zeilen geschrieben, und der eine Befund an einem `match` mit drei Zweigen.
- **Zählung:** alle `.fuga`-Dateien unter `docs/brainstorming/korpus/`, alle `fuga`-Blöcke der Seiten `docs/product/SZ-*.md` und die 96 Programme des Berichts in der Fassung, die läuft; gezählt am Baum, mindestens zwei `if`, eines im letzten Zweig des anderen.

## Nicht in diesem Paket

- Die Form für Abläufe („tu dies, warte, tu das“), die auf derselben Karte stand; sie hat ihr eigenes Paket.
- Was `(entered?)` im Zweig eines `match` im Modell gibt: Das Modell hält dort an einem Kasten an ([[46-entered]]), der Text ist entschieden.
- Der Kasten im Editor; er gehört zum Editor.
