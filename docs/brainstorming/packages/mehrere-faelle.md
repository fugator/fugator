# Mehrere Fälle mit `cond`: Fragen zum Entscheiden

Paket Mehrere Fälle, [Issue #418](https://github.com/fugator/fugator/issues/418). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 83a459c. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. `cond` ist eine kleine Form für mehrere Fälle untereinander. Sie steht für die Treppe aus `if`, die man heute schreibt. Im Graphen ist sie ein Node statt einer Kette von Nodes.
2. **Zwei Karten** sind offen: wie der letzte Fall geschrieben wird (Karte 1) und ob er immer dastehen muss (Karte 2). Sie hängen nicht voneinander ab.
3. Ein Punkt bekommt keine Karte, verdient aber deinen Blick: Kommt ein Fall nach einem anderen wieder dran, beginnt er neu, wie bei `match` (Abschnitt „Wurzel“). Heute zeigt kein Programm eines Szenarios den Unterschied.
4. Alles Übrige folgt aus dem, was für `if` und `match` schon gilt.
5. Gebaut wird erst, wenn du es auf einer eigenen Karte sagst.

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
| Karte 1 | Wie der letzte Fall geschrieben wird | `:else 0.8` | **ja** |
| Karte 2 | Muss der letzte Fall dastehen? | ja, immer; sonst ein Fehler | **ja** |
| Wurzel | Beginnt ein Fall neu, der nach einem anderen wieder drankommt? | ja, wie bei `match` | keine |
| P1 | Welcher Fall gilt und was läuft | der erste, dessen Bedingung wahr ist; alles andere ruht wie bei `if` | keine |
| P2 | Wie ein Fall geschrieben wird | ein Paar in Klammern, `(bedingung wert)`, wie ein Zweig von `match` | keine |
| P3 | Welche Zeile ein Fehler nennt | die Zeile des Falls, der falsch ist | keine |
| P4 | Typ der Fälle | alle zusammen, wie die Zweige eines `match` | keine |
| P5 | Ändern während der Show | der Zustand bleibt wie bei der Treppe | keine |
| P6 | `cond` als Name | wie `when`: ein eigener Name `cond` verdeckt es | keine |
| P7 | Der Graph | ein Node mit einer Reihe je Fall; bestehende Treppen bleiben Treppen | keine |

## Worum es geht

**Umfang.** Du hast am 22.12.2026 um 19:22 UTC auf die Karte „Sollen wir diese vier Lücken jetzt angehen?“ geantwortet: „Ja, alle vier“. Auf der Karte stand dazu: „Für mehrere Fälle käme eine kleine Form dazu: (cond ((= w 'geh') 1) ((= w 'nimm') 2) (else 0)).“ und „Wie sie genau aussehen, entscheidest du danach auf Karten.“ Die Schreibweise dort war der Wunsch aus dem Bericht „Was Fuga noch nicht ausdrücken kann“, Punkt 3, und legt nichts fest.

**Wie oft es vorkommt.** Eine Treppe heißt hier: Im letzten Zweig eines `if` steht wieder ein `if`. Gezählt nach dem Text:

| Quelle | Programme mit Treppe | Treppen | längste |
| --- | --- | --- | --- |
| Programme aus dem Bericht | 19 von 96 | 22 | 5 Bedingungen |
| Korpus | 6 von 113 Dateien | 6 | 4 (SZ-11, `teil-bei`) |
| Seiten der Szenarien | 7 | 18 | 10 (SZ-07) |

Bei 7 der 22 Treppen aus dem Bericht vergleicht jede Bedingung denselben Wert mit einer festen Zahl oder einem festen Text; bei den übrigen sind die Bedingungen verschieden. Deshalb hilft eine Form über Bedingungen allen, ein `match` über Zahlen und Texte nur einem Drittel.

**Stand.** Das Modell kennt `cond` nicht und hält daran an. Was ein `cond` gibt, habe ich an der Treppe, für die es steht, mit `python model/spec.py run` gerechnet („Belege“). Was der Prüfer zu einem `cond` meldet, ist von Hand aus den Sätzen gerechnet.

**So liest du es.** Entschiedenen Text zitiere ich wörtlich. Die Sätze, die Regeln würden, heißen S1 bis S8; ihre Nummern vergibt der Bau im neuen Kapitel `36-cond`. Außer bei Karte 1 schreiben alle Beispiele den letzten Fall mit `:else`. `t` zählt in den Beispielen die Ticks ab 1.

**Zusagen.** [[ZS-10]] hält: Welcher Fall gilt, folgt aus den Bedingungen dieses Ticks und sonst aus nichts. [[ZS-20]] bis [[ZS-24]] halten, wie sie für `if` halten; der Bau nimmt `cond` in die kleinen Programme auf, an denen ihre Treiber rechnen. [[ZS-26]] bis [[ZS-28]] halten, weil ein `cond` dieselben Stellen hat wie seine Treppe (S7). [[ZS-30]] hält, weil Bedingungen und Fälle gewöhnliche Ausdrücke bleiben. Eine neue Zusage braucht es nicht.

Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt. Die Klasse des Baus rechnet `risk`, wenn er da ist.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | warum |
| --- | --- | --- |
| Karte 1, Schreibweise | ja | Jedes `cond` sieht danach anders aus, zuerst das Saallicht aus SZ-07 ([[ADR-0079]] Satz 1); „wie sie genau aussehen“ wolltest du auf Karten (Satz 5) |
| Karte 2, Pflicht | ja | Man spürt es beim Schreiben, sobald man das „sonst“ weglässt; auch das gehört zu „wie sie genau aussehen“ (Satz 5) |
| Wurzel, Beginn eines Falls | keine | In keinem Programm eines Szenarios, des Korpus oder des Berichts steht `(entered?)` in einem Fall einer Treppe; an SZ-07 ändert keine Antwort das Bild (Satz 4) |
| P1 bis P6 | keine | Eine andere sinnvolle Antwort macht aus keinem Programm eines Szenarios oder des Korpus etwas anderes, oder sie widerspräche dem, was für `if` und `match` gilt (Satz 4) |
| P7 Graph | keine | Es ändert keinen Wert und keinen Fehler (Satz 1) |

Willst du zu einem Punkt ohne Karte doch eine, bekommt er eine (Satz 5).

## Karte 1: Wie wird der letzte Fall geschrieben?

**Frage.** Der letzte Fall gilt, wenn keine Bedingung wahr ist. Er hat selbst keine Bedingung. Was steht an ihrer Stelle?

| Antwort | so sieht es aus |
| --- | --- |
| **A: `:else` und der Wert** | `(cond ((= saal 1) 1.0) ((= b 2) 0.0) :else 0.8)` |
| B: `else` in Klammern | `(cond ((= saal 1) 1.0) ((= b 2) 0.0) (else 0.8))` |
| C: `:else` in Klammern | `(cond ((= saal 1) 1.0) ((= b 2) 0.0) (:else 0.8))` |

Der Wert ist unter allen dreien derselbe. Wer unter einer Antwort die Schreibweise einer anderen nimmt, bekommt `E-FORM-03`, und die Meldung nennt die richtige.

**Was dafür und dagegen spricht.**

- **A** schreibt „sonst“ so, wie Fuga es überall schreibt: `(mean xs :else 0)`, `(try (play film) :else …)`, `(Stored n :type Int :else 0)`. Ein Wort mit Doppelpunkt kann kein Name sein, also kann es nichts verdecken. Der Preis: Der letzte Fall sieht anders aus als die übrigen; er ist die einzige Reihe ohne Klammern.
- **B** steht so in Racket und Scheme und auf deiner Karte. Jede Reihe ist ein Paar. Vier Programme des Berichts schrieben in ihrer ersten Fassung ein `cond`, bevor klar war, dass es fehlt, und alle vier mit `(else …)` (8, 18, 20 und 60): Wer es aus einer anderen Sprache kennt, schreibt es so von selbst. Der Preis: `else` wird an dieser Stelle ein besonderes Wort. `(let [else 1] else)` läuft heute und gibt 1; ein eigener Name `else` ließe sich dann nicht mehr allein als Bedingung schreiben.
- **C** hält jede Reihe ein Paar und braucht kein besonderes Wort. Der Preis: `:else` steht in Fuga sonst nie am Anfang einer Klammer; es wäre eine dritte Schreibweise neben A und B, die man sich merken muss.

**Empfehlung: A.** Ein Wort für „sonst“, in der ganzen Sprache gleich geschrieben.

> S1: Ein `cond` ist `(cond (bedingung wert) … :else wert)`: mindestens ein Fall als Paar aus Bedingung und Wert, und der letzte Fall am Ende.

Unter B steht darin `(else wert)`, unter C `(:else wert)`.

## Karte 2: Muss der letzte Fall dastehen?

**Frage.** Du schreibst das Saallicht und vergisst das „sonst“. Was ist, wenn keine Bedingung wahr ist?

```
(cond ((= saal 1) 1.0)
      ((= b 2)    0.0)
      ((= b 3)    0.3)
      ((= b 4)    1.0))        ; und im Standby?
```

| Antwort | was daraus wird |
| --- | --- |
| **A: Er steht immer da** | Ein Fehler, `E-FORM-03` in der Zeile des `cond`: Der letzte Fall fehlt. Auch wo nur gesendet wird, steht `:else (nothing)`. |
| B: Er darf fehlen, wo nur gesendet wird | Ein fehlender letzter Fall ist `(nothing)`, wie bei `when`. Beim Saallicht ist auch das ein Fehler, `E-TYP-09`, denn `(nothing)` ist kein Licht. Ein `cond`, dessen Fälle nur senden, geht ohne letzten Fall. |
| C: Er darf immer fehlen | Kein Fehler. Im Standby hat das Licht keinen Wert, wie bei einem `match`, dem ein Fall fehlt ([[MATCH-07]]). Weil der Prüfer nicht wissen kann, ob die Bedingungen reichen, gilt jedes `cond` ohne letzten Fall als unfertig und darf außer in `:develop` an keinem Ausgang hängen ([[MATCH-08]]). |

**Was dafür und dagegen spricht.** Bei `if` ist es entschieden: „`if` hat zwei Zweige gleichen Typs.“ ([[IF-01]]), `(if true 1)` ist ein Fehler. Bei `match` darf ein Fall fehlen, weil der Prüfer die fehlenden aufzählen kann; bei Bedingungen kann er das nicht. In keiner der 22 Treppen aus dem Bericht und in keiner des Korpus oder der Szenarien steht am Ende „nichts“: Jede hat einen echten letzten Wert. Für B sprechen drei Programme im Bericht, in denen zwei `when` nebeneinander stehen (32, 48 und 50); sie gehen auch weiter als zwei `when`. Wer unter A absichtlich etwas offen lassen will, schreibt `:else _`.

**Empfehlung: A.** Es ist dieselbe Regel wie bei `if`, und sie fängt das vergessene „sonst“ beim Schreiben. A lässt sich später zu B lockern, ohne dass ein Programm sich ändert; umgekehrt nicht.

> S2: Der letzte Fall eines `cond` steht immer da.

Unter B hieße S2: „Fehlt der letzte Fall eines `cond`, ist er `(nothing)`.“ Unter C: „Fehlt der letzte Fall und ist keine Bedingung wahr, hat das `cond` in diesem Tick keinen Wert, und `check` führt den fehlenden Fall als unfertig.“

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(cond (true 1))` | `E-FORM-03` | `E-TYP-09` | 1, unfertig |
| `(cond (false 1) (true 2))`: `(true 2)` ist ein Fall und nicht der letzte | `E-FORM-03` | `E-TYP-09` | 2, unfertig |
| `(cond ((= t 1) (send 1.0 -> a)))` | `E-FORM-03` | sendet im ersten Tick | sendet im ersten Tick, unfertig |
| `(cond ((= t 1) (send 1.0 -> a)) :else (nothing))` | sendet im ersten Tick | ebenso | ebenso |

## Wurzel: Beginnt ein Fall neu, wenn er wieder drankommt?

**Frage.** Zustand in einem Fall ruht, solange ein anderer Fall dran ist, und läuft danach weiter; das ist wie bei `if` und `match` und steht nicht zur Wahl. Offen ist `(entered?)`: das Zeichen „hier beginnt es gerade“, an dem ein Film oder ein Zähler von vorn startet. Ist es wahr, wenn ein Fall nach einem anderen wieder drankommt?

Bei `match` stehen die Zweige nebeneinander, und es ist jedes Mal wahr. In einer Treppe aus `if` liegt jeder Fall im letzten Zweig des Falls darüber. `(entered?)` ist „wahr bei der ersten Aktivierung eines Kontexts, wenn er bei der vorigen Aktivierung des umgebenden Kontexts nicht aktiv war“ ([[ENTER-01]]); Kontext heißt hier: der Zweig, in dem es steht. Gilt ein Fall weiter oben, hält er alle Fälle darunter an, und die Treppe hält das für eine Pause. Gilt ein Fall weiter unten, ist es keine.

**Beispiel.** Szene 2 zählt ihre Bilder und beginnt bei `(entered?)` mit 1. Die Show springt 2, 2, 1, 2, 3, 2:

```
(cond ((= szene 1) 10)
      ((= szene 2) (let [n (if (entered?) 1 (+ (prev n 0) 1))] n))
      :else        30)
```

| Antwort | Werte | |
| --- | --- | --- |
| **A: Jeder Fall beginnt neu** | 1, 2, 10, **1**, 30, **1** | nach Szene 1 und nach Szene 3 neu |
| B: Wie in der Treppe | 1, 2, 10, **3**, 30, **1** | nach Szene 1 weiter, nach Szene 3 neu |

**Was dafür und dagegen spricht.** Unter A sagt ein Satz alles: Kommt ein Fall dran, der gerade nicht dran war, beginnt er. Die Reihenfolge der Fälle ist dafür gleichgültig, und es ist dasselbe wie bei `match`. Der Preis hat zwei Teile. Steht eine Pause als erster Fall, beginnen die Szenen darunter nach der Pause neu; wer das nicht will, schreibt die Pause um das `cond` herum, wie SZ-07 es für „Malen läuft dort weiter, wo es stand“ mit seinem `(if laeuft …)` tut. Und `cond` ist an dieser Stelle nicht mehr genau die Treppe. Unter B wäre es das. Dafür änderte sich, wann Szene 2 neu beginnt, sobald man Szene 3 über sie schiebt, und im Graphen, wo die Fälle in einem Node untereinander stehen, sieht man das nicht.

**Empfehlung: A.** Man sieht mehrere Fälle nebeneinander, also sollen sie sich so verhalten.

> S3: Jeder Fall eines `cond`, auch der letzte, ist ein Kontext für `(entered?)`; sein umgebender Kontext ist der, in dem das `cond` steht, und den liest auch ein `(entered?)` in einer Bedingung.

Unter B entfällt S3. Der letzte Halbsatz trennt so: `(cond ((= t 1) 10) ((entered?) 20) :else 30)` auf oberster Ebene gibt unter A 10, 30, 30, unter B 10, 20, 30.

**Warum keine Karte.** Kein Programm eines Szenarios oder des Korpus läuft unter A und B verschieden. In SZ-07 gibt das Bild in allen 26 Ticks dasselbe; nur die Spalte, mit der die Seite Eintritte zählt, unterschiede sich, schriebe man die Pause als ersten Fall (wahr in Tick 8, 13 und 20 statt 8 und 20).

## Konflikte mit entschiedenem Text

- **a) kern 1.2.** „Eine Umschreibung hat keine eigene Bedeutung; sie steht für Kernformen und Operatoren.“ `cond` weicht an zwei Stellen von seiner Treppe ab: in dem, was `(entered?)` liest (S3), und darin, wie der Prüfer die Typen der Fälle vergleicht (S6). Den Wert ändert nur S3. Das ist eine echte Ausnahme, kein Fall wie `xfade`: Dass dessen Zweige Kontexte sind ([[FADE-27]]), folgt schon aus seiner Umschreibung. Der Grund für die Ausnahme ist die Gleichheit mit `match`. S4 nennt sie. Unter Antwort B der Wurzel bliebe nur S6.
- **b) [[ENTER-02]].** „Kontext ist der nächste umgebende Zweig von `if` oder `match` oder der Element-Körper; …“ nennt `cond` nicht. S3 ergänzt es; der Satz selbst bleibt. Weil eine Bedingung in keinem Fall liegt, darf ein `(entered?)` in der zweiten Bedingung auch dort stehen, wo es in der Treppe ein Fehler ist: im Startwert eines `prev` ([[ENTER-09]]).
- **c) [[MATCH-11]].** „Auswahl ohne Blende ist `match`, mit Blende `xfade`.“ Der Satz kommt aus kern 10.2, wo er die Form `switch` ersetzt. Ich lese ihn als Auswahl nach dem Fall eines Werts. `cond` wählt nach Bedingungen, wie `if` es heute schon tut. Der Satz bleibt.
- **d) [[LET-11]] und [[REWRITE-02]].** Beide zählen die Umschreibungen auf, die es gab. S8 und S7 sagen dasselbe für `cond`.

## Ohne Karte

### P1 Welcher Fall gilt und was läuft

> S4: `(cond (a x) (b y) … :else z)` steht für `(if a x (if b y … z))`, außer für `(entered?)` (S3) und die Typen (S6): Der erste Fall, dessen Bedingung wahr ist, gibt den Wert, und wenn keine wahr ist, der letzte.

Daraus folgt ohne eigenen Satz, was für `if` entschieden ist: Eine Bedingung ist ein `Bool` ([[IF-04]]). Gerechnet werden nur die Bedingungen bis zur ersten wahren und nur der Fall, der gilt ([[IF-02]]); was nicht läuft, ruht mit seinem Zustand. Der Prüfer liest trotzdem jeden Fall ([[IF-03]]). Ein `cond` darf stehen, wo die Treppe stehen darf: in einem GPU-Körper, und mit Wirkungen in den Fällen, wo Wirkungen stehen dürfen. Eine Bedingung, die ein Raster ist, ist derselbe Fehler wie bei `if` ([[GPU-30]]).

| Programm | Werte |
| --- | --- |
| `(cond ((= t 2) 1.0) ((< t 4) 0.5) :else 0.0)` | 0.5, 1.0, 0.5, 0.0 |
| `(cond ((< t 3) 1) ((< t 5) 2) :else 3)`: in Tick 1 sind beide Bedingungen wahr, die erste gilt | 1, 1, 2, 2, 3 |
| `(cond ((= t 3) 10) :else (let [n (+ (prev n 0) 1)] n))`: der Zähler ruht in Tick 3 | 1, 2, 10, 3, 4 |
| `(cond ((= t 2) 10) ((< 2 (let [n (+ (prev n 0) 1)] n)) 20) :else 30)`: auch ein Zähler in einer Bedingung ruht, wenn ein Fall darüber gilt | 30, 10, 30, 20 |

**Warum keine Karte.** Alle Bedingungen immer zu rechnen, wäre die andere Antwort. Dann schützte eine Bedingung die nächste nicht mehr, und `cond` wäre die einzige Form, die mehr rechnet, als sie braucht.

### P2 Wie ein Fall geschrieben wird

S1 sagt es: ein Paar in Klammern, wie „`(match wert ((Show l) ausdruck) (_ ausdruck))`: Zweige sind Paare (W10).“ ([[MATCH-09]]). Braucht ein Fall mehrere Ausdrücke, stehen sie in einem `do`.

**Warum keine Karte.** Clojure schreibt die Paare ohne Klammern: `(cond (= b 2) 0.0 (= b 3) 0.3 …)`. In Fuga stehen Zweige mit einer Wahl davor überall in Klammern, bei `match` und bei `xfade`, und eine vergessene Bedingung verschiebt dann nicht alles dahinter. Ob auch der letzte Fall Klammern bekommt, fragt Karte 1.

### P3 Welche Zeile ein Fehler nennt

> S5: Was nicht so geschrieben ist, ist `E-FORM-03`: in der Zeile des Teils, der kein Paar ist oder nach dem letzten Fall steht, und in der Zeile des `cond`, wo ein Fall fehlt.

Zu viele Teile in einem Fall, Zeile 2:

```
(cond ((= t 1) 1.0)
      ((= t 2) 0.5 0.3)
      :else    0.0)
```

Kein Paar, Zeile 2:

```
(cond ((= t 1) 1.0)
      0.5
      :else    0.0)
```

Etwas nach dem letzten Fall, Zeile 3:

```
(cond ((= t 1) 1.0)
      :else    0.0
      ((= t 2) 0.5))
```

Nur ein letzter Fall, `(cond :else 0.0)`, oder keiner, `(cond ((= t 1) 1.0))`: die Zeile des `cond`. Die Meldung sagt, was fehlt und wie es heißt.

Ein Fehler in einer Bedingung oder einem Wert steht wie überall dort, wo er im Text steht: `(t 0.5)` als zweiter Fall ist `E-TYP-09` in seiner Zeile, denn `t` ist kein `Bool`. Das passt zu dem Satz, der mit PR 366 kommt: „Wo eine Regel nichts anderes sagt, steht ein Befund in der Zeile, in der beginnt, was falsch ist“. `(hell 0.5)` in einem `cond` liest der Prüfer als Paar aus der Bedingung `hell` und dem Wert `0.5`, nicht als Aufruf von `hell`; so ist es bei `match` auch.

### P4 Typ der Fälle

> S6: Die Fälle eines `cond` bekommen ihren Typ mit dem Ausdruck, wie die Zweige eines `match`.

Das ist [[TYPE-04]] für `cond`. `(cond (true 1) :else 0.5)` ist ein `Float`, der Wert ist 1.0. Hier passt der zweite Fall nicht zu den anderen, und es gibt einen Befund, `E-TYP-09` in Zeile 2:

```
(cond (true  1)
      (false "a")
      :else  0)
```

Die Treppe gibt dort heute zwei, in der Zeile von `"a"` und in der von `0`; der zweite führt in die Irre.

### P5 Ändern während der Show

> S7: Stellen und Aufrufstellen in einem `cond` sind die der Treppe, für die es steht.

Die Stelle sagt dem Swap, welcher Zustand in der neuen Fassung wohin gehört. S7 ist [[REWRITE-02]] für `cond`, und daraus folgt:

- **Treppe zu `cond`.** Schreibst du während der Show eine Treppe in ein `cond` um, behält jede Zelle ihren Wert, und beim Umschreiben beginnt nichts neu ([[ENTER-13]]). Danach gilt S3: Geschieht es in einer Pause, die als erster Fall dasteht, beginnt nach ihr neu, was in der Treppe weitergelaufen wäre.
- **Ein Fall kommt oben dazu.** Die Stellen darunter rücken, wie heute bei der Treppe. Ein Zähler, dessen Name im Körper nur einmal vorkommt, läuft weiter ([[SWAP-10]]). Steht `(entered?)` in einem Fall darunter, ist es ein Verlust: Der Swap wird abgelehnt, und mit `confirm` beginnt dieser Fall neu. `random` in einem Fall darunter zieht andere Zahlen ([[RAND-02]]).

**Warum keine Karte.** Schöner wäre beim Einfügen, wenn jeder Fall nach seiner Bedingung hieße, wie ein Zweig von `match` nach seinem Fall heißt. Dann wäre aber das Umschreiben einer Treppe ein Verlust, und eine geänderte Bedingung auch. Kein Programm eines Szenarios oder des Korpus trennt die beiden, und S7 lässt sich später ändern, ohne dass ein Programm anders geschrieben werden muss.

### P6 `cond` als Name

> S8: Der Kopf `cond` ist ein Name wie die der Bibliothek: Eine Bindung verdeckt ihn.

Das ist [[LET-11]] für `cond`. Eine achtzehnte Kernform wird es nicht; [[LET-10]] spricht weiter von den „siebzehn Kernformen aus kern 1.1“. Jedes Modul sieht `cond` ohne `use` ([[MOD-05]]). Kein Programm des Korpus und des Berichts bindet den Namen.

### P7 Der Graph

Ein `cond` ist ein Node. Er hat eine Reihe je Fall mit zwei Eingängen, links die Bedingung, rechts der Wert, unten den letzten Fall und einen Ausgang. Das Saallicht wird so ein Node statt vier. Das ist eine Vorgabe für den Editor, kein Satz der Sprache. Eine Treppe, die im Text als Treppe steht, bleibt im Graphen eine Treppe: „Die Datei ist die Wahrheit.“ (kern 2 Nr. 10), und nichts schreibt sie still um. Ein Knopf im Editor, der sie umschreibt, wäre eine eigene Sache.

## Geprüft und nicht vorgeschlagen

- **`(_ 0.8)` für den letzten Fall**, wie der letzte Zweig von `match`. An der Stelle einer Bedingung steht ein Ausdruck, und dort sagt kern 2 Nr. 13: „`_` ist ein Loch, wo ein Ausdruck oder das Feld einer Deklaration stehen müsste“.
- **Zahlen und Texte als Muster in `match`.** Das ist entschieden: „Ein Muster ist ein Fall mit je einem Muster für jedes Feld seines Payloads, ein Name oder `_`.“ ([[MATCH-01]]). Es hülfe 7 der 22 Treppen.
- **Eine Form, die einen Wert mit festen Werten vergleicht**, wie `case` in anderen Sprachen. Sie sparte in diesen 7 Treppen das `(= w …)`, wäre aber eine zweite Form neben `cond`.
- **Namen zwischen den Fällen**, etwa ein `let` nach dem zweiten Fall. Ein `let` um das `cond` oder in einem Fall reicht in allen 22 Treppen.
- **Ein Hinweis für Fälle, die nie drankommen**, etwa nach einer Bedingung `true`. `if` hat auch keinen.

## Was der Bau bringt

Die Entscheidung ADR-0135, das Kapitel `36-cond` mit den Regeln S1 bis S8 und ihren Beispielen, und den Code. An rund fünfzehn Stellen fragt der Code des Modells heute nach `if`. Den meisten genügt es, wenn das Modell ein `cond` vor dem Prüfen in seine Treppe umschreibt. Wer wissen will, ob etwas in einem Zweig liegt ([[ENTER-09]], [[FN-18]], [[EACH-14]], [[INCR-01]]), und das Bit der obersten Ebene ([[ENTER-03]]) müssen die Fälle dagegen nebeneinander sehen (S3), der Prüfer der Typen auch (S6). Die Meldung zu [[MATCH-01]], „dafür schreibt man if“, nennt dann auch `cond`. Offen bleibt keine Frage; NR-196 bis NR-199 gehen zurück, wenn der Bau keine findet.

## Belege

Alles mit `python model/spec.py run` auf `main` bei 83a459c.

- **Saallicht:** das Zahlenprogramm der Seite SZ-07 über 26 Ticks mit `licht` als letztem Ausdruck.
- **Wurzel, drei Szenen, B:** die Treppe `(if (= szene 1) 10 (if (= szene 2) (let [n …] n) 30))` mit `szene` = 2, 2, 1, 2, 3, 2 gibt 1, 2, 10, 3, 30, 1. **A:** erst die Nummer des Falls, dann ein eigenes `if` je Fall, damit die Zweige nebeneinander liegen; die Summe gibt 1, 2, 10, 1, 30, 1.
- **Wurzel, SZ-07:** dasselbe Zahlenprogramm mit `e-akt` als letztem Ausdruck. Wie es auf der Seite steht: wahr in Tick 8 und 20. Als Treppe mit `(not laeuft)` als erster Bedingung: 8 und 20. Mit einem eigenen `if` je Fall: 8, 13 und 20. `bild` gibt auf beide Arten dieselben 26 Werte.
- **P1, P4:** jede Zeile an ihrer Treppe; die zwei Befunde an `(if true 1 (if false "a" 0))`, über mehrere Zeilen geschrieben, und der eine Befund an einem `match` mit drei Zweigen.
- **P5:** ein Swap in Tick 3, der über Szene 2 einen Fall einfügt, an der Treppe: ohne `confirm` läuft die alte Fassung weiter, mit `confirm` beginnt Szene 2 neu; ohne `(entered?)` zählt sie auch ohne `confirm` weiter.
- **Zählung:** alle `.fuga`-Dateien unter `docs/brainstorming/korpus/`, alle `fuga`-Blöcke der Seiten `docs/product/SZ-*.md` und die 96 Programme des Berichts in der Fassung, die läuft; gezählt am Baum, mindestens zwei `if`, eines im letzten Zweig des anderen. Die 7 Treppen über einen einzigen Wert stehen in den Programmen 5, 10, 12, 24 (zwei), 45 und 78. Die Programme des Berichts liegen nicht im Repository, sondern in den Dateien des Projekts unter `luecken-suche/proben/`.

## Nicht in diesem Paket

- Die Form für Abläufe („tu dies, warte, tu das“), die auf derselben Karte stand; sie hat ihr eigenes Paket.
- Was `(entered?)` im Zweig eines `match` im Modell gibt: Der Text ist entschieden, das Modell hält dort noch an ([[46-entered]]).
- Der Node im Editor; er gehört zum Editor.

## Nachtrag vom 22.12.2026, 19:57 UTC: die zwei Karten

Johannes hat am 22.12.2026 beide Karten beantwortet, wie empfohlen. Bei seinen Antworten stand das Dokument am Commit 576f199, ohne Nachtrag.

| Karte | Frage auf der Karte | Antwort | Zeit (UTC) |
| --- | --- | --- | --- |
| 1 | Wie schreibt man bei cond (mehrere Fälle untereinander) den letzten Fall, das „sonst“? | „A: :else 0.8, ohne Klammern“ | 19:56:00 |
| 2 | Muss bei cond (mehrere Fälle untereinander) immer ein letzter Fall „sonst“ dastehen? | „A: Ja, immer“ | 19:56:11 |

Damit bleiben S1 und S2, wie sie oben stehen. Die Wurzel (S3) und die Punkte ohne Karte entscheidet sein Merge.
