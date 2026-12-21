# Ports und Controls: Fragen zum Entscheiden

Paket Ports und Controls, [Issue #314](https://github.com/fugator/fugator/issues/314). Stand vor der ersten Karte: 21.12.2026, geprüft an `main` bei 8445a0d. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Auf `main` warten neun offene Fragen zu Islands, Ports, Controls und Zeit. Dieses Paket legt sie dir gemeinsam vor, jede mit Beispielen und einer Empfehlung. An ihnen halten heute 28 Beispiele der Spezifikation an.
2. **Eine Karte: [[NR-69]].** `korpus/35-speichern.fuga` schreibt in Zeile 40 `(port foto fired)`, und `foto` ist ein Trigger. Unter der Empfehlung ist das ein Fehler, unter einer anderen Antwort macht das Programm ein Foto je Druck. Das spürt man beim Schreiben, darum die Karte ([[ADR-0079]] Satz 1).
3. **Die übrigen acht ohne Karte.** Kein Programm eines Szenarios oder des Korpus schreibt, was ihre Antworten trennt. Willst du zu einer doch eine Karte, bekommt sie eine (Satz 5).
4. **Wo ich von der Frage abweiche:** Bei [[NR-74]] empfahl die Notiz „einmal, beim ersten Lesen“. Ich empfehle „bei jedem Lesen neu“: Unter „einmal“ hielte ein Leser einen Wert, den er selbst gerechnet hat, und ein `fn`, der einen Port mit `:init` liest, hätte damit Zustand, gegen [[FN-02]]. Der Wortlaut von [[PORT-04]] („was es zuletzt gelesen hat“) spricht eher für „einmal“; das steht als Konflikt unten. Bei den übrigen acht empfehle ich, was die Notiz der Frage empfiehlt.
5. **Konflikte**, je ohne Karte, im Abschnitt „Wurzeln und Konflikte“: Bei sechs Fragen macht die Empfehlung eine Ausnahme von entschiedenem Text oder liest ihn enger, als er dasteht: F1 Teil 1, 2 und 4, F4, F5, F6, F7 und F9. Am schwersten wiegen F6 (E13 gegen die Zustellung im Block) und F7 (`prev` gegen „Events leben einen Tick“).
6. Der Bau: die Entscheidung ADR-0099, sechzehn neue Regeln, die neun Fragen werden `answered`, und das Modell rechnet, wo es heute anhält.

## Die neun auf einen Blick

| | Frage | Beispiel | Empfehlung | Karte |
| --- | --- | --- | --- | --- |
| F1 | [[NR-68]] Was die Sätze über Zeit offen lassen | `(+ tick-dt now)`, `(seconds 40000000)`, `(cycle tick-dt …)` | `+` in beiden Reihenfolgen, `(- d t)` ein Fehler; die nähere Grenze; `cycle` auch über `Duration`; knapp unter 1 die größte `Float` unter 1 | keine |
| F2 | [[NR-69]] Was `port` an einem Trigger liest | `(port foto fired)` in 35-speichern | `E-PORT-03`; gelesen wird ein Trigger mit `(port show foto)` | **ja** |
| F3 | [[NR-73]] Wer den `:default` eines Control auswertet | `(Control c :default tick-rate)` | der Host, außerhalb eines Ticks: Lesen ist `E-FREI-01` | keine |
| F4 | [[NR-74]] Wie oft das `:init` eines Lesers gerechnet wird | `(port a n :init (entered?))` | bei jedem Lesen neu, bis zur ersten Nachricht | keine |
| F5 | [[NR-75]] Ob ein Control mit `:read :all` gelesen werden kann | `(control helligkeit :read :all)` | nein, nur `:latest` und `:interpolated` | keine |
| F6 | [[NR-76]] Was eine Island im Sample-Takt von ihrem eigenen Ausgang liest | Zähler über den eigenen Ausgang, `:block 4` | wie mit Blöcken von einem Sample | keine |
| F7 | [[NR-86]] Was ein `prev` über Events gibt | `(prev es (list Int))` mit Events | `E-ZUSTAND-01` | keine |
| F8 | [[NR-88]] Was `n` in `(every n k)` sein darf | `(let [n 2] (every n 1))` | nur eine ganze Zahl im Text, mindestens 1; sonst `E-FORM-03` | keine |
| F9 | [[NR-99]] Wovon `:slew` nach einem Swap ausgeht | Swap ändert den `:default` von 0.0 auf 0.5 | vom zuletzt gesendeten Wert | keine |

## Worum es geht

**Umfang.** Die neun offenen Fragen auf `main` zu Islands, Ports, Controls und Zeit. Johannes hat es am 21.12.2026 um 19:33 UTC so gewollt: „Ja“ auf den Vorschlag des Koordinators, zwei Pakete gesammelt vorzubereiten, „Typen-Restcodes“ und „Ports und Controls“, mit den Fragen „NR-68, 69, 73 bis 76, 86, 88, 99“. Fünf der Fragen kamen aus den Durchsichten des Pakets Islands ([[ADR-0056]]: [[NR-73]] bis [[NR-76]], [[NR-86]]), eine aus Bibliothek Teil 1 ([[ADR-0088]]: [[NR-68]]), zwei aus Quellen und Drehbuch ([[ADR-0090]]: [[NR-69]], [[NR-99]]) und eine aus Übergänge ([[ADR-0070]]: [[NR-88]]).

**Stand.** Jede Frage liegt als Notiz in `docs/spec/`, mit dem, was der Text sagt, ihren Antworten und den Programmen, an denen das Modell anhält. Dieses Dokument wiederholt davon nur, was die Entscheidung braucht, und nennt die Sätze, die Regeln werden sollen. Die Werte unten habe ich aus den Sätzen gerechnet und an einem Stellvertreter nachgerechnet: an einer Kopie des Modells, in der eine Antwort eingebaut ist, oder an einem Programm, das nach entschiedenen Regeln dasselbe rechnet. Welcher es war, sagt der Abschnitt „Belege“. Code trägt noch keine Datei.

**So liest du es.** Zu jeder Frage: worum es geht, was der Text sagt, die Antworten mit ihren Ergebnissen, die Empfehlung mit ihrem Grund und der neue Satz. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle. Die Werte sind Tick 0, 1, 2 und so fort von `main` mit 60 Hz.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält unter jeder Empfehlung: Keine macht einen Wert von etwas abhängig, das nicht im Argument des Ticks steht. [[ZS-19]] (Nie im selben Tick) und [[ZS-25]] (Einmal und nie verloren) halten unter F6: Ein Sample liest den eigenen Ausgang frühestens im nächsten Sample, und das ist ein späterer Tick ([[ISLAND-22]]); jede Nachricht liest höchstens ein Sample. Die Gesetze [[ZS-20]] bis [[ZS-24]] ändern sich nicht: Jede neue Fehlermeldung hängt an einer Stelle im Text von `p`, nicht an der Hülle, und [[ZS-24]] gilt nur für `Int`, `Float` und `Bool`, nicht für Events. Die Zusagen des Swaps sprechen für F9: Unter der Gegenposition bräche [[ZS-26]] (Null-Swap), siehe dort. [[ZS-30]] (Gehalten gleich) hält unter F4: Das `:init` ist rein, und ob die Runtime es neu rechnet oder stehen lässt, ändert nichts, solange das Gelesene gleich bleibt. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt ein Punkt nur, wenn ein Programm eines Szenarios oder des Korpus unter den Antworten einen Fehler bekommt oder nicht, oder anders aussieht, klingt oder abläuft ([[ADR-0079]] Satz 1). Gesucht habe ich in allen `.fuga`-Dateien unter `docs/brainstorming/` (Korpus, `korpus/neu/` mit den Szenarien, `projekt/`, Probe) und in den Programmen der Seiten `docs/product/SZ-*.md`; dazu hat das Modell jede Datei des Korpus geprüft und gesagt, an welcher der neun Fragen es anhält (Abschnitt „Belege“).

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| F1 [[NR-68]] | vier Lücken; Teil 1, 2 und 4 Konflikte | keine | kein Programm schreibt eine `Duration` vor einer `ShowTime`, `seconds` mit mehr als 36.310.201 Sekunden oder `cycle`; Teil 4 trennt die Antworten (a) und (b) nur im letzten Bit (Satz 1 und 2) |
| F2 [[NR-69]] | kleine Frage | **ja** | `korpus/35-speichern.fuga` Zeile 40 bekommt unter Antwort 1 und 3 einen Fehler, unter Antwort 2 nicht (Satz 1) |
| F3 [[NR-73]] | kleine Frage | keine | alle 62 `:default` des Korpus und alle in den Szenarien rechnen nur: Literale, `rgb`, `vec2`, `vec3`, Fälle eines Enums; keiner liest, hat Zustand oder wirkt (Satz 1) |
| F4 [[NR-74]] | Konflikt | keine | kein Programm hat ein `:init` an einem Leser, das etwas liest; das eine in der Probe ist das Literal `0.0` (Satz 1) |
| F5 [[NR-75]] | Konflikt | keine | kein Programm liest ein Control mit `:read` (Satz 1 und 4) |
| F6 [[NR-76]] | Konflikt | keine | die vier Islands mit `:block 256` (`18-klang`, `SZ-02`, `SZ-07`, `SZ-11`) lesen ihren eigenen Ausgang nicht (Satz 1 und 4) |
| F7 [[NR-86]] | Konflikt | keine | kein `prev` des Korpus hält Events; Events über Ticks hält dort immer ein `fold` in eine Liste (Satz 1 und 4) |
| F8 [[NR-88]] | kleine Frage | keine | `n` steht nur als `256` im Text, in `18-klang` und `SZ-02` (Satz 1) |
| F9 [[NR-99]] | Konflikt; die Gegenposition bräche [[ZS-26]] | keine | `:slew` hat nur `wobble` (01-julia, SZ-16, `projekt/controls`), und kein Szenario swappt, während `wobble` gleitet oder sein Fader vom `:default` weg steht; die Swaps von [[SZ-06]] treffen kein Control mit `:slew` (Satz 1 und 4) |

Eine Wurzel hat das Paket nicht: Keine Antwort trägt Regeln anderer Fragen des Pakets. Eine Durchsicht mit frischem Kontext hat diese Einteilung und jeden Punkt gegen den entschiedenen Text geprüft, bevor die erste Karte kommt; was sie fand und wie es eingearbeitet ist, steht im Pull Request.

## Wurzeln und Konflikte

**F6, [[NR-76]]: E13 gegen die Zustellung im Block.** Entschiedene Texte geben verschiedene Werte, und keiner sagt, welcher gilt. E13 (`korpus/befunde.md`, „Entscheidungen Gruppe NB: Takte (30.11.2026)“) sagt: „Sample-Takt wird in Blöcken ausgeführt; das Gerät zieht nur die Ausführung. Innerhalb der Island ändert die Blockgröße nichts am Ergebnis; zwischen Islands bestimmt sie, wann Nachrichten ankommen.“ Dagegen stehen [[PORT-16]] ([[ADR-0056]], Z5): „Eine Island darf ihren eigenen Ausgang lesen; sie liest ihn wie jeder Leser, frühestens einen Tick später.“, [[ISLAND-03]]: „Eine Nachricht liest der erste Tick des Empfängers nach ihrer Sendezeit, der noch nicht gerechnet ist.“, [[ISLAND-05]]: „Ein Tick gilt für die Zustellung als gerechnet, sobald er begonnen hat.“, [[ISLAND-22]] (Z8): „In einer Island mit `:tick f :block n` ist jedes Sample ein Tick; die n Ticks eines Blocks beginnen zusammen, wenn der Block beginnt, und was ein Tick sendet, geht ab, wenn er fertig ist.“ und [[ISLAND-32]] (Z20): „Eine Nachricht an eine Island im Sample-Takt geht an das erste Sample nach ihrer Sendezeit, dessen Block noch nicht begonnen hat; Events dazu mit dem Offset aus F8.“ (F8 ist dort eine Frage des Pakets Islands, heute [[ISLAND-33]].) Schon [[ISLAND-03]] mit [[ISLAND-05]] und [[ISLAND-22]] gibt: Ein Sample liest, was bis zum Beginn seines Blocks gesendet war. E13 selbst enthält beide Seiten, denn seine Zustellregel lautet: „erster Empfänger-Tick nach der Sendezeit, der noch nicht gerechnet ist“. Die Empfehlung nimmt die Nachricht an den eigenen Ausgang von [[ISLAND-03]], [[ISLAND-05]], [[ISLAND-32]] und [[ISLAND-33]] aus und lässt „die n Ticks eines Blocks beginnen zusammen“ aus [[ISLAND-22]] für sie nicht gelten; [[PORT-16]] bleibt, wie es ist.

**F7, [[NR-86]]: kern 4.1 Nr. 1 gegen kern 5.1.** [[PREV-01]]: „`(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird; beim ersten Mal und nach einem Reset ist es `start`.“ Eine Art von Werten nimmt der Satz nicht aus. kern 5.1, Zeile der Events: „`(Events T)` | leben einen Tick, mit Position in der Tick-Ordnung; `merge` führt Ports in dieser Ordnung zusammen | E2“. Die Empfehlung nimmt Events von [[PREV-01]] aus.

**F5, [[NR-75]]: die Klammer von [[PORT-25]] gegen [[PORT-03]].** kern 7 Nr. 8: „Ein Control zu lesen ist Port-Lesen aus der Island `show` (Standard 120 Hz).“ [[PORT-03]] gibt dem Port-Lesen `:latest` und `:all`. [[PORT-25]] (E15): „Ein Control zu lesen ist Port-Lesen (`:latest`, mindestens ein eigener Tick später; `:interpolated` für Zahlen).“ Die Empfehlung liest die Klammer als vollständig und nimmt ein Control damit von `:all` aus.

**F1 Teil 4, [[NR-68]]: [[TIME-12]] widerspricht sich, wo der Bruch auf 1.0 rundet.** „`(cycle t d)` ist der Anteil, den `t` seit dem letzten ganzzahligen Vielfachen von `d` erreicht hat, als `Float` von 0 bis unter 1, aus dem genauen Bruch einmal gerundet.“ Rundet der Bruch auf 1.0, gelten „unter 1“ und „einmal gerundet“ nicht zugleich. Die Empfehlung lässt „unter 1“ gelten und macht von „einmal gerundet“ eine Ausnahme.

**F4, [[NR-74]]: der Wortlaut von [[PORT-04]] gegen [[PREV-06]] und [[FN-02]].** [[PORT-04]] (Z4): „`:latest` liest von den Nachrichten, die diesem Tick zugestellt sind, die letzte in der Folge von ISLAND-08; ist ihm keine zugestellt, liest es, was es zuletzt gelesen hat, und vor der ersten Nachricht den Startwert.“ Wörtlich hat ein Leser in Tick 1 „zuletzt gelesen“, was er in Tick 0 als Startwert bekam; das spricht für „einmal“. [[PREV-06]]: „Der Startwert ist ein fauler Ausdruck ohne eigenen Zustand. Er wird nur berechnet, wenn ein Leser keinen vorigen Wert findet.“ [[PORT-31]] stellt das `:init` neben diesen Startwert, und [[FN-02]] sagt: „Ein `fn` definiert keinen Zustand und sendet nicht; er darf im Tick feste Werte lesen und `prev` auf äußere Namen.“ Die Empfehlung liest „was es zuletzt gelesen hat“ als die Zeit nach der ersten Nachricht, für die der Satz eigens „den Startwert“ nennt, und engt ihn damit ein.

**F9, [[NR-99]]: [[SRC-16]] und ein Swap.** [[SRC-16]] (N16): „Bis etwas den Fader eines Controls bewegt, steht er auf dem `:default`, und von diesem Wert geht `show` aus.“ Zählt ein Swap als Anfang von `show`, ginge `show` danach vom `:default` aus; so liest es die Gegenposition. Die Empfehlung liest den Satz für den Anfang eines Laufs, nicht für einen Swap. Für sie spricht [[ZS-26]] ([[ADR-0074]]), siehe F9.

**F1 Teil 1 und 2: [[TIME-05]] und [[TIME-07]] enger gelesen.** [[TIME-05]] ließe wörtlich auch `(- d t)` zu („eine `ShowTime` und eine `Duration` mit `+` oder `-` eine `ShowTime`“); TIME-16 liest den Satz für `-` mit der `ShowTime` vorn. [[TIME-07]] sagt: „Verlässt eine Rechnung mit Zeiten den Bereich ihres Typs, läuft sie um wie eine Grundrechenart mit `Int` ([[NUM-03]]).“ Zählt `(seconds x)` als Rechnung mit Zeiten, liefe es um; TIME-17 liest es als Umwandlung wie [[LIB-25]] für eine `Float` und nimmt es von [[TIME-07]] aus.

## Die Frage mit Karte

### F2 [[NR-69]] Was `port` an einem Trigger liest (Karte)

**Die Frage.** Ein Trigger ist eine Taste am Pult. Was `(port t n)` liest, wenn `t` ein Trigger ist, sagt kein entschiedener Text.

**Was der Text sagt.** [[SRC-19]] ([[ADR-0090]], N19): „Ein Trigger ist ein Ausgang von `show` vom Typ `(Events Unit)`, der in jedem Tick von `show` ein Event trägt, so oft er in ihm auslöst.“ Gelesen wird er also als `(port show t)`. [[SRC-22]] (N22): „Ein Eingang `(n (Events Unit) :from t)` mit einem Trigger `t` liest dessen Events.“ [[PORT-18]] ([[ADR-0056]]): „Liest ein Programm mit `port` einen Ausgang einer Island, den es nicht gibt, ist es `E-PORT-03`.“ Ein Trigger ist keine Island.

**Das Programm von der Bühne.** `korpus/35-speichern.fuga`, Julias Bild beim Beenden sichern und auf Tastendruck ein Standbild ausgeben (Zeilen 12, 13 und 37 bis 42):

```fuga
(Trigger sichern)
(Trigger foto)

(let [pic (port painting canvas)]
  (for-each [_ (port foto fired)]
    (send (WriteImage (format "out/{}.png" (wall-clock-text)) pic) -> files))
  (output main pic))
```

Heute hält das Modell in Zeile 40 an dieser Frage an; die Datei hat daneben schon vier Fehler, drei Entscheidungen unter `expects` nennen: `E-MODUL-03` in Zeile 9 ([[ADR-0073]]), `E-PORT-02` in Zeile 16 ([[ADR-0056]]), `E-PORT-04` in Zeile 21 und 26 ([[ADR-0088]]).

**Die Antworten und was sie aus dem Programm machen.**

| | Antwort | 35-speichern, Zeile 40 | `(Trigger leeren)` `(count (port leeren x))` | `(count (port leeren leeren))` |
| --- | --- | --- | --- | --- |
| 1 | `E-PORT-03`: Ein Trigger hat keine Ausgänge, er ist selbst einer, an `show` | `E-PORT-03` in Zeile 40; richtig wäre `(port show foto)` | `E-PORT-03` in Zeile 2 | `E-PORT-03` in Zeile 2 |
| 2 | `(port t n)` liest die Events von `t`, gleich welches `n` | ein Foto je Druck auf `foto`, wie geschrieben | `0`, `0`, `0`, solange niemand drückt | `0`, `0`, `0` |
| 3 | nur `(port t t)` liest die Events, jedes andere `n` ist `E-PORT-03` | `E-PORT-03` in Zeile 40 | `E-PORT-03` in Zeile 2 | `0`, `0`, `0` |

Unter jeder Antwort liest `(count (port show leeren))` `0`, `0`, `0` und einen Wert je Druck, wie heute ([[SRC-19]]).

**Empfehlung: Antwort 1.** [[SRC-19]] sagt, wessen Ausgang ein Trigger ist, und `(port show foto)` liest ihn schon; ebenso `(jetzt (Events Unit) :from foto)` in einem Eingang, wie Zeile 17 derselben Datei es mit `sichern` tut. Antwort 2 nähme jeden Namen hinter dem Trigger an, auch einen Tippfehler wie `(port foto fird)`. Antwort 3 wäre eine dritte Schreibweise, die im Korpus nicht vorkommt. Unter Antwort 1 bekommt 35-speichern einen fünften Eintrag unter `expects` in ADR-0099: `korpus/35-speichern.fuga E-PORT-03@40`. Die Meldung kann sagen, wie es richtig heißt: „`foto` ist ein Trigger; lies ihn mit `(port show foto)`.“ Die Datei selbst bleibt, wie sie ist (`AGENTS.md` Regel 7).

**Neuer Satz** (Antwort 1), Regel SRC-23 in 72-sources:

> `(port t n)` mit einem Trigger `t` ist `E-PORT-03`.

Unter Antwort 2 hieße er „`(port t n)` mit einem Trigger `t` liest dessen Events, gleich welches `n` dort steht.“, unter Antwort 3 „`(port t t)` mit einem Trigger `t` liest dessen Events; mit einem anderen Namen hinter `t` ist es `E-PORT-03`.“

## Die Fragen ohne Karte

### F1 [[NR-68]] Was die Sätze über Zeit offen lassen

Vier Lücken an den Sätzen über `ShowTime` und `Duration` ([[ADR-0088]]). Jede bekommt einen eigenen Satz.

**Teil 1: eine `Duration` vor einer `ShowTime`.** [[TIME-05]]: „Zwei `ShowTime` voneinander abgezogen ergeben eine `Duration`, eine `ShowTime` und eine `Duration` mit `+` oder `-` eine `ShowTime`, zwei `Duration` eine `Duration`, und `-` mit einer `Duration` negiert sie.“ Die Reihenfolge nennt der Satz nicht.

| Programm | (a) `+` frei, `(- d t)` Fehler | (b) beide frei | (c) `ShowTime` immer vorn |
| --- | --- | --- | --- |
| `(seconds (+ tick-dt now))` | `0.01666666753590107`, `0.03333333507180214`, `0.05000000074505806` | ebenso | `E-TYP-09` in Zeile 1 |
| `(- tick-dt now)` | `E-TYP-09` in Zeile 1 | eine `ShowTime` vor dem Anfang der Show | `E-TYP-09` in Zeile 1 |

Empfehlung (a): Bei `+` meint ein Mensch dasselbe in beiden Reihenfolgen; `(- d t)` hat keinen Sinn. Neue Sätze, Regeln TIME-15 und TIME-16 in 74-time:

> `(+ d t)` mit einer `Duration` `d` und einer `ShowTime` `t` ist `(+ t d)`.

> `(- d t)` mit einer `Duration` `d` und einer `ShowTime` `t` ist `E-TYP-09`.

**Teil 2: `(seconds x)` für einen `Int` jenseits von 64 Bit.** [[TIME-09]]: „`(seconds x)` einer Zahl ist die `Duration` von x Sekunden.“ Für eine `Float` sagt [[LIB-25]]: „Wird eine `Float` zum `Int` oder zur `Duration` und liegt sie außerhalb ihres Bereichs, ist das Ergebnis die nähere Grenze.“, und [[LIB-27]] gibt dazu eine Warnung zur Laufzeit. Für einen `Int` sagt es kein Satz. Es geht um mehr als 36.310.201 Sekunden, gut 420 Tage.

| Programm | (a) die nähere Grenze und eine Warnung | (b) Umlaufen wie [[TIME-07]] |
| --- | --- | --- |
| `(= (seconds 40000000) (seconds 50000000))` | `true` | `false` |
| `(< (seconds 40000000) (seconds 0))` | `false` | `true`: 40.000.000 Sekunden laufen ins Negative um |
| `(seconds (seconds 40000000))` | `36310200.0` | `-32620442.0` |

Empfehlung (a), wie bei einer `Float`: Wer `(seconds 40000000)` schreibt, meint eine sehr lange Zeit, keine negative. Neue Sätze, Regeln TIME-17 und TIME-18 in 74-time:

> Liegen x Sekunden eines `Int` x außerhalb des Bereichs von `Duration`, ist `(seconds x)` die nähere Grenze.

> Liegen x Sekunden eines `Int` x außerhalb des Bereichs von `Duration`, gibt `(seconds x)` eine Warnung zur Laufzeit.

Zu TIME-18: `(seconds 40000000)` gibt in jedem Tick, in dem es rechnet, eine Warnung zur Laufzeit; `(seconds 36310201)` gibt keine. Das Modell zeigt die Warnung nicht; es kennt keine Meldungen zur Laufzeit (Kasten `warnings`, wie bei [[LIB-27]]), und das Beispiel der Regel zeigt nur den Wert.

**Teil 3: `cycle` über einer `Duration`.** [[TIME-12]] nennt den Typ von `t` nicht.

| Programm | (a) nur `ShowTime` | (b) auch `Duration` |
| --- | --- | --- |
| `(cycle tick-dt (seconds 2.0))` | `E-TYP-09` in Zeile 1 | `0.008333333767950535` in jedem Tick |
| `(cycle (- tick-dt) (seconds 2.0))` | `E-TYP-09` in Zeile 1 | `0.9916666746139526` in jedem Tick |

Empfehlung (b): Eine Phase über einer Spanne, etwa über der Zeit seit einem Cue, braucht die Bühne. Neuer Satz, Regel TIME-19 in 74-time:

> In `(cycle t d)` darf `t` auch eine `Duration` sein.

**Teil 4: Der Bruch rundet auf 1.0.** Siehe „Wurzeln und Konflikte“. Das Beispiel aus [[TIME-12]]: Die Periode ist drei Einheiten länger als ein Tick, und im zweiten Tick liegt der Bruch knapp unter 1.

| Programm | (a) größte `Float` unter 1 | (b) 1.0 | (c) 0.0 | (d) zur Null hin runden |
| --- | --- | --- | --- | --- |
| `(cycle now (+ tick-dt (seconds 0.00000000001)))` | `0.0`, `0.9999999403953552` | `0.0`, `1.0` | `0.0`, `0.0` | `0.0`, `0.9999999403953552`; dazu rundet `cycle` überall anders als [[TIME-10]] |

Empfehlung (a): Der Wertebereich „von 0 bis unter 1“ hält, und jeder andere Bruch rundet wie bisher. (b) bricht den Bereich, (c) springt an der falschen Stelle zurück, (d) ändert das letzte Bit vieler Werte. Neuer Satz, Regel TIME-20 in 74-time:

> Rundet der Bruch in `(cycle t d)` auf 1.0, ist das Ergebnis die größte `Float` unter 1.

### F3 [[NR-73]] Wer den `:default` eines Control auswertet

**Die Frage.** Rechnet der Host den `:default` einmal, außerhalb eines Ticks, oder rechnet ihn ein Tick? Davon hängt ab, ob er lesen darf und welchen Code Zustand und Wirkung in ihm haben.

**Was der Text sagt.** [[PORT-29]] (N14): „Vor der ersten Nachricht aus `show` liest `(control c)` den `:default` der Deklaration, außer am Leser steht ein `:init`.“ [[SRC-16]] (N16): „Bis etwas den Fader eines Controls bewegt, steht er auf dem `:default`, und von diesem Wert geht `show` aus.“ `kern.md` 9.1, Zeile der Deklarationen: „rein; umgebungsfrei, wo der Host außerhalb eines Ticks auswertet“. [[PURE-58]] ([[ADR-0071]]): „Wertet der Host eine Deklaration außerhalb eines Ticks aus, meldet der Prüfer Gelesenes, Zustand und Wirkung in ihren Ausdrücken und Delegates mit `E-FREI-01`.“ [[PURE-13]]: „Was in einem Ausdruck oder Delegate einer Deklaration nicht rein ist, ist `E-REIN-03`, außer im Körper einer Deklaration mit eigener Island (`Test … :run`).“ Am nächsten an Antwort 3 liegt [[PORT-24]]: „Die Show-Engine rechnet Controls als eingebaute Island `show` mit festem Takt (Standard 120 Hz).“

| Programm | 1: der Host | 2: der Tick, der liest | 3: die Island `show` |
| --- | --- | --- | --- |
| `(Control c :default tick-rate)` `(control c)` | `E-FREI-01` in Zeile 1 | `60.0`, `60.0`, `60.0` (das `tick-rate` von `main`) | `120.0`, … (das von `show`) |
| `(Control c :default (let [x (+ (prev x 0.0) 1.0)] x))` `(control c)` | `E-FREI-01` in Zeile 1 | `E-REIN-03` in Zeile 1 | `E-REIN-03` in Zeile 1 |
| `(Control c :default (+ 0.5 0.25))` `(control c)` | `0.75`, `0.75`, `0.75` | ebenso | ebenso |
| `(defisland a :tick 60 :out [(n Float :init 0.0)] (send 1.0 -> n))` `(Control hell :default 0.5 :range [0 (port a n)])` | `E-FREI-01` in Zeile 2 | der Bereich wechselt mit dem, was `a` sendet: anfangs `[0 0.0]`, dann `[0 1.0]` | ebenso, gelesen in `show` |

**Empfehlung: Antwort 1.** `kern.md` 1.4 gibt „Geräte, Verbindungen, Dienste und Streams“ als Deklarationen dem Host, und ein Control ist eine Deklaration, auch wenn der Absatz es nicht nennt; N11 sagt, der `:default` gilt, „solange nichts angegeben ist“, also auch, bevor eine Island ihren ersten Tick rechnet; die Bedienung zeigt den Fader schon vor dem Start; und [[SRC-16]] stellt den Fader auf den `:default`, bevor `show` sendet. Unter Antwort 2 begännen zwei Leser in verschiedenen Islands mit verschiedenen Werten. [[PORT-24]] steht dem nicht entgegen: Danach rechnet `show`, was sie von einem Control sendet, Schritt für Schritt nach [[SRC-15]]; von welchem Wert sie ausgeht, sagt [[SRC-16]], und den stellt der Host vor dem Start. Kein Control des Korpus verliert etwas. Das Modell rechnet den `:default`, die Grenzen und `:slew` schon heute einmal im Lauf ([[ADR-0090]], „Beim Eintrag festgelegt“).

**Neue Sätze**, Regeln PORT-37, PORT-38 und PORT-39 in 61-ports:

> Den `:default` eines Control wertet der Host außerhalb eines Ticks aus.

> Die Grenzen von `:range` eines Control wertet der Host außerhalb eines Ticks aus.

> Den `:slew` eines Control wertet der Host außerhalb eines Ticks aus.

Die Frage nennt nur den `:default`. PORT-38 und PORT-39 gehen darüber hinaus, weil das Modell an den Grenzen und an `:slew` an derselben Frage anhält ([[ADR-0090]], „Beim Eintrag festgelegt“) und für sie dasselbe gilt; jeder Satz kann für sich verletzt werden (`AGENTS.md` Regel 8). Den Code gibt dann [[PURE-58]]: `E-FREI-01`. Zu PORT-39: `(Control c :default 0.5 :range [0 1] :slew (control d))` mit einem Control `d` ist `E-FREI-01` in Zeile 1.

### F4 [[NR-74]] Wie oft das `:init` eines Lesers gerechnet wird

**Die Frage.** Ein Leser `(port a n :init v)` liest vor der ersten Nachricht sein `:init`. Rechnet er es einmal, beim ersten Lesen, oder bei jedem Lesen neu? Verschieden ist das, wo das `:init` etwas liest, das sich ändert.

**Was der Text sagt.** [[PORT-04]] (Z4): „`:latest` liest von den Nachrichten, die diesem Tick zugestellt sind, die letzte in der Folge von ISLAND-08; ist ihm keine zugestellt, liest es, was es zuletzt gelesen hat, und vor der ersten Nachricht den Startwert.“ [[PORT-31]] (P4): „`:init` am Leser, `(port a n :init v)`, gilt wie der Startwert eines `prev`: rein, Lesen erlaubt.“ [[PREV-06]]: „Der Startwert ist ein fauler Ausdruck ohne eigenen Zustand. Er wird nur berechnet, wenn ein Leser keinen vorigen Wert findet.“ N11: „`:init`: womit etwas beginnt.“

[[FN-02]]: „Ein `fn` definiert keinen Zustand und sendet nicht; er darf im Tick feste Werte lesen und `prev` auf äußere Namen.“ Die Sätze stehen auch unter „Wurzeln und Konflikte“.

In allen Programmen sendet `a` erst in seinem Tick 3, und `main` liest die Nachricht in Tick 4:

| Programm | 1: einmal, beim ersten Lesen | 2: bei jedem Lesen neu |
| --- | --- | --- |
| `(port a n :init (entered?))` | `true`, `true`, `true`, `true`, `true` | `true`, `false`, `false`, `false`, `true` |
| `(let [k (+ (prev k 0) 1)] (port a n :init (prev k 0)))`, `a` sendet `100` | `0`, `0`, `0`, `0`, `100` | `0`, `1`, `2`, `3`, `100` |
| `(let [f (fn [x] (port a n :init x))] (+ (f 1) (f 2)))`, `a` sendet `100` | hält der Leser je Stelle im Text: `2`, `2`, `2`, `2`, `200`; hält er je Aufruf: `3`, `3`, `3`, `3`, `200`; in beiden Fällen hält der `fn` einen Wert | `3`, `3`, `3`, `3`, `200`, und der `fn` hält nichts |
| `(port a n :init tick-rate)`, `a` sendet `1.0` | `60.0`, `60.0`, `60.0`, `60.0`, `1.0` | ebenso |

**Empfehlung: Antwort 2**, anders als die Notiz der Frage, die Antwort 1 empfiehlt. Gründe:

- Unter Antwort 1 hält ein Leser einen Wert, den er selbst gerechnet hat. Steht er in einem `fn`, hat der `fn` damit Zustand, gegen [[FN-02]], gleich ob der Wert je Stelle im Text oder je Aufruf gehalten wird (dritte Zeile). Unter Antwort 2 hält ein Port nur, was ihm zugestellt ist.
- So verhält sich der Startwert eines `prev`, neben den [[PORT-31]] das `:init` stellt: Er ist „ohne eigenen Zustand“ und wird berechnet, „wenn ein Leser keinen vorigen Wert findet“ ([[PREV-06]]). Ein Port findet vor der ersten Nachricht keinen.
- Antwort 1 bräuchte weitere Sätze: was ein Leser ist, in einem `fn` und im Körper eines `for-each`, und ob der gehaltene Wert einen Swap ([[ADR-0074]]) oder einen Neustart übersteht. Unter Antwort 2 gibt es nichts zu halten.

Kostet: Der Wortlaut von [[PORT-04]] wird enger gelesen (siehe „Wurzeln und Konflikte“). Und vor der ersten Nachricht kann der Wert springen, wo das `:init` etwas liest, das springt, wie `(entered?)` oben; das ist dann, was der Ausdruck sagt. Wer einen festen Anfang will, schreibt ein Literal.

**Neuer Satz**, Regel PORT-40 in 61-ports:

> Vor der ersten Nachricht rechnet ein Leser sein `:init` bei jedem Lesen neu.

Die Notiz der Frage sagt in Antwort 2 „in jedem Tick neu“. Der Satz sagt „bei jedem Lesen“, weil ein Tick denselben Leser mehrmals lesen kann, etwa in einem `fn` mit verschiedenen Argumenten (dritte Zeile); gemeint ist dieselbe Antwort. Unter Antwort 1 hieße er „Vor der ersten Nachricht rechnet ein Leser sein `:init` einmal, beim ersten Lesen, und liest diesen Wert bis zur ersten Nachricht wieder.“, und dazu käme ein Satz, was ein Leser ist.

### F5 [[NR-75]] Ob ein Control mit `:read :all` gelesen werden kann

**Die Frage.** Darf man ein Control mit `:read :all` lesen und bekommt dann jeden Wert, den `show` seit dem vorigen eigenen Tick gesendet hat? Siehe „Wurzeln und Konflikte“ für die Sätze.

| Programm | 1: erlaubt | 2: nicht erlaubt |
| --- | --- | --- |
| `(Control helligkeit :default 0.5)` `(count (control helligkeit :read :all))` | sendet `show` in jedem ihrer Ticks ([[PORT-24]] „mit festem Takt“), ab Tick 1 `2` je Tick von `main`, auch wenn der Fader stillsteht; sendet sie nur, wenn sich der Wert ändert, wie das Modell rechnet ([[ADR-0091]] T3), `0`, solange er stillsteht | ein Fehler; das Modell hält wie bei `(control helligkeit :read :manchmal)` am Kasten `signatures` an |
| dasselbe mit `(port show helligkeit :read :all)` | ebenso | ebenso |
| ein Eingang `(helligkeit Float :from show :read :all)` | ebenso | ebenso |
| `(control helligkeit :read :latest)` | `0.5`, `0.5`, `0.5` | ebenso |

**Empfehlung: Antwort 2.** E15 nennt die Lese-Arten eines Control in einer eigenen Klammer und lässt `:all` dort weg; kein Programm liest ein Control mit `:read`; was `:all` an einem Control ergäbe, hinge an einer weiteren offenen Frage, ob `show` in jedem Tick sendet oder nur bei einer Änderung; und Antwort 2 lässt sich später zu Antwort 1 erweitern, ohne dass ein Programm bricht, umgekehrt nicht. Wer jede Stellung eines Faders braucht, liest mit `:interpolated`.

Einen eigenen Code gibt die Empfehlung nicht: `:read :all` an einem Control ist eine Lese-Art, die es dort nicht gibt, und die meldet die Signatur von `control` und `port`, wie jede andere ([[61-ports]], „Eine Lese-Art, die es nicht gibt“). Die Signaturen kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]); an diesem Kasten hält es dann an, statt an der Frage.

**Neuer Satz**, Regel PORT-41 in 61-ports:

> Ein Control liest man nur mit `:latest` oder `:interpolated`, auch über `(port show c)` und über einen Eingang mit `:from show`.

### F6 [[NR-76]] Was eine Island im Sample-Takt von ihrem eigenen Ausgang liest

**Die Frage.** Eine Audio-Island rechnet mit 48 kHz in Blöcken von 256 Samples. Liest sie ihren eigenen Ausgang, liest ein Sample dann, was das Sample davor gesendet hat, oder was bis zum Beginn seines Blocks gesendet war? Die Sätze stehen unter „Wurzeln und Konflikte“.

Die Island `a` zählt über ihren eigenen Ausgang; `main` liest den Zähler:

| Programm | 1: das Sample davor | 2: bis zum Beginn des Blocks | 3: ein Fehler |
| --- | --- | --- | --- |
| `(defisland a :tick 480 :block 4 :out [(n Int :init 0)] (send (+ (port a n) 1) -> n))` `(port a n)` | `0`, `8`, `16`, `24` | `0`, `2`, `4`, `6` | ein Fehler, wo `a` liest, mit neuem Code |
| dasselbe mit `:block 2` | `0`, `8`, `16`, `24` | `0`, `4`, `8`, `12` | ebenso |
| über einen Eingang `(m Int :from a)`, `:block 4` | `0`, `8`, `16`, `24` | `0`, `2`, `4`, `6` | ebenso |
| Events an den eigenen Ausgang: `(defisland a :tick 480 :block 4 :out [(e (Events Int)) (n Int :init 0)] (let [c (+ (prev c 0) (count (port a e)))] (do (send 1 -> e) (send c -> n))))` `(port a n)` | `0`, `6`, `14`, `22` | hängt am Offset aus [[ISLAND-33]] und an der Blockgröße | ebenso |
| dasselbe mit `:block 1` | `0`, `6`, `14`, `22` | ebenso | ebenso, wie heute |
| der Zähler mit `prev`, `:block 4` | `0`, `8`, `16`, `24` | ebenso | ebenso |

**Empfehlung: Antwort 1.** E13 sagt ausdrücklich, dass die Blockgröße innerhalb der Island nichts am Ergebnis ändert, und `formal.md` hat das als Zusage ZS14 vorgemerkt. `kern.md` 10.3 nennt als Wert des eigenen Ports den „vor dem eigenen Tick“, und im Sample-Takt ist das Sample der Tick ([[ISLAND-22]]). Antwort 1 hält beides und die Erlaubnis aus [[PORT-16]]; sie nimmt nur die Zustellung an den eigenen Ausgang aus [[ISLAND-32]] und [[ISLAND-33]] heraus. Wer `:block 256` in `:block 64` ändert, um die Latenz zu senken, ändert dann nicht, was die Island rechnet. Die Runtime kann das, denn sie rechnet die Samples eines Blocks nacheinander.

Die Notiz der Frage ließ offen, ob für Events an den eigenen Ausgang der Offset aus [[ISLAND-33]] gilt (F8 des Pakets Islands). Der Satz unten beantwortet das mit: so, wie mit Blöcken von einem Sample. Dort ist der Offset ohne Angabe eine Blocklänge, also ein Sample ([[ISLAND-33]]), und keiner hängt an der Blockgröße. Das Modell rechnet die Blöcke von einem Sample schon heute; mit ihnen gibt die vierte Zeile `0`, `6`, `14`, `22`.

**Neuer Satz**, Regel ISLAND-36 in 60-islands:

> Ihren eigenen Ausgang liest eine Island im Sample-Takt so, wie sie ihn mit Blöcken von einem Sample läse.

### F7 [[NR-86]] Was ein `prev` über Events gibt

**Die Frage.** Ein `prev`, dessen Wert Events sind, gäbe im nächsten Tick die Events des vorigen. Events leben aber einen Tick. Die Sätze stehen unter „Wurzeln und Konflikte“; dazu E3 und E14 in `korpus/befunde.md` und die Meldung zu F08 im Fehlerkorpus: „Zustand im Koerper eines for-each ueber Events. Events leben einen Tick. Sammle sie mit fold in eine Liste im prev.“

`takt` sendet mit 120 Hz in jedem Tick ein Event; `main` bekommt ab Tick 1 zwei je Tick:

| Programm | 1: ein Fehler | 2: die Events des vorigen Ticks | 3: eine Liste |
| --- | --- | --- | --- |
| `(let [es (port takt e)] (count (prev es (list Int))))` | `E-ZUSTAND-01` in Zeile 3 | `0`, `0`, `2`, wenn `(list Int)` als Startwert für Events gilt; welcher Startwert den Typ `(Events Int)` hat, sagt kein Satz | `0`, `0`, `2` |
| dasselbe in `(if false … 0)` | `E-ZUSTAND-01` in Zeile 3 ([[ADR-0019]]) | `0`, `0`, `0` | `0`, `0`, `0` |
| dasselbe hinter einem Aufruf `(f (port takt e))` mit `f` gleich `(fn [x] x)` | `E-ZUSTAND-01` in Zeile 4; das Modell hält dort an, siehe unten | wie oben | wie oben |
| dasselbe hinter dem Aufruf und in `(if false … 0)` | ebenso | `0`, `0`, `0` | `0`, `0`, `0` |
| `(let [n (count (port takt e))] (prev n 0))` | `0`, `0`, `2` | ebenso | ebenso |

**Empfehlung: Antwort 1.** Sie nimmt „leben einen Tick“ wörtlich; Events über Ticks hält dann nur eine Liste, gefaltet wie in F08 oder gesammelt mit `gather` (E14), wie es der Korpus überall tut. Antwort 2 öffnet Fragen zur Tick-Ordnung und zum Startwert, die kein Text beantwortet; Antwort 3 überträgt eine Regel der `Seq` auf Events. Ein späteres Ja bricht kein Programm. Den Code nimmt die Empfehlung von [[EACH-32]], dessen Meldung schon sagt, dass Events einen Tick leben.

**Neuer Satz**, Regel PREV-13 in 40-state:

> Ist `e` in `(prev e start)` vom Typ `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`.

Hinter einem Aufruf sieht der Prüfer des Modells den Typ nicht ([[PORT-05]], „Modell“). Dort meldet er den Fehler nicht, und das Modell darf auch keinen Wert geben: Es hält an, an einem Kasten für die Typen hinter einem Aufruf, auch in einem Zweig, der nie läuft. Heute gibt das letzte Programm der Tabelle dort `0`, `0`, `0`; unter der Empfehlung hält es an. Der Bau nennt den Kasten.

### F8 [[NR-88]] Was `n` in `(every n k)` und `(pulse-every n)` sein darf

**Die Frage.** kern 1.2 nennt nur die Umschreibung: „`(every n k)` | `(every-when (pulse-every n) k)` | E14“. Welchen Typ `n` hat, ob es ein Wert sein darf, der sich ändert, und was eine Zahl unter 1 ergibt, sagt kein Text. [[EVERY-14]] ([[ADR-0070]]): „`(pulse-every n)` zählt die Aktivierungen seines Kontexts und ist wahr, wenn ihre Zahl weniger 1 durch n teilbar ist.“

| Programm | 1: nur eine ganze Zahl im Text, mindestens 1 | 2: ein `Int`, auch ein Wert; unter 1 ein Fehler zur Laufzeit |
| --- | --- | --- |
| `(let [t (+ (prev t 0) 1)] (every 2 t))` | `1`, `1`, `3`, `3` | ebenso |
| `(let [n 2] (every n 1))` | `E-FORM-03` in Zeile 1 | `1`, `1`, `1` |
| `(let [t (+ (prev t 0) 1)] (every (if (< t 3) 1 2) t))` | `E-FORM-03` in Zeile 2 | `1`, `2`, `3`, `3` |
| `(pulse-every 0)`, `(every -1 1)` | `E-FORM-03` in Zeile 1 | ein Fehler zur Laufzeit; was dann gilt, braucht eine eigene Regel |
| `(every 2.0 1)`, `(pulse-every true)` | `E-FORM-03` in Zeile 1 | `E-TYP-09` in Zeile 1 |

**Empfehlung: Antwort 1**, bis ein Programm einen Wert braucht. Der Korpus schreibt `n` nur als `256`. Antwort 1 lässt sich später erweitern, ohne dass ein Programm bricht. Antwort 3 der Frage, „offen lassen bis NM“, empfehle ich nicht: Bibliothek Teil 1 ist entschieden ([[ADR-0088]]), und Teil 2 ist für die Operatoren des Zeichnens geplant (`plan-durchsicht-2026-12-15.md`, Ziel J2), nicht für `pulse-every`; was `n` sein darf, hängt an `every-when` und an der Zählung von [[EVERY-14]], die schon entschieden ist. Ein Code für alles, `E-FORM-03`, weil der Satz die Schreibweise verlangt, wie [[FADE-23]] für `:inactive`; `E-TYP-09` für `2.0` sagte, nur der Typ sei falsch, und ein `Int`-Wert ginge.

**Neuer Satz**, Regel EVERY-21 in 44-every-when:

> In `(every n k)` und `(pulse-every n)` ist `n` eine ganze Zahl im Text, mindestens 1; anderes meldet der Prüfer mit `E-FORM-03`.

Mit dem `let` aus der Frage, `(let [a (every b 1) b 2] a)`, meldet der Prüfer dann `E-NAME-01` ([[LET-03]]) und `E-FORM-03`, beide in Zeile 1.

### F9 [[NR-99]] Wovon `:slew` nach einem Swap ausgeht

**Die Frage.** Ein Control mit `:slew` gleitet zu seinem Fader, statt zu springen. Beginnt `show` nach einem Swap, geht es dann von dem Wert aus, den es zuletzt gesendet hat, oder vom `:default` der neuen Fassung?

**Was der Text sagt.** [[SRC-15]] (N15): „Mit `:slew` wird der Wert `v`, den `show` von einem Control sendet, in jedem Tick von `show` zu `(if (<= (abs (- f v)) s) f (if (< v f) (+ v s) (- v s)))`, mit dem Wert `f` seines Faders und seinem Schritt `s`.“ [[SRC-16]] (N16), oben bei F3. [[ZS-26]] ([[ADR-0074]]): „Ein Swap auf dieselbe oder eine gleichbedeutende Fassung (anders formatiert, `|>` statt verschachtelt, andere Kommentare) ändert weder Zustand noch Ausgabe.“

Der Swap in Tick 2 ändert den `:default` von `0.0` auf `0.5`; niemand hat den Fader bewegt, er steht also auf dem neuen `:default` ([[SRC-16]]). `:slew 0.2` über den Bereich 0 bis 1 heißt ein Schritt von 1/24 je Tick von `show`:

```fuga
(Control w :default 0.0 :range [0 1] :slew 0.2)
(control w)
;; === swap 2
(Control w :default 0.5 :range [0 1] :slew 0.2)
(control w)
```

| | Tick 0 bis 2 | Tick 3 | 4 | 5 | 6 | 7 | 8 | 9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1: vom zuletzt gesendeten Wert | `0.0` | `0.0833333358168602` | `0.1666666716337204` | `0.25` | `0.3333333134651184` | `0.4166666269302368` | `0.4999999403953552` | `0.5` |
| 2: vom `:default` der neuen Fassung | `0.0` | `0.5` | `0.5` | `0.5` | `0.5` | `0.5` | `0.5` | `0.5` |

**Empfehlung: Antwort 1.** `:slew` ist dafür da, dass ein Control nicht springt; ein Swap mitten in der Show soll daran nichts ändern. Und Antwort 2 bräche [[ZS-26]]: Hat jemand den Fader bewegt und gleitet `w` noch zu ihm hin, begänne es nach einem Swap auf dieselbe Fassung wieder beim `:default` und glitte von vorn; `main` läse andere Werte als ohne Swap. Unter Antwort 1 läuft es weiter, als wäre nichts gewesen.

**Neuer Satz**, Regel SRC-24 in 72-sources:

> Nach einem Swap geht `:slew` von dem Wert aus, den `show` zuletzt von dem Control desselben Namens gesendet hat.

Ein Control, das die neue Fassung neu bringt, hat keinen solchen Wert und beginnt beim `:default` ([[SRC-16]]), wie [[ZS-27]] (Frisch gleich) es verlangt.

## Neuer Wortlaut

Sechzehn Sätze, jeder eine Regel mit `status: decided` und `decisions: [[ADR-0099]]` nach dem Merge. F1 hat sechs und F3 drei, weil jeder Teil seinen Satz bekommt und jeder für sich verletzt werden kann (`AGENTS.md` Regel 8). Für F2 steht die Empfehlung; die Karte kann sie ändern.

| Regel | Kapitel | Frage | Satz |
| --- | --- | --- | --- |
| TIME-15 | 74-time | F1 | `(+ d t)` mit einer `Duration` `d` und einer `ShowTime` `t` ist `(+ t d)`. |
| TIME-16 | 74-time | F1 | `(- d t)` mit einer `Duration` `d` und einer `ShowTime` `t` ist `E-TYP-09`. |
| TIME-17 | 74-time | F1 | Liegen x Sekunden eines `Int` x außerhalb des Bereichs von `Duration`, ist `(seconds x)` die nähere Grenze. |
| TIME-18 | 74-time | F1 | Liegen x Sekunden eines `Int` x außerhalb des Bereichs von `Duration`, gibt `(seconds x)` eine Warnung zur Laufzeit. |
| TIME-19 | 74-time | F1 | In `(cycle t d)` darf `t` auch eine `Duration` sein. |
| TIME-20 | 74-time | F1 | Rundet der Bruch in `(cycle t d)` auf 1.0, ist das Ergebnis die größte `Float` unter 1. |
| SRC-23 | 72-sources | F2 | `(port t n)` mit einem Trigger `t` ist `E-PORT-03`. |
| PORT-37 | 61-ports | F3 | Den `:default` eines Control wertet der Host außerhalb eines Ticks aus. |
| PORT-38 | 61-ports | F3 | Die Grenzen von `:range` eines Control wertet der Host außerhalb eines Ticks aus. |
| PORT-39 | 61-ports | F3 | Den `:slew` eines Control wertet der Host außerhalb eines Ticks aus. |
| PORT-40 | 61-ports | F4 | Vor der ersten Nachricht rechnet ein Leser sein `:init` bei jedem Lesen neu. |
| PORT-41 | 61-ports | F5 | Ein Control liest man nur mit `:latest` oder `:interpolated`, auch über `(port show c)` und über einen Eingang mit `:from show`. |
| ISLAND-36 | 60-islands | F6 | Ihren eigenen Ausgang liest eine Island im Sample-Takt so, wie sie ihn mit Blöcken von einem Sample läse. |
| PREV-13 | 40-state | F7 | Ist `e` in `(prev e start)` vom Typ `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`. |
| EVERY-21 | 44-every-when | F8 | In `(every n k)` und `(pulse-every n)` ist `n` eine ganze Zahl im Text, mindestens 1; anderes meldet der Prüfer mit `E-FORM-03`. |
| SRC-24 | 72-sources | F9 | Nach einem Swap geht `:slew` von dem Wert aus, den `show` zuletzt von dem Control desselben Namens gesendet hat. |

Neue Codes braucht kein Satz. Die Nummern sind die nächsten freien auf `main` bei 8445a0d; ist eine beim Bau vergeben, nimmt die Regel die nächste. Anders als das Issue sagt („in die Kapitel der Fragen“), stehen zwei Regeln nicht im Kapitel ihrer Frage: ISLAND-36 in 60-islands neben [[ISLAND-22]] und [[ISLAND-32]], deren Zustellung sie ausnimmt, und PREV-13 in 40-state neben [[PREV-01]], von dem sie eine Ausnahme macht.

## Was sich im Modell ändert

- Die 28 Beispiele, die heute mit `open=` an einer der neun Fragen anhalten, bekommen ihr Urteil: [[NR-68]] 6 (in [[TIME-05]], [[TIME-12]] und der Frage), [[NR-69]] 1, [[NR-73]] 3 (in [[72-sources]] und der Frage), [[NR-74]] 2, [[NR-75]] 3 (in [[PORT-26]] und der Frage), [[NR-76]] 3, [[NR-86]] 3, [[NR-88]] 6 und [[NR-99]] 1. Unter [[NR-75]] halten die drei danach am Kasten `signatures` an, statt an der Frage. Ihre Urteile stehen in den Tabellen oben.
- Im Korpus ändert sich nur `korpus/35-speichern.fuga`: Zeile 40 bekommt `E-PORT-03` (unter Antwort 1 der Karte) und dafür einen Eintrag unter `expects` in ADR-0099.
- Die neun Notizen der Fragen werden `answered`, jede mit `answer: "[[ADR-0099]]"`.
- Das Modell hält an diesen Stellen nicht mehr an: `held_start` an [[PORT-04]] (F4), `own_output` an [[PORT-16]] (F6), `carried_events` und `carried_stops` an [[PORT-05]] (F7; hinter einem Aufruf hält es an einem Kasten an, siehe F7), `reading_stops` und `all_from_show` in [[61-ports]] (F2, F5; F5 dann am Kasten `signatures`), `default_stops` in [[61-ports]] und `option_stops` in [[72-sources]] (F3), `swapped_slew` in [[72-sources]] (F9), die Typen von `+`, `-` und `cycle` an [[TIME-05]] und [[TIME-12]] und der Bereich an [[TIME-09]] (F1), `pulse-every` an [[EVERY-14]] (F8). Dazu ändert sich die Sitzung (`pycon`) in [[NR-88]]: Statt `['NR-88: pulse-every mit b in Zeile 1']` meldet der Prüfer `E-FORM-03` neben `E-NAME-01`. Die Sätze dieser Regeln ändern sich nicht; ihre Erklärungen, die auf die Fragen zeigen, schon.

## Nicht in diesem Paket

- Die sieben Fragen zu Typen und Codes, [[NR-87]], [[NR-90]], [[NR-92]] bis [[NR-96]]: das Paket „Typen-Restcodes“, das daneben vorbereitet wird. Berührung: Steht in `(every n k)` eine ganze Zahl über dem Bereich von `Int`, meldet der Prüfer erst, was [[NR-92]] für ein solches Literal sagt.
- [[NR-01]] bis [[NR-06]] (Zeichnen in 3D), [[NR-79]], [[NR-80]], [[NR-82]] bis [[NR-84]] (Raster), [[NR-54]], [[NR-59]], [[NR-89]]: spätere Pakete.
- [[NR-13]], [[NR-77]], [[NR-78]], [[NR-81]], [[NR-85]], [[NR-100]] warten auf die Spikes auf der GPU; [[NR-40]], [[NR-42]], [[NR-60]] auf einen Korpus aus alten und neuen Fassungen; [[NR-41]] auf die Bibliothek; [[NR-91]] und [[NR-97]] auf eine Ausarbeitung.
- Ob `show` in jedem Tick sendet oder nur bei einer Änderung: Unter der Empfehlung zu F5 liest kein Programm den Unterschied, und es bleibt beim Modell, wie es ist ([[ADR-0091]] T3).
- Dass ein Leser in einer Methode `port`, `control` oder `fired?` liest, ohne dass der Prüfer `E-FREI-01` meldet ([[PURE-22]]): ein Fehler des Modells, den das Paket Quellen und Drehbuch fand; ein eigenes Issue.

## Belege

- Gelesen: die neun Fragen in `docs/spec/`; [[ADR-0056]], [[ADR-0070]], [[ADR-0071]], [[ADR-0074]], [[ADR-0079]], [[ADR-0088]], [[ADR-0090]], [[ADR-0091]]; die Regeln [[PORT-03]] bis [[PORT-06]], [[PORT-16]], [[PORT-18]], [[PORT-22]], [[PORT-24]] bis [[PORT-31]], [[ISLAND-22]], [[ISLAND-32]], [[ISLAND-33]], [[SRC-15]], [[SRC-16]], [[SRC-19]], [[SRC-22]], [[TIME-05]] bis [[TIME-14]], [[LIB-25]], [[LIB-27]], [[EVERY-14]], [[PREV-01]], [[PREV-06]], [[EACH-32]], [[PURE-13]], [[PURE-58]], [[FADE-23]] und die Zusagen [[ZS-10]], [[ZS-19]] bis [[ZS-30]]; `kern.md` 1.2, 1.4, 4.1, 5.1, 7 und 9.1; E3, E13, E14 und E15 in `korpus/befunde.md`.
- Korpus: Das Modell hat jede Datei des Korpus geprüft, mit den Modulen, die sie erreicht, wie der Treiber `korpus.py` es tut, und alle Stellen gesammelt, an denen es anhält; an einer der neun Fragen hält es nur in `korpus/35-speichern.fuga` Zeile 40 an ([[NR-69]]). Die Fragen, an denen erst der Lauf anhält, habe ich am Text gesucht: `:slew` nur an `wobble` (`01-julia`, `korpus/neu/SZ-16-malen-mit-dem-tablett`, `projekt/controls`); kein `:init` an einem Leser außer `(port welt zahl :init 0.0)` in der Probe (`probe/v2/neu/gut/G04-port-mit-startwert.fuga`); kein `:read` an `control`; `every` nur als `(every 256 …)` in `18-klang` und `korpus/neu/SZ-02-klang-treibt-bild`; kein `cycle`; keine `Duration` vor einer `ShowTime`; jedes `prev` neben Events über einen `fold` in eine Liste; die Islands mit `:block 256` in `18-klang`, `SZ-02`, `SZ-07` und `SZ-11` lesen ihren eigenen Ausgang nicht.
- Stellvertreter, an einer Kopie des Modells auf 8445a0d, mit `python model/spec.py run`:
  - F9: `control_value` in [[72-sources]] geht nach dem Swap vom zuletzt gesendeten Wert aus (Antwort 1) oder vom `:default` (Antwort 2), ohne anzuhalten; zehn Ticks.
  - F4: `held_start` in [[PORT-04]] gibt den Wert des ersten Lesens (Antwort 1) oder den dieses Lesens (Antwort 2), ohne anzuhalten; sechs Ticks.
  - F6: dieselben Programme mit `:block 1`, an denen das Modell nicht anhält; die Werte unter Antwort 2 nennt die Notiz der Frage.
  - F1: `(cycle (+ now tick-dt) (seconds 2.0))` für Teil 3 (Tick 0) und `(cycle (- now tick-dt) (seconds 2.0))` für die negative Spanne (Tick 0); `(seconds (+ now tick-dt))` für Teil 1; `(seconds 40000000.0)` und `(seconds 50000000.0)` für Teil 2 (die nähere Grenze nach [[LIB-25]]); `(let [t (+ (prev t 0) 1)] (every 2 t))` für F8. Teil 2 unter (b) und Teil 4 von Hand: 40.000.000 · 254.016.000.000 Einheiten, um 2^64 umgelaufen, sind −8.286.104.073.709.551.616, also −32.620.441,7 Sekunden, als `Float` −32620442.0; die größte `Float` unter 1 ist 1 − 2^−24.
- Die Nummern TIME-15 bis TIME-20, SRC-23, SRC-24, PORT-37 bis PORT-41, ISLAND-36, PREV-13 und EVERY-21 sind die nächsten freien auf `main` bei 8445a0d und in keinem offenen Zweig vergeben. ADR-0098 nimmt das Paket Offene Auslegungen (Pull Request 302); ADR-0099 ist in der Planung des Projekts für dieses Paket reserviert, das Paket „Typen-Restcodes“ nimmt die nächste.

## Was danach passiert

Wenn du bereit bist, kommt die eine Karte zu F2. Danach baue ich den Pull Request: die Entscheidung ADR-0099, die Regeln mit ihren Beispielen, den Code, die neun Fragen `answered`. Entschieden ist es mit deinem „merge PR …“ für diesen Pull Request.
