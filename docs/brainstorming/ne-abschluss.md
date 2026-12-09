---
status: draft
date: 2026-12-02
---
# NE abschließen: Fehler

Arbeitsdatei zu Schritt 4 des Vorgehens (`abgleich.md`, Abschnitt 0). Wörter nach N23 in `nd-abschluss.md`. Kennungen: NE1, NE2 und so weiter sind die Punkte dieser Datei; Kennungen mit Punkt (N19.7) sind Befunde aus den Korpus-Programmen. Nichts hier ist entschieden, bis es dasteht.

## 1 Ausgangslage

**Spezifikation v0.2, Kapitel Fehlermodell** (`abgleich.md` 2.8): "Ein Fehler hält nie den Frame an: Islands behalten den letzten guten Wert und machen den Fehler sichtbar, Actors stürzen ab und werden neu gestartet, erwartbare Fehler sind `Result`-Werte." Status pro Node: Error (Ausgang: letzter guter Wert, `:on-error :keep`), Pending (Platzhalter), Nachfolger rechnen mit dem gehaltenen Wert weiter. `:on-error :keep | :default | :propagate`, pro Element `:skip`. State wird bei einem Fehler im Tick nicht committet; GPU-State doppelt gepuffert, `:in-place` nur ausdrücklich. Späte GPU-Fehler rollen zurück; Device Lost stellt aus Pipeline-Cache und Snapshot wieder her. `:nan-guard` (Standard an). Panics in nativen Nodes werden abgefangen, bei Wiederholung wird der State zurückgesetzt. `Result`, `Option`, `try` (wie `?` in Rust), `catch`, `raise`; kein `Result` im Shader.

**Blueprint v4:** Slots tragen Wert, Change Stamp und Status (`Ok`, `Error`, `Pending`); jeder Kernel läuft in `catch_unwind`; ein Fehler markiert Downstream, der Rest läuft weiter; langsame Nodes liefern den letzten Wert plus `Pending`; der verursachende Kernel wird bei Device Lost gesperrt.

**Korpus:** `19` schreibt `(try (play film) :else …)`, `(ok? live)` mit `debounce`, `(freeze-last (texture live))`, `(select (is-nan x) …)`, `Result` mit `match`, `(or-else (at …) …)`, `(port system errors)`. `37` schreibt `(ready? finale)`, `40` schreibt `(age maske)`. `:on-error` kommt nie vor. Befunde: N19.1 bis N19.8, N21.4, N31.8, N37.3, N40.4.

**Schon entschieden:** Eine Island ist eine reine Schrittfunktion; Zustand und Wirkungen gehören der Runtime (N1). Zwischen zwei Ticks überlebt nur der Wert der Zellen (E1). Geräte, Verbindungen, Dienste und Streams sind Deklarationen; Islands sprechen mit ihnen nur über Ports, und ein Wert-Port hat immer einen Wert (W5, E15). Ein Neuöffnen sieht für das Programm aus wie Ausfall und Wiederkehr (E18 Regel 3). `:else` heißt: was gilt, wenn nichts vorhanden ist (N11). Für Texturen gibt es `select` und `(finite x ersatz)` (E8). In-place ist eine Optimierung des Compilers (E1 Regel 3, E8).

**Konflikt X3:** In-place als Optimierung gegen Rückrollen auf den letzten guten Zustand.

**Von ND hierher gegeben** (`nd-abschluss.md`, Abschnitt 3): "Ein gescheiterter Tick schreibt und sendet nichts" (Befund N19.7; `abgleich.md` 2.8 mit dem Urteil "bleibt", statt `defprocess`-State alle Zellen; fehlte hier bis zur Prüfung am 01.12. abends, siehe Abschnitt 5); was als Ausfall einer Island zählt; ob ein Fehler in einem einzelnen Operator zählt; ob anhaltender Rückstand in der Bewährungszeit zählt; Fehler auf nur einem Replikat; die Island, die auch unter der bewährten Fassung ausfällt; der Fehler in einem Zweig, der erst später aktiv wird; der Mechanismus "Ausfall und Wiederkehr"; die noch ladende Datei; Bestand auf der GPU gegen Geräteverlust sichern; der Ersatz für Klang.

**Der Kern des Konflikts:** v0.2 hält pro Node einen letzten guten Wert. Das ist versteckter Zustand in jedem Node und verträgt sich nicht mit E1; auf der GPU gibt es ihn für Zwischenwerte gar nicht, weil deren Texturen in den Vorrat zurückgehen (E18 Regel 1).

## 2 Blöcke

1. Grundlage: Arten von Fehlern, was aussetzt, `try`, X3, die Grenze zu ND.
2. Wiederholung und Ausfall: Zähler, Zurücksetzen, Sperren; wann der Rückfall greift; Überlast; NaN; späte GPU-Fehler und Device Lost.
3. Was ein Fehler trägt, Meldungen, Debugging: der Inhalt eines Fehlers, Fehler als Events, Meldungen des Programms und der Runtime, was Sprache und Runtime für das Debugging zusagen, Status von Quellen als Werte (mit NG), `Result` und `Option` mit ihren Operatoren, N19.5, N21.4. Entwurf in Abschnitt 4.

## 3 Block 1: Grundlage

Entschieden am 02.12.2026 in der Fassung von Abschnitt 5.2b: NE2 und NE5 stehen dort neu, NE1, NE3 und NE4 gelten mit den Änderungen aus der Liste der Folgen. Der Text darunter ist der Stand vom 01.12. Durchgespielt an `19` (alle fünf Fälle), `01` mit zwei Ausgängen, `18`, `37`, `40` und `13` als Island.

**NE1 Drei Arten, drei Mittel.**
1. Daten können falsch sein oder fehlen (Text von außen, Zugriff in eine Liste, Suche): Das sind Werte, `Result` und `Option`. Der Compiler verlangt, dass sie behandelt werden.
2. Quellen können fehlen oder zu spät sein (Gerät, Datei, Netz, Dienst, etwas lädt noch): Das ist kein Fehler des Programms. Eine Quelle liefert immer einen Wert, nämlich den letzten, sonst ihren Ersatz (`:else` an der Deklaration oder am Lesen), sonst den neutralen ihres Typs (durchsichtiges Bild, Stille, keine Events). Daneben liefert sie ihren Status als Wert: `(ok? q)`, `(ready? q)`, `(age q)`. Die Liste gehört zu NG.
3. Das Programm scheitert zur Laufzeit (ein nativer Operator bricht ab, ein später GPU-Fehler, ein Operator, der ausdrücklich scheitern kann, wie `at!`): Das ist ein Fehler.

**NE2 Ein Fehler lässt aussetzen, was von ihm abhängt (ersetzt durch den Wortlaut in 5.2b, entschieden am 02.12.2026; der Text hier ist der Stand vom 01.12.).** Für diesen Tick gilt: Zellen, die vom gescheiterten Ausdruck abhängen, behalten ihren Wert; Wirkungen, die von ihm abhängen, bleiben aus; Ausgänge, die von ihm abhängen, zeigen ihren Ersatz (Bild: das letzte Bild nach `:fallback` der Ausgangsstufe; Klang: Stille nach einem Block Ausblenden). Alles andere in der Island läuft weiter. Aussetzen ist dieselbe Pause wie in einem inaktiven Zweig (E14): Die Zeit steht dort, und es gibt keinen Eintritt. Im nächsten Tick wird neu gerechnet. Was abhängt, steht beim Übersetzen fest; `check` kann es zeigen.

**NE3 Scheitern und Fangen (ergänzt am 01.12. nach der Frage zu Exceptions).** Exceptions mit Aufrufstapel gibt es nicht, weil es zur Laufzeit keinen Stapel gibt: Operatoren sind Instanzen im Graph. An ihre Stelle tritt:
1. Scheitern: `(raise text)` scheitert immer und passt an jede Stelle. Operatoren, die scheitern können, tragen ein Ausrufezeichen (`at!`, `last!` im Korpus); native Operatoren können scheitern, wenn sie es nicht ausschließen. Ob ein Operator scheitern kann, ist eine abgeleitete Eigenschaft wie "hat Zustand" (W3); `check` zeigt sie.
2. Ausbreiten: Ein Fehler läuft dorthin, wo der Wert gebraucht wird (NE2), also durch die umgebenden Ausdrücke nach außen wie eine Exception, aber nur bis zu dem, was den Wert braucht. Geschwister laufen weiter.
3. Fangen: `(catch e)` liefert `(Result T Fehler)`; "Fehler" ist ein eingebauter Record (Abschnitt 4). `(try e :else y)` ist die Umschreibung auf `catch` und `match`: Setzt `e` aus, gilt `y`. `catch` ist eine Kernform, die siebzehnte, weil sich Fangen nicht aus den anderen bauen lässt; in einem GPU-Körper steht es nicht.
4. Kein `finally`: Ein Ausdruck besitzt nichts, was aufzuräumen wäre. Ressourcen gehören dem Host (E18), und Zustand wird erst am Ende des Ticks geschrieben (NE4).
5. Gefangen wird, was beim Rechnen des Ticks scheitert. Späte GPU-Fehler kommen einen Tick später an und sind Sache von Block 2.
6. Für Quellen braucht es kein `try`: `(play film :else (testbild "Film fehlt"))` oder `(if (ok? film) (play film) …)`.
7. `try` wie `?` in Rust (v0.2) entfällt; `Result` wird mit `match`, `or-else` und `and-then` weitergereicht. `try` mit Zeitlimit in `21` ist etwas anderes und geht an NI.

**NE4 X3.** Zustand bleibt bis zum Ende des Ticks unangetastet. Auf der CPU immer: `prev` hält seinen Wert bis dahin (persistente Strukturen teilen, flache Sammlungen wechseln zwischen zwei Buffern). Auf der GPU für Bestand immer (doppelt gepuffert). Flüchtiger Zustand darf in place geschrieben werden, wenn der Compiler es wählt; `explain` zeigt es; nach einem späten GPU-Fehler beginnt er neu. Das ändert in E8 einen Satz: Auch `prev` mit nur einem Leser hält seinen Wert bis zum Ende des Ticks.

**NE5 Die Grenze zu ND (N17).** Im Sinn des Rückfalls fällt eine Island aus, wenn in ihr ein Fehler nach NE1 Punkt 3 ungefangen bleibt. Eine fehlende Quelle (Punkt 2) und ein gefangener Fehler (`try`) sind kein Ausfall. Wie oft in Folge, klärt Block 2.

**Was aus v0.2 wird.**

| v0.2 | hier |
| --- | --- |
| Status Error mit letztem gutem Wert pro Node (`:on-error :keep`) | Fehler; was abhängt, setzt aus. Einen letzten guten Wert gibt es dort, wo ohnehin Zustand ist: in Zellen, an Ports, in der Ausgangsstufe |
| Status Pending mit Platzhalter | Quelle, die noch nicht bereit ist: Ersatz und `(ready? q)` |
| Nachfolger rechnen mit dem gehaltenen Wert weiter | Nachfolger setzen aus, außer ein `try` gibt ihnen einen Ersatz |
| `:on-error :default`, `:propagate`, `:skip` | `try … :else`; pro Element `(for-each [x xs] (try (f x) :else y))` |
| "Ein Fehler hält nie den Frame an" | bleibt, genauer: Nur was abhängt, setzt aus; andere Ausgänge und Islands laufen weiter |
| `:in-place` nur ausdrücklich | NE4 |

**Durchgespielt.**
- `19` (1) Datei fehlt: `check` meldet es vor dem Start; verschwindet sie im Betrieb, liefert `(play film)` den Ersatz. (2) Kamera weg: `(texture live)` liefert das letzte Bild, `(ok? live)` wird falsch; `freeze-last` ist dafür nicht mehr nötig. (3) NaN: Mittel im Programm nach E8; der Rest in Block 2. (4) und (5): Werte.
- `01` mit zwei Ausgängen: Scheitert etwas, das nur zur Wand führt, setzt nur die Wand aus; Julias Display läuft weiter. Die Striche liegen in `world` und sind nicht betroffen.
- `18`: Bricht ein nativer Filter ab, setzt `mix` und damit der Klang-Ausgang aus. `voices` hängt nicht am Filter und zählt Noten weiter; kommt der Filter zurück, stimmen die Stimmen.
- `37`, `40`: `(ready? finale)` und `(age maske)` sind schon so geschrieben. `13` liest den Status anders, nämlich als Feld im Zustand des Geräts (`lamp.online` über `(state-of beamer)`; berichtigt am 01.12. abends, vorher stand hier fälschlich `(ok? beamer)`). Ob beides bleibt, gehört zu NG.

**Was im Korpus zu ändern wäre:** `19` Fall 1 (`try` um eine Quelle wird `:else` am Lesen) und Fall 2 (`freeze-last` entfällt dort).

## 4 Entwurf zu Block 3: Was ein Fehler trägt, Meldungen, Debugging

Entwurf nach der Frage vom 01.12. ("Was ist mit Exceptions und Logging, Debugging"), nicht entschieden. Ausgangslage: v0.2 nennt `catch`, `raise`, `try`, "Diagnosen erscheinen in Presence", "wiederholte Fehler sind eine Diagnose mit Zähler", Inspector, Live-Werte, `why`, Showbook mit Replay. Der Blueprint nennt `catch_unwind` pro Kernel, Debug-Ausgang für fusionierte Drähte, `observer`-Nodes, die MCP-Werkzeuge `inspect_pin`, `capture_viewport`, `why`, die Skills `debugging` und `reporting`, rerun für Tick-Logs, tracing und OpenTelemetry. Der Korpus schreibt `(port system errors)` mit `e.where` und `e.text`, `(emit (Info …))`, `(emit (Warn …))`, `(send (Warn …) -> pult)`, `hud`, `Test … :expect (fn [trace] …)` und Golden Images. In dieser Sitzung ist nichts davon gegen die neuen Entscheidungen geprüft worden.

**NE6 Was ein Fehler trägt.** Art (Abbruch eines nativen Operators, später GPU-Fehler, `raise`), Text, der Ausdruck (genannt nach NE9 Punkt 2) mit Island, Fassung und Tick, die Ursache, falls ein Fehler aus einem anderen folgt, und die Liste dessen, was seinetwegen aussetzt. Gleiche Fehler in Folge sind eine Meldung mit Zähler (v0.2).

**NE7 Drei Orte, nicht einer.**
1. Das Journal hält, was Zustand ändert (Eingaben, Swaps, Werte, Bedienung). Es ist kein Protokoll für Menschen.
2. Meldungen: Diagnosen der Runtime (Fehler, was aussetzt, NaN, Rückstand) und Nachrichten des Programms (`(emit (Info …))`, `(emit (Warn …))`; `emit` ist `send` an die eingebaute Deklaration `system`). Sie gehen an die Werkzeuge (Presence, auch aus der Ferne), auf Wunsch ans Pult, und werden pro Sitzung neben dem Journal aufbewahrt. Das Programm liest sie als Events über `(port system errors)` (N19.8); in einer `:exact`-Island kommen sie wie jede Eingabe von außen durchs Journal.
3. Telemetrie des Hosts (Frame-Zeiten, verlorene Frames, Latenz; tracing und OpenTelemetry im Blueprint). Sie gehört nicht zur Sprache.
Eine Meldung des Programms ist eine Wirkung nach außen: Textreihenfolge (K4), nie zweimal und nicht noch einmal im Replay (N19), im Probelauf aufgezeichnet und verglichen (B1 Regel 5). Sie trägt von selbst ihren Ausdruck (NE9 Punkt 2), Island, Tick und Fassung. Für Werte in jedem Tick ist sie das falsche Mittel; dafür gibt es das Ansehen nach NE8.

**NE8 Was Sprache und Runtime für das Debugging zusagen.** Einen Debugger mit Haltepunkten und Einzelschritt auf der Bühne gibt es nicht. Zugesagt wird:
1. Ansehen: Der Wert jedes Ausdrucks lässt sich live ansehen, ohne das Programm zu ändern (Live-Werte, `inspect_pin`, Textur-Vorschau; auf der GPU über einen Debug-Ausgang, also einige Bilder später). Dazu eine neunte Invariante im Sinn von N1: Beobachten ändert kein Ergebnis, weder Zustand noch Wirkungen. In `:exact`-Islands und überall auf der CPU gilt das auf das Bit. Auf der GPU übersetzt der Debug-Ausgang die Gruppe neu (v4 §6 C); dort darf sich höchstens ändern, was auch zwei Rechner unterscheidet, und wo es genau sein muss, rechnet das Werkzeug die Beobachtung in einem zweiten Lauf (NE9 Punkt 5). Vorgabe an NF: Ob eine Zelle weiterläuft, darf nicht davon abhängen, ob jemand ihren Wert braucht oder ansieht.
2. Festhalten: Die Runtime hält einen Tick fest: das Argument der Schrittfunktion (Zustand davor, Eingänge, Werte; N1), dazu Fassung und Rechner. Der Zustand davor ist ein Stand (N18). Auf Wunsch gilt es ab dem nächsten Tick und ist dann vollständig. Bei einem Fehler oder einer Bedingung, die ein Werkzeug setzt, geschieht es rückwirkend. Das geht, weil der Zustand bis zum Ende des Ticks unangetastet bleibt (NE4), mit zwei Lücken (berichtigt am 01.12.): Flüchtiger Zustand, den der Compiler in place schreibt, ist dann schon überschrieben; und was auf der GPU erst Ticks später bekannt wird (später GPU-Fehler, Bedingung über ein Raster), kommt für den Zustand davor zu spät. Die Meldung sagt, was fehlt. In `:develop` kann ein Werkzeug vorab bestellen, dass eine Island ihren Zustand so lange hält; das kostet Speicher.
3. Wiederholen: Ein festgehaltener Tick lässt sich überall noch einmal rechnen, weil eine Island eine reine Schrittfunktion ist (N1); auf der CPU genau, auf der GPU auf demselben Rechner annähernd. Er ist der Fehlerbericht (Skill `reporting`) und wird ein `Test`. Für die exakte Welt kommt das Replay bis zu jedem Tick dazu.
4. Anhalten und schrittweise rechnen: nur in einem Fork oder ohne Echtzeit, nie an einem Ausgang der Bühne. Entwurf in NE9.
5. Schon da und unverändert: `explain`, Plan und Bericht, `why`, `hud`, Zeiten pro Pass, `Test` mit Verlauf und Golden Image. Fehler und Messwerte nennen den Ausdruck nach NE9 Punkt 2; im Editor über das Handle (W1).

**NE9 Der Debugger (Entwurf nach dem Hinweis vom 01.12.: in einem Fork, ohne Echtzeit, auch auf der GPU, mit Ansehen von Werten; am selben Tag an `01`, `16`, `18`, `19` und einem Raster mit Rückkopplung durchgespielt und berichtigt).**
1. Grundlage. Es gilt schon: Ein Tick einer Island ist eine reine Funktion von Zustand, Eingängen und Werten (N1). Wirkungen sind Daten, die sie zurückgibt; ein Fork zeichnet sie auf, statt sie auszuführen (v0.2 Kap. 16, B1 Regel 5). Was von der Echtzeit abhängt (Werte von Geräten, Events, der Status einer Quelle, ein spät angekommenes `readback`), kommt als Eingang in den Tick. Also lässt sich ein Tick beliebig oft rechnen, solange sein Argument steht. Der Debugger hält vor jedem Tick, den er rechnet, einen Stand; dann schreibt die Runtime dort nichts in place (`kern.md` 4.1 Nummer 8).
2. Wie ein Ausdruck genannt wird: durch seinen Kontext (`kern.md` 4.1; dieselben Segmente wie in einer Stelle: Island, Bindung, Operator, Element-Schlüssel, Zweig, Schritt, N8) und seinen Knoten in der Fassung (im Editor das Handle, W1). Im Tick kommen der Durchlauf und auf der GPU Texel oder Element dazu. "Stelle" bleibt der Ort einer Zelle (N23). Einen Aufrufstapel gibt es nicht (NE3); der Kontext sagt, wo man ist.
3. Zwei Bewegungen.
   - Zwischen Ticks: einen Tick weiter, einen zurück, oder weiter, bis eine Bedingung gilt. Nur hier ändert sich Zustand. "Weiter" gilt für eine gewählte Island; die anderen rechnen, was bis dahin fällig ist (zwischen Islands wird nie im selben Tick gelesen, E15). Bei Klang im Sample-Takt ist ein Tick ein Sample; der Debugger geht wahlweise um einen Block und zeigt ihn als Verlauf. "Zurück" ist kein Sprung der Show-Zeit, es gibt kein `on-seek`: Danach steht genau der frühere Zustand. Exakte Islands erreichen ihn per Replay. Für die übrigen behält der Debugger zu den Ticks, die er rechnet, die Eingänge und nach Budget Stände; so weit reicht "zurück".
   - Im Tick: Dort ändert sich nichts, alle Werte stehen fest. Was wie ein Einzelschritt aussieht, ist ein Gang durch fertige Werte: weiter zur nächsten Bindung oder zum nächsten Ausdruck im selben Körper (Textreihenfolge, K4); hinein in die Instanz eines Operators, in ein Element eines `for-each` nach seinem Schlüssel, in einen Durchlauf von `fold` oder `iterate`, in den aktiven Zweig, in einen Delegate; hinaus. Rückwärts geht wie vorwärts. Der Gang folgt dem geschriebenen Text; eine Umschreibung zeigt er auf Wunsch aufgeklappt.
4. Was der Gang zeigt: den Wert jedes Ausdrucks; bei einer Zelle den Wert vorher und nachher; bei einem inaktiven Zweig "nicht aktiv" mit dem Wert der Bedingung, bei `every-when` "läuft nicht" und seit wann der Wert hält (E14); nach einem Fehler, was aussetzt und weshalb (NE2); am Ende die Wirkungen des Ticks mit ihren Kennungen (N19).
5. GPU. Jeder Ausdruck bedeutet ein fertiges Raster (E9 Regel 10), auch ein Teilausdruck im Körper eines `generate`. Der Debugger zeigt also zu jedem Ausdruck das Raster und zu jedem Durchlauf eines `iterate` eines. Ohne Echtzeit zählen weder die Bildzeit noch die Verzögerung eines Readback.
   - Regel: Der Lauf, der Zustand schreibt, ist der unveränderte. Was der Debugger zeigt, stammt aus einem zweiten Lauf desselben Ticks mit Debug-Ausgang (v4 §6 C), dessen Zustand verworfen wird. Weicht dessen Ausgang vom ersten Lauf ab, sagt es der Debugger.
   - Hinein in einen Texel oder in ein Element eines Pools: Der Debugger geht den Körper für genau diesen Texel durch. Die Werte rechnet der Referenz-Interpreter auf der CPU, den es als Orakel für `generate`, Lifting und Pools gibt (E12, Prüfung); daneben steht der Wert der GPU. Ein Unterschied zeigt einen Fehler in der Übersetzung oder die Grenze der Genauigkeit.
   - Bei `draw` geht der Gang durch die Delegates (`:vertex` für einen Eckpunkt, `:fragment` für einen Pixel mit den interpoliert ankommenden Feldern). Die Rasterung dazwischen ist undurchsichtig; ihre Referenz ist der nicht optimierte Pfad (E12). Ein nativer Operator in WGSL hat keine Referenz (N23.3) und zeigt Eingänge und Ausgang.
6. Werte ansehen, nach Typ: Zahl, Record und Enum als Text; Liste als Tabelle; Events eines Ports pro Tick; Raster als Bild mit Wert unter dem Zeiger, Statistik und Differenz zu einem zweiten Raster; Pool als Tabelle; jeder Wert mit Verlauf über die Ticks (dasselbe wie `trace` im `Test`). Weil sich jeder Wert eines Ticks beliebig oft herausführen lässt, kann man suchen und vergleichen: der erste Ausdruck mit NaN (`inspect_pin` zählt NaN und Inf); die Zellen, die sich in diesem Tick ändern; in der exakten Welt der letzte Tick, in dem sich eine Zelle geändert hat; was zwei Fassungen auf demselben Tick verschieden rechnen. Dieselben Abfragen gehen über MCP (Skill `debugging`).
7. Woher Zustand und Eingänge kommen.
   - Aus einem festgehaltenen Tick (NE8 Punkt 2). Dafür braucht es keinen Fork, nur eine Sitzung ohne Echtzeit, wie `Test` sie benutzt.
   - Aus einem Fork mit stehender Zeit (`:frozen`): ab jetzt, alle Islands in einem gemeinsamen Schnitt. Oder für eine Island, die der letzte Swap geändert hat, ab ihrem Stand von T (N18), mit der alten oder der neuen Fassung; die exakte Welt kommt per Replay ab T dazu, was sonst in die Island fließt, steht oder kommt aus einer Aufzeichnung. Das ist der Fall beim Live-Coding ("seit meinem letzten Swap stimmt es nicht") und derselbe Fork wie der Probelauf, nur mit stehender Zeit.
   - Für die exakte Welt aus Snapshot und Journal: per Replay an jeden Tick der Sitzung, auch nach der Show.
   - Vorwärts kommen die Eingänge stehend, aus einer Aufzeichnung (`:with` wie im `Test`), von Hand oder live (`:follow`). Geräte und Streams liest ein Fork dieselben wie die Show (N13); bei stehender Zeit liefern sie, was jetzt anliegt.
   - Was sich von einem vergangenen Tick zeigen lässt, folgt aus den Klassen (B1): bei exakten Islands jeder Tick; bei einer Island ohne eigenen Zustand, die nur aus exakten liest (`main` in `01`), jeder Zeitpunkt, im Rahmen der Genauigkeit der GPU; bei Islands mit eigenem, nicht exaktem Zustand nur ab einem Stand vorwärts; was von Geräten kommt, nur, wenn es festgehalten oder aufgezeichnet wurde.
8. Bedingung statt Haltepunkt. Eine Bedingung ist ein reiner Ausdruck über Werten (ein Wert ist NaN, eine Zelle ändert sich, ein Zweig wird aktiv, eine Wirkung entsteht, ein Fehler tritt auf). Sie gehört dem Werkzeug und nicht dem Programmtext, löst also keinen Swap aus. Im Fork hält sie in genau dem Tick an, in dem sie gilt. An der laufenden Show hält sie den Tick fest (NE8 Punkt 2), über Werten der GPU also verspätet.
9. Reparieren. Im Fork gilt der Swap mit allen Regeln. Den Text ändern, denselben Tick mit der neuen Fassung rechnen, vergleichen; passt es, wird der Fork angewendet (`apply`), und das ist das Einreichen des Swap an die Show. Der Debugger braucht dafür nichts Eigenes.
10. Grenzen.
   - Fehler in der Zeit (Rückstand, Latenz, welches Readback wann ankam) zeigt er nicht, denn ohne Echtzeit gibt es sie nicht. Dafür bleiben die Zeiten pro Pass und die Telemetrie (NE7). Was ein Tick wegen der Zeit gelesen hat, steht aber in seinen Eingängen.
   - Native Operatoren sind undurchsichtig. Ein Operator ohne Snapshot wird beim Wiederholen nicht noch einmal gerechnet und liefert im Fork seinen letzten Wert (N13).
   - Islands mit nicht exaktem Zustand haben keine Vergangenheit außer ihren Ständen. Offen: ob `:develop` Eingänge und Stände solcher Islands eine Weile mitschreibt (Kosten; mit NG).
   - Werte der GPU stimmen zwischen zwei Rechnern nicht auf das Bit. Ein festgehaltener Tick braucht einen Rechner, der seine Raster fassen kann.
   - Ein Fork auf einem Rechner der Show teilt sich dessen GPU. Invariante 4 schützt Zustand und Wirkungen, nicht die Bildzeit; Platz und Budget eines Forks gehören in Kapitel 15 der Spezifikation. Offen auch: wer in `:show` festhalten und einen Fork zum Debuggen öffnen darf.
11. Was in die Spezifikation gehört (Kapitel 22): Ein Tick ist wiederholbar, wenn sein Argument steht; jeder Ausdruck lässt sich nennen und sein Wert herausführen, bis zu Texel, Element und Durchlauf; Beobachten ändert kein Ergebnis (NE8 Punkt 1). Alles Übrige ist Sache der Werkzeuge. Vorgaben: an NI, dass Rechnen ohne Echtzeit eine Uhr von Hand kennt (Tick weiter, bis Bedingung) und wie Quellen sich dort verhalten (mit NG); an NM, dass `Test` einen Anfangszustand annehmen kann (einen Stand als Fixture), sonst wird aus einem festgehaltenen Tick kein Test. Zum Wort: "Schritt" ist vergeben (Schrittfunktion in N1; Schritt eines Ablaufs als Segment der Stelle, N8 und N9; "gröbere Schritte" in E14) und gehört in die Liste der doppelt belegten Wörter für die Schlussprüfung (N23). Der Debugger sagt "Tick weiter" und "im Tick weitergehen".
12. Vorschlag für Blueprint §15, zu entscheiden mit v5:

| Was | Phase |
| --- | --- |
| Festhalten und Wiederholen ohne Echtzeit; Werte herausführen (`inspect_pin`, Bild-Capture) | 1, mit den Ständen und dem Testläufer |
| Gang durch den Tick im Editor; Abfragen über MCP | 2 |
| Exakte Welt per Replay an jeden Tick | 3, mit dem Replay |
| Debugger am Fork der laufenden Show; Reparieren im Fork und anwenden | nach dem MVP, mit den Forks |

Der Mechanismus (ein Stand, in einer zweiten Instanz ohne Echtzeit weitergerechnet) ist derselbe wie beim kleinen Probelauf aus N24 Punkt 7. Beides sollte mit §15 zusammen entschieden werden.

**An die Werkzeuge (Kapitel 22 der Spezifikation, Blueprint §11 und §12):** die Anzeige dessen, was bei einem Fehler aussetzen würde (steht beim Übersetzen fest); ob `:develop` zusätzlich die laufende Sitzung selbst anhalten und Tick für Tick rechnen kann (nur vorwärts, Wirkungen werden ausgeführt; nach NE9 Punkt 12 nicht nötig); `inspect_pin` und die Zeiten pro Pass auf Ausdrücke nach NE9 Punkt 2 statt auf Node-IDs; das Format eines festgehaltenen Ticks (Werte der CPU und Raster) und sein Weg in einen Fehlerbericht.

## 5 Prüfung vom 01.12., abends, und Durchgang in fünf Schritten

Anlass: Johannes verlangt, das Ganze noch einmal genau durchzugehen und auf Denk- und Designfehler zu prüfen: Umgang mit Fehlern, live debuggen (Werte unter dem Zeiger), schrittweise debuggen und einen Fork Tick für Tick laufen lassen, Loggen; in mehreren Schritten, weil es sonst zu viel ist. Nichts in diesem Abschnitt ist entschieden.

**Durchgang.**

| Schritt | Frage | Punkte |
| --- | --- | --- |
| 1 | Was ist ein Fehler, und was setzt aus | NE1 bis NE5 |
| 2 | Wiederholung und Ausfall: wie oft, was dann, Rückfall, Überlast, NaN, späte GPU-Fehler, Device Lost, Ersatz für Klang | Block 2 |
| 3 | Live ansehen: Werte unter dem Zeiger, ohne das Programm zu stören | NE8 Punkt 1 |
| 4 | Schrittweise: festgehaltene Ticks, Fork Tick für Tick | NE8 Punkte 2 bis 4, NE9 |
| 5 | Loggen: was, wohin, wie lange | NE6, NE7 |

Stand 03.12.2026: Schritt 1 ist in der Wurzel entschieden (5.2b). Die übrigen Folgen für Schritt 1 hat Johannes am 02.12. bestätigt ("passt"; Ende von 5.2b). Schritt 1 ist damit abgeschlossen. Schritt 2 ist am 02.12. abgeschlossen (Abschnitt 6: 6.1, 6.1a, 6.1b und 6.2 bis 6.6 entschieden). Schritt 3 ist am 02.12. entschieden (Abschnitt 7). Schritt 4 ist am 03.12. abgeschlossen (8.1 und 8.2). Schritt 5 ist am 03.12. entschieden (Abschnitt 9). Damit ist NE abgeschlossen; die Zusammenfassung steht in Abschnitt 10.

### 5.1 Befunde zu Schritt 1 (Block 1)

- P1. NE2 widerspricht einer Vorgabe, ohne es zu sagen. ND gibt an NE: "Ein gescheiterter Tick schreibt und sendet nichts" (N19.7); `abgleich.md` 2.8 führt "State wird bei einem Fehler im Tick nicht committet" mit dem Urteil "bleibt", für alle Zellen. NE2 lässt dagegen nur aussetzen, was vom Fehler abhängt; alles andere schreibt und sendet. In der Ausgangslage fehlte die Vorgabe (Regel 2 des Vorgehens verletzt). Das ist die Wurzelfrage in 5.2.
- P2. "Aussetzen ist dieselbe Pause wie in einem inaktiven Zweig (E14)" stimmt für NE2 nicht. Ein Zweig hält einen ganzen Kontext an; NE2 hält einen Kegel an, der quer durch Kontexte läuft. Folgen, die NE2 nicht nennt: Zwei Zellen, die zusammengehören (Index und Puffer), laufen auseinander. Von zwei `send`, die zusammengehören, geht eines hinaus. Die Events eines Ticks sind für die Zellen im Kegel verbraucht und verloren (`18`: scheitert etwas im `fold` über die Noten, kann eine Note hängen bleiben).
- P3. NE1 kennt drei Arten. Die entschiedenen Regeln benutzen "Fehlerstatus" aber für zwei verschiedene Dinge. Ohne Ergebnis: Größen, die sich erst zur Laufzeit als ungleich erweisen (E9 Regel 5); erreichte Rekursionstiefe (`kern.md` 2 Nummer 6). Mit festgelegtem Ergebnis: doppelter Schlüssel, das erste Element bekommt den Zustand (E3); verpasste Frist bei `readback :delay k`, voriger Wert (E10); voller Pool, neue verfallen, und `(bounded liste n)`, schneidet ab (E11). Das zweite ist kein Fehler im Sinn von NE1 Punkt 3: Das Programm rechnet mit einem festgelegten Ergebnis weiter, die Runtime meldet es. Es fehlt als vierte Art (Warnung zur Laufzeit), und das Wort "Fehlerstatus" braucht an jeder dieser Stellen ein Urteil.
- P4. NE3: "weil es zur Laufzeit keinen Stapel gibt" ist falsch. Rekursive reine Operatoren auf der CPU sind erlaubt (`kern.md` 2 Nummer 6) und haben einen. Die Folgerung bleibt (keine Exceptions, die einen Stapel abwickeln), die Begründung ist: Ein Ausdruck besitzt nichts, was abzuwickeln wäre. Betrifft auch NE9 Punkt 2: Bei Rekursion gehört die Tiefe zur Nennung des Ausdrucks.
- P5. NE3 sagt nicht, ob in einem GPU-Körper etwas scheitern kann. Vorschlag: nein. Operatoren mit `!` und `raise` sind dort ein Übersetzungsfehler; Zugriffe außerhalb folgen der Randregel (`:edge`, E9 Regel 3). Auf der GPU bleiben damit nur NaN (Werte) und Fehler des Geräts (Schritt 2).
- P6. NE3 Punkt 7 schiebt N21.4 an NI, obwohl NE1 es beantwortet: Ein Zeitlimit ist erwartbar, also ein Wert (`Option`). `21` schreibt dann `match` oder `or-else` statt `try`; nur die Form des Wartens bleibt bei NI.
- P7. Die Durchspiel-Zeile zu `13` war falsch (oben berichtigt).
- P8. "Kann scheitern" hat zwei Quellen, die NE3 vermischt: was ein Operator laut seiner Beschreibung tut (`!`, `raise`; steht beim Übersetzen fest, `check` zeigt es) und der Defekt in nativem Code (kann überall auftreten, wird abgefangen und gleich behandelt, ist aber nicht vorhersehbar). "Diese Island kann nicht scheitern" heißt also nur: Sie enthält keine Stelle der ersten Art. Vorgabe an NJ: Ein nativer Operator sagt in seiner Beschreibung, ob er scheitern kann (wie `:pure`, `:deterministic`, `:snapshot` in `23`).
- P9. NE4 nennt den Sample-Takt nicht. Eine flache Zelle (Verzögerungsleitung) pro Sample zu kopieren ist zu teuer; dort muss die Sicherung pro Block gelten, mit Nachrechnen bis zum Sample davor, damit die Blockgröße das Ergebnis nicht ändert (E13). Vorgabe an den späteren Bau des Sample-Takts.
- P10. Nativer Zustand ohne Snapshot (`:state :opaque :snapshot false` in `23`) lässt sich nicht zurückhalten. Er ist von "schreibt nichts" ausgenommen; `check` nennt ihn.
- P11. An NM: Soll Rechnen nie scheitern, braucht die Ganzzahl-Division durch null ein festgelegtes Ergebnis (mit Warnung zur Laufzeit) oder eine Fassung mit `!`.
- P12. Für Schritt 2 vorgemerkt: Scheitert ein Tick einer `:exact`-Island aus einem Grund, der nicht aus Zustand, Eingängen, Werten und Fassung folgt (Defekt, Speicher), muss das im Journal stehen, sonst weicht das Replay ab (Invariante 3). Der Eintrag gehört zur Fassung und fällt beim Zurücknehmen eines Swap mit ihr.

### 5.2 Wurzelfrage zu Schritt 1: Was setzt aus, wenn ein Ausdruck scheitert und niemand ihn fängt

Stand 02.12., vormittags. Auf Wunsch von Johannes ("im Detail durchdenken, theoretisch durchspielen, wie gehen andere Sprachen und Programme damit um; extrem wichtig fürs Live-Coding") zum zweiten Mal geprüft. Die Empfehlung vom 01.12. abends (A) ist zurückgenommen. Empfohlen wird B in der genauen Fassung unten. Entschieden am 02.12.2026; es gilt der Wortlaut in 5.2b.

**Die beiden Antworten.**
- A. Der Tick der Island gilt ganz oder gar nicht. Keine Zelle ändert sich, keine Wirkung geht hinaus, die Ausgänge der Island zeigen ihr letztes Bild, Wert-Ports behalten ihren Wert; andere Islands laufen weiter. `try` zieht eine engere Grenze. So die Vorgabe aus ND und der Vorschlag in N19.7.
- B. Es setzt nur aus, was den Wert des gescheiterten Ausdrucks braucht; alles andere in der Island schreibt und sendet (NE2 vom 01.12. nachmittags, dort ungenau gefasst).
- Zur Einordnung: v0.2 und Blueprint v4 liegen nahe bei B (ein Fehler markiert stromabwärts, der Rest läuft weiter), rechnen stromabwärts aber mit dem letzten guten Wert weiter. Der letzte gute Wert pro Node ist versteckter Zustand und bleibt verworfen (Abschnitt 1).

**Der entscheidende Fall (am 01.12. abends übersehen).** Unter A ändert ein gescheiterter Tick nichts. Hängt der Fehler am eigenen Zustand der Island, wiederholt er sich darum in jedem Tick, und die Island steht, bis jemand eingreift. Unter B läuft weiter, was nicht am Fehler hängt, und der Fehler kann vorübergehen.

```
(let [schritt (+ (prev schritt 0) 1)
      farbe   (at! palette (mod schritt 5))   ; palette hat vier Einträge
      bild    (zeichne farbe)]
  (output main bild))
```

| Tick | A: ganzer Tick | B: nur was den Wert braucht |
| --- | --- | --- |
| 3 | `schritt` 3, Bild | `schritt` 3, Bild |
| 4 | `at!` scheitert, der Tick gilt nicht, `schritt` bleibt 3 | `at!` scheitert; `schritt` wird 4; `farbe` und `bild` haben keinen Wert, der Ausgang hält sein Bild |
| 5 | rechnet wieder `schritt` 4 und scheitert wieder | `schritt` 5, Index 0, Bild |
| danach | steht für immer | ein gehaltenes Bild alle fünf Ticks |

Das ist der gewöhnliche Fehler beim Live-Coding (um eins daneben). A macht daraus ein stehendes Bild, B ein Stolpern. Allgemein: Unter A kommt eine Island aus einem Fehler nur heraus, wenn sich ihre Eingänge ändern (Zeit, Ports, neue Events); unter B auch dadurch, dass ihr eigener übriger Zustand weiterläuft.

**Woher die Vorgabe kommt.** "Ein gescheiterter Tick schreibt und sendet nichts" stammt aus N19.7. Dort stehen zwei Fragen: was fließt, wenn ein Operator scheitert (letzter guter Wert, Standardwert oder nichts), und ob die `send` dieses Ticks dann schon hinaus sind. Die zweite Frage hat N1 erledigt: Wirkungen sind Daten, die die Schrittfunktion zurückgibt, und werden erst nach dem Tick ausgeführt. Auf die erste antwortet auch B: Es fließt nichts, weder ein letzter guter Wert noch ein Standardwert. Die Transaktion über den ganzen Tick war eine mögliche Antwort, nicht die einzige.

**Wie andere es machen** (nachgesehen am 02.12.; Quellen am Ende des Abschnitts).

| System | Verhalten | entspricht |
| --- | --- | --- |
| TidalCycles | Seit 1.6.0 bleibt bei einem Parse-Fehler das vorige Pattern; die Auswertung wird erzwungen, bevor das alte ersetzt wird | Prüfung vor dem Swap, Rückfall |
| LiveCodeLab | Ein Programm, das eine Zeit lang ohne Fehler lief, gilt als stabil; bei einem Laufzeitfehler kehrt die Umgebung zum letzten stabilen zurück | Bewährungszeit und Rückfall (N17) |
| Sonic Pi | Ein Laufzeitfehler beendet nur den Thread (`live_loop`), in dem er auftritt; die anderen laufen. Rat für Auftritte: immer mehr als einen Thread laufen lassen | A, mit kleiner Einheit |
| vvvv gamma | Der Node wird pink. Je nach "Pause on Error" hält der Patch an oder läuft weiter; eine Try-Region fängt. Angezeigt werden der werfende Node, die Aufrufkette und die nicht ausgeführten Nodes. 2021.4.12 musste die Weitergabe der Fehleranzeige nachgebessert werden, weil ein innerer Fehler alles rot färbte | B; Pause als Modus zum Debuggen |
| vvvv beta | "errors typically don't break the system"; der Node wird rot, der Patch läuft | B mit Ersatzwert |
| TouchDesigner | Fehlermarke am Operator, die an den umgebenden Komponenten nach oben sichtbar wird; Error DAT listet die Fehler | Anzeige; das Verhalten stromabwärts ist in der Dokumentation nicht beschrieben |
| Unity | Der Rest der Methode wird nicht ausgeführt; Unity protokolliert und macht mit dem nächsten Frame weiter | B-artig, Einheit Aufruf |
| Tabellenkalkulation | Ein Fehlerwert wandert über Bezüge in die abhängigen Zellen; IFERROR setzt einen Ersatz. Kritik: IFERROR verdeckt echte Fehler | B genau; Warnung für `try` |
| React | Ein ungefangener Fehler entfernt den ganzen Komponentenbaum; eine Error Boundary begrenzt auf den Teilbaum und zeigt Ersatz | A mit `try` als Grenze |
| Erlang/OTP | Der Prozess stürzt ab, der Supervisor startet ihn im Anfangszustand neu, begrenzt durch eine Neustart-Grenze. Mit demselben Zustand neu zu starten gilt als schlechte Idee, weil er zum Absturz geführt haben kann | A, mit Zurücksetzen; Schritt 2 |
| Max | Fehler gehen in die Konsole; das Objekt `error` macht sie zu Nachrichten für den Patch | `(port system errors)` |
| Quil (Clojure) | Middleware `pause-on-error` hält den Sketch an, wenn ein Handler wirft | Pause als Modus zum Debuggen |

**Was daraus folgt.**
1. Neuer Code, der nicht läuft, ersetzt den alten nicht (Tidal, LiveCodeLab). Das hat Fuga schon und stärker: Typprüfung, Probe-Draw, Rückfall in der Bewährungszeit (N17).
2. Für Fehler im laufenden Programm lässt keines der Systeme für den Live-Betrieb das ganze Programm stehen. Wo eine ganze Einheit ausfällt, ist die Einheit klein (Thread, Komponente, Prozess), und der Rat lautet, mehrere davon zu haben. Ganz anhalten ist ein Modus zum Debuggen (vvvv, Quil).
3. React ist das Gegenbeispiel für A: Ohne Grenze fällt alles, und in der Praxis setzt man deshalb Grenzen um jedes Teil.
4. Wo Fehler den Abhängigkeiten folgen, muss die Anzeige den Ursprung vom Betroffenen trennen (vvvv). Das gehört zu den Schritten 3 und 5.
5. Ersatzwerte verdecken Fehler (IFERROR, rote Nodes in vvvv beta). `try` bleibt deshalb ausdrücklich, und der Fehler wird trotzdem gemeldet.
6. Zustand, der den Fehler verursacht, heilt nicht durch Wiederholen (Erlang startet deshalb frisch). Das gehört zu Schritt 2.

**B, genau.**
1. Ein Ausdruck hat in einem Tick einen Wert oder keinen. Er hat keinen, wenn er scheitert oder wenn ihm ein Wert fehlt, den er braucht.
2. Ein Operator braucht alle seine Argumente. Fehlt eines, läuft seine Instanz in diesem Tick nicht, und ihre Zellen behalten ihren Wert. Das ist die Pause eines inaktiven Zweigs (E14): Die Zeit steht dort. Scheitert etwas im Körper eines Operators, gilt Regel 1 dort für jeden Ausdruck einzeln; der Aufruf hat einen Wert, wenn sein Ergebnis einen hat.
3. `if` und `match` brauchen ihre Bedingung. Fehlt sie, läuft in diesem Tick kein Zweig. Für `(entered?)` zählt ein solcher Tick nicht: Läuft danach derselbe Zweig weiter, gibt es keinen Eintritt (Ergänzung zu E7). Dasselbe gilt nach Regel 2.
4. Eine Zelle, deren neuer Wert fehlt, behält den alten. Eine Wirkung, der ein Wert fehlt, bleibt aus. Ein Ausgang ohne Wert zeigt sein letztes Bild (Ausgangsstufe, `:fallback`); den Klang klärt Schritt 2. Ein Wert-Port behält seinen Wert.
5. Sammlungen sind streng: Fehlt das Ergebnis des Körpers für ein Element, fehlt das Ergebnis des `for-each`; die Zellen der anderen Elemente laufen weiter. Fehlt ein Durchlauf eines `fold`, fehlt der `fold`.
6. `(catch e)` hat immer einen Wert; `(try e :else y)` ist `e` oder, wenn `e` keinen Wert hat, `y`.
7. Ein Name, dessen Wert fehlt und den in diesem Tick niemand braucht, stört nichts.
8. Alles andere läuft. Gemeldet wird der Fehler an seinem Ursprung, mit der Liste dessen, was seinetwegen ohne Wert blieb.

Fehlen ist damit eine vierte Art Lücke neben den dreien aus E14 und verhält sich wie Pause. Was fehlen kann, steht beim Übersetzen fest, soweit es aus der Beschreibung der Operatoren folgt (P8); `check` zeigt es.

**Der Preis von B und die Mittel dagegen.**
- Zwei Zellen, die zusammengehören (Index und Puffer), können auseinanderlaufen, wenn nur eine am Fehler hängt. Mittel: Sie sind eine Zelle, ein Record; dann gilt für sie alles oder nichts. Eine ganze Island kann so geschrieben werden (ein Zustand, ein Schritt); das ist A als Stil, wo man es will.
- Von zwei Wirkungen, die zusammengehören, kann eine hinausgehen. Mittel: Beide hängen an einem gemeinsamen Wert.
- Ein `fold` über Events, dessen Ergebnis fehlt, hat die Events dieses Ticks verbraucht (`18`: eine Note kann hängen). Mittel: `try` um den Schritt pro Event, dann fällt nur das eine Event aus; die Meldung nennt Port und Zahl. Offen an NG: ob das Lesen von Events von sich aus pro Event fängt.
- Was aussetzt, sieht man dem Text nicht an. Mittel: Der Graph zeigt es (stromabwärts), `check` listet es.
- "Ausfall einer Island" (N17) ist unter B kein Ja oder Nein mehr; Schritt 2.

**Durchgespielt.**

| Fall | A: ganzer Tick | B: nur was den Wert braucht |
| --- | --- | --- |
| Zähler und `at!` (oben) | steht für immer | stolpert jeden fünften Tick |
| `01`, Fehler in einem Effekt nur für die Wand | Beide Ausgänge halten ihr Bild, bis ein `try` oder eine eigene Island den Effekt abtrennt | Nur die Wand hält |
| `16`, Fehler im `fold` für das Saallicht (`saal`) in der Island `ablauf` | Die Island steht; die Kommandos vom Pult (`op`) warten, auch die für `betrieb` | `betrieb` läuft weiter; das Kommando für `saal` ist verloren |
| `18`, nativer Filter bricht für einen Block ab | Der Block gilt nicht; seine Noten kommen im nächsten wieder | Der Klang setzt aus, `voices` zählt weiter |
| `18`, Fehler im `fold` über die Noten | Die Noten kommen im nächsten Tick wieder; scheitert es am selben Event, für immer | Die Noten dieses Ticks fehlen in `held`; eine Note kann hängen |
| Zwei `send` gehören zusammen, eines hängt am Fehler | Keines geht hinaus | Eines geht hinaus |
| Zwei Zellen gehören zusammen (Index und Puffer) | Beide bleiben stehen | Eine läuft weiter |
| Anhaltender Fehler, Kommandos laufen auf | Sie stauen sich und kommen später auf einmal (zwei GO hintereinander) | Sie werden verarbeitet oder gehen einzeln verloren |

**Was sich ändert, wenn B entschieden wird.**
- NE2 wird in der Fassung "B, genau" neu geschrieben. Der Satz über die Pause stimmt dann für Regel 2 und 3.
- Die Vorgabe aus ND wird ausdrücklich ersetzt: "Ein gescheiterter Ausdruck schreibt und sendet nichts; was seinen Wert nicht braucht, schon." Vermerk in `nd-abschluss.md` Abschnitt 3, `korpus/stand.md` und `abgleich.md` 2.8 (dort wird aus "bleibt, alle Zellen": die Zellen, deren neuer Wert fehlt).
- NE3: `catch` bleibt Kernform, die siebzehnte; `try … :else` bleibt Umschreibung.
- NE4 bleibt: Eine Zelle behält ihren Wert, bis ihr neuer feststeht; an Arbeitswerten im Tick darf in place geändert werden (`33`). Dazu P9 und P10.
- NE5: Was als Ausfall zählt, klärt Schritt 2 neu.
- P3 bis P8 und P11 gelten unabhängig von A oder B.

**Für Schritt 2 vorgemerkt.**
- Zustand, der seinen eigenen Fehler verursacht (die Zelle hängt an sich selbst), bleibt auch unter B stehen. Dafür braucht es Zurücksetzen, von Hand oder nach Regel.
- Unter B stellt sich für `:develop` neu, ob ein Fehler im frischen Code den Swap zurücknimmt (N17; so LiveCodeLab) oder sichtbar stehen bleibt und im laufenden Programm behoben wird (so vvvv im Alltag).
- Ob ein Fehler als Ausfall zählt, wenn er nichts erreicht, was nach außen geht.

**Quellen.**
- vvvv gamma, Exception Handling: https://thegraybook.vvvv.org/reference/language/exception-handling.html ; Debugging: https://thegraybook.vvvv.org/reference/hde/debugging.html ; Changelog 2021.4: https://thegraybook.vvvv.org/changelog/2021.4.html ; "VL: One frame at a time": https://vvvv.org/blog/vl-one-frame-at-a-time ; Forum zu "Pause on error": https://forum.vvvv.org/t/ability-to-toggle-pause-on-error-on-the-fly/22103 ; vvvv beta, Debugging: https://beta.vvvv.org/using-vvvv/patching/debugging.html
- TouchDesigner, Troubleshooting: https://derivative.ca/UserGuide/Troubleshooting_in_TouchDesigner ; Error DAT: https://derivative.ca/UserGuide/Error_DAT
- Sonic Pi, Forum "Compilation error while doing a live set": https://in-thread.sonic-pi.net/t/compilation-error-while-doing-a-live-set/3941
- TidalCycles, Changelog 1.6.0: https://hackage-content-origin.haskell.org/package/tidal-1.6.1/candidate/changelog ; Stream.hs: https://hackage-content-origin.haskell.org/package/tidal-1.3.0/candidate/src/src/Sound/Tidal/Stream.hs
- LiveCodeLab, beschrieben in Ogborn u. a., "Estuary", ICLC 2017: https://iclc.toplap.org/2017/cameraReady/ICLC_2017_paper_78.pdf
- Unity: https://jacksondunstan.com/articles/5344 ; https://discussions.unity.com/t/getting-missingreferenceexception-the-variable-of-doesnt-exist-anymore-error-after-calling-set/673578.md
- React, Error Boundaries: https://legacy.reactjs.org/docs/error-boundaries.html
- Erlang/OTP, Supervisor Behaviour: https://www.erlang.org/docs/24/design_principles/sup_princ ; Mailingliste zum Neustart ohne alten Zustand: https://erlang.org/pipermail/erlang-questions/2010-September/053431.html
- Excel, IFERROR: https://support.microsoft.com/en-us/excel/functions/iferror-function ; Fehlerwerte über Bezüge: https://support.microsoft.com/en-US/excel/how-to-correct-a-value-error-in-the-if-function
- Max, Objekt `error`: https://docs.cycling74.com/reference/error/
- Quil, `pause-on-error`: https://cljdoc.org/d/quil/quil/4.3.1563/api/quil.middlewares.pause-on-error

### 5.2a Einstellbares Fehlerverhalten

Frage von Johannes am 02.12.: Was ist mit konfigurierbarem Fehlerverhalten, also mehreren Optionen; ergibt das Sinn für uns, für Patcher, die Fuga benutzen, und für das LLM über MCP? Entschieden am 02.12.2026 mit den Präzisierungen in 5.2b. Setzt B voraus (5.2).

**Grundsatz.** Einstellbar ist, was im Programmtext an der Stelle steht, die es betrifft, und was nur die Werkzeuge betrifft. Nicht einstellbar ist, was ein Programm bedeutet. Eine Einstellung außerhalb des Textes ändert nie, was ein Tick rechnet, und sie ist im Werkzeug sichtbar; genauer: Modus und Werkzeug ändern nie die Schrittfunktion. So hält es Fuga schon bei Quellen (`:on-late`, `:else`, `:reconnect` an der Deklaration), Ausgängen (`:fallback` an der Ausgangsstufe) und Zeit (`:on-overrun`, die Angabe für den Sprung).

**Vier Orte.**

| Ort | Was dort wählbar wäre | Urteil |
| --- | --- | --- |
| 1. Die Bedeutung: ein Schalter zwischen "ganzer Tick" und "nur was den Wert braucht", für das Projekt oder pro Island | zwei Regelwerke | nein |
| 2. Die Stelle im Programm | aussetzen (ohne Zutun); Ersatzwert `(try e :else y)`; letzter Wert `(try e :hold start)`; in Sammlungen das gescheiterte Element überspringen | ja, als Formen |
| 3. Die Island bei anhaltendem Fehler | zum Beispiel nur melden, Zustand zurücksetzen (nur fester und flüchtiger), Ersatz zeigen; Rückfall in der Bewährungszeit an oder aus | ja, wenige Optionen mit Vorgabe pro Modus; Schritt 2 |
| 4. Die Werkzeuge | bei Fehler anhalten (nur `:develop`), zum Fehler springen, wohin Meldungen gehen, wie streng `check` im jeweiligen Modus ist | ja, sichtbar; Schritte 4 und 5 |

Zu 1: Ein Schalter für die Bedeutung verdoppelt, was gelernt, getestet und zugesagt werden muss (jede Invariante aus N1 zweimal). Liegt er außerhalb des Textes, verhält sich derselbe Patch bei zwei Leuten verschieden, und das LLM kann das Verhalten nicht mehr aus dem Text ableiten. Liegt er an der Island, ist er lesbar, bringt aber nichts, was die Mittel aus 5.2 nicht leisten (ein Record als eine Zelle; ein gemeinsamer Wert für Wirkungen), und holt das Stehenbleiben aus A zurück. Der Wunsch "bei jedem Fehler frisch anfangen" (Erlang) ist eine Regel nach Ort 3, keine andere Bedeutung.

Zu 2: Das sind `:propagate`, `:default`, `:keep` und `:skip` aus v0.2, aber als Formen an der Stelle statt als Angabe am Node. Der Editor bietet sie am Node als Menü ("Bei Fehler") an und schreibt die Form; im Graph ist sie eine Region um den Node, wie die Try-Region in vvvv. Nicht am Operator: Ob gefangen wird, steht dort, wo aufgerufen wird. Sonst entstehen pro Operator eigene Stile (N19.1; vvvv gamma hat laut Forum Nodes mit Success-Ausgang, mit Default-Eingang und solche, die werfen).

**Einzelheiten zu `(try e :hold start)`.** Neu; Umschreibung auf `catch`, `match` und `prev`. Der Wert ist `e`, sonst der letzte Wert, den `e` hatte, anfangs `start`. Das ist eine Zelle mit Klasse nach B1; ihre Stelle wird am umgeschriebenen Baum gebildet wie bei einer Operator-Instanz mit Zustand, mit Nummer, wo nötig (berichtigt am 02.12.: Die Warnung W04 gilt hier nicht, die Form darf ohne eigene Bindung stehen); auf der GPU ist es ein Raster im Bestand, `explain` zeigt es. Damit gibt es den "letzten guten Wert" aus v0.2 wieder, aber nur dort, wo ihn jemand hinschreibt, also als sichtbaren Zustand (Abschnitt 1, Kern des Konflikts). Wort offen: `:keep` ist vergeben (N7), `hold` passt zu `hold-when` (E14). Im Korpus bisher nur `freeze-last` in `19`. Vorsicht an Wirkungen: Ein gehaltener Wert an einem `send` für Events wiederholt das Event; dafür ein Lint. Vorsicht bei Klang: Ein gehaltenes Klang-Signal wiederholt den letzten Block oder hält das letzte Sample; ebenfalls ein Lint, der Ersatz für Klang ist Stille (Schritt 2). Zur Wahl zwischen beiden: Bei einem Fehler, der kommt und geht, flackert `:else` (ein Bild Ersatz, dann wieder das echte), `:hold` nicht; wer nach einer Weile vom gehaltenen Bild auf einen Ersatz wechseln will, rechnet die Dauer aus `(catch e)` mit `debounce` (wie N19.3). Das Überspringen eines Elements braucht eine Kurzform (an NM).

**Für wen.**

| | Schalter für die Bedeutung | Wahl an der Stelle | Regel an der Island | Einstellung der Werkzeuge |
| --- | --- | --- | --- | --- |
| Wir (Show) | kein Nutzen, doppelte Tests | ja: pro Ebene entscheiden, was das Publikum sieht (Ebene fällt weg, Ebene friert ein, Ausgang hält) | ja: Probe laut, Show leise und selbstheilend | ja |
| Patcher | derselbe Patch verhält sich je nach Einstellung anders | ja: kennen es als Try-Region; Menü am Node, Vorgabe "aussetzen" reicht meist | Vorgaben reichen meist | ja: erwarten "Pause on Error"; muss sichtbar sein |
| LLM über MCP | kann Verhalten nicht aus dem Text ableiten | ja: schreibt die Form; braucht von `check` die Stellen | liest sie als Angabe | unberührt; bekommt den festgehaltenen Tick |

**`check` dazu (auch als Daten über MCP).**
1. Eine Stelle kann laut Beschreibung scheitern und ist nicht gefangen: Hinweis mit der Liste dessen, was dann ohne Wert bleibt; im Preflight für `:show` eine Warnung, wenn ein Ausgang der Bühne dabei ist.
2. Ein `try` um etwas, das laut Beschreibung nicht scheitern kann: Hinweis ("fängt nur Defekte").
3. Ein Ersatzwert, der in einer `:exact`-Island in eine Zelle geht: Hinweis ("erfindet einen Wert in der Logik").
4. Ein gefangener Fehler wird gezählt und im Editor an der Form gezeigt; ob und wie er gemeldet wird, klärt Schritt 5.

**Vergleich.**
- n8n: An jedem Node steht "On Error" mit drei Werten (Workflow stoppen, weiterlaufen, über einen Fehlerausgang weiterlaufen), dazu "Retry on Fail" und ein Fehler-Workflow für alles Ungefangene. Gemeldete Fehler zeigen, dass sich die Einstellungen gegenseitig aushebeln (Wiederholen wirkt nicht, sobald "Continue" gewählt ist). Lehre: wenige Optionen, die sich nicht überschneiden.
- LabVIEW: Das Anhalten mit Fehlerdialog ("automatic error handling") ist eine Eigenschaft der Entwicklungsumgebung, pro VI abschaltbar, in der Run-Time Engine nicht vorhanden. Im Datenfluss selbst laufen Fehler mit den Daten durch die Kette, und ein Node, der einen Fehler hereinbekommt, arbeitet nicht (wie B).
- vvvv gamma: "Pause on Error" ist eine Einstellung des Werkzeugs; im Forum berichtet ein Anwender, wie lange er unerwarteten Pausen nachging, bis ihm die eigene Einstellung einfiel. Lehre: Einstellungen der Werkzeuge müssen sichtbar sein.
- Erlang/OTP: Die Reaktion auf wiederholtes Scheitern steht am Supervisor (Strategie, Zahl der Neustarts, Zeitraum). Das ist Ort 3.
- LLM: Aus der Praxis kommt die Klage, dass Modelle gern einen Ersatzwert zurückgeben und den Fehler damit stumm schalten; eine Studie zu ChatGPT fand in 81 von 92 Aufgaben unvollständige Fehlerbehandlung. Lehre: Das LLM wählt Fehlerverhalten unzuverlässig in beide Richtungen; es braucht die Auskunft von `check`, wo etwas scheitern kann und wo ein `try` nichts fängt.

**Quellen.**
- n8n: https://community.n8n.io/t/catch-errors-in-workflow/225059 ; https://github.com/n8n-io/n8n/issues/9236 ; https://docs.n8n.io/build/flow-logic/handle-errors-gracefully.md
- LabVIEW, Handling Errors: https://www.ni.com/docs/en-US/bundle/labview/page/handling-errors.html
- vvvv: https://forum.vvvv.org/t/reminder-that-pause-on-error-is-enabled-on-runtime-exceptions/20932 ; https://forum.vvvv.org/t/softer-errors-for-system-xml-nodes/18227
- Erlang/OTP: https://www.erlang.org/doc/system/sup_princ.md
- LLM: https://www.lesswrong.com/posts/TsDcAZJB9sdj57KCo/beware-llms-pathological-guardrailing ; https://arxiv.org/pdf/2309.15606

### 5.2b Entscheidung zu Schritt 1 (02.12.2026)

Johannes: "noch ein letztes Mal zur Sicherheit gründlich prüfen und durchdenken, mögliche Workflows durchspielen ... aber denke ansonsten sollte das so passen". Geprüft an zwölf Abläufen (unten) und gegen `kern.md`, E7, E13, E14, N1, N8, N11, N13, N17 und N19. Die Wurzel hält. Dazugekommen sind die Präzisierungen weiter unten; sie sind Johannes ausdrücklich genannt.

**Was gilt (ersetzt NE2).** Wenn ein Ausdruck scheitert und niemand ihn fängt, setzt aus, was seinen Wert braucht; alles andere läuft.
1. Ein Ausdruck hat in einem Tick einen Wert oder keinen. Er hat keinen, wenn er scheitert oder wenn ihm ein Wert fehlt, den er braucht.
2. Ein Operator braucht alle seine Argumente (`kern.md` 1.1: Die Argumente eines Operators werden immer berechnet). Fehlt eines, läuft seine Instanz in diesem Tick nicht, und ihre Zellen behalten ihren Wert: Pause wie in einem inaktiven Zweig (E14), die Zeit steht dort. Scheitert etwas im Körper eines Operators, gilt Regel 1 dort für jeden Ausdruck einzeln; der Aufruf hat einen Wert, wenn sein Ergebnis einen hat.
3. Eine Form braucht ihre Bedingung: `if`, `match`, `every-when`, `reset-when`. Fehlt sie, hat die Form in diesem Tick keinen Wert; kein Zweig und kein Körper läuft, und nichts wird zurückgesetzt. Wer es anders will, schreibt es hin: `(reset-when (try c :else false) k)`.
4. `for-each` braucht seine Sammlung. Fehlt sie, läuft kein Element, und alle Elemente bleiben bestehen: Das ist Pause, nicht das Ende der Instanz (E14 meint mit dem fehlenden Schlüssel eine vorhandene Sammlung ohne ihn). Fehlt das Ergebnis des Körpers für ein Element, fehlt das Ergebnis des `for-each`; die Zellen der anderen Elemente laufen weiter. Fehlt ein Durchlauf eines `fold`, fehlt der `fold`.
5. Für `(entered?)` zählt ein Tick nicht, in dem ein Zweig oder ein Element nur deshalb nicht lief, weil ein Wert fehlte: Läuft danach dasselbe weiter, gibt es keinen Eintritt (Ergänzung zu E7).
6. Eine Zelle, deren neuer Wert fehlt, behält den alten. Eine Wirkung, der ein Wert fehlt, bleibt aus. Ein Ausgang ohne Wert zeigt sein letztes Bild; wie lange, sagt die Ausgangsstufe (`:fallback`, Schritt 2). Ein Wert-Port behält seinen Wert, ein Event-Port sendet nichts.
7. Nur `catch` und `try` fangen. `(catch e)` hat immer einen Wert, ein `(Result T Fehler)`; `catch` ist eine Kernform, die siebzehnte, weil nur eine Form bestimmen kann, ob etwas läuft (`kern.md` 1.1). `(try e :else y)` ist die Umschreibung auf `catch` und `match`: `e` oder, wenn `e` keinen Wert hat, `y`; `y` wird nur dann gerechnet und ist ein Zweig. `:else` an einem Aggregat, an einer Quelle oder an einem Feld und `or-else` fangen nichts: Sie gelten für leere und fehlende Daten (N11), nicht für Fehler.
8. Ein Name, dessen Wert fehlt und den in diesem Tick niemand braucht, stört nichts. Das Verhalten hängt damit nicht davon ab, ob Unbenutztes gerechnet wird.
9. Ungefangen heißt ein Fehler, wenn seinetwegen in diesem Tick eine Zelle, eine Wirkung, ein Ausgang oder ein Port ohne Wert bleibt. Gemeldet wird er an seinem Ursprung, mit der Liste dessen. Bleibt nichts ohne Wert, ist er gefangen oder folgenlos.
10. Fehlt beim ersten Mal der Startwert eines `prev`, hat es in diesem Tick keinen Wert.

Fehlen ist eine vierte Art Lücke neben den dreien aus E14 und verhält sich wie Pause.

**Einstellbar ist** (5.2a): nichts an dieser Bedeutung; an der Stelle drei Wahlen als Formen (aussetzen ohne Zutun, `(try e :else y)`, `(try e :hold start)` mit offenem Wort); an der Island Regeln für den anhaltenden Fehler mit Vorgabe pro Modus (Schritt 2); an den Werkzeugen sichtbare Einstellungen (Schritte 4 und 5).

**Geprüfte Abläufe.**
1. Live-Coding im Text: Tippfehler (alte Fassung läuft); Fehler sofort nach dem Swap (N17); Fehler, der kommt und geht (das Programm stolpert, der Ursprung ist markiert, ein `try` darum ist ein Swap ohne Verlust von Zustand, siehe Präzisierung 5).
2. Patchen im Graph: roter Node am Ursprung, stromabwärts "ohne Wert", Menü "Bei Fehler" schreibt die Form als Region; derselbe Patch verhält sich bei jedem gleich.
3. LLM über MCP: `check` nennt die Stelle und was ohne Wert bliebe; das LLM setzt `try` oder fragt; in `:show` arbeitet es im Fork.
4. Show, später Fehler in einem Effekt nur für die Wand (`01`): die Wand hält, Julias Ausgang läuft; Meldung am Pult; was die Wand nach längerer Zeit zeigt, ist Sache der Ausgangsstufe (Schritt 2).
5. Probe: der Tick wird festgehalten, offline geöffnet, behoben; für den Test daraus fehlt `Test` der Anfangszustand (an NM, Schritt 4).
6. Installation ohne Aufsicht: Betroffenes hält, der Rest läuft; Zurücksetzen nach Regel (Schritt 2).
7. Cluster: In `:exact`-Islands scheitern alle Kopien gleich; ein Defekt auf einem Rechner ist P12 und Sache von Schritt 2; bei `:visual` hält nur der betroffene Rechner.
8. Julias Weg (`01`): `world` enthält keine Stelle, die laut Beschreibung scheitern kann; scheitert `main`, gehen keine Striche verloren, weil sie in `world` liegen. Mit `(output julia (over (try canvas :hold leer) (pen-overlay huion)))` bleibt der Stift auch dann sichtbar, wenn `canvas` scheitert.
9. Klang (`18`): `try` pro Stimme lässt nur die eine verstummen; `:hold` taugt für Klang nicht (Präzisierung 7).
10. Hot-Swap: `(try e :hold start)` hinzufügen legt eine Zelle an, entfernen legt sie in die Stände; ein gefangener Fehler in der Bewährungszeit ist kein Ausfall.
11. Festgehaltener Tick und Debugger: der Tick lässt sich mit demselben Fehlen wiederholen; der Gang zeigt je Ausdruck, weshalb er keinen Wert hat.
12. Replay: In `:exact`-Islands fehlt beim Nachspielen dasselbe wie in der Sitzung, solange der Fehler aus Zustand, Eingängen, Werten und Fassung folgt (sonst P12).

**Präzisierungen aus der Prüfung.**
1. Regel 4, erster Teil: Eine fehlende Sammlung beendet keine Element-Instanzen. Ohne den Satz hätte ein Fehler von einem Tick den Zustand aller Elemente gelöscht.
2. Regel 3 nennt auch `every-when` und `reset-when` (alle Formen aus `kern.md` 1.1, die bestimmen, ob etwas läuft).
3. Regel 7, letzter Satz: Nur `catch` und `try` fangen; `:else` an anderer Stelle nicht.
4. Regel 9: "ungefangen" ist bestimmt über das, was ohne Wert bleibt. Das ist die Grundlage für NE5 und für Schritt 2.
5. Ergänzung zu N8 (ND ist abgeschlossen, deshalb ausdrücklich): `catch` ist kein Segment der Stelle, wie `reset-when`. Ein `try` um einen Ausdruck zu legen oder zu entfernen ändert damit keine Stelle der Zellen darin. In den Testkorpus aus Fassungspaaren gehören Paare mit und ohne `try`. Die Zelle von `:hold` wird wie eine Operator-Instanz mit Zustand geführt (5.2a berichtigt).
6. Vorgabe an NF: Ein gescheiterter Ausdruck wird im nächsten Tick neu gerechnet, auch wenn sich seine Eingänge nicht geändert haben (sonst bliebe ein Defekt für immer stehen). Offen an NF: ob ein Parameter als "darf fehlen" gekennzeichnet werden kann; bis dahin nimmt ein eigener Operator Fehlendes nur über einen Delegate an (`(soft (fn [] ebene))`).
7. `:hold` an einem Klang-Signal und an einem `send` für Events: Lints (5.2a). `:else` flackert bei einem Fehler, der kommt und geht, `:hold` nicht.
8. Grenze, ausdrücklich: Liegt der Fehler auf dem Weg zu einem Ausgang, hält der Ausgang, solange der Fehler dauert, wie unter A. Der Gewinn liegt im Zustand und in allem, was nicht am Fehler hängt. Dagegen stehen `try` und der Hinweis von `check` im Preflight.
9. Vorgabe an NI: Scheitert die Aktion eines Schritts in einem Ablauf, bleibt sie aus, und der Ablauf geht weiter, außer seine Bedingung hängt selbst am Fehler (folgt aus Regel 6).
10. Vorgabe an NM: `hud` und andere Anzeigen auf dem Weg zum Ausgang sollten ihren Inhalt fangen (als Umschreibung), sonst hält ein Fehler im Anzeigetext das Bild an.
11. `kern.md`: 17 statt 16 Kernformen; der Satz in 1.1 und die "drei Arten Lücke" bekommen einen Nachtrag.
12. Der Grundsatz in 5.2a heißt genauer: Modus und Werkzeug ändern nie die Schrittfunktion.

**NE5 neu.** Im Sinn des Rückfalls (N17) zählt ein ungefangener Fehler nach Regel 9. Eine Quelle ohne Wert und ein gefangener Fehler zählen nicht. Wie oft und in welchem Modus, klärt Schritt 2.

**Vermerke in anderen Dateien (am 02.12. eingetragen).** `nd-abschluss.md`, Nachträge: die Vorgabe "Ein gescheiterter Tick schreibt und sendet nichts" ist ersetzt; Ergänzung zu N8. `abgleich.md` 2.8: drei Zeilen. `korpus/stand.md`: Stand und Vorgabe. `kern.md` 1.1, 7 Nummer 10 und 10.3.

**Die übrigen Folgen für Schritt 1 (bestätigt am 02.12.2026, "passt").**
1. NE1 mit vier Arten: Daten sind Werte (`Result`, `Option`); eine Quelle liefert immer einen Wert und daneben ihren Status; scheitert das Programm, ist es ein Fehler (Regeln oben); ist eine Grenze erreicht und das Ergebnis festgelegt, ist es eine Warnung zur Laufzeit, und das Programm rechnet weiter. Das Wort "Fehlerstatus" in den entschiedenen Regeln heißt damit Fehler bei E9 Regel 5 (Größen) und bei der Rekursionstiefe, Warnung bei E3 (doppelter Schlüssel), E10 (verpasste Frist) und E11 (voller Pool, `bounded`).
2. Scheitern (NE3): `(raise text)`; Operatoren, die laut Beschreibung scheitern können, tragen `!`; das ist eine abgeleitete Eigenschaft wie "hat Zustand", `check` zeigt sie; native Operatoren sagen es in ihrer Beschreibung (an NJ); ein Defekt in nativem Code kann überall auftreten und wird gleich behandelt. Kein `finally`. Begründung berichtigt (P4).
3. In einem GPU-Körper kann nichts scheitern: `!` und `raise` sind dort ein Übersetzungsfehler, Zugriffe außerhalb folgen `:edge` (P5). Der Sample-Takt wird mit seinem Bau entschieden (P9).
4. Ein Zeitlimit ist ein Wert (`Option`); `21` schreibt `match` oder `or-else`; die Form des Wartens bleibt NI (N21.4, P6).
5. In-place (NE4, X3): Eine Zelle behält ihren Wert, bis ihr neuer feststeht. Auf der CPU immer; Bestand auf der GPU doppelt gepuffert; flüchtiger Zustand auf der GPU darf in place geschrieben werden und beginnt nach einem späten GPU-Fehler neu. An Arbeitswerten im Tick bleibt in place erlaubt (`33`). Ausgenommen ist nativer Zustand ohne Snapshot (P10). In E8 ändert sich ein Satz: Auch `prev` mit nur einem Leser hält seinen Wert bis zum Ende des Ticks.
6. Korpus: `19` Fall 1 (`:else` am Lesen statt `try` um die Quelle) und Fall 2 (`freeze-last` entfällt), `21` (Zeitlimit).
7. An NM: Ganzzahl-Division durch null (P11); eine Kurzform, um ein gescheitertes Element zu überspringen. An NG: ob das Lesen von Events von sich aus pro Event fängt.

### 5.3 Für die Schritte 3 bis 5 vorgemerkt

- Schritt 3: welche Instanz der Zeiger meint, wenn ein Ausdruck viele Instanzen hat; was unter dem Zeiger sofort da ist und was erst einen Debug-Ausgang braucht (die Gruppe wird neu übersetzt); Werte, die sich mit jedem Bild ändern; Events; Ansehen in `:show` auf Rechnern der Bühne; die Vorgabe an NF.
- Schritt 4: NE9 Punkt 2 (Rekursion, P4); der Fork ab dem Stand von T hat nur für die geänderte Island einen echten Stand; nativer Zustand ohne Snapshot; was der Debugger unter A oder B bei einem Fehler zeigt.
- Schritt 5: was ohne Zutun geloggt wird; Stufen; Mengenbegrenzung; wie lange es bleibt; der Bericht nach Probe und Show (Blueprint §16); Fehler als Events in derselben Island, die gescheitert ist.
- Aus Schritt 2 dazugekommen (02.12.). An Schritt 3: Beobachten und Vorschau geben bei Überlast zuerst nach (6.6) und dürfen selbst nicht ruckeln lassen (6.1a). An Schritt 4: Abdeckung (welche Zweige, Cues und Regionen in der Probe gelaufen sind) und Durchlauf im Fork (Cue-Liste ohne Echtzeit; die aufgezeichnete Probe gegen die heutige Fassung) aus 6.2; die Herkunft eines NaN finden (6.5); Kosten je Cue aus dem Durchlauf und der Hänger im Probelauf (6.6); der Probelauf im MVP (N24 Punkt 7, Entscheidung von Johannes). An Schritt 5: eine Ursache, eine Meldung (N19.8); die Zähler nicht angenommener Werte (6.5); die Anzeige von Last und Speicher, "seit Swap N", und der volle Datenträger (6.6).

## 6 Schritt 2: Wiederholung und Ausfall

Begonnen am 02.12.2026, nachdem Schritt 1 abgeschlossen ist. Nichts in diesem Abschnitt ist entschieden, bis es dasteht.

**Was hierher gehört** (aus `nd-abschluss.md` Abschnitt 3, v0.2 Kapitel Fehlermodell, Blueprint v4 §3 und §6, E13, Abschnitt 5.2b):

| Nr. | Frage |
| --- | --- |
| 6.1 | Wann nimmt ein Fehler einen Swap zurück, und in welchem Modus |
| 6.2 | Was tut die Runtime bei anhaltendem Fehler in bewährtem Code; Zurücksetzen |
| 6.3 | Was sieht und hört das Publikum: Ausgang ohne Wert, Ersatz für Klang |
| 6.4 | Was nicht vom Programm kommt: Defekte in nativem Code, späte GPU-Fehler, Verlust des GPU-Geräts, Fehler auf nur einer Kopie, P12 |
| 6.5 | NaN |
| 6.6 | Überlast und Zeitgrenze |

### 6.1 Wann nimmt ein Fehler einen Swap zurück (entschieden am 02.12.2026, mit 6.1a und 6.1b)

**Ausgangslage.** N17 (entschieden): Der Host nimmt einen Swap zurück, wenn in der Bewährungszeit eine Island ausfällt, in jedem Modus; die Bewährungszeit ist in `:develop` kurz (Größenordnung eine Sekunde), in `:show` länger. Was als Ausfall zählt, zieht NE. Offen aus ND: ob ein Fehler in einem einzelnen Operator zählt, ob anhaltender Rückstand zählt, der Fehler auf nur einer Kopie. Seit 5.2b gibt es keinen Ausfall einer ganzen Island mehr; es gibt ungefangene Fehler (Regel 9). Vergleich (5.2): LiveCodeLab nimmt zurück; in vvvv bleibt der Fehler stehen und wird im laufenden Patch behoben.

**Vorschlag.**
1. Drei Gründe nehmen einen Swap in seiner Bewährungszeit zurück: (a) ein neuer ungefangener Fehler; (b) ein Absturz des Hosts oder der Verlust des GPU-Geräts; (c) ein Hänger, also ein Tick oder ein Bild über einer harten Zeitgrenze (6.6). In `:develop` wird bei (b) und (c) zuerst der Verursacher gesperrt, wenn er sich benennen lässt; dann läuft die Fassung weiter, mit ihm als Baustelle (6.1b, G4).
2. "Neu" heißt: Der Ursprung ist in dieser Sitzung unter der bewährten Fassung nicht schon gescheitert. Ein Fehler, den es vor dem Swap schon gab, nimmt den Swap nicht zurück.
3. (a) gilt beim ersten Mal, ohne Zählung.
4. (b) und (c) gelten in jedem Modus. (a) gilt in `:rehearsal`, `:show` und `:installation`. In `:develop` ist (a) abgeschaltet: Der Fehler bleibt stehen, markiert am Ursprung, und wird im laufenden Programm behoben. Das ist eine sichtbare Einstellung der Sitzung und lässt sich am einzelnen Swap überschreiben (ein LLM oder ein Auftritt im Entwicklungsmodus stellt "zurücknehmen" ein). In `:show` schaltet (a) nur ab, wer dort ändern darf. (Zu (c) in `:develop` siehe 6.1a, F7.)
5. Bewährt ist eine Fassung, die ihre Bewährungszeit übersteht, ohne zurückgenommen zu werden (so steht es schon in N23). In `:develop` wird damit auch eine Fassung bewährt, die stolpert oder Baustellen hat (6.1a); ein Absturz fällt auf die letzte zurück, die eine Bewährungszeit ohne Absturz und ohne Hänger gelaufen ist. Berichtigt am 02.12. beim zweiten Durchgang zu 6.1a: Vorher stand hier "ohne neuen ungefangenen Fehler". Beim Patchen mit einem Fehler, der stehen bleibt, wäre dann nie mehr eine Fassung bewährt worden; der Stand von T bliebe liegen (N18), und ein Absturz fiele um Stunden zurück.

| In der Bewährungszeit | nimmt zurück |
| --- | --- |
| neuer ungefangener Fehler | ja, beim ersten Mal (in `:develop` nur auf Wunsch) |
| gefangener Fehler (`try`, `catch`) | nein |
| Fehler, den es vor dem Swap schon gab | nein |
| Quelle ohne Wert, Gerät weg, Datei lädt noch | nein (N17) |
| Warnung zur Laufzeit | nein |
| Absturz des Hosts, Verlust des GPU-Geräts | ja, in jedem Modus |
| Hänger | ja, in jedem Modus |
| gewöhnlicher Rückstand | nein; Meldung (6.6) |
| Fehler auf nur einer Kopie einer `:exact`-Island | nein; die Kopie wird geheilt (N17, Einzelheiten NL) |

**Nachtrag vom 02.12. aus der letzten Prüfung zu 6.4 (dort L8; Johannes ausdrücklich genannt).** Ein neuer ungefangener Fehler oder Defekt nimmt den Swap nur zurück, wenn der Swap die Island des Ursprungs berührt hat: Er hat sie geändert (E19 Regel 5), oder sie liest, direkt oder über andere, Werte von einer geänderten. Der Verlust des GPU-Geräts nimmt nur zurück, wenn der Swap eine Island berührt hat, die auf der GPU rechnet. Absturz des Hosts und Hänger nehmen weiter immer zurück.

**Was das an Entschiedenem ändert (ausdrücklich).** N17 Punkt 1: statt "eine Island fällt aus" die drei Gründe. N17 Punkt 3: "bewährt" bleibt, wie N23 es sagt (Punkt 5); in `:develop` ist (a) abgeschaltet. N21c: Ein Swap trägt zusätzlich die Angabe, ob ein neuer Fehler ihn zurücknimmt (Vorgabe aus dem Modus). Unverändert: was beim Rückfall mit Zustand geschieht (N16, N17 Punkt 1), dass die Datei den neuen Text behält, N18.

**Durchgespielt.**
- `:develop`, neuer Code scheitert in jedem Tick: Er bleibt stehen. Der Text im Editor ist das laufende Programm; die Werte um den Fehler sind live zu sehen; beheben, einreichen, fertig. Die Fassung dazwischen wird bewährt, weil nichts sie zurücknimmt (Punkt 5).
- `:show`, neuer Code scheitert im dritten Tick: zurück auf die bewährte Fassung, das Publikum sieht höchstens ein gehaltenes Bild. Der Editor zeigt: zurückgenommen, die Datei ist voraus, Fehler am Ursprung mit festgehaltenem Tick.
- `:show`, ein alter Ausdruck stolpert seit Stunden einmal pro Minute; jemand reicht etwas anderes ein, und in dessen Bewährungszeit stolpert er wieder: kein Rückfall (Punkt 2).
- `:show`, der neue Code schickt Werte, an denen ein alter, bisher fehlerfreier Ausdruck scheitert: neu, also Rückfall.
- LLM in `:develop`: stellt am Swap "zurücknehmen" ein, bekommt den Fehler als Daten und versucht es neu; der Mensch daneben behält seine Einstellung.
- Mehrere unbewährte Fassungen übereinander in `:develop`, dann Absturz: Wiederaufnahme mit der letzten bewährten (E19 Regel 11); die Dateien behalten den Text.

### 6.1a Fluss beim Patchen und beim Coden (zweite Fassung; entschieden am 02.12.2026)

**Stand.** Von Johannes am 02.12. bestätigt ("ja ... jetzt fühlt es sich langsam so an, als ob man damit patchen könnte ... das ist gut"), zusammen mit 6.1 und mit dem Auftrag, an Ressourcen, Geräten und Verbindungen noch einmal zu prüfen. Diese Prüfung steht in 6.1b; Johannes hat sie am 02.12. bestätigt ("ja"). Ihre Änderungen an F1, F2, F5 und F7 sind unten eingearbeitet und mit "6.1b" markiert. In die anderen Dateien ist am 02.12. alles zusammen eingetragen.

**Anlass.** Johannes zu 6.1: Beim Entwickeln, etwa in vvvv gamma, kommt es zu Fehlern, einfach weil der Patch noch nicht fertig gebaut ist oder weil man gerade etwas ausprobiert. Das muss gut gefangen und erlaubt sein, gerade in `:develop`; sonst wird der Patch nie fertig, wenn man bei jeder Kleinigkeit etwas bestätigen muss oder anders gestört wird. Auftrag: tief durchdenken, Designfehler suchen, Abläufe durchspielen, mit Betonung auf Fluss. Es muss sich flüssig patchen lassen.

Johannes zur ersten Fassung: Das geht in die richtige Richtung. Fugator ist ein Live-Coding-System und ein Live-Patching-System. Beim Coding ist es einfacher: Man schreibt halbwegs fertig hin, was man möchte, und klickt dann auf Senden, Speichern oder Anwenden. Beim Patching hat man zwischendurch immer Patches, die noch nicht fertig sind, weil man sie nacheinander aufbaut. Das ist entscheidend.

**Befund.**
1. Der Designfehler liegt nicht in 6.1, sondern davor. Nach E19 Regel 1 und v0.2 ("Kompilierfehler lassen die letzte gute Revision laufen") wird eine Fassung mit einem Übersetzungsfehler abgelehnt, und ein Swap ist immer das ganze Projekt (E19 Regel 4). Ein unfertiger Node irgendwo auf der Fläche hält damit jeden anderen Edit auf, bis er verbunden oder gelöscht ist.
2. Text und Graph unterscheiden sich darin, wer entscheidet, wann eingereicht wird. Beim Text entscheidet der Autor (W2 Regel 5: Getippter Text gilt erst mit dem Einreichen, also Speichern oder Auswerten). Was er einreicht, hält er für fertig; ein Übersetzungsfehler darin ist ein Versehen, und dafür ist "ablehnen, die laufende Fassung läuft weiter" richtig (TidalCycles hält es bei einem Parse-Fehler genauso). Im Graph ändert jede Geste das Programm (W2 Regel 3) und soll sofort wirken; fast jeder Stand zwischen zwei Gesten ist unfertig, und dort ist dieselbe Regel die Blockade aus Punkt 1.
3. Die erste Fassung von 6.1a hat beides gleich behandelt: Alles Unfertige wird Baustelle. Für Text wäre das ein Rückschritt gewesen (ein Tippfehler hielte einen Ausgang an, statt dass das Programm unverändert weiterläuft). Für den Graph fehlte, was das Bauen in Schritten trägt: dass sich jeder Zwischenstand als Text schreiben lässt, dass eine Geste ein Schritt ist, und womit ein neuer Node beginnt.
4. Beides läuft im selben Programm zusammen. Wer patcht, lässt Unfertiges liegen und wechselt in den Text. Reste vom Patchen dürfen das Einreichen von Text nicht aufhalten, sonst ist die Blockade aus Punkt 1 wieder da.
5. Patchen in Schritten gibt es in jedem Modus, auch in der Probe und im Auftritt. "Keine Baustellen außerhalb von `:develop`" (erste Fassung, F9) hieße dort: Auf der Seite bauen und ansehen geht nicht, weil der halbe Effekt nie ins laufende Programm kommt.

**Was den Fluss bricht, und wo es heute steckt.**

| Störung | Wo heute | Vorschlag |
| --- | --- | --- |
| Blockade: Nichts wirkt, bis etwas anderes fertig ist | Fassung mit Übersetzungsfehler wird abgelehnt (E19 Regel 1) | F1 bis F3 |
| Verlust: Etwas Gebautes ist weg, weil es kurz ungültig war | Ein Node, der kurz nicht stimmt, gilt als verschwunden; exakter Zustand kehrt nicht von selbst zurück (B1) | F4 |
| Frage: Erst bestätigen, dann weiter | Verlust von exaktem und geschütztem Zustand braucht in jedem Modus einen Menschen (N20); bei festem Zustand mit Kandidat wird gefragt | F5 |
| Blockade bei T | Absage, wenn eine Bedingung verletzt ist und exakter Zustand verloren ginge (N15) | F5 |
| Sprung: Das System ändert, was läuft oder was man sieht | Rückfall bei Fehler (N17); danach ist die Datei voraus | 6.1: in `:develop` aus; F7 |
| Rückgängig bringt den Zustand nicht zurück | Ein Swap auf den früheren Text holt exakten und geschützten Zustand nicht (N16) | F6 |
| Lärm: Meldungen für Erwartbares | offen | F2, F8 |
| Viele Handgriffe für einen Gedanken; ein Ausgang steht, während man umbaut | offen (Vormerkung zu W2: Liste der Gesten) | F9 |
| Warten | Probelauf ist in `:develop` schon aus (E19 Regel 3); Cluster wartet nicht (N21); Vorbereiten läuft im Hintergrund | bleibt; Ziel für die Zeit von der Geste bis zur Wirkung gehört in den Blueprint (Spike S2) |

**Begriffe (Vorschlag; Wörter offen).**
- Loch: das Zeichen `_`, wo ein Ausdruck stehen müsste. Ein offener Eingang, ein leerer Körper, ein Zweig, den es noch nicht gibt. In Mustern heißt `_` schon "egal" (`match`, W10, im Korpus überall); in einem Ausdruck heißt es "fehlt noch" (so auch die typed holes in Haskell). "Lücke" ist vergeben: `kern.md` 7 Nummer 10 nennt so die Ticks, in denen etwas nicht läuft.
- Baustelle: ein Loch, ein Übersetzungsfehler oder etwas, das sich nicht vorbereiten lässt (6.1b, G3), in einer Fassung, die angenommen ist.
- Zwischenstand: Angabe am Swap. Sie sagt, dass der Einreicher die Fassung nicht für fertig hält.
- Entwurf: was in der Datei steht, aber nicht läuft: nach einer Ablehnung, nach einem Rückfall, beim Sammeln (6.1b, G4 c).

**Vorschlag.**
- F1. Annehmen oder ablehnen. Zwei Regeln, unabhängig voneinander.
  - (a) Wie eingereicht wurde. Eine Geste im Graph reicht sofort ein, als Zwischenstand: Löcher und neue Übersetzungsfehler werden angenommen. Was jemand bewusst einreicht (Text mit Speichern oder Auswerten, die Transaktion eines Agenten, gesammelte Änderungen), gilt als fertig gemeint: Löcher werden angenommen, denn wer `_` schreibt, meint es; ein neuer Übersetzungsfehler führt zur Ablehnung, die laufende Fassung läuft weiter, der Bericht nennt die Fehler. Wer will, reicht ausdrücklich als Zwischenstand ein (ein großer Umbau im Text in Etappen).
  - (b) In welchem Modus. In `:develop` darf alles von einer Baustelle abhängen; was abhängt, wartet. In `:rehearsal`, `:show` und `:installation` darf kein Ausgang, keine Wirkung und kein Port von einer Baustelle abhängen; sonst wird abgelehnt, und der Editor sammelt die Gesten, bis es passt. Abhängen heißt: Es gibt einen Weg im Datenfluss von der Baustelle dorthin, auch über Zellen, Ports und Aufrufe; ein `catch` oder `try` auf dem Weg beendet ihn, weil dahinter ein Wert steht (dieselbe Grenze wie "ungefangen" in 5.2b Regel 9). Geprüft wird statisch und vorsichtig; ein Zweig, der nie läuft, zählt mit.
  - (c) Neu ist ein Übersetzungsfehler an einem Knoten, der in der laufenden Fassung keine Baustelle ist (innerhalb der Sitzung nach Handle, W1; für Text von außen nach der Zuordnung, E16). Kein Swap wird wegen etwas abgelehnt, das schon läuft.
  - (d) Ein Text, der sich nicht lesen lässt (Klammern), wird abgelehnt, solange eine Fassung läuft. Aus Gesten entsteht er nicht.
  - (e) Ablehnen heißt: Die laufende Fassung bleibt. Wo keine läuft, beim Laden eines Projekts, gilt in `:develop` alles als Zwischenstand, damit sich ein halber Patch von gestern öffnen lässt; eine Datei, die sich nicht lesen lässt, ist dann als Ganzes eine Baustelle (ihre Definitionen fehlen, und was sie braucht, wartet). In den anderen Modi startet ein Projekt nur, wenn (b) erfüllt ist.
  - (f) Was sich nicht vorbereiten lässt (Speicher, Pipeline, fehlendes Modul, gesperrter Kernel), folgt denselben Regeln wie ein Übersetzungsfehler: bei einer Geste angenommen, bewusst eingereicht abgelehnt, wenn es neu ist (6.1b, G3).
  - (g) Eine Geste reicht ein, was läuft, und sich selbst. Ein Entwurf kommt nie über eine Geste hinein, sondern nur, wenn jemand ihn einreicht (6.1b, G4 c).
  - Abgelehnt wird weiter, was nicht am Programm liegt (falsche Basis, fehlendes Recht).
- F2. Bedeutung. Eine Baustelle hat in keinem Tick einen Wert, und es gelten die Regeln aus 5.2b ohne Zusatz: Was ihren Wert braucht, läuft nicht und behält seinen Zustand; alles andere läuft. Für die Schrittfunktion ist ein Loch dasselbe wie ein Ausdruck, der in jedem Tick scheitert; es kommt keine Kernform dazu. `catch` und `try` fangen eine Baustelle wie jeden fehlenden Wert (der Fehlerwert sagt "unfertig"); `(try _ :else leer)` hält damit einen Ausgang am Laufen, während dahinter gebaut wird. Eine Baustelle ist kein Fehler: keine Meldung, kein Zähler, kein Rückfall, kein Neustart eines Actors durch die Supervision (6.1b, G9); die abgeleitete Eigenschaft "kann scheitern" (5.2b, Folge 2) zählt sie nicht mit. `_` steht auch in Feldern von Deklarationen (6.1b, G5). `check` führt sie als unfertig, mit dem erwarteten Typ. Der Editor zeichnet, was ihretwegen wartet, bis zum Ausgang, damit ein stehendes Bild kein Rätsel ist. Im GPU-Körper gilt eine Baustelle für den ganzen Aufruf des Kernels, weil dort nichts einzeln scheitern kann (5.2b, Folge 3). Fehlende Zweige eines `match` zählen als Löcher in diesen Zweigen, damit die vorhandenen weiterlaufen.
- F3. Eingrenzen. Der Compiler grenzt einen Übersetzungsfehler auf den kleinsten Ausdruck ein, der ihn enthält (bei einem Argument, das nicht passt, auf dieses Argument). Nach außen hat die Baustelle den Typ, den ihre Umgebung erwartet; wo keiner erwartet wird, ist der Typ unbekannt, und was davon abhängt, wird nicht weiter geprüft und meldet keine Folgefehler. Eine Definition mit einer Baustelle im Körper behält ihre Signatur; ist die Signatur selbst betroffen, ist die Definition die Baustelle, und ihre Aufrufe warten. Steht die Baustelle, wo die Struktur von ihr abhängt (Größe, Takt, Typ; die Strukturstellen aus W8 Regel 4), ist das Kleinste, das sich noch übersetzen lässt, entsprechend größer: der Aufruf, die Definition, im äußersten Fall die Island; ihre Zellen frieren dann ein (F4), Wert-Ports behalten ihren Wert. Der unbekannte Typ ist kein Typ der Sprache; es gibt ihn nur beim Prüfen.
- F4. Zustand. Was in einer Baustelle steckt, verliert keinen Zustand. Die Zellen eines Knotens, der selbst nicht übersetzt (unbekannter Name) oder dessen Typ wegen einer Baustelle unbekannt ist, frieren ein, statt als verschwunden zu gelten; sie werden bei jedem Swap neu zugeordnet, und über Verlust wird erst entschieden, wenn der Knoten wieder übersetzt. Was nur wartet, weil ihm ein Wert fehlt, ist ohnehin Pause (5.2b Regel 2). Was aus dem Programm entfernt wird, ist entfernt und folgt B1, F5 und F6. Geräte und Vorrat, die nur noch an Wartendem hängen, bleiben, wie sie sind. Eingefrorenen flüchtigen Zustand darf das Budget räumen wie jeden Stand (N18).
- F5. In `:develop` fragt ein Swap nie vorher. Die Bestätigung für den Verlust von exaktem und festem Zustand gilt dort als im Voraus gegeben (N20 kennt die Bestätigung im Voraus); der Bericht nennt den Verlust, das Journal auch, und das Werkzeug bietet an, ihn zurückzuholen. Deshalb gibt es dort auch keine Absage bei T (N15). Gibt es einen Kandidaten für die Zuordnung, wird nicht gefragt, sondern danach angeboten. Auch geschützter Zustand (`:keep`) fragt nicht vorher: Sein Stand bleibt die Sitzung über liegen und wird nie von selbst geräumt (N18, unverändert), ein Hinweis bleibt stehen, bis jemand den Stand zurückholt oder verwirft, und gefragt wird beim Verwerfen, am Ende der Sitzung und beim Wechsel des Modus. Für Swaps eines Agenten bleibt N20: festen Zustand darf er aufgeben, exakten und geschützten nicht. Im Voraus gegeben ist in `:develop` auch die Bestätigung für das Neuöffnen eines Ausgangs oder des Tons (E18 Regel 3; 6.1b, G8). F5 gilt für Zustand, weil Zustand zurückkehrt; für Wirkungen nach außen gilt 6.1b, G7.
- F6. Rückgängig im Editor bringt auch den Zustand zurück: festen und flüchtigen aus den Ständen, wie bisher; geschützten aus seinem Stand, wenn die Zelle durch das Rückgängig wiederkommt; exakten, indem der Editor Swaps zurücknimmt (N16), der Reihe nach vom Ende der Folge, soweit Stände und Journal reichen. Dabei kommt auch wieder, was inzwischen hereinkam (Replay).
- F7. 6.1 gilt wie vorgelegt: Ein neuer Fehler zur Laufzeit nimmt in `:develop` nichts zurück. Ein Hänger nimmt in `:develop` erst zurück, wenn der Host selbst keine Eingriffe mehr annimmt (6.1b, G10; vorher stand hier "der Editor", aber eine abgerissene Verbindung zum Editor zählt nicht); wer etwas Schweres ausprobiert, wird nicht zurückgesetzt, solange er selbst eingreifen kann. Lässt sich der Verursacher benennen, wird er gesperrt (6.1b, G4 a).
- F8. Nichts unterbricht von selbst: keine modale Meldung, kein Sprung des Editors, keine Pause, außer man hat es eingeschaltet. Ein Fehler zur Laufzeit ist ein Eintrag mit Zähler und eine Marke am Ursprung; ändert ein Swap den Knoten, schließt der Eintrag. Die Hinweise von `check` stehen in einer Liste und drängen sich nicht auf.
- F9. Was das Bauen in Schritten trägt (Vorgaben an die Werkzeuge, NH; die Semantik braucht davon nur das Loch).
  1. Jeder Stand des Graphen hat einen Text: Ein offener Eingang ist `_`, ein Node ohne Verbraucher eine unbenutzte Bindung, ein leerer Körper `_`. Sonst ließe sich ein halber Patch nicht speichern (W2 Regel 1: die Datei ist die Wahrheit).
  2. Eine Geste ist eine Transaktion und ein Swap, ohne Stand dazwischen: auf einen belegten Eingang stecken (ersetzt die Verbindung), einen Node auf eine Verbindung fallen lassen, löschen mit Durchverbinden, eine Verbindung ins Leere ziehen und den Node dort anlegen, einen Node umbenennen (er behält Handle und Verbindungen; Argumente, die die neue Signatur nicht kennt, bleiben stehen und sind rot), Parameter einer Definition ändern samt ihren Aufrufen, eine Auswahl in eine Definition auslagern (mit Hinweisen für die Zuordnung, N8).
  3. Ein neuer Node entsteht so fertig wie möglich. Benannte Parameter mit `:default` bleiben weg. Für Pflichtparameter schreibt der Editor als Literal, was die Definition als Vorschlagswert nennt (neu, Wort und Schreibweise offen, an NM); nennt sie keinen, bleibt ein Loch. Der Editor erfindet keine Werte (keine 0, kein leeres Bild): Erfundene Werte erzeugen genau die Fehler, um die es geht, und füttern Zustand mit Unsinn.
  4. Ein neuer Parameter einer Definition entsteht benannt mit `:default` (K1 Regel 6), damit kein Aufruf zur Baustelle wird. Zur Pflicht wird er durch eine eigene Geste.
  5. Auf der Seite bauen, dann umstecken: Auf diesem Weg wartet nie ein Ausgang. Dafür muss sich ansehen lassen, was noch niemand braucht (Vorgabe an Schritt 3).
  6. Sammeln: Ein Patch oder eine Definition lässt sich auf "sammeln" stellen; die gesammelten Gesten werden dann bewusst eingereicht (F1 a). In den anderen Modi sammelt der Editor von selbst, wo F1 (b) es verlangt.
- F10. Wechsel des Modus und Export. Der Wechsel aus `:develop` verlangt, dass kein Ausgang, keine Wirkung und kein Port an einer Baustelle hängt; die Liste zeigt, was fehlt. Was auf der Seite liegt, darf bleiben. Der Export verlangt ein Programm ohne Baustellen.

**F1 als Tabelle.**

| | Geste im Graph | bewusst eingereicht (Text, Agent, Gesammeltes) |
| --- | --- | --- |
| Loch `_` | angenommen | angenommen |
| neuer Übersetzungsfehler, oder etwas, das sich nicht vorbereiten lässt | angenommen, rot gezeichnet | abgelehnt; die laufende Fassung bleibt |
| Text nicht lesbar | entsteht nicht | abgelehnt (beim Laden in `:develop`: die Datei ist die Baustelle) |
| Fehler zur Laufzeit in `:develop` | bleibt stehen (6.1) | bleibt stehen (6.1) |
| Ausgang, Wirkung oder Port hängt an einer Baustelle | `:develop`: wartet. Sonst: abgelehnt, der Editor sammelt | `:develop`: wartet. Sonst: abgelehnt |

**Durchgespielt: Patchen in `:develop`, an `01` (Julia).**

| Nr. | Geste | Text danach | Was läuft |
| --- | --- | --- | --- |
| 1 | `blur` aus dem Node-Browser | neue Bindung `b (blur _ 3.0)` im `let` | Niemand braucht `b`. Alles läuft, und jede weitere Geste wirkt. Nach E19 Regel 1: abgelehnt, und nichts hätte mehr gewirkt |
| 2 | `canvas` an den Eingang | `b (blur canvas 3.0)` | `b` lässt sich ansehen. Die Wand zeigt weiter `canvas` |
| 3 | Ausgang von `b` auf den belegten Eingang der Wand | `(output wall b)` | eine Geste, ein Swap; die Wand hat keinen Tick gewartet |
| 4 | stattdessen erst getrennt | `(output wall _)` | Die Wand hält ihr Bild, Julias Ausgang läuft, der Editor zeigt, dass `wall` wartet. Verbunden: läuft weiter |
| 5 | Regler am Radius gezogen | anderes Literal | Wertänderung, wirkt sofort (W8) |
| 6 | eine Zahl an einen Bild-Eingang gehängt | Typfehler an diesem Argument | Verbindung rot. Der Node dahinter wartet mit seinem Zustand. Richtig gesteckt: Er läuft dort weiter, wo er stand |
| 7 | Node umbenannt und vertippt (`blurr`) | unbekannter Name | Node rot, behält Handle und Verbindungen; seine Zellen frieren ein (F4). Korrigiert: läuft weiter |
| 8 | Node angelegt, den es noch nicht gibt (`mein-effekt`) | unbekannter Name | rot, wartet; der Editor bietet an, die Definition anzulegen. Von oben nach unten bauen geht |
| 9 | eine Definition geöffnet, die an fünf Orten benutzt wird, und innen auf der Seite gebaut | Bindungen im Körper | Alle fünf laufen. Erst das Umstecken zum Ergebnis wirkt, überall zugleich |
| 10 | neuer Eingang an dieser Definition | `:haerte (haerte Float :default 0.5)` | kein Aufruf wird rot |
| 11 | im Text eine Formel geändert, mit Tippfehler gespeichert | Datei ist voraus | abgelehnt; alles läuft wie vorher; der Fehler steht an der Zeile. Die rote Verbindung aus 6 hätte das Speichern nicht aufgehalten (F1 c) |
| 12 | im Text `(over hintergrund _)` geschrieben und gespeichert | Loch | angenommen; der Ausgang wartet, bis das Loch gefüllt ist. Mit `(try _ :else leer)` liefe er |
| 13 | etwas ausprobiert, das zur Laufzeit scheitert (`at!` über das Ende) | unverändert | rote Marke am Ursprung, Zähler; kein Rückfall (6.1). `try` darum über das Menü, ohne Verlust von Zustand (Ergänzung zu N8) |
| 14 | Node mit geschütztem Zustand gelöscht | Node fehlt | keine Frage; ein Hinweis bleibt stehen. Rückgängig bringt Node und Zustand zurück |
| 15 | ein Control gelöscht, das noch gelesen wird | Leser: unbekannter Name | keine Frage; die Leser sind rot und warten. Rückgängig nimmt den Swap zurück (N16): Control und Wert sind wieder da, und was inzwischen hereinkam, auch |
| 16 | Wechsel nach `:rehearsal` | unverändert | geht, sobald nichts Sichtbares an einer Baustelle hängt; der halbe Effekt auf der Seite darf bleiben |
| 17 | in `:rehearsal` die Verbindung zur Wand getrennt | Entwurf im Editor | abgelehnt; der Editor sammelt und reicht ein, sobald die Wand wieder ganz verbunden ist. Umstecken in einer Geste (3) geht direkt |

**Durchgespielt: Coden in `:develop`.**
- Gespeichert mit einer fehlenden Klammer: abgelehnt, die laufende Fassung bleibt.
- Gespeichert mit einem Typfehler oder einem vertippten Namen: abgelehnt, die laufende Fassung bleibt, der Bericht nennt, wo im Text. Bisheriges Verhalten (E19 Regel 1).
- Absichtlich `_` geschrieben: angenommen.
- Die Datei enthält rote Reste vom Patchen: kein Hindernis (F1 c).
- Eine Definition umbenannt und die Aufrufe vergessen: neue Fehler an den Aufrufen, abgelehnt mit der Liste.
- Fehler zur Laufzeit nach dem Einreichen: bleibt stehen (6.1).
- Agent über MCP: Eine Transaktion aus mehreren Deltas ist ein Swap. Löcher darf er lassen und in der nächsten Transaktion füllen; neue Übersetzungsfehler kommen als Daten zurück, und nichts hat sich geändert.
- Ein externer Editor oder ein `git checkout` ändert die Datei: wie Speichern.
- Das Projekt von gestern geöffnet, mit roten Resten und einem halben Effekt: Es startet in `:develop`, wie es war (F1 e). In `:show` startet es nur, wenn nichts Sichtbares an einer Baustelle hängt.

**Grenzen (ehrlich).**
1. Ein Loch auf einem laufenden Pfad hält den Ausgang an. In vvvv rechnet ein offener Pin mit seinem Vorgabewert weiter. Dafür entstehen hier keine Fehler aus Werten, die niemand gewählt hat, Zustand pausiert, statt mit Vorgabewerten weiterzurechnen, und ein Ausgang hält sein Bild, statt Schwarz zu zeigen. Der Preis: Zu sehen ist erst etwas, wenn alle Pflichteingänge belegt sind. Dagegen stehen K1 Regel 8 (Pflicht ist nur, was durchfließt und den Operator ausmacht), der Vorschlagswert (F9.3) und die Vorschau (F9.5). Im Korpus hat von 51 `defop` nur einer benannte Parameter; ohne Vorschlagswerte hätte ein neuer Node dort oft mehrere Löcher.
2. Was wartet, verarbeitet nicht, was in der Zeit ankommt (5.2b Regel 6). Wer an einem Pfad baut, über den gerade Events laufen, verliert die der Zwischenzeit; ob Events dort von sich aus gefangen oder nachgeholt werden, liegt bei NG, die nachträgliche Korrektur ab T ist in N22 notiert. Deshalb F9.5 und F9.6.
3. Ein Loch auf dem Weg zum Ergebnis einer geteilten Definition hält alle ihre Verwendungen an.
4. Swaps kommen in `:develop` im Takt der Gesten, bei Rückgängig mit Tastenwiederholung mehrere pro Sekunde. Vorgabe an den Blueprint: inkrementell übersetzen, Pipelines aus dem Vorrat, Snapshot der exakten Welt über geteilte Struktur (E19 Regel 8), Fassungen im Journal als Änderungen. N18 trägt die schnelle Folge schon (ein Stand von T je Island), E19 Regel 7 verdrängt Wartendes.

**Vergleich.**
- vvvv (Forum und Dokumentation zu vvvv beta): Ein nicht verbundener Pin hat einen Vorgabewert; im Patch ist nicht zu sehen, ob ein Wert gesetzt wurde oder die Vorgabe gilt (Wunsch nach einer Markierung im Forum). Wie vvvv gamma Übersetzungsfehler im Einzelnen behandelt, ist hier nicht belegt.
- TouchDesigner: Ein Operator, dem ein Eingang fehlt, trägt eine Fehlermarke ("Not enough sources specified").
- TidalCycles (seit 1.7.5): Bei einem Parse-Fehler bleibt das vorige Pattern.
- Hazel (Omar u. a., POPL 2019): Unvollständige Programme sind Ausdrücke mit Löchern; die Auswertung läuft um die Löcher herum, und nach dem Füllen wird dort fortgesetzt, wo die Auswertung stand ("fill-and-resume"). Leitsatz des Projekts: Es gibt keine bedeutungslosen Zustände des Editors.
- GHC, `-fdefer-type-errors` und typed holes: Typfehler werden zu Warnungen; die typkorrekten Teile laufen, und erst der Gebrauch eines betroffenen Werts scheitert. `_` in einem Ausdruck ist dort ein Loch, dessen erwarteten Typ der Compiler nennt (typed holes; hier nicht nachgeschlagen).
- Max: Ein Objekt, dessen Name nicht stimmt, bleibt gestrichelt stehen und behält seine Kabel, damit man es nur neu tippen muss.
- Unity als Gegenbeispiel: Solange irgendein Skript einen Fehler hat, lässt sich der Play-Modus nicht starten.

**Geändert gegenüber der ersten Fassung von 6.1a (Johannes ausdrücklich genannt).**
1. Bewusst eingereichter Text mit einem neuen Übersetzungsfehler wird wieder abgelehnt (erste Fassung: wird Baustelle).
2. Auch `:keep` fragt in `:develop` nicht vorher (erste Fassung: fragt weiter). Grund: Ein Dialog mitten im Patchen wird weggeklickt; der Stand, der liegen bleibt, und Rückgängig schützen besser.
3. Zustand friert nur ein, wo der Knoten selbst nicht übersetzt; Gelöschtes ist gelöscht (erste Fassung: nichts gilt als verloren, solange die oberste Bindung eine Baustelle enthält). Grund: Beim Patchen enthält ein Patch fast immer irgendwo eine Baustelle; es würde nie etwas freigegeben, und der Bericht über Verluste käme Stunden später auf einmal.
4. In den anderen Modi darf Unfertiges bleiben, solange nichts Sichtbares daran hängt (erste Fassung: keine Baustellen).
5. Ein Text, der sich nicht lesen lässt, wird abgelehnt, solange eine Fassung läuft; eine Baustelle ist eine solche Datei nur beim Laden (erste Fassung: immer).
6. "Loch" statt "Lücke"; `catch` fängt eine Baustelle; fehlende Zweige eines `match` als Löcher.
7. In 6.1 ist "bewährt" berichtigt (dort Punkt 5).

**Was das an Entschiedenem ändert (ausdrücklich).**
- E19 Regel 1 und v0.2 ("Kompilierfehler lassen die letzte gute Revision laufen"): bleibt für bewusst Eingereichtes, mit zwei Änderungen: Ein Loch ist kein Übersetzungsfehler, und abgelehnt wird nur wegen neuer. Für Gesten gilt F1.
- `kern.md`: `_` als Ausdruck. Keine Kernform; Bedeutung "hat nie einen Wert". 5.2b bleibt unverändert.
- W2: Regel 5 ergänzt (eine Geste reicht sofort ein); die Vormerkung "Liste der Gesten im Graph mit ihrer Textänderung" ergänzt um F9.1 und F9.2.
- N21c: Ein Swap trägt zusätzlich, ob er ein Zwischenstand ist (Vorgabe vom Einreicher: Geste ja, sonst nein) und ob ein neuer Fehler zur Laufzeit ihn zurücknimmt (Vorgabe aus dem Modus, 6.1).
- E16 und B1 Regel 2 (Verlust heißt auch "nicht zuordenbar"): F4 setzt davor "eingefroren", solange der Knoten nicht übersetzt.
- N20 ("Exakten und geschützten Zustand gibt nur ein Mensch auf, in jedem Modus"): In `:develop` gilt die Bestätigung als im Voraus gegeben (F5); für Agenten bleibt es.
- N18 ("ob ein Stand von selbst zurückkehrt: fest und flüchtig, wenn verschwunden: ja; alles andere: nein"): Ein geschützter Stand kehrt zurück, wenn ein Mensch die Zelle mit Rückgängig wiederbringt (F6).
- N15 Punkt 3: in `:develop` keine Absage.
- N16 und N23 (Rückgängig löst einen Swap auf die frühere Fassung aus): F6.
- N17: wie in 6.1; der Hänger nach F7.
- K1: unverändert; der Vorschlagswert ist eine Angabe für Werkzeuge (an NM).
- Unverändert: N1 (ein Swap gilt ganz oder gar nicht; Invariante 6 wird stärker, Invariante 7 gilt auch über eine Baustelle hinweg), W8, N19.

**Offen dazu.** Die Wörter "Loch", "Baustelle", "Zwischenstand" und das Zeichen `_`; Wort und Schreibweise des Vorschlagswerts (NM); ob ein Agent als Zwischenstand einreichen darf (Rechte, NH); ob ein Text-Editor, der bei jedem lesbaren Stand von selbst einreicht, als Geste zählt (Einstellung des Werkzeugs); ob der Editor eine Verbindung, die nicht passt, zulässt und rot zeichnet oder schon beim Ziehen verhindert ("Undo vor Verhindern" spricht für zulassen; NH); welche Fehler des Fehlerkorpus (`kern.md` 10.2) sich nicht eingrenzen lassen; wie `explain` Baustellen und Wartendes zeigt; ob der Wechsel aus `:develop` bei stehenden Fehlern zur Laufzeit warnt (zu 6.2).

**Quellen.**
- vvvv: https://forum.vvvv.org/t/feature-request-indicate-unconnected-input-pin-has-modified-assigned-value/11558 ; https://vvvv.org/documentation/pin-attributes
- TouchDesigner: https://forum.derivative.ca/t/troubleshooting-error-not-enough-ressources-specified/204739
- TidalCycles: https://hackage.haskell.org/package/tidal-1.7.10/changelog
- Hazel: https://arxiv.org/abs/1805.00155 ; https://eecs.engin.umich.edu/stories/tools-for-more-humane-coding
- GHC: https://ghc.gitlab.haskell.org/ghc/doc/users_guide/exts/defer_type_errors.html
- Max: https://docs.cycling74.com/max8/vignettes/error_messages
- Unity: https://support.unity.com/hc/en-us/articles/205637689

### 6.1b Prüfung an Ressourcen, Geräten und Verbindungen (entschieden am 02.12.2026)

**Anlass.** Johannes zu 6.1 und 6.1a: "ja ... jetzt fühlt es sich langsam so an, als ob man damit patchen könnte ... das ist gut." Auftrag: zur Sicherheit noch einmal prüfen, tief durchdenken, weitere Szenarien durchspielen; was ist mit Ressourcen, mit Geräten, mit Netzwerkverbindungen. Gelesen dafür: E18 (Ressourcen beim Hot-Swap), E19, N13, N14, N18 bis N20, v0.2 (Fehlermodell, Schutz gegen Fehlbedienung, Ausgangsstufe), Blueprint v4 §3, §4, §6, §8, und im Korpus `13` (Actor mit TCP), `14` (Kamera, Stream, `history`), `34` (OSC, HTTP, NDI), `38` (Cluster).

**Was schon trägt (entschieden, hier nur geprüft).**
- Geräte und Verbindungen gehören dem Host, nicht dem Draht: Schlüssel ist der Name der Deklaration, beim Swap bleiben sie offen, Felder werden einzeln verglichen, eine umbenannte Deklaration behält ihr Gerät (E18 Regeln 1 und 2). Eine Baustelle im Datenfluss schließt nichts, solange das Gerät noch irgendwo im Programm genannt ist, auch an etwas, das wartet.
- Ein fehlendes Gerät blockiert keinen Swap; eine Änderung am Gerät kann scheitern, der Swap gilt trotzdem (E18 Regeln 4 und 5). Eine Quelle liefert immer einen Wert und einen Status (5.2b, Folge 1). Patchen zu Hause ohne Projektor, DMX und Tablett geht damit ohne Zutun.
- Islands entkoppeln: Eine Baustelle in einer Island hält die anderen nicht an; Wert-Ports behalten ihren Wert. In `01` faltet `world` die Striche, und `main` liest sie als Wert. Wer am Bild patcht, verliert keinen Strich.
- Pipelines und Dateien liegen im Vorrat, nach Herleitung oder Inhalt (E18 Regel 1). Löschen und Rückgängig übersetzt und lädt nichts neu, solange das Budget sie hält.
- Eine schnelle Folge von Swaps kostet einen Stand von T je Island (N18). Keine Wirkung wird zweimal ausgeführt (N19).
- Was niemand braucht, kostet nichts, bis man es ansieht: `observer`-Nodes sind nur Roots, wenn ihre Ansicht sichtbar ist (Blueprint v4 §4). Die Fusion hat live kleine Gruppen mit stabilen Grenzen (§4); VRAM wird pro Node angezeigt (§6).

**Befunde.** Wo entschiedene Regeln beim Patchen in Schritten brechen. R1 bis R5 haben dasselbe Muster wie E19 Regel 1: Eine Regel, die für einen seltenen, überlegten Swap richtig ist, wird bei einem Swap pro Geste zur Blockade oder zum Dauerumbau.

| Nr. | Befund |
| --- | --- |
| R1 | E18 Regel 2: Ein Gerät ist offen, "solange es deklariert und irgendwo im Programm benutzt ist". Beim Patchen verschwindet die Benutzung ständig für Sekunden (trennen, löschen und neu anlegen, ausschneiden und einfügen). Kamera, NDI, Ton und TCP würden jedes Mal schließen und neu öffnen |
| R2 | E18 Regel 7 ("Alles Neue entsteht vor dem Umschalten") und N14 (c) (`:preload :at-start` heißt bei einem Swap: vor dem Umschalten). Eine Geste, die eine große Datei oder einen langsamen Kernel bringt, hält alle folgenden Gesten auf: E19 Regel 7 verdrängt den wartenden Swap, aber die neue Fassung braucht dasselbe. Kommen Gesten in dichter Folge, schaltet nie etwas um |
| R3 | E18 Regel 10 ("sonst Swap ablehnen") und v0.2 ("GPU-Fehler bei der Pipeline-Erzeugung fallen vor dem Revisionswechsel auf"): Eine Geste, die sich nicht vorbereiten lässt, wird abgelehnt. Danach fallen Graph und laufendes Programm auseinander, und jede weitere Geste scheitert am selben Node. 6.1a F1 nennt als Ablehnungsgründe nur Basis und Recht; das Vorbereiten fehlt dort |
| R4 | E18 Regel 3: Ein Neuöffnen an Ausgängen und Ton "braucht eine Bestätigung am Swap". Das ist eine Frage im Voraus, die F5 nicht nennt |
| R5 | 6.1 (b) und (c): Nach einem Rückfall wegen Absturz, Verlust des GPU-Geräts oder Hänger liegt die Datei voraus. Die nächste Geste reicht die ganze Fassung ein und schaltet den Auslöser wieder ein. Dasselbe nach einer Ablehnung von Text: Die nächste Geste brächte das Abgelehnte als Zwischenstand doch hinein |
| R6 | Eine Geräte-Deklaration, die gerade angelegt wird und der die Adresse fehlt, wäre als Loch im Datenfluss falsch behandelt: Alles dahinter wartete, obwohl ein Gerät, das nicht da ist, sonst nur ein Status ist |
| R7 | Eine Geste wirkt sofort, auch nach außen: auf Geräte, Cues, Dateien. Das kehrt nicht zurück. F5 ("nie vorher fragen") stützt sich darauf, dass Zustand zurückkehrt, und gilt deshalb nur für Zustand |
| R8 | "Der Ausgang hält" und "der Wert-Port behält" (5.2b Regel 6) sind für ein Gerät nicht genau genug. Bei einem Strom (DMX, NDI) muss Halten heißen: weiter senden. Und Halten ist nicht für jedes Gerät richtig (Laser, Motoren, Nebel, gehaltene Noten) |
| R9 | Teures ohne Stand: eine native Instanz ohne Snapshot (`23`: `:snapshot false`), eine offene Verbindung. Löschen und Rückgängig baut neu auf (Modell laden, neu verbinden) |
| R10 | Actor (`13`): Nach v0.2 stürzt ein Actor bei einem Fehler ab und wird neu gestartet. Eine Baustelle im Handler darf das nicht auslösen, sonst trennt die Supervision bei jedem Zwischenstand die Verbindung |
| R11 | F7 ("... wenn auch der Editor nicht mehr reagiert"): Der Editor kann über das Netz verbunden sein (N38.9). Ein WLAN-Abriss während eines schweren Versuchs wäre dann ein Rückfall |
| R12 | Kopieren einer Geräte-Deklaration ergibt "dasselbe Gerät unter zwei Deklarationen" (E18 Regel 2, Fehler beim Übersetzen); Kopieren einer Bindung ergibt einen doppelten Namen. Offen war, welche der beiden die Baustelle ist |
| R13 | Cluster: was nur ein Rechner nicht vorbereiten kann (weniger VRAM, fehlendes Modul) |
| R14 | Speicher über Stunden: Stände fester Zellen bleiben die Sitzung über (N18); bei einem Swap pro Geste sammelt sich das |

**Vorschlag.**
- G1 (zu R1, R9). Schonfrist. In `:develop` wird nichts Teures sofort geschlossen oder zerstört, weil es aus dem Programm verschwindet: kein offenes Gerät, keine Verbindung, keine native Instanz ohne Snapshot. Ein Gerät, dessen Deklaration noch da ist, bleibt offen, auch wenn niemand es mehr benutzt (geöffnet wird weiter erst bei der ersten Benutzung). Verschwindet die Deklaration oder der Node, wird das Gerät oder die Instanz beiseitegelegt und läuft weiter, wenn es zurückkehrt (Gerät: an den Feldern erkannt, die es ausmachen; Instanz: am Handle, sonst an der Stelle). Beiseitegelegtes endet nach einer Frist (Geräte; Größenordnung eine Minute) oder nach Budget (Instanzen), beim Wechsel des Modus, oder von Hand. Solange ein Gerät beiseiteliegt, wird Empfangenes verworfen, und für Gesendetes gilt G6. Eine Liste zeigt, was beiseiteliegt, zusammen mit den Ständen. Einen Vorläufer gibt es schon: Nach N17 Punkt 6 bleibt bis zum Ende der Bewährungszeit im Vorrat, was die letzte bewährte Fassung braucht, und ein Gerät, das nur sie deklariert, wird erst danach geschlossen. G1 verlängert das in `:develop` und dehnt es von "deklariert" auf "benutzt" und auf native Instanzen aus.
- G2 (zu R2). In `:develop` wirkt jede Geste spätestens nach einer kurzen Frist (Größenordnung eine halbe Sekunde; die Zahl gehört in den Blueprint, Spike S2; einstellbar bis "ohne Grenze", das ist das heutige Verhalten). Was bis dahin nicht vorbereitet ist, heißt "wird vorbereitet": Eine Datei liefert Platzhalter und Status (v0.2: Pending), ein Kernel wartet wie eine Baustelle. Beides beginnt von selbst, sobald es bereit ist, mit einem Eintrag `ready` im Journal (W8 Regel 1 kennt die Bereitschaft schon). Die Frist zählt ab der ältesten Geste, die noch nicht wirkt, damit das Verdrängen (E19 Regel 7) sie nicht verlängert. Für bewusst Eingereichtes bleibt E18 Regel 7, außer dass es in `:develop` auf Dateien nie länger als die Frist wartet; in den anderen Modi bleibt alles, wie es ist.
- G3 (zu R3). Was sich nicht vorbereiten lässt, ist die dritte Art Baustelle neben Loch und Übersetzungsfehler: Der Speicher reicht nicht, eine Pipeline lässt sich nicht bauen, ein Modul oder ein nativer Operator fehlt auf diesem Rechner, ein Kernel ist gesperrt (G4). Sie folgt F1: bei einer Geste angenommen (der Knoten wartet und nennt den Grund), bewusst eingereicht abgelehnt, wenn sie neu ist. Es trifft das Neue; was läuft, behält, was es hat.
- G4 (zu R5). Sperren statt Auseinanderfallen.
  - (a) Nimmt in `:develop` ein Verlust des GPU-Geräts oder ein Hänger eine Fassung zurück und lässt sich der Verursacher benennen (Blueprint v4 §3: "Der verursachende Kernel wird gesperrt und mit ID gemeldet"; für den Hänger die Zeiten pro Pass), wird er gesperrt, und die Fassung der Datei läuft weiter, mit ihm als Baustelle (G3). Graph und laufendes Programm bleiben gleich. Entsperrt wird durch Ändern oder von Hand.
  - (b) Lässt sich keiner benennen (Absturz des Hosts), bleibt es beim Rückfall.
  - (c) Was in der Datei steht, aber nicht läuft (nach einem Rückfall, nach einer Ablehnung, beim Sammeln), ist ein Entwurf. Eine Geste reicht ein, was läuft, und sich selbst; der Entwurf kommt nie über eine Geste hinein, sondern nur, wenn jemand ihn einreicht. Der Graph zeichnet ihn anders als das Laufende.
  - Einzelheiten zu (a) gehören zu 6.4 und 6.6.
- G5 (zu R6, R12). Geräte-Deklarationen. Fehlt eine Angabe, die nur den Host betrifft (Adresse, Port, Pfad, Name der Quelle), ist das Gerät "nicht eingerichtet": Es wird nicht geöffnet, und für das Programm ist es ein Gerät, das nicht da ist (Wert und Status; E18 Regel 4). Fehlt eine Angabe, die den Typ bestimmt (Format eines Streams, Typ von Routen), ist die Deklaration eine Baustelle; was sie liest, wartet, ohne Folgefehler (F3). `_` steht damit auch in Feldern von Deklarationen. Stehen zwei Deklarationen oder zwei Bindungen im Konflikt, ist die Baustelle die neue; die laufende bleibt (F1 c). In den Daten einer Deklaration (Presets, Cues, Bindings; W8 Regel 3) ist die Baustelle der einzelne Eintrag: Ein Preset, das ein gelöschtes Control nennt, gilt für die übrigen weiter.
- G6 (zu R8). Ohne Wert an einem Gerät. Was "die Wirkung bleibt aus" und "der Wert-Port behält" an einem Gerät heißen, sagt das Gerät: Ein Strom (Bild, DMX, NDI) wird mit dem letzten Wert weiter gesendet; Klang blendet aus; Ereignisse werden nicht gesendet. Wo Halten falsch oder gefährlich ist, nennt die Deklaration, was nach welcher Zeit gilt (dunkel tasten, anhalten, alle Noten aus). Das ist dieselbe Frage wie `:fallback` an der Ausgangsstufe und gehört zu 6.3, dort für alle Senken, nicht nur für Bild und Klang. Vorgabe an NJ und NK.
- G7 (zu R7). Wirkungen nach außen. F5 gilt für Zustand. Für Wirkungen nach außen:
  - (a) Ein Ziel kann geschützt sein: `:guard` mit `:arm` (v0.2, Schutz gegen Fehlbedienung; laut `abgleich.md` bleibt er) gilt auch für Wirkungen aus dem Programm, nicht nur für Bedienung. Eine neue Wirkung auf ein geschütztes Ziel beginnt unscharf: Sie wird gerechnet und angezeigt, aber nicht ausgeführt, bis jemand sie scharf schaltet. Ohne `:guard` wirkt alles sofort, wie in vvvv.
  - (b) Der Host hat in `:develop` einen Schalter "Geräte stumm", für alle oder einzeln: gerechnet und angezeigt, nicht ausgeführt. Das ist eine Einstellung des Hosts wie ein gezogenes Kabel; die Schrittfunktion ändert sie nicht (Grundsatz aus 5.2a).
  - (c) Überschreibt ein `Save` aus einer nicht exakten Island ein `Stored`, bleibt der alte Inhalt als Stand liegen (N18) und lässt sich von Hand zurückholen. Von selbst kehrt er nicht zurück (N19 Punkt 4 bleibt).
  - An NK und NJ; hier nur der Grundsatz und (c).
- G8 (zu R4). In `:develop` gilt auch die Bestätigung für das Neuöffnen eines Ausgangs oder des Tons (E18 Regel 3) als im Voraus gegeben. Der Bericht nennt die Unterbrechung.
- G9 (zu R10). Eine Baustelle im Handler eines Actors ist kein Absturz: Die Supervision startet nicht neu, die Verbindung bleibt. Was mit Nachrichten geschieht, die auf die Baustelle treffen (verwerfen oder im Postfach lassen), entscheidet NG.
- G10 (zu R11). F7 genauer: Ein Hänger nimmt in `:develop` erst zurück, wenn der Host selbst keine Eingriffe mehr annimmt. Eine abgerissene Verbindung zum Editor zählt nicht. Vorgabe an den Blueprint: Der Weg für Eingriffe (Rückgängig, Sperren, Geräte stumm) darf nicht an der GPU hängen, die gerade überlastet ist.
- G11 (zu R13, an NL). Kann nur ein Rechner etwas nicht vorbereiten, ist es dort eine Baustelle, wenn es nur seine eigenen Ausgänge betrifft; für replizierte Islands zählt der Rechner als Nachzügler (N21).
- G12 (zu R14, an den Blueprint). Stände dürfen bei Druck auf die Platte, GPU-Stände zuerst in den Hauptspeicher. Die Liste aus G1 nennt Größen.
- G13 (aus dem zweiten Durchgang durch 6.1a). Zwei Präzisierungen. (a) Eingefrorenes (F4) ist ein Stand mit dem Grund "eingefroren" (N18). Für exakten, geschützten und festen Zustand steht er im Snapshot und wird am Ende der Sitzung gesichert, damit ein halber Patch auch einen Neustart ohne Verlust übersteht (sonst hielte F1 e nur für das Programm, nicht für seinen Zustand). (b) Beim Wechsel des Modus nennt die Liste auch die Baustellen, die ein `try` oder `catch` fängt, als Hinweis; sie hindern den Wechsel nicht (F1 b), sollen aber nicht unbemerkt in einen Auftritt gehen.

**Durchgespielt.**

| Nr. | Was geschieht | Nach den entschiedenen Regeln | Mit dem Vorschlag |
| --- | --- | --- | --- |
| 1 | `14`: `(texture live)` gelöscht und neu angelegt | Stream und Kamera schließen und öffnen neu | bleiben offen (G1); `history` dahinter pausiert und läuft mit seinem Ring weiter |
| 2 | `34`: den NDI-Eingang `gast` in einer Geste umgesteckt | bleibt offen | unverändert |
| 3 | Deklaration `OscIn` ausgeschnitten und in eine andere Datei eingefügt | zwei Swaps: schließt, öffnet | liegt beiseite und kommt zurück (G1) |
| 4 | neuer Node mit einem Film von 4 GB, fester Pfad | der Swap wartet, bis geladen ist; alle Gesten warten mit | nach der Frist umgeschaltet; der Film zeigt Platzhalter und Status, bis er bereit ist (G2) |
| 5 | neuer Kernel, dessen Pipeline drei Sekunden braucht, auf der Seite gebaut | alle Gesten warten drei Sekunden | alles andere wirkt sofort; der Node zeigt "wird vorbereitet" (G2) |
| 6 | derselbe Kernel auf einem laufenden Pfad eingefügt | das alte Bild läuft drei Sekunden weiter, dann Wechsel | bis zur Frist läuft das alte weiter; danach hält der Ausgang, bis die Pipeline bereit ist. Das ist der Preis von G2; auf der Seite bauen vermeidet ihn |
| 7 | Node, der mehr VRAM braucht, als das Budget hat | abgelehnt; jede weitere Geste auch | der Node wartet mit "kein Speicher"; alles andere läuft (G3) |
| 8 | ein Versuch reißt den GPU-Treiber | Gerät neu, Rückfall; die nächste Geste bringt den Kernel wieder | Kernel gesperrt; die Fassung der Datei läuft mit ihm als Baustelle (G4) |
| 9 | Text mit Tippfehler gespeichert und abgelehnt, danach eine Geste im Graph | die Geste reichte die Datei ein, samt Tippfehler | der Tippfehler bleibt Entwurf; die Geste wirkt für sich (G4 c) |
| 10 | `OscOut` neu angelegt, Adresse noch leer | nicht geregelt | nicht eingerichtet; ein `send` dorthin bleibt aus; nichts wartet (G5) |
| 11 | Deklaration `Camera` kopiert | Fehler beim Übersetzen, abgelehnt | die Kopie ist rot, die laufende Kamera bleibt (G5) |
| 12 | der Pfad zu einem DMX-Ausgang wartet wegen eines Lochs | "der Wert-Port behält" | der Host sendet das letzte Bild des Universums weiter; die Lampen bleiben, wie sie sind (G6) |
| 13 | dasselbe an einem Laser | hält die letzte Figur | die Deklaration nennt, nach welcher Zeit dunkel getastet wird (G6, 6.3) |
| 14 | aus Versehen Events an `(send (Go Main ...) -> show)` gehängt | Cues laufen los | ist `Main` geschützt: unscharf, bis scharf geschaltet (G7 a); sonst wie heute |
| 15 | aus Versehen `(Send beamer (PowerOff))` ausgelöst | der Projektor geht aus | mit "Geräte stumm" oder `:guard`: nein (G7); sonst ja |
| 16 | `13`: im Handler von `beamer` gebaut, Loch in einem Zweig | nach v0.2 Absturz und Neustart, die Verbindung wird getrennt | kein Neustart, TCP bleibt (G9); Nachrichten für diesen Zweig: NG |
| 17 | Auflösung eines Ausgangs geändert | Bestätigung am Swap | ohne Frage; im Bericht (G8) |
| 18 | der Laptop mit dem Editor verliert das WLAN, während ein schwerer Shader läuft | F7: "Editor reagiert nicht", also Rückfall | kein Rückfall, solange der Host Eingriffe annimmt (G10) |
| 19 | zu Hause geöffnet, ohne Projektor, DMX und Tablett | Geräte fehlen: kein Hindernis (E18 Regel 4) | unverändert |
| 20 | zu Hause fehlt ein natives Modul | Übersetzungsfehler an jedem Aufruf | das Projekt startet (F1 e, G3); die Aufrufe warten; `check` nennt die Ursache einmal (an Schritt 5) |
| 21 | Julia malt, während am Bild gepatcht wird | | `world` läuft, `main` liest den Port; kein Strich geht verloren |
| 22 | Note an gesendet, dann wartet der Pfad zum MIDI-Ausgang | Note aus wird nicht gesendet | bleibt eine Grenze; die Deklaration kann "alle Noten aus" nach einer Zeit nennen (G6) |
| 23 | `34`: neben der HTTP-Abfrage `wetter` (alle 600 s) wird gepatcht | Deklaration unverändert: keine neue Abfrage | unverändert |
| 24 | nativer Operator mit einem Modell (20 s Ladezeit): Node gelöscht, Rückgängig | Zustand ohne Snapshot beginnt neu: 20 s | die Instanz lag beiseite und läuft weiter (G1) |
| 25 | Cluster: eine Geste braucht eine Datei, die auf Rechner b noch fehlt | das Asset gilt ab `ready` | unverändert; b zeigt den Platzhalter |
| 26 | stundenlang gepatcht, viele gelöschte Nodes mit festem Zustand | Stände bleiben die Sitzung über | Liste mit Größen; Auslagern auf die Platte (G12) |
| 27 | Sitzung beendet mit einem roten Node, der exakten Zustand trug; am nächsten Tag geöffnet und korrigiert | eingefrorene Zellen wären mit der Sitzung weg | sie standen im Snapshot und laufen weiter (G13 a) |
| 28 | ein Control gelöscht, das in drei Presets steht | Presets nennen einen unbekannten Namen | die drei Einträge sind rot; die Presets gelten für den Rest (G5) |
| 29 | innerhalb eines reinen `every-when`-Körpers gepatcht | er läuft nach jedem Swap einmal (N6) | unverändert, und gewollt: Jede Geste zeigt ihr Ergebnis. Ein Körper mit Zustand oder `send` wartet auf seine Bedingung, eine Geste löst also keine Wirkung aus |

**Was das an 6.1 und 6.1a ändert (beide am 02.12. entschieden; hier ausdrücklich).**
- F1: dritte Art Baustelle (G3); "abgelehnt wird, was nicht am Programm liegt" nennt weiter nur Basis und Recht, das Vorbereiten folgt jetzt F1. Dazu G4 (c): Der Entwurf kommt nicht über eine Geste hinein.
- F2: Eine Baustelle ist auch kein Absturz im Sinn der Supervision (G9).
- F5: gilt für Zustand und für das Neuöffnen von Ausgang und Ton (G8); nicht für Wirkungen nach außen (G7).
- F7: "der Host" statt "der Editor" (G10).
- 6.1 (b) und (c): in `:develop` zuerst sperren (G4 a), Rückfall nur, wenn sich kein Verursacher benennen lässt.
- "Offen" in 6.1a: `_` in Deklarationen ist mit G5 beantwortet.

**Was das an Entschiedenem sonst ändert (ausdrücklich).**
- E18 Regel 2: In `:develop` schließt ein Gerät nicht, weil seine Benutzung verschwindet (G1). Regel 8 (genau ein Besitzer): Beiseitegelegtes gehört dem Vorrat.
- E18 Regel 3: Bestätigung in `:develop` im Voraus (G8).
- E18 Regel 7 und N14 (c): für Gesten in `:develop` die Frist (G2).
- E18 Regel 10 und v0.2 (Fehler bei der Pipeline-Erzeugung): für Gesten in `:develop` Baustelle statt Ablehnung (G3).
- `kern.md` 4.1 Nummer 9: "freigeben" einer nativen Instanz wird in `:develop` aufgeschoben (G1).
- N18: Ein überschriebenes `Stored` hinterlässt einen Stand (G7 c); Auslagern (G12).
- v0.2 `:guard`: auch für Wirkungen aus dem Programm (G7 a), an NK.
- Unverändert: N1. Zu Invariante 5: Der Swap gilt ganz; was "wird vorbereitet", hat bis zum Eintrag `ready` keinen Wert, und die Bereitschaft ist ein Eingang wie bei einem Asset.

**Grenzen, die bleiben.**
1. G2 hat einen Preis (Zeile 6): Ein langsamer Kernel auf einem laufenden Pfad lässt den Ausgang nach der Frist stehen, bis er bereit ist. Dagegen: auf der Seite bauen; die Frist lässt sich abschalten; und als Vorgabe an den Blueprint: Ein neuer Kernel läuft zuerst in einer Form, die sofort bereitsteht (nicht fusioniert, aus dem Vorrat), und wird ersetzt, wenn die schnelle fertig ist, sofern das kein Ergebnis ändert (N1 Invariante 8).
2. Was ein wartender `fold` hätte falten müssen, ist für ihn verloren (6.1a, Grenze 2); gehaltene Noten und ähnliche Paare aus An und Aus können hängen bleiben (Zeile 22). N16 nennt die Regel für Programme schon: Was eine Geschichte hat, liegt in einer `:exact`-Island und geht als Wert weiter.
3. Ohne `:guard` und ohne "Geräte stumm" wirkt eine falsche Verbindung sofort auf die Außenwelt. Das ist in vvvv genauso.

**Weitergereicht.** 6.3: G6 (alle Senken). 6.4 und 6.6: G4 (a), wie der Verursacher benannt wird. NG: Events und Nachrichten, die auf etwas Wartendes treffen (G9, Grenze 2). NI: was ein Ablauf tut, dessen Schritt auf eine Baustelle trifft (warten liegt näher als weitergehen). NJ und NK: `:guard` für Wirkungen, "ohne Wert" je Gerät, welche Felder ein Gerät ausmachen. NL: G11. Schritt 3: Ansehen darf beim ersten Mal nicht rucken (Texturen und Debug-Ausgang werden im Hintergrund vorbereitet). Schritt 5: eine Ursache, eine Meldung (fehlendes Modul). Blueprint: Frist und Zielzeiten (S2), sofort lauffähige Form, Weg für Eingriffe neben der GPU, Stände auf die Platte.

**Entscheidung.** Johannes am 02.12.2026: "ja", auf die Frage nach der Frist (G2) und dem Schutz für Wirkungen nach außen (G7). Damit sind 6.1, 6.1a und 6.1b entschieden. Nachgetragen am 02.12. in `nd-abschluss.md` (Nachträge nach dem Abschluss), `korpus/befunde.md` (Vermerk vor dem Abschluss von ND; E18, E19, W2), `abgleich.md`, `kern.md` (`_` als Ausdruck und in Feldern von Deklarationen; 4.1 Nummer 9; 10.3) und `korpus/stand.md`. Vorläufig bleiben die Wörter (Loch, Baustelle, Zwischenstand, Entwurf, Schonfrist, sperren) bis zur Schlussprüfung und die Zahlen (Frist, Schonfrist) bis zum Blueprint.

### 6.2 Anhaltender Fehler und Zurücksetzen (zweite Fassung; entschieden am 02.12.2026)

**Entscheidung (02.12.2026).** Johannes zur zweiten Fassung: "das ist die richtige Richtung". Zu `:show`: "ist ja bewacht; hier fährt man etwas, was man vorher getestet hat"; auf die Frage, was er heute tut, wenn in der Show ein Effekt hängt: "Derzeit in vvvv teste ich es vorher und hoffe, dass es hält; aber in Fuga will ich es besser haben." Auf die Frage, ob in Probe und Show von selbst neu beginnen soll, was nur in Bild oder Klang wirkt: "das passt, sofern es abschaltbar ist". Damit gilt, und wo der Text weiter unten abweicht, gilt diese Liste:
1. Grundsatz (Teil A): Ein Wert von außen lässt nichts scheitern, außer wo der Autor eine Form gewählt hat, die scheitern darf (`!`, `raise`). Die Tabelle in Teil A gilt. Ihre fünf neuen Zeilen (Ganzzahl-Division, Umwandeln, `at` mit Randregel, Größe einer Quelle, NaN an einer Quelle) sind in der Richtung entschieden; Namen und Einzelheiten gehen an NM, NJ und NG.
2. `check` nennt je Ausgang, woran er stehen kann; im Preflight für `:rehearsal`, `:show` und `:installation` als Warnung.
3. Hält ein Fehler an, bestimmt die Runtime seine Art (vier Arten, Teil B) und meldet sie mit dem, wovon der Ursprung abhängt.
4. Von selbst beginnt nie eine einzelne Zelle neu, sondern eine Einheit: ein Element eines `for-each`, die Island, zuletzt der Host. Eine Region, die der Autor markiert hat, heilt sich nach ihrem eigenen Text, in jedem Modus gleich (Umschreibung auf `catch`, `prev`, `reset-when`; Kurzform an NM); sie ist damit geprobt.
5. Nie von selbst angefasst: `Stored`, Zustand einer Island mit `:resume`, die exakte Welt, `:keep`. Der Autor kann es pro Island im Voraus erlauben.
6. Nach Modus. `:develop`: nichts von selbst, alles angeboten. `:rehearsal` und `:show`, beide gleich, weil man fährt, was man geprobt hat: Eine Einheit, deren Zustand nur in Bild oder Klang wirkt, beginnt nach einer Wartezeit von selbst neu, und das Pult meldet es; was nach außen wirkt oder bleiben muss, wird gezeigt und auf eine Taste gelegt (mit `:guard`), nie von selbst angefasst. `:installation`: die ganze Leiter aus Teil B.
7. Abschaltbar (Bedingung von Johannes): im Projekt für jeden Modus einzeln, an der Island, und am Pult für die laufende Sitzung (als Eintrag im Journal). Wörter offen.
8. Störungen proben: In `:develop`, `:rehearsal` und in `Test` lässt sich ein Ausdruck gezielt scheitern lassen, für eine Dauer oder bis auf Widerruf, als Eintrag im Journal. Nur so gehört das Verhalten im Fehlerfall zu dem, was getestet ist. An die Werkzeuge und NM.
9. Von Hand: "Zustand zurücksetzen" am Fehler, mit Umfang (die Einheit, oder die Zellen, von denen der Ursprung abhängt), Warnung bei Wirkung nach außen, altem Wert als Stand, Eintrag im Journal; wer darf, folgt N20.
10. Nach einem Rückfall: Der Stand von T wird in `:installation` von selbst genommen, sonst angeboten (beantwortet N17 Punkt 1).
11. An Schritt 4: Abdeckung (welche Zweige, Cues und Regionen in der Probe gelaufen sind) und Durchlauf im Fork (Cue-Liste ohne Echtzeit; die aufgezeichnete Probe gegen die heutige Fassung, mit Vergleich der Wirkungen nach B1 Regel 5).

**Verlauf zu `:show`.** Die zweite Fassung stellte `:rehearsal` zu `:develop` und fragte, ob `:show` Stufe 3 von selbst nimmt. Aus "bewacht" und "getestet" folgte zuerst der Vorschlag, in Probe und Show gar nichts von selbst zu tun (sonst liefe im Fehlerfall ein ungeprobter Weg), dazu die Idee, Feststeckendes beim nächsten Eintritt seines Zweigs frisch beginnen zu lassen. Mit der Antwort "teste ich es vorher und hoffe" fiel beides: Es gibt keinen eingeübten Handgriff am Pult, und er ist in der Show selbst Spieler. Weil Probe und Show gleich sind und sich Störungen auslösen lassen (Punkt 8), ist auch das selbsttätige Verhalten geprobt.

**Frage.** Was tut die Runtime, wenn ein ungefangener Fehler in laufendem Code nicht weggeht: nach der Bewährungszeit, oder in `:develop`, wo 6.1 nichts zurücknimmt. Nach 5.2b hält dann alles, was den Wert braucht; ein Ausgang auf dem Weg steht.

**Erste Fassung (02.12., von Johannes nicht angenommen).** Die Runtime setzt in keinem Modus von selbst Zustand zurück; sie meldet die Art des Fehlers und bietet das Zurücksetzen an; Neubeginn nur auf Ansage im Programm oder im Betrieb. Preis: "Eine Installation, für die niemand etwas angesagt hat, steht, bis jemand kommt."

**Einwand von Johannes.** Da ist er sich nicht sicher. Dass eine Installation steht, will man bei etwas, das allein läuft, nicht unbedingt, nur weil zum Beispiel ein Sensor einen falschen Wert liefert. Das soll gründlich durchdacht werden: Was heißt hier "ansagen"? Gibt es Dinge, die theoretisch scheitern dürfen?

**Befund.**
1. Mein Beispiel war falsch gewählt. In der Tabelle der ersten Fassung stand unter "hängt an einem Eingang": "Control steht auf 0, Division; Sensor außerhalb des Bereichs". Nach NE1 (entschieden) kann beides nicht scheitern: Daten sind Werte (`Result`, `Option`), der Compiler verlangt, dass sie behandelt werden; eine Quelle liefert immer einen Wert und ihren Status; Rechnen mit Fließkomma ergibt NaN oder Inf, und das sind Werte. Ein Zugriff scheitert nur, wenn der Autor `at!` geschrieben hat. Im ganzen Korpus (41 Dateien) stehen drei Aufrufe mit `!` (`at!` zweimal in `33`, `last!` in `27`) und kein `raise`.
2. Die Frage "was darf scheitern" war nie als Liste beantwortet. An vier Orten kann ein Wert von außen doch etwas scheitern lassen, ohne dass der Autor es verlangt hat: Ganzzahl-Division durch null (P11, offen), Umwandeln von Fließkomma in Ganzzahl, die Größenprüfung zur Laufzeit (E9 Regel 5), wenn eine Quelle ihre Größe ändert, und die Rekursionstiefe bei Daten von außen.
3. Die erste Fassung hat alle Modi nach dem Bedarf von `:develop` und `:show` beurteilt. Für eine Installation trägt ein anderes Argument: Sie muss ein Aus- und Einschalten ohnehin überstehen. Was dabei neu beginnt, darf auch von selbst neu beginnen.
4. Für Fließkomma ist das Risiko nicht das Scheitern, sondern NaN, das sich in einer Rückkopplung festsetzt (`19`, Fall 3). Das ist 6.5 und gehört zur selben Sorge.

#### Teil A: Was scheitern darf

**Grundsatz.** Ein Wert von außen (Sensor, Netz, Datei, Bedienung) lässt nichts scheitern, außer der Autor hat an dieser Stelle eine Form gewählt, die scheitern darf.

| Was | Scheitert es | Stand |
| --- | --- | --- |
| Quelle fehlt, kommt zu spät, lädt noch | nein: letzter Wert, sonst Ersatz, sonst der neutrale; dazu der Status | entschieden (NE1 Punkt 2) |
| Zugriff in eine Liste, Suche, `get` | nein: `Option`, der Compiler verlangt die Behandlung | entschieden (NE1 Punkt 1, N19.6, N31.8) |
| Text von außen lesen | nein: `Result` | entschieden |
| Rechnen mit Fließkomma | nein: NaN und Inf sind Werte | entschieden; was aus NaN wird: 6.5 |
| Warten mit Zeitlimit | nein: `Option` | entschieden (5.2b, Folge 4) |
| doppelter Schlüssel, voller Pool, verpasste Frist | nein: festgelegtes Ergebnis, Warnung zur Laufzeit | entschieden (5.2b, Folge 1) |
| Ganzzahl-Division und `mod` durch null | Vorschlag: nein, Ergebnis 0 mit Warnung zur Laufzeit; wer scheitern will, nimmt eine Form mit `!` | neu; beantwortet P11 in der Richtung, Namen an NM |
| Fließkomma in Ganzzahl (NaN, außerhalb des Bereichs) | Vorschlag: nein, begrenzt auf den Bereich, NaN wird 0, Warnung zur Laufzeit | neu; an NM |
| Zugriff mit Randregel `(at xs i :edge :wrap)`, `:clamp` | nein; dieselben Wörter wie bei Rastern (E9 Regel 3) | neu; Vormerkung aus W4 ("möglichst mit derselben Wortfamilie wie die Randregel"); an NM |
| Größe oder Format einer Quelle weicht ab | Vorschlag: nein. Eine Quelle liefert in der deklarierten Größe; weicht das Gerät ab, passt der Host an und sagt es im Status | neu; schließt eine Lücke zu E9 Regel 5; an NJ, NG |
| Wert einer Quelle ist NaN oder Inf | Vorschlag: kommt nicht ins Programm; die Quelle hält ihren letzten gültigen Wert und sagt es im Status | neu; an NG, mit 6.5 |
| `at!`, `last!` und andere Formen mit `!`; `raise` | ja: Der Autor verlangt es | entschieden (NE3) |
| zwei Raster, deren Größe erst zur Laufzeit feststeht, werden verknüpft | ja (E9 Regel 5); `check` zeigt die Stelle | entschieden; kein `!` im Text, deshalb hier genannt |
| Rekursionstiefe, Zeitgrenze im Tick | ja: eine Grenze | entschieden (kern.md 3 Nummer 6); Zeitgrenze 6.6 |
| Defekt: nativer Code, GPU-Treiber, Fehler in der Runtime | ja, überall möglich | 6.4 |

Damit gilt: Ein Programm ohne `!` und ohne `raise` scheitert nur an einer Größe, die erst zur Laufzeit feststeht, an einer Grenze oder an einem Defekt. `check` sagt es je Ausgang: entweder "kann nur durch einen Defekt stehen", oder die Liste der Stellen (5.2a, `check` Punkt 1; im Preflight für `:show` und `:installation` als Warnung).

**Falsche Werte scheitern nicht, sie fließen.** Ein Sensor, der Unsinn liefert, hält nichts an; er liefert ein falsches Bild. Dagegen stehen: an der Quelle ein gültiger Bereich (an NJ: `:range` gibt es an `Control`), an der Stelle `clamp` und `(finite x ersatz)`, und am Zustand 6.5.

#### Teil B: Wenn ein Fehler trotzdem anhält

**Vier Arten** (Beispiele berichtigt). Der Compiler kennt, wovon ein Ursprung abhängt: Eingänge und Zellen. Die Schrittfunktion ist rein: Ändert sich davon nichts, scheitert der Ursprung wieder.

| Art | Beispiel | Woran die Runtime sie erkennt | Hilft ein Neubeginn |
| --- | --- | --- | --- |
| kommt und geht | `(at! palette (mod schritt 5))` bei vier Einträgen | scheitert nicht bei jeder Auswertung | nein |
| hängt an einem Eingang | `(at! palette (control index))`, der Regler steht zu hoch | scheitert bei jeder Auswertung; der Ursprung hängt von einem Eingang ab | nein; es löst sich mit dem Eingang |
| steckt fest | eine Zelle hält einen Index außerhalb der Liste, und ihr neuer Wert braucht den Zugriff, der scheitert | scheitert bei jeder Auswertung; der Ursprung hängt nur von Zellen ab, die sich ohne ihn nicht mehr ändern | ja |
| scheitert immer | ein Zweig mit einem Fehler wird mit Cue 7 zum ersten Mal aktiv; ein nativer Operator mit einem Defekt | scheitert bei jeder Auswertung; hängt von nichts ab, das sich ändert | nein; bei einem Defekt hilft manchmal der Neubeginn des Operators (6.4) |

**Einheiten.** Von selbst beginnt nie eine einzelne Zelle neu, sondern eine Einheit, die allein neu beginnen kann, weil ihr Anfang zum gewöhnlichen Betrieb gehört:
1. ein Element eines `for-each` (ein neuer Schlüssel beginnt ohnehin frisch),
2. eine Region, die der Autor dafür markiert hat (neu, Wort offen; im Graph eine Region wie die Try-Region). Sie heilt sich nach ihrem eigenen Text und in jedem Modus gleich; der Host fasst sie nicht an (Entscheidung, Punkt 4),
3. die Island (wie beim Einschalten),
4. der Host (Neustart; den gibt es schon: Schutz gegen Absturzschleifen aus E6, Fallback-Prozess im Blueprint).

Einzelne Zellen zurückzusetzen bleibt eine Aktion von Hand: Wer es tut, sieht, was er trennt (Orte ohne ihre Geschwindigkeiten).

**Was bleibt.** Nie von selbst angefasst wird, was auch ein Aus- und Einschalten überstanden hätte, und was geschützt ist: `Stored`, Zustand einer Island mit `:resume`, die exakte Welt (sie kommt aus dem Journal wieder), `:keep`. Hängt der Fehler daran, hält die Einheit, und es wird gemeldet. Der Autor kann pro Island im Voraus erlauben, dass im Notfall auch das neu beginnt (B1 Regel 3 kennt die Bestätigung im Voraus für das Einspielen auf eine Installation).

**Die Leiter.** Jede Stufe hat eine Wartezeit, wachsende Abstände und eine Grenze für die Zahl der Versuche; jede steht als Eintrag des Hosts im Journal und wird gemeldet.

| Stufe | Was geschieht | Hilft gegen |
| --- | --- | --- |
| 0 | Nur was den Wert braucht, hält; andere Islands laufen (5.2b) | alles, sofort |
| 1 | Der Ausgang zeigt seinen Ersatz nach `:fallback` (6.3) | was das Publikum sieht, bei jeder Art |
| 2 | Liegt nach einem Rückfall ein Stand von T, wird er genommen (N17 Punkt 1) | Zustand, den die neue Fassung verdorben hat |
| 3 | Die kleinste Einheit um den Ursprung beginnt neu; hilft es nicht, die nächstgrößere, bis zur Island | "steckt fest" |
| 4 | Neustart des Hosts über den Watchdog | Defekte in nativem Code, Treiber, Speicher |
| 5 | Benachrichtigen (`defhealth`) | alles, was bleibt |

Die Stufen 2 und 3 greifen nur, wenn Zustand unter dem ist, wovon der Ursprung abhängt. Bei "hängt an einem Eingang" und "scheitert immer" bleiben 0, 1 und 5.

**Nach Modus.**

| | `:develop` | `:rehearsal`, `:show` | `:installation` |
| --- | --- | --- | --- |
| Stufe 1, Ersatz am Ausgang | nein, der Ausgang hält | nach 6.3 | nach 6.3 |
| Stufe 2, Stand von T | angeboten | angeboten | von selbst |
| Stufe 3, Einheit beginnt neu | angeboten | von selbst, wenn ihr Zustand nur in Bild oder Klang wirkt; sonst gezeigt und angeboten, mit Warnung | von selbst |
| Stufe 4, Neustart des Hosts | nein | nach Venue (NL) | von selbst |
| Stufe 5 | Meldung im Editor | Meldung am Pult | Benachrichtigung |
| abschaltbar | entfällt | im Projekt, an der Island, am Pult | im Projekt, an der Island |

(Geändert mit der Entscheidung: `:rehearsal` steht bei `:show`, nicht bei `:develop`.) "Wirkt nur in Bild oder Klang" leitet der Compiler ab: Vom Zustand der Einheit führt kein Weg zu einem `send` an ein Gerät, zu einem `Save`, zu einem Event oder in die exakte Welt (dieselbe Ableitung wie für die Warnung in N16). Der Modus ist die Ansage: Wer `:installation` wählt, sagt "läuft allein". Das Verhalten des Hosts wechselt mit dem Modus, die Schrittfunktion nicht (Grundsatz aus 5.2a); im Replay stehen die Einträge des Hosts wie die eines Menschen.

**Warum die Einwände der ersten Fassung für `:installation` nicht tragen.**
- "Fester Zustand, der neu beginnt, kann nach außen wirken": Er wirkt wie beim Einschalten, und das muss eine Installation aushalten. B1 Regel 4 nimmt die Kanten ohnehin heraus.
- "Ein Versuch lässt sich nicht zurücknehmen": stimmt; deshalb Wartezeit, Grenze und Meldung, und der alte Wert bleibt als Stand liegen.
- "Die Runtime weiß nicht, was der Autor für entbehrlich hält": Sie weiß, was er für unentbehrlich erklärt hat (`Stored`, `:resume`, `:exact`, `:keep`). Angesagt wird also, was bleiben muss, nicht, was gehen darf.
- "In `:develop` will man den Fehler sehen": bleibt; dort geschieht nichts von selbst.

#### Teil C: Was "ansagen" heißt

| Wo | Was man damit sagt | Ohne diese Ansage |
| --- | --- | --- |
| an der Stelle: `!`, `raise` | Hier darf das Programm scheitern | Daten lassen nichts scheitern (Teil A) |
| an der Stelle: `(try e :else y)`, `(try e :hold start)` | Scheitert es hier, gilt das | Was den Wert braucht, wartet |
| am Zustand: `Stored`, `:resume`, `:exact`, `:keep` | Das muss bleiben | darf in `:installation` mit seiner Einheit neu beginnen |
| um eine Region (neu, Wort offen) | Das darf allein neu beginnen | Einheit ist das Element oder die Island |
| an der Island (neu, Wort offen) | die Leiter abschalten, andere Zeiten, oder im Notfall auch Bleibendes neu beginnen lassen | Vorgabe des Modus |
| am Ausgang: `:fallback` | was das Publikum inzwischen sieht | Vorgabe nach 6.3 |
| am Projekt: der Modus | läuft allein, oder Menschen sind da | |
| im Betrieb: `defhealth`, Bindungen | wer benachrichtigt wird; Zurücksetzen auf einer Taste | Meldung |

**Von Hand** (wie in der ersten Fassung): "Zustand zurücksetzen" wird am Fehler angeboten, mit einem Umfang: die Einheit, oder die Zellen, von denen der Ursprung abhängt. Das Werkzeug zeigt vorher, was neu beginnt, und warnt, wenn etwas davon Events faltet oder eine Wirkung nach außen steuert. Der alte Wert bleibt als Stand liegen (N18). Die Aktion steht im Journal. Wer darf, folgt N20.

**Durchgespielt: eine Installation, für die niemand etwas angesagt hat.**
1. Der Sensor fällt aus: Die Quelle hält ihren letzten Wert, der Status sagt es. Nichts scheitert.
2. Der Sensor liefert 9999 statt 0 bis 7, als Index in eine Palette: `(at palette i)` ist eine `Option`, der Compiler hat einen Ersatz verlangt; mit `:edge :wrap` bricht der Index um. Nichts scheitert.
3. Der Sensor liefert NaN: kommt nicht ins Programm (Teil A). Liefert er 0 und das Programm teilt dadurch: Inf, ein Wert; ob er sich in einer Rückkopplung festsetzt, ist 6.5.
4. Der Autor hat `(at! palette i)` geschrieben, ungefangen: `check` hat vor dem Einspielen gewarnt ("hier kann `wall` stehen"). Solange der Index falsch ist, wartet diese Ebene, alles andere läuft; nach 6.3 zeigt der Ausgang seinen Ersatz; mit dem Sensor kommt die Ebene zurück. Ein Neubeginn hülfe nicht und geschieht nicht.
5. Eine Simulation auf der CPU läuft aus ihrer Liste und steckt fest: Nach der Wartezeit beginnt das Element neu, sonst die Island; die Meldung geht hinaus. Niemand muss kommen.
6. Dasselbe in einer Island mit `:resume`: Sie hält; Ausgang auf Ersatz; Benachrichtigung. `check` hat vorher gesagt, dass diese Island im Notfall stehen bleibt, solange der Autor den Neubeginn nicht erlaubt.
7. Ein nativer Operator bricht in jedem Tick ab: 6.4 (sein eigener Zustand beginnt neu), dann die Island, dann der Host.
8. Die Kamera liefert nach einem Neustart eine andere Auflösung: Der Host passt an die deklarierte Größe an und sagt es im Status. Ohne diese Regel scheiterte jede Verknüpfung mit einem anderen Raster (E9 Regel 5), und kein Neubeginn hülfe.
9. Ein Automat wartet für immer auf ein Event, das nie kommt: kein Fehler, also keine Leiter. Das fängt nur eine Regel in `defhealth` ("Ausgang unverändert seit zehn Minuten").
10. Stromausfall: Start wie immer; `Stored` und `:resume` sind da.

**Durchgespielt: Show und Entwicklung.**
- `:show`, eine Partikel-Ebene auf der CPU steckt fest: Ihr Zustand wirkt nur ins Bild, also beginnt sie nach der Wartezeit neu; Meldung am Pult.
- `:show`, der Automat `betrieb` in `16` steckt fest: Er steuert das Saallicht. Nichts von selbst; am Pult angeboten, mit Warnung. (Liegt er in einer `:exact`-Island, wie N16 es für Logik empfiehlt, ohnehin nur ein Mensch.)
- `:develop`: Der Fehler steht mit seinem Zustand da; alles wird angeboten, nichts geschieht.
- Agent über MCP: liest Art, Einheit und Umfang als Daten; darf in `:develop` festen Zustand zurücksetzen (N20).

**Vergleich.**
- vvvv beta: Beim Zugriff auf Slices wird modulo der eigenen Länge gezählt; einen Index außerhalb gibt es dort nicht.
- Installationen mit vvvv und TouchDesigner werden von außen am Leben gehalten: Rechner so einrichten, dass Aus- und Einschalten genügt (Rat im vvvv-Forum für ein Museum); Watchdog-Skripte und Dienste, die einen abgestürzten Prozess neu starten und den Status melden. Die Einheit ist dort immer der ganze Prozess.
- Erlang/OTP: Neubeginn in einem Baum von Einheiten, mit Grenze für die Zahl der Versuche in einem Zeitraum, dann die nächsthöhere Einheit (Quelle in 5.2a).

**Was das an Entschiedenem ändert (ausdrücklich).**
- N16 ("Fester und geschützter Zustand wird nie von selbst ersetzt") und N20 (der Editor gibt festen Zustand in `:show` nie von selbst auf): Bei einem Fehler, der feststeckt, beginnt fester Zustand mit seiner Einheit von selbst neu: in `:installation` immer, in `:rehearsal` und `:show` nur, wenn er nur in Bild oder Klang wirkt; abschaltbar. Geschützter und exakter Zustand weiter nie von selbst.
- N17 Punkt 1: In `:installation` wird der Stand von T von selbst genommen, sonst angeboten.
- 5.2a, Ort 3: bleibt, wie entschieden ("wenige Optionen mit Vorgabe pro Modus"); die erste Fassung von 6.2 wich davon ab, diese nicht mehr.
- P11 (Ganzzahl-Division): Richtung "festgelegtes Ergebnis mit Warnung".
- E9 Regel 5: unverändert; eine Quelle kann sie nicht mehr auslösen.
- NE1 Punkt 2: Eine Quelle liefert einen gültigen Wert in ihrer deklarierten Größe.
- W4, Vormerkung: `at` mit Randregel.

**Offen dazu.** Wörter für die Region, die Angabe an der Island und die Aktion im Betrieb; Wartezeiten und Grenzen (Zahlen an die Venue); wie der Compiler "wirkt nur in Bild oder Klang" über Ports hinweg ableitet; nach einem Update als weitere Stufe die vorige Fassung (an NL).

**Quellen.**
- vvvv, Patching with Spreads: https://vvvv.org/node/187448
- vvvv-Forum, Installation im Museum: https://vvvv.org/node/23681
- TouchDesigner, Watchdog: https://derivative.ca/community-post/asset/watchdog/69401 ; Owlette: https://theexperiential.github.io/owlette/dashboard/process-management

### 6.3 Ausgang und Geräte ohne Wert (entschieden am 02.12.2026; Punkte 2 und 11 in zweiter Fassung)

**Entscheidung.** Johannes am 02.12.2026: "ja", nachdem die Punkte 2 und 11 auf seine Bitte genau durchdacht und erklärt waren. Es gilt der Vorschlag unten mit der zweiten Fassung dieser beiden Punkte. Nachgetragen in `nd-abschluss.md` (Nachträge), `korpus/befunde.md`, `abgleich.md`, `kern.md` (10.3) und `korpus/stand.md`.

**Frage.** Was sieht und hört das Publikum, und was tun Geräte, wenn bei ihnen kein neuer Wert ankommt.

**Ausgangslage.**
- 5.2b Regel 6 (entschieden): Ein Ausgang ohne Wert zeigt sein letztes Bild; eine Wirkung ohne Wert bleibt aus; ein Wert-Port behält, ein Event-Port sendet nichts.
- v0.2, Ausgangsstufe: Jeder Ausgang hat hinter dem Rendering eine Stufe mit `output-master`, `output-blackout`, `output-freeze` und Standbild; sie wird direkt angesteuert, nicht über das Journal, und wird nie geschützt. `:fallback` pro Ausgang, zum Beispiel `[:last-frame 2.0 (still "notbild.png") :black]`, "greift nur bei technischem Ausfall"; ein Fallback-Prozess zeigt das Notbild hinter dem Hauptfenster (Blueprint v4 §3).
- 6.1b G6 (entschieden): Was "ohne Wert" an einem Gerät heißt, sagt das Gerät; ein Strom wird weiter gesendet; wo Halten falsch oder gefährlich ist, nennt die Deklaration, was nach welcher Zeit gilt. Die Einzelheiten gehören hierher, für alle Senken.
- 6.2 (entschieden): Der Ersatz am Ausgang ist Stufe 1 der Leiter; in `:develop` hält der Ausgang, in `:rehearsal`, `:show` und `:installation` gilt 6.3.
- W9: Ausgänge blenden über; der Ton über einen Block.

**Wann ein Ausgang keinen neuen Wert hat.** Ein ungefangener Fehler auf seinem Weg (5.2b); in `:develop` eine Baustelle oder etwas, das noch vorbereitet wird (6.1a, 6.1b); die Island liefert nicht (Hänger, Verlust des GPU-Geräts, anhaltender Rückstand); der Host ist abgestürzt; niemand im Programm schreibt den Ausgang; der Start vor dem ersten Bild. Eine fehlende Quelle gehört nicht dazu: Sie liefert einen Wert und ihren Status, und das Programm entscheidet.

**Vorschlag.**
1. Eine Regel für jede Ursache. Es zählt nur, seit wann der Ausgang kein neues Bild bekommen hat. Die Trennung aus v0.2 ("nur bei technischem Ausfall") entfällt: Dem Publikum ist gleich, warum das Bild steht, und zwei Mechanismen müsste man zweimal proben.
2. Ohne Angabe (zweite Fassung, siehe "Zu den beiden Fragen" unten). Der Ausgang hält zuerst immer sein letztes Bild und sendet es weiter (der Projektor verliert kein Signal); gab es noch kein Bild, ist er schwarz. Danach nach Modus: In `:develop`, `:rehearsal` und `:show` hält er ohne Ende. In `:installation` hält er eine Zeit (Vorgabe 30 Sekunden, länger als die Leiter aus 6.2 braucht) und blendet dann langsam nach Schwarz; die Vorgabe dort ist also die Kette `[:last-frame 30.0 :black]`. Wer etwas anderes will, sagt es mit Punkt 3. (Erste Fassung: halten ohne Ende in jedem Modus.)
3. `:fallback` am Ausgang (in der Venue) ist eine Kette aus Schritten mit Dauer: `:last-frame t`, `(still datei)`, `:black`; der letzte Schritt gilt ohne Ende. Übergänge blenden (Vorgabe eine halbe Sekunde). Die Kette gilt in `:rehearsal`, `:show` und `:installation` gleich; in `:develop` hält der Ausgang immer, damit beim Patchen kein Notbild aufspringt.
4. Kommt wieder ein Bild, blendet der Ausgang zurück (W9), kein harter Schnitt.
5. Von Hand geht die Ausgangsstufe immer vor (Blackout, Freeze, Standbild), in jedem Modus, ungeschützt (v0.2).
6. Klang hält nie. Ohne neuen Wert blendet der Ausgang in wenigen Millisekunden aus, höchstens über einen Block, und bei der Rückkehr über einen Block ein. Ein gehaltenes Klang-Signal wäre ein Dauerton oder eine Schleife.
7. Andere Senken tragen dasselbe Wort `:fallback` an ihrer Deklaration. Ohne Angabe gilt nach Art des Geräts (Liste an NJ):

   | Art | Ohne Angabe |
   | --- | --- |
   | Strom mit Zustand: Bild nach außen (NDI, Spout), DMX über Art-Net und sACN | weiter senden mit dem letzten Wert, ohne Ende |
   | Klang | ausblenden (Punkt 6) |
   | Ereignisse und Befehle: OSC, MIDI-Befehle, Gerätesteuerung, `Save` | nichts senden |
   | Paare aus An und Aus: gehaltene MIDI-Noten | nach kurzer Zeit "alle Noten aus" |
   | Geräte, bei denen Halten gefährlich ist: Laser, Motoren, Nebel, Pyrotechnik | keine Vorgabe: Die Deklaration muss einen sicheren Zustand und eine Zeit nennen; fehlt beides, meldet `check` es im Preflight als Fehler |

8. Fuga ersetzt keine Sicherheitskette aus Hardware. Stürzt der Host ab, sendet niemand mehr; was ein Gerät dann tut, bestimmt das Gerät.
9. Stürzt der Host ab, zeigt der Fallback-Prozess das Standbild oder Schwarz aus der Kette; das letzte Bild gibt es dann nicht mehr (zwischen Prozessen wird keine Textur geteilt, Blueprint v4 §3).
10. Zeiten zur Leiter aus 6.2: Der Neubeginn einer Einheit wartet kürzer, als der Ausgang hält; sonst sieht das Publikum das Notbild, bevor der Versuch gemacht ist. `check` gibt einen Hinweis, wenn die Zeiten anders stehen.
11. Ebenen (zweite Fassung, siehe unten). `over` und die anderen Operatoren, mit denen im Korpus geschichtet wird, fangen nichts; sie brauchen alle ihre Argumente (5.2b Regel 2, 5.2a). Stattdessen:
    - (a) An der Ebene sagen, was bei einem Fehler gilt: `(try ebene :else leer)` (fällt weg), `(try ebene :hold leer)` (hält ihr letztes Bild), oder nichts (das Ganze wartet). Im Graph ist das ein Menü am Eingang (5.2a, entschieden).
    - (b) `check` nennt im Preflight für `:rehearsal`, `:show` und `:installation` jede Ebene auf dem Weg zu einem Ausgang, die nichts sagt, und bietet an, es für alle auf einmal in den Text zu schreiben.
    - (c) Eine eigene Form für unabhängige Ebenen, als Umschreibung auf (a): Wer sie schreibt, sagt, dass jede Ebene für sich scheitern darf; Vorgabe je Ebene "fällt weg", an der einzelnen Ebene `:hold`. Name und Gestalt an NK, wo `compose` aus v0.2 ohnehin offen ist (`abgleich.md`: "`defcompose` mit `layer`, `stack` ... offen NK").
    - Für uns: In `(output julia (over canvas (pen-overlay huion)))` gehört `:hold` an `canvas`, damit Julias Stift nicht einfriert, wenn der Weg zu `canvas` scheitert.
    - (Erste Fassung: Die Form zum Schichten fängt jede Ebene von selbst; ob `over` dazugehört, blieb offen.)
12. `check`, als Hinweis im Preflight für `:installation`: Ausgänge ohne `:fallback`.

**Zu den beiden Fragen (Johannes am 02.12.: "das bitte nochmal genau durchdenken und erklären").**

Frage 1: Soll "halten ohne Ende" die Vorgabe sein, auch in der Installation? Gemeint ist der Fall, dass der ganze Ausgang kein neues Bild mehr bekommt und der Autor nichts angegeben hat. Der Ablauf hat drei Abschnitte: sofort hält der Ausgang (immer richtig, sonst flackert er bei jedem kurzen Fehler); in den folgenden Sekunden versucht die Leiter aus 6.2, das Bild zurückzubringen; hilft nichts, bleibt ein Dauerzustand, bis jemand kommt. Nur um diesen Dauerzustand geht es.

| Dauerzustand | Wie es aussieht | Folge |
| --- | --- | --- |
| letztes Bild steht | wie ein Standbild; bei einem bewegten oder interaktiven Stück wie "kaputt", aber oft unbemerkt | Das Personal merkt es spät oder nie. Das Bild ist zufällig: ein halber Übergang, das Bild eines Besuchers. Auf OLED und LED brennt ein stehendes Bild über Tage ein |
| Schwarz | wie ausgeschaltet | fällt dem Personal auf; Aus- und Einschalten liegt nahe, und dafür ist die Installation gebaut (6.2) |
| eigenes Notbild oder Leerlauf | wie beabsichtigt | das Beste, braucht aber eine Angabe (`:fallback`) |

Dazu kommt: Nach einem Neustart des Hosts (Stufe 4) und nach einem Absturz gibt es kein letztes Bild mehr; dort endet die Installation ohnehin in Schwarz oder im Standbild des Fallback-Prozesses. Mit "halten ohne Ende" hinge der Dauerzustand davon ab, ob neu gestartet wurde. In der Show ist es umgekehrt: Dort ist plötzliches Schwarz das Schlimmste, und der Mensch am Pult hat Blackout und Standbild selbst in der Hand. Deshalb die zweite Fassung von Punkt 2: in der Show halten ohne Ende, in der Installation erst halten, dann Schwarz.

Frage 2: Sollen Ebenen einzeln fangen? Gemeint ist: Nach 5.2b braucht ein Operator alle seine Argumente. In `(over hintergrund funken)` hat `over` keinen Wert, sobald `funken` scheitert; der Ausgang dahinter hält, und das ganze Bild steht, obwohl `hintergrund` in Ordnung ist. "Einzeln fangen" hieße, dass `funken` wegfällt und `hintergrund` weiterläuft. Eine Ebene scheitert selten: Im GPU-Körper kann nichts scheitern (5.2b, Folge 3); es trifft Ebenen, deren Parameter auf der CPU scheitern (`at!`, ein nativer Operator mit Defekt).

Gegen die erste Fassung (die Form zum Schichten fängt von selbst) spricht dreierlei. Erstens: Im Korpus wird mit `over` geschichtet (14-mal), und `over` ist ein Operator; finge er, gälte "ein Operator braucht alle seine Argumente" für genau einen Operator nicht, und für `mix` oder `+` müsste man es einzeln lernen. Zweitens: Der richtige Ersatz hängt von der Ebene ab. Fällt eine Verzierung weg, merkt es kaum jemand; fällt der Träger weg (die Leinwand), schweben die Funken auf Schwarz, und das ist schlimmer als ein stehendes Bild. Eine Vorgabe für alle Ebenen ist für eine davon falsch. Drittens: Was gefangen wird, soll im Text stehen (5.2a), damit Mensch und LLM das Verhalten aus dem Text lesen. Deshalb die zweite Fassung von Punkt 11: `over` bleibt streng; die Robustheit kommt aus der Angabe an der Ebene, aus `check`, das vor der Show alle Ebenen ohne Angabe nennt und sie auf Wunsch auf einmal fängt, und aus einer eigenen Form, die "unabhängige Ebenen" bedeutet.

**Durchgespielt.**
- Show, eine Ebene von fünf scheitert: Hat sie `:else` oder steht sie in der Form für unabhängige Ebenen, fällt sie weg, und vier laufen; am Pult steht, welche. Sagt sie nichts, steht das Bild, und `check` hatte es vor der Show genannt (Punkt 11). Nach 6.2 beginnt ihre Einheit nach der Wartezeit neu, wenn sie nur ins Bild wirkt.
- Show, der ganze Weg zur Wand scheitert, ohne `:fallback`: Die Wand hält ihr letztes Bild; der Projektor bekommt weiter ein Signal. Am Pult: Blackout oder Standbild von Hand.
- Dasselbe mit `[:last-frame 2.0 (still "pause.png")]`: zwei Sekunden Stand, dann blendet das Standbild ein; kommt das Bild wieder, blendet es zurück.
- Installation, alles Heilen hat nicht geholfen: Ohne Angabe blendet der Ausgang nach 30 Sekunden nach Schwarz; mit `:fallback` zeigt er den letzten Schritt seiner Kette. Die Benachrichtigung ist draußen (6.2, Stufe 5).
- Der Host stürzt ab: Der Fallback-Prozess zeigt das Standbild; nach dem Neustart blendet das Programm ein.
- Der Weg zu einem DMX-Universum wartet: Die Lampen bleiben, wie sie sind; mit `:fallback [(hold 5.0) (scene notlicht)]` gehen sie nach fünf Sekunden auf das Notlicht (Schreibweise offen).
- Der Weg zum Klang scheitert für einen halben Block: ein kurzes Aus- und Einblenden, kein Knacken.
- Ein Laser ohne `:fallback`: `check` lehnt das Einspielen für `:show` ab.
- `:develop`, ein Loch auf dem Weg zur Wand: Die Wand hält, kein Notbild (6.1a).

**Was das an Entschiedenem ändert (ausdrücklich).**
- v0.2 ("`:fallback` greift nur bei technischem Ausfall"): gilt für jede Ursache (Punkt 1).
- 5.2b Regel 6: unverändert; "zeigt sein letztes Bild" ist der erste Schritt der Kette und die Vorgabe.
- 5.2a ("Nicht am Operator: Ob gefangen wird, steht dort, wo aufgerufen wird"): bleibt ohne Ausnahme (zweite Fassung von Punkt 11); eine Form für unabhängige Ebenen ist eine Umschreibung, deren Name es sagt, wie für `hud` schon vorgemerkt.
- 6.1b G6: ausgeführt in den Punkten 6 bis 8.

**Offen dazu.** Schreibweise der Kette an Geräten; ob ein Film als Schritt der Kette geht (an NK); die Liste der Gerätearten und was als gefährlich gilt (an NJ); Name und Gestalt der Form für unabhängige Ebenen (an NK, mit `compose`); die Zeit bis Schwarz in `:installation`.

### 6.4 Defekte: nativer Code, GPU, Verlust des Geräts, eine Kopie (zweite Fassung; entschieden am 02.12.2026 mit den Präzisierungen der letzten Prüfung)

**Entscheidung.** Johannes am 02.12.2026 zur zweiten Fassung: "ja passt so glaube ich ... ein letztes mal auf Fehlannahmen und Designfehler prüfen ... aber sollte passen". Es gilt der Vorschlag unten in der zweiten Fassung, mit den Präzisierungen aus der letzten Prüfung. Wo eine Präzisierung dem Text unten widerspricht, gilt sie. Die Präzisierungen, darunter die Änderung an 6.1 (L8), hat Johannes am 02.12. gesehen und bestätigt: "ok das nehmen wir so".

**Letzte Prüfung auf Fehlannahmen und Designfehler (02.12.), Johannes ausdrücklich genannt.**

Drei Punkte ändern den Vorschlag:
- L1, Fehlannahme in Punkt 5 ("GPU-Bestand geht auf seinen letzten gültigen Wert, doppelt gepuffert"). wgpu legt nicht fest, ob ein Fehler sofort oder später gemeldet wird; es hängt am Backend. Kommt er einen Tick später, hat der nächste Tick den vorigen Wert schon überschrieben, und mit zwei Puffern ist kein gültiger mehr da. Es gilt: Ein neuer GPU-Wert wird erst gültig, wenn feststeht, dass sein Pass ohne Fehler durchlief; bis dahin hält die Runtime den vorigen. Wie (dritte Generation oder Warten auf die Meldung), ist eine Vorgabe an den Blueprint und ein Spike. Betrifft auch den Wortlaut von NE4.
- L2, Fehlannahme in Punkt 5 ("meist lässt sich eine Ressource nicht anlegen" als später Fehler). Ob Speicher und Größe reichen, prüft die Runtime selbst, bevor der Befehl hinausgeht, nach ihrem eigenen Budget (E18 Regel 10: wgpu misst nicht verlässlich) und nach den Grenzen des Geräts. Das ist kein später Fehler: Der Kernel hat sofort keinen Wert, wartet mit dem Grund und versucht es wieder; geschrieben wurde nichts, also bleibt aller Zustand, wie er war. Meldet das Gerät trotzdem fehlenden Speicher (das Budget ist eine Schätzung, andere Programme belegen auch), gilt dasselbe, und die Runtime berichtigt ihr Budget. Meldet es einen Validierungsfehler oder einen inneren Fehler, ist das ein Defekt der Engine oder des Treibers: Der Kernel bleibt gesperrt, bis er geändert ist. Kann nach einem Wechsel der Auflösung nicht neu angelegt werden, bleibt die alte Größe (E18 Regel 5).
- L3, Designfehler in den Punkten 5 und 6 (wiederholte Versuche nach einem Hänger der GPU). Windows setzt einen Treiber nach zwei Sekunden ohne Antwort zurück und beendet nach mehr als fünf solchen Resets in einer Minute das ganze System mit einem Bugcheck. Deshalb: (a) Ein Kernel, der im Verdacht steht, das Gerät verloren zu haben, wird nie von selbst wieder versucht, nur nach einer Änderung oder von Hand. Verdacht fällt nur auf etwas, das sich geändert hat und noch nicht lange läuft (Grenze: Blueprint); in einer Installation, an der niemand etwas ändert, wird deshalb nichts gesperrt. (b) Das Gerät wird in kurzer Zeit höchstens wenige Male neu angelegt (Zahl an den Blueprint, deutlich unter fünf in der Minute; ein Neustart des Hosts zählt mit). Danach zeigt der Ausgang seinen Ersatz (6.3), es wird benachrichtigt, und weitere Versuche gibt es nur in großen Abständen (Minuten): in `:installation` von selbst, sonst von Hand.

Was fehlte:
- L4, unbrauchbare Instanz in einer `:exact`-Island. Nativer Zustand in einer `:exact`-Island hat immer einen Snapshot, sonst wäre sie nicht exakt (`check`). Nach einem Abbruch wird die Instanz aus Snapshot und Replay auf den Stand vor dem Tick gebracht, von selbst und in jedem Modus, weil dabei nichts verloren geht (N16: Was sich neu rechnen lässt, darf von selbst ersetzt werden); die Island holt den Rückstand auf. Bricht sie im selben Tick wieder ab, gehört der Abbruch zur Geschichte: Er steht im Journal (Punkt 9), ihr Zustand bleibt der von davor (5.2b Regel 6), und im nächsten Tick läuft sie wieder. Bricht sie mehrmals in Folge ab, wird sie gesperrt, mit Eintrag im Journal, und ein Mensch entscheidet; frisch beginnt in `:exact` nichts von selbst (6.2 Punkt 5), außer die Island erlaubt es im Voraus. Ob die Island beim Wiederherstellen wartet oder ohne die Instanz weiterläuft (dann mit Einträgen im Journal), entscheidet NL.

Präzisierungen:
- L5. Neu beginnen heißt: eine neue Instanz anlegen, nicht `zurücksetzen` auf der unbrauchbaren aufrufen. Die alte wird freigegeben; bricht auch das ab, bleibt sie liegen, und die Meldung nennt das Leck. Die neue wird im Hintergrund vorbereitet (6.1b G2); "ein Bild Lücke" gilt nur, wenn das Anlegen billig ist. Der Zähler für die wachsenden Abstände fällt zurück, wenn die Instanz eine Weile ohne Abbruch gelaufen ist. Der zweite Versuch beginnt frisch, auch wenn es einen Snapshot gibt.
- L6. "Zustand als Wert" heißt: ein Fuga-Wert in einer Zelle, den der Operator nur liest, oder GPU-Bestand, den die Runtime doppelt puffert. Ein Rust-Wert mit innerer Veränderlichkeit oder mit Verweisen auf eigene Ressourcen zählt als undurchsichtig.
- L7. Ein Operator, der sich rein nennt, aber verborgenen gemeinsamen Zustand hat (ein Cache hinter einer Sperre), scheitert nach einem Abbruch überall und für immer. Das ist ein Defekt der Bibliothek; die Instanz neu anzulegen hilft nicht. Native Bibliotheken lassen sich im Betrieb nicht tauschen (E19 Regel 14), es bleibt der Neustart des Hosts; bei einer WASM-Komponente genügt eine neue Instanz. "Neuladen der Bibliothek" in Punkt 4 heißt deshalb: Neuladen einer WASM-Komponente.
- L8, zu 6.1 (entschieden; kleine Änderung). Bisher entschied nur die Zeit: Jeder neue ungefangene Fehler in der Bewährungszeit nahm den Swap zurück, auch einer, mit dem der Swap nichts zu tun haben kann (ein Decoder in einer anderen Island bricht in diesen Sekunden zufällig an einem kaputten Frame ab). Dazu kommt eine zweite Bedingung: Der Swap muss die Island des Ursprungs berührt haben. Berührt ist eine Island, die der Swap geändert hat (E19 Regel 5) oder die, direkt oder über andere, Werte von einer geänderten liest (Ports, Nachrichten, gemeinsamer Zustand). Ein Fehler oder Defekt mit Ursprung in einer unberührten Island nimmt den Swap nicht zurück; für ihn gilt 6.2. Der Verlust des GPU-Geräts nimmt einen Swap nur zurück, wenn dieser eine Island berührt hat, die auf der GPU rechnet. Absturz des Hosts und Hänger nehmen weiter immer zurück, weil sich ihre Ursache nicht eingrenzen lässt (ein Speicherfehler zeigt sich irgendwo). Wege außen herum, über Geräte, werden nicht verfolgt. Der Fall aus 6.1 ("der neue Code schickt Werte, an denen ein alter Ausdruck scheitert: Rückfall") bleibt, weil die Island des alten Ausdrucks dann berührt ist. Vorgabe an 6.6: Scheitert etwas an einer Zeitgrenze, weil der neue Code die Last erhöht hat, zählt das als Hänger, nicht als Fehler in einer unberührten Island.
- L9. Die Sicherung von GPU-Zustand ist kein eigener Mechanismus pro Zelle, sondern Teil des Snapshots der Island (ein Schnitt zu einem Tick; ihr CPU-Zustand kostet dabei fast nichts). `:keep` an GPU-Zustand heißt also: Die Island zieht in Abständen Snapshots, die diesen Zustand enthalten. Nach dem Verlust des Geräts kommt nur der GPU-Teil aus dem Snapshot; der CPU-Zustand ist der laufende und damit neuer. Den Unterschied sieht die Island als Sprung (Punkt 6).
- L10. Etwas, das zur Laufzeit gesperrt wurde, zählt bei einem späteren Swap nicht als neue Baustelle (6.1a F1 c: Kein Swap wird wegen etwas abgelehnt, das schon läuft).
- L11, Vorgaben an den Blueprint. Der Abbruch wird im Plugin selbst gefangen, weil ein Abwickeln über die Grenze der Bibliothek hinweg den Prozess beendet; was sich nicht fangen lässt (Stapelüberlauf, Speicherfehler), fällt unter Punkt 8. Die Spur aus Punkt 8 nennt den letzten Aufruf; bei einem Speicherfehler kann das ein Opfer sein, deshalb heißt es auch dort Verdacht. Der Wechsel auf die neuen Zellwerte am Ende eines Ticks ist ein einziger Schritt, damit ein Abbruch der Runtime nie einen halben Stand hinterlässt (Voraussetzung für Punkt 10). Nach dem Verlust des Geräts darf kein leeres Fenster des Hosts das Notbild des Fallback-Prozesses verdecken (Blueprint v4 §3: sein Fenster liegt hinter dem Hauptfenster); zu prüfen ist, ob der Fallback-Prozess einen Reset des Treibers selbst übersteht, wenn er dieselbe Karte benutzt.
- L12, zu Punkt 6 ("Der Ausgang zeigt inzwischen seine Kette"). Was ein Bildschirm während eines Resets des Treibers zeigt, bestimmt das Betriebssystem, meist kurz Schwarz; das kann Fuga nicht verhindern. Die Kette greift, sobald wieder ein Gerät da ist. Ein Ausgang als Strom (NDI) kann sein letztes Bild aus dem Hauptspeicher weiter senden.
- L13, Kosten. Ein Abbruch ist teuer (Abwickeln, Meldung). Bricht derselbe Aufruf sehr oft ab, etwa in einer Schleife über viele Elemente in jedem Tick, darf die Runtime ihn drosseln: eine Weile nicht aufrufen und als gesperrt mit Frist zeigen. Das gilt auch für reine Operatoren (Punkt 3 sagt nur, dass ihr Zustand keinen Grund zum Sperren gibt). Einzelheiten an 6.6.

Quellen zur Prüfung: wgpu, Fehler synchron oder asynchron je nach Backend: Dokumentation zu `wgpu::Error`, gelesen über https://docs.rs/flow-ngin/0.1.14/flow_ngin/enum.Error.html ; WebGPU-Header, welche Fehler asynchron kommen: https://webgpu-native.github.io/webgpu-headers/Errors.html ; Windows TDR (zwei Sekunden; mehr als fünf in einer Minute): https://learn.microsoft.com/en-us/windows-hardware/drivers/display/timeout-detection-and-recovery , https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/bug-check-0x116---video-tdr-failure , https://learn.microsoft.com/en-us/windows-hardware/drivers/display/tdr-registry-keys

**Frage.** Was geschieht, wenn etwas scheitert, das nicht vom Programm kommt.

**Ausgangslage.**
- 5.2b und P8: Ein Defekt in nativem Code kann überall auftreten, wird abgefangen und wie ein Fehler behandelt; er ist nicht vorhersehbar und trägt kein `!`. P10: Nativer Zustand ohne Snapshot (`:state :opaque :snapshot false` in `23`) lässt sich nicht zurückhalten. P12: Scheitert ein Tick einer `:exact`-Island aus einem Grund, der nicht aus Zustand, Eingängen, Werten und Fassung folgt, muss das im Journal stehen.
- v0.2: "Panics in nativen Nodes werden abgefangen; bei Wiederholung wird der Node-State zurückgesetzt." "Laufzeitfehler der GPU sind späte Fehler: Die Island rollt auf ihren letzten guten Zustand zurück." "Fehler nur auf einem Replikat führen in `:exact` zur Heilung statt zu lokalem Halten." Snapshots macht jeder Rechner lokal (`:snapshot {:at :sections :every t}`).
- Blueprint v4: Jeder Kernel läuft in `catch_unwind` (§5). Verlust des Geräts: Gerät und Ressourcen neu, Pipelines aus dem Cache, Zustand aus dem letzten lokalen Snapshot und dem Journal; "der verursachende Kernel wird gesperrt und mit ID gemeldet" (§3). Späte GPU-Fehler: zurück auf den letzten gültigen GPU-Zustand (§6 E). `check` meldet `:exact` an GPU-Zustand als Fehler (§9). Zwei Klassen von Plugins: native Bibliothek im selben Prozess, WASM abgeschottet.
- NE4 (entschieden): GPU-Bestand ist doppelt gepuffert; flüchtiger Zustand darf in place geschrieben werden und beginnt nach einem späten GPU-Fehler neu.
- E18, Vorgabe an NE: ob Bestand auf der GPU gegen Verlust des Geräts regelmäßig gesichert wird.
- 6.1 und 6.1b G4 (entschieden): Absturz und Verlust des Geräts nehmen in der Bewährungszeit einen Swap zurück; in `:develop` wird zuerst der Verursacher gesperrt. 6.2 (entschieden): die Leiter aus Einheiten, nach Modus.
- N16, Grenze c: Für einen Sprung gilt, was die Island angibt (`:continue`, `:reset`, `:preroll`), auch bei spätem Start.

**Vorschlag.**
1. Fehler oder Defekt. Ein nativer Operator, der laut seiner Beschreibung scheitern kann und einen Fehler zurückgibt, ist ein gewöhnlicher Fehler nach 5.2b; sein Zustand ist in Ordnung. Ein Defekt ist ein Abbruch, den niemand vorgesehen hat: ein Panic oder Trap in nativem Code, ein Fehler der GPU zur Laufzeit, ein Fehler in der Runtime selbst.
2. Für das Programm ist ein Defekt ein Fehler nach 5.2b: Was den Wert braucht, wartet; alles andere läuft. Gemeldet wird er immer und als Defekt, mit Operator, Version und festgehaltenem Tick, auch in der Show; er liegt in Code, den der Autor des Programms nicht geschrieben hat.
3. Was ein Abbruch vom Zustand übrig lässt (zweite Fassung; siehe "Zu den beiden Fragen" unten; dazu L6, L7, L13). Es hängt an der Art des Operators, nicht an der Zahl der Abbrüche:

   | Art | Beispiel | Nach einem Abbruch | Folge |
   | --- | --- | --- | --- |
   | rein | `fft-real`, `barcode` in `23` | nichts zu verderben | er scheitert, solange der Grund besteht, und läuft danach von selbst wieder; keine Sperre |
   | Zustand als Wert (der Operator bekommt den alten Zustand und gibt den neuen zurück; E18 Regel 6) | Filter, Zähler, kleine Simulationen | Der alte Wert ist heil, weil ihn die Runtime hält (5.2b Regel 6) | wie rein; keine Sperre, kein Verlust |
   | undurchsichtig und in place geändert (`:state :opaque`) | `lbm-step` in `23`, Decoder, alles um eine fremde Bibliothek | Der Zustand kann mitten in einer Änderung stehen geblieben sein; ob er noch stimmt, weiß niemand | unbrauchbar: Die Instanz wird nie wieder mit diesem Zustand aufgerufen. Ausnahme: Der Operator sagt in seiner Deklaration zu, dass er Abbrüche übersteht (Wort offen, an NJ) |

   Unbrauchbar heißt gesperrt: Die Instanz wird nicht ausgeführt und hat keinen Wert (wie eine Baustelle nach 6.1b G3), bis sie neu begonnen hat oder geändert ist. Grund: Rust selbst behandelt Daten nach einem Abbruch so (ein Mutex ist danach vergiftet); liegt eine fremde Bibliothek dahinter, kann der nächste Aufruf den Host mitreißen. (Erste Fassung: gesperrt wird alles, was Zustand hat, der den Abbruch miterlebt hat; die mittlere Zeile fehlte.)
4. Neubeginn des Gesperrten (zweite Fassung; dazu L4, L5, L7). Die Instanz ist die kleinste Einheit der Leiter aus 6.2, vor Element und Island. Der erste Neubeginn wartet nicht: Der Zustand ist ohnehin unbrauchbar, Warten rettet nichts. Danach wachsende Abstände und eine Grenze, damit ein Operator, der bei jeder Eingabe abbricht, nicht in jedem Tick neu angelegt wird. Sie beginnt mit ihrem letzten Snapshot, wenn sie einen hat, der vor dem Abbruch liegt, sonst frisch. Wer auslöst, folgt 6.2: in `:rehearsal` und `:show` von selbst, wenn der Zustand nur in Bild oder Klang wirkt, sonst gezeigt und auf einer Taste; in `:installation` von selbst; in `:develop` von Hand, durch Ändern oder durch Neuladen der Bibliothek, dazu eine sichtbare Einstellung der Werkzeuge "nach einem Abbruch von selbst neu beginnen". Das ersetzt v0.2 ("bei Wiederholung wird der Node-State zurückgesetzt"): v0.2 riefe einen Operator mit verdächtigem Zustand noch mehrmals auf, bevor es zurücksetzt. (Erste Fassung: Neubeginn erst nach der Wartezeit der Leiter; ein Decoder, der an einem Frame abbricht, wäre in der Show zwei Sekunden weg gewesen statt ein Bild.)
5. Späte GPU-Fehler (zweite Fassung; geändert durch L1, L2, L3). Meist lässt sich zur Laufzeit eine Ressource nicht anlegen: Der Speicher reicht nicht, oder eine Größe liegt über einer Grenze des Geräts. Dann wartet der Kernel mit dem Grund, wie in 6.1b G3, und versucht es nach der Leiter wieder; wird Speicher frei, läuft er. Selten ist es ein Fehler in erzeugtem Code; dann bleibt der Kernel gesperrt, bis er geändert ist, und die Meldung nennt es einen Defekt der Engine. In beiden Fällen geht GPU-Bestand auf seinen letzten gültigen Wert (doppelt gepuffert), und flüchtiger Zustand in place beginnt neu (NE4). Ein Bild, das schon hinausging, bleibt geschehen.
6. Verlust des GPU-Geräts (zweite Fassung; geändert durch L3; dazu L8, L9, L12). Gerät, Ressourcen und Pipelines werden neu angelegt (Vorrat). CPU-Zustand und die exakte Welt sind unberührt. Für das, was auf der GPU lag, gibt es drei Fälle:

   | Was | Beispiel | Nach dem Verlust |
   | --- | --- | --- |
   | wird in jedem Tick aus CPU-Zustand neu gerechnet | in `01` die Leinwand aus den Strichen | ist im nächsten Bild wieder da; nichts zu sichern |
   | flüchtiger Zustand | Spuren, Rückkopplungen, Simulationen | beginnt neu, nach der Angabe der Island für einen Sprung (`:continue`, `:reset`, `:preroll`; N16, Grenze c) |
   | geschützter Zustand (`:keep`) und anderer, für den eine Sicherung angegeben ist | eine Leinwand, die auf der GPU gemalt wird | kommt aus der letzten Sicherung (Punkt 7); was seither dazukam, behandelt die Island wie einen Sprung |

   Für die Island ist der Verlust damit dasselbe wie ein später Start. Der Ausgang zeigt inzwischen seine Kette (6.3; ein letztes Bild gibt es nicht, wenn das Fenster neu entsteht). Gibt es einen Verdächtigen (Vorgabe: der zuletzt geänderte Kernel unter denen, die liefen), wird er gesperrt, und die Meldung nennt ihn als Verdacht; hat sich nichts geändert, wird nichts gesperrt.
7. GPU-Zustand sichern (zweite Fassung; beantwortet die Frage aus E18; dazu L9). `:keep` an GPU-Zustand schließt die Sicherung ein: Die Runtime liest ihn in Abständen zurück (Vorgabe eine Minute, einstellbar; `explain` zeigt die Kosten). "Geschützt" soll auch gegen den Verlust des Geräts gelten, und wer `:keep` schreibt, hat die Kosten gewählt. Für anderen GPU-Zustand gibt es die Sicherung auf Wunsch (`:snapshot`, wie in v0.2); flüchtiger wird nie gesichert. Am sichersten bleibt, was gar keinen GPU-Zustand braucht, weil es aus CPU-Zustand gerechnet wird. (Erste Fassung: nichts von selbst, `check` gibt bei `:keep` nur einen Hinweis.)
8. Absturz des Hosts durch nativen Code (Speicherfehler, Abbruch ohne Panic; dazu L11). Der Host führt eine Spur, die einen Absturz übersteht: welcher native Aufruf und welche GPU-Pässe zuletzt liefen. Nach dem Neustart ist der Verursacher damit benannt und gesperrt (6.1b G4 a gilt dann auch für Abstürze). Eine WASM-Komponente kann den Host nicht mitreißen; ihr Trap ist ein Defekt nach Punkt 1. Vorgabe an den Blueprint.
9. `:exact`, Replay und Kopien (P12; dazu L4). Weicht in einer `:exact`-Island ein Tick wegen eines Defekts von dem ab, was Zustand, Eingänge, Werte und Fassung ergeben, und wird das nicht weggeheilt, steht es im Journal: welcher Ausdruck, in welchem Tick. Replay und Kopien übernehmen den Eintrag, statt selbst zu rechnen, damit alle dieselbe Geschichte haben (N1 Invariante 3). Eine Zeitgrenze, die ein Ergebnis ändert, soll es in `:exact` nicht geben (an 6.6: Überlast heißt dort Rückstand und Aufholen, nie Abbruch). Der Eintrag gehört zur Fassung und fällt beim Zurücknehmen eines Swap mit ihr. Scheitert nur eine Kopie und der Server nicht, wird die Kopie geheilt wie ein Nachzügler (Snapshot und Journal vom Server); das ist kein Ausfall und kein Grund für einen Rückfall (N17 Punkt 2). Wie eine Abweichung erkannt wird und was gilt, wenn der Server selbst scheitert, entscheidet NL; hier steht nur fest: Nach jedem Tick sind alle Kopien gleich.
10. Defekt der Runtime in einem Tick (zweite Fassung; dazu L11). Der Tick fehlt (keine Zelle bekommt einen neuen Wert). Die Island wird aus ihren Zellen neu aufgebaut, wie nach einem Swap auf dieselbe Fassung: Der Zustand liegt in den Zellen, nicht im Interpreter, und geht deshalb nicht verloren. Wiederholt es sich, gilt die Leiter ab der Island.
11. In der Bewährungszeit gilt 6.1 mit L8: Ein Defekt im neuen Code ist ein neuer ungefangener Fehler und nimmt den Swap zurück, außer in `:develop`.
12. Proben. Zu "Störungen proben" (6.2, Punkt 8) gehören auch ein Abbruch in einer nativen Instanz und der Verlust des GPU-Geräts.

**Zu den beiden Fragen (Johannes am 02.12.: "nochmal genau durchdenken").**

Frage 1: Soll schon beim ersten Abbruch gesperrt werden statt erst bei Wiederholung? Die Frage war falsch gestellt. Entscheidend ist nicht, der wievielte Abbruch es ist, sondern ob dem Zustand danach zu trauen ist (Tabelle in Punkt 3). Für reine Operatoren und für Zustand als Wert stellt sich die Frage nicht: Dort ist nichts verdorben, also wird weder gesperrt noch zurückgesetzt, und der Operator läuft von selbst wieder, sobald der Grund weg ist. Die erste Fassung hätte hier gesperrt und heilen Zustand weggeworfen (ein Abbruch kommt oft aus einer Prüfung der Eingabe, bevor irgendetwas geändert ist). Für undurchsichtigen Zustand in place gibt es drei Möglichkeiten: weiter aufrufen und bei Wiederholung zurücksetzen (v0.2), sperren und nach einer Wartezeit neu beginnen (erste Fassung), sofort neu beginnen (jetzt). v0.2 benutzt verdächtigen Zustand weiter; das kann falsche Bilder geben und bei fremden Bibliotheken den Host mitreißen. Die erste Fassung war sicher, ließ aber eine Lücke von Sekunden, wo ein Bild genügt. Sofort neu beginnen ist sicher und kurz; verloren geht nur, was ohnehin unbrauchbar war.

Frage 2: Soll GPU-Zustand nur auf Angabe gesichert werden? Gemeint ist der Fall, dass der Treiber die Karte zurücksetzt: Dann sind alle Raster weg. Die Tabelle in Punkt 6 trennt drei Fälle. Für den ersten und zweiten braucht es keine Sicherung. Für den dritten war die erste Fassung zu schwach: Wer `:keep` an eine Leinwand schreibt, die auf der GPU gemalt wird, erwartet, dass ein Reset des Treibers sie nicht löscht; ein Hinweis von `check` ändert nichts daran, dass sie weg wäre. Deshalb ist `:keep` selbst die Angabe. Die Kosten sind das Zurücklesen: bei einem Raster in 4K mit 16 Bit Float je Kanal rund 66 MB je Sicherung (3840 × 2160 × 8 Byte), einmal in der Minute. Offen bleibt der Verlust seit der letzten Sicherung; ob die Island ihn nachrechnet oder hinnimmt, sagt ihre Angabe für einen Sprung.

**Durchgespielt.**

| Was geschieht | Für das Programm | Danach |
| --- | --- | --- |
| Ein Decoder (nativ, undurchsichtiger Zustand) bricht an einem kaputten Frame ab | sein Aufruf hat in diesem Tick keinen Wert; die Ebene dahinter wartet oder fällt weg (6.3) | Show: beginnt sofort frisch, weil er nur ins Bild wirkt, also ein Bild Lücke; `:develop`: gesperrt, bis du klickst, änderst oder die Einstellung "von selbst" gesetzt ist |
| `fft-real` (rein) bricht bei einer bestimmten Eingabe ab | scheitert in diesem Tick | nicht gesperrt; scheitert, solange die Eingabe so bleibt ("hängt an einem Eingang") |
| `lbm-step` (`:snapshot false`) bricht ab | kein Wert | unbrauchbar; beginnt frisch (kein Snapshot); die Strömung fängt von vorn an |
| Ein Filter mit Zustand als Wert bricht an einer Eingabe ab | kein Wert in diesem Tick | nichts gesperrt, nichts verloren; mit der nächsten guten Eingabe läuft er mit seinem alten Zustand weiter |
| Für einen Kernel reicht zur Laufzeit der Speicher der GPU nicht | er wartet mit dem Grund; geschrieben wurde nichts, aller Zustand bleibt (L2) | neuer Versuch mit wachsenden Abständen; wird Speicher frei, läuft er |
| Der Treiber setzt die GPU zurück | CPU und `world` unberührt; alle Raster neu | Leinwand aus den Strichen im nächsten Bild wieder da; Spuren und Rückkopplungen nach der Angabe der Island; Zustand mit `:keep` aus der letzten Sicherung; Ausgang inzwischen auf seiner Kette |
| Eine native Bibliothek reißt den Host mit | Neustart; `:resume`, `Stored`, Journal | die Spur nennt den Aufruf; er ist gesperrt, das Programm läuft ohne ihn |
| Ein nativer Operator bricht in einer `:exact`-Island ab | kein Wert in diesem Tick; Eintrag im Journal | Replay und Kopien übernehmen den Eintrag |
| Nur Rechner b scheitert in `world` | b weicht ab | b wird geheilt wie ein Nachzügler; kein Rückfall |
| Ein Kernel lässt die GPU hängen, der Treiber setzt sie zurück, und das dreimal in kurzer Zeit (L3) | jedes Mal wie ein Verlust des Geräts | Hat sich kurz davor etwas geändert, ist es als Verdacht gesperrt und wird nicht von selbst versucht. Sonst nach wenigen Versuchen: Ersatz am Ausgang, Meldung, weitere Versuche nur im Abstand von Minuten |
| In der Bewährungszeit eines Swap, der nur `fx` ändert, bricht ein Decoder in `player` ab; `player` liest nichts von `fx` (L8) | der Decoder beginnt neu (Punkt 4) | kein Rückfall, der Swap bleibt |
| Eine Physik-Bibliothek (nativ, mit Snapshot) bricht in `world` (`:exact`) ab (L4) | `world` wartet; die Instanz kommt aus Snapshot und Replay zurück; `world` holt auf | bricht sie im selben Tick wieder ab: Eintrag im Journal, Zustand von davor, weiter im nächsten Tick |

**Was das an Entschiedenem ändert (ausdrücklich).**
- v0.2 ("bei Wiederholung wird der Node-State zurückgesetzt"): Nur undurchsichtiger Zustand in place wird unbrauchbar, und dann beginnt die Instanz sofort neu (Punkte 3 und 4).
- 6.2: Die Leiter bekommt vor dem Element eine weitere Einheit, die Instanz eines nativen Operators oder ein Kernel.
- 6.1b G4 a: gilt mit Punkt 8 auch nach einem Absturz des Hosts; "sperren" gilt nach einem Defekt in jedem Modus, nicht nur in `:develop`.
- E18, Vorgabe an NE: beantwortet mit Punkt 7 (`:keep` schließt die Sicherung ein; sonst auf Wunsch). N7 (`:keep`) bekommt damit eine zweite Wirkung auf der GPU. E6 (`:resume`: "GPU-Zustand auf Wunsch") bleibt.
- N17 Punkt 2 (eine Kopie ist kein Ausfall): bestätigt. P12: Punkt 9.
- 6.1 (entschieden): dazu die Bedingung aus L8. Der Swap muss die Island des Ursprungs berührt haben; der Verlust des Geräts zählt nur, wenn der Swap eine Island berührt hat, die auf der GPU rechnet.
- NE4 (Wortlaut): "doppelt gepuffert" heißt, dass der vorige Wert bleibt, bis feststeht, dass der neue ohne Fehler entstand (L1).
- Blueprint v4 §3 ("der verursachende Kernel wird gesperrt"): gesperrt wird auf Verdacht und nur, was sich geändert hat (Punkt 6, L3). §3 und §6 E ("späte GPU-Fehler führen zum Rollback"): Davon bleibt der Validierungsfehler; fehlender Speicher ist kein später Fehler (L2). Der NaN-Guard als später Fehler geht an 6.5.
- Unverändert: N13, N16.

**Offen dazu.** Das Wort für die Zusage "übersteht Abbrüche" und die beiden Formen nativen Zustands (NJ); wann ein Verdacht fällt (Blueprint); ob die Sperre einen Neustart des Hosts übersteht (Vorschlag: ja, in der Sitzung); der Abstand für `:snapshot` an GPU-Zustand und ob er an der Zelle oder an der Island steht (NJ, NL); Heilung, wenn der Server scheitert (NL); die Zahl der Versuche, das Gerät neu anzulegen, und die Abstände danach (Blueprint, L3); wie der vorige GPU-Wert gehalten wird, bis der neue feststeht (Blueprint, Spike, L1); ob eine `:exact`-Island beim Wiederherstellen einer Instanz wartet (NL, L4); ob der Fallback-Prozess einen Reset des Treibers übersteht (Blueprint, L11).

### 6.5 NaN und Unendlich (entschieden am 02.12.2026)

**Entscheidung.** Johannes am 02.12.2026: "ok das nehmen wir so". Es gilt der Vorschlag unten. Vorgelegt war er in der Antwort als: NaN und Unendlich gibt es nur innerhalb eines Ticks; Quelle, Zelle und Senke lassen sie nicht durch; die Zelle behält ihren alten Wert, je Zahl, Vektor oder Texel, endlich im Format der Zelle; nie still (gezählt in jedem Modus, Warnung, Marke, lesbarer Zähler); abschaltbar an der Island; hält es an, gilt 6.2; Erkennung auf der GPU am Bitmuster mit Selbsttest. In der Antwort nicht einzeln genannt waren Punkt 9 (`:exact`), der zusätzliche Pass bei gezeichnetem Zustand (Punkt 8) und die Liste der Vorgaben; sie sind Johannes danach ausdrücklich genannt.

**Frage.** Was geschieht mit einer Zahl, die keine endliche Zahl ist (NaN, plus oder minus Unendlich)? Sie ist kein Fehler: Kein Ausdruck scheitert an ihr (6.2, Teil A). Aber sie vergiftet Zustand. Einmal in einer Rückkopplung, bleibt sie für immer, und auf der GPU breitet sie sich mit jedem Bild aus. Das ist "steckt fest" (6.2) ohne Fehler; die Leiter aus 6.2 sieht es nicht. 6.2, Befund 4, hat es hierher verwiesen: "gehört zur selben Sorge".

**Ausgangslage.**
- v0.2, Kapitel 8: "`:nan-guard` (Standard an) ersetzt beim Commit von State NaN und Inf durch den alten Wert; in `:develop` und `:rehearsal` zählt er mit und meldet die Quelle. `:nan-guard :off` pro Process." `abgleich.md` führt das als "bleibt".
- Blueprint v4: "`:nan-guard` prüft beim Commit des Zustands" (§6 E); "Späte GPU-Fehler (Validierung, NaN-Guard) führen zum Rollback auf den letzten committeten GPU-Zustand" (§3). `inspect_pin` zählt NaN und Inf an einem Draht. Für `:exact`: kanonisches NaN, kein `:fast-math` (§9).
- E8: für Texturen `select` oder `(finite x ersatz)`. Korpus `19`, Fall 3: `(select (is-nan x) (rgb 0 0 0) x)` in einer Rückkopplung; Befund N19.4: Die Reparatur muss pro Pixel auf der GPU geschehen.
- 6.2 (entschieden): Eine Quelle liefert nie NaN oder Unendlich; sie hält ihren letzten gültigen Wert, und der Status sagt es. Ganzzahl-Division durch null und Umwandeln ergeben ein festgelegtes Ergebnis mit Warnung.
- 5.2b Regel 6: Scheitert ein Ausdruck, behält die Zelle ihren Wert.
- Vorüberlegung vom 02.12., geschrieben vor 6.2 (steht unten): kein stiller Ersatz; der Autor schreibt `finite`; `check` warnt; die Runtime zählt.
- WGSL sagt über NaN und Unendlich nichts Verlässliches zu: Eine Implementierung darf annehmen, dass sie zur Laufzeit nicht vorkommen; das Ergebnis ist dann unbestimmt. Ein Vergleich im Shader, der NaN erkennen soll, darf wegfallen.

**Fälle.**

| Was geschieht | ohne Schutz | mit dem Vorschlag |
| --- | --- | --- |
| 1. Rückkopplung im Bild (`19`, Fall 3): Ein Texel wird NaN, etwa 0/0 in einem `normalize` | Der Blur verteilt es mit jedem Bild weiter, bis das ganze Raster NaN ist; es bleibt so, auch wenn die Ursache längst weg ist | Der Texel behält für diesen Tick seinen alten Wert; nichts breitet sich aus; der Zähler der Zelle zeigt 1 |
| 2. Beim Patchen dreht jemand die Verstärkung einer Rückkopplung über 1 | Die Werte laufen über (bei 16 Bit Float ab 65504), werden Unendlich und bleiben es, auch wenn die Verstärkung wieder unter 1 ist; nur Zurücksetzen hilft | Die Texel bleiben bei ihrem letzten endlichen Wert stehen; mit der Verstärkung unter 1 klingt das Bild von selbst ab |
| 3. Ein Filter mit Zustand (CPU oder Klang) bekommt einmal NaN, etwa weil durch `tick-dt` geteilt wurde und es 0 war | Sein Zustand ist NaN für immer; der Ausgang schweigt oder rauscht | Der Zustand bleibt für diesen Tick, wie er war; im nächsten läuft der Filter weiter |
| 4. Ein Partikel sitzt genau im Zentrum einer Kraft (1/r² mit r = 0) | Position NaN; je nach Karte ein Dreieck quer über das Bild oder nichts | Das Partikel bleibt für diesen Tick, wo es war |
| 5. Eine Rechnung ohne Zustand ergibt in jedem Bild an einem Texel NaN | schwarzer oder zufälliger Texel am Ausgang, in HDR unbestimmt | schwarzer Texel am Ausgang, gezählt und gemeldet |
| 6. Ein NaN geht als Wert an ein Gerät (OSC, DMX, Klang) | Das Gerät bekommt NaN oder, nach dem Umwandeln, irgendeine Zahl | Die Senke sendet es nicht; für sie fehlt der Wert (6.3) |
| 7. Installation: Fall 1 oder 2 geschieht nachts | Das Bild ist am Morgen schwarz oder weiß; kein Fehler hat etwas gemeldet, keine Leiter hat gegriffen | wie oben; hält es doch an, greift 6.2 (Punkt 7) |

**Vorschlag.**
1. Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754. Nichts scheitert an ihnen. Es gibt `(is-nan x)`, `(finite? x)` und `(finite x ersatz)` (E8), auf CPU und GPU.
2. An drei Rändern kommen sie nicht durch. Eine Quelle liefert sie nicht (6.2, entschieden). Eine Zelle nimmt sie nicht an (Punkt 3). Eine Senke sendet sie nicht (Punkt 6). NaN und Unendlich gibt es damit nur innerhalb eines Ticks.
3. Zelle. Wäre der neue Wert einer Zelle am Ende des Ticks nicht endlich, behält sie ihren alten. Das ist dieselbe Regel wie bei einem gescheiterten Ausdruck (5.2b Regel 6), nur kleiner: Sie gilt für die Zahl selbst oder, wenn die Zahl Teil eines Vektors, einer Farbe oder eines Texels ist, für diesen als Ganzes; Felder eines Records und Elemente einer Sammlung einzeln. Ein Raster mit einem schlechten Texel behält genau diesen Texel. "Endlich" heißt: im Format der Zelle darstellbar (bei 16 Bit Float bis 65504). Das ist `:nan-guard` aus v0.2, in der Vorgabe an.
4. Nie still. Jeder nicht angenommene Wert wird gezählt, in jedem Modus. Pro Zelle gibt es eine Meldung als Warnung (seit wann, wie oft; N19.8: eine Ursache, eine Meldung) und eine Marke im Graph. Der Zähler ist im Programm als Status lesbar. In `:develop` und `:rehearsal` zeigen die Werkzeuge dazu, wo aus endlichen Eingängen zuerst etwas Unendliches wurde (an Schritt 4).
5. Abschaltbar im Text, nicht nach Modus: `:nan-guard false` an der Island (v0.2: pro Process). `explain` zeigt, was der Schutz kostet; `check` nennt im Preflight Islands mit Rückkopplung und abgeschaltetem Schutz. Wer einen anderen Ersatz will als den alten Wert, schreibt `(finite x ersatz)` vor die Zelle; dann greift der Schutz nie.
6. Senken. Am Bildausgang wird, was nicht endlich ist, Schwarz (die Ausgangsstufe rechnet ohnehin einen Pass). Am Klangausgang wird es Stille, mit kurzem Aus- und Einblenden. An jeder anderen Senke fehlt der Wert für diese Sendung, und es gilt 6.3: Ein Strom hält seinen letzten Wert, ein Ereignis wird nicht gesendet. Gezählt und gemeldet wie in Punkt 4.
7. Hält es an. Nimmt eine ganze Zelle über längere Zeit keinen neuen Wert mehr an, zählt das für 6.2 wie ein Fehler, der anhält: dieselben vier Arten, dieselbe Leiter, dieselben Regeln je Modus. In Fall 2 hängt es an einem Eingang (der Verstärkung) und löst sich mit ihm; nichts beginnt neu. Rechnet eine Zelle sich selbst ins Unendliche, ohne dass ein Eingang es ändern kann, steckt sie fest, und die Einheit beginnt nach 6.2 neu. Einzelne Texel oder Elemente, die nichts annehmen, lösen nichts aus; sie werden gemeldet.
8. GPU. Der Compiler setzt die Prüfung in den Kernel, der die Zelle schreibt. Das kostet ein Lesen des alten Werts, das eine Rückkopplung ohnehin hat; bei Zustand in place nur ein Schreiben, das ausbleibt. Wo erst das Mischen im Raster den Wert bildet (additives Zeichnen in ein Float-Format), braucht es einen zusätzlichen Pass; `explain` weist ihn aus. Erkannt wird am Bitmuster, nicht mit einem Vergleich, den der Shader-Compiler streichen darf. Weil WGSL auch das nicht zusagt, prüft der Host beim Start auf jedem Gerät, ob die Erkennung wirkt, und sagt es im Status, wenn nicht. Vorgabe an den Blueprint, mit Spike.
9. `:exact`. Der Schutz ist eine reine Funktion und gehört zur Schrittfunktion. NaN-Bits unterscheiden sich zwischen Prozessoren; weil in einer Zelle nie ein NaN steht, kann das exakten Zustand nicht verschieden machen.

**Präzisierung nach der Entscheidung (02.12., Johannes ausdrücklich genannt).** Punkt 3 sagt "behält ihren alten Wert"; beim ersten Mal gibt es keinen. Ist der Startwert einer Zelle nicht endlich, gilt stattdessen der neutrale Wert des Typs (NE1; bei Zahlen 0), gezählt und gemeldet wie jeder nicht angenommene Wert. Steht ein nicht endlicher Startwert als Literal im Text, meldet `check` das bei eingeschaltetem Schutz als Fehler.

**Was das an Entschiedenem und an den Entwürfen ändert (ausdrücklich).**
- v0.2 `:nan-guard`: bleibt, jetzt mit Begründung (5.2b), mit der Einheit des Ersatzes, dem Format, dem Zählen in jedem Modus, und an der Island statt am Process.
- Blueprint v4 §3 und §6 E ("NaN-Guard führt zum Rollback auf den letzten committeten GPU-Zustand"): ersetzt. Ein Texel behält seinen Wert. Das ganze Raster zurückzurollen hielte eine Rückkopplung wegen eines Texels an, und bei einer Ursache, die bleibt, für immer.
- Meine Vorüberlegung (kein stiller Ersatz; der Autor schreibt `finite`): zurückgenommen. Sie stammt von vor 6.2. Seitdem gilt: Ein Wert lässt nichts scheitern, es gibt ein festgelegtes Ergebnis mit Warnung, und eine Installation darf nicht stecken bleiben. Ohne Schutz in der Vorgabe steckt sie nach dem ersten NaN fest, und kein Fehler meldet es. Der Einwand "versteckte Semantik" ist mit Punkt 4 beantwortet: Es ist eine Regel, sie gilt in jedem Modus gleich, und sie ist nie still.
- Neu gegenüber v0.2: die Senken (Punkt 6), "hält an" (Punkt 7), der Selbsttest (Punkt 8), der lesbare Zähler.
- E8 und Korpus `19`, Fall 3, bleiben gültig. Das `select` dort wählt Schwarz statt des alten Texels; nötig ist es nicht mehr, damit das Bild überlebt.
- 6.2 Teil A (Quellen): unverändert. 6.3: Senken bekommen einen weiteren Grund für "ohne Wert".

**Vergleich.** Unity HDRP hat an der Kamera die Option "Stop NaNs": Sie ersetzt NaN und Unendlich durch Schwarz, bevor das Post-Processing läuft, weil Bloom einen einzelnen schlechten Texel über das ganze Bild verteilt; sie ist ein eigener Pass und gilt als teuer. Unitys älterer Post-Processing-Stack hat denselben Schalter und rät, ihn anzulassen. TouchDesigner und vvvv haben, soweit ich weiß, keinen Schutz in der Vorgabe; man schreibt die Prüfung in den Shader oder setzt die Rückkopplung zurück. Beim Klang sichern Hosts meist den Ausgang, und Sprachen bieten Operatoren an, die schlechte Werte ersetzen. Der Vorschlag setzt den Schutz dorthin, wo das Gift überdauert (an die Zelle), statt einen Pass vor jede Wirkung zu legen.

**Grenzen.**
- Der Schutz hält das Gift auf, nicht die Ursache. Das Partikel im Zentrum der Kraft bleibt dort stehen, solange die Rechnung dort NaN ergibt. Die Meldung zeigt es.
- Zustand, in dem Unendlich etwas bedeuten soll ("noch kein Treffer"), geht mit dem Schutz nicht; dafür `Option` oder eine große Zahl, oder der Schutz ist an dieser Island aus.
- Innerhalb eines Ticks schützt nichts. Ein NaN-Texel aus einer Rechnung ohne Zustand, der im selben Tick durch einen Bloom läuft, macht für dieses Bild den ganzen Ausgang schwarz, und im nächsten wieder. Dagegen hilft `finite` vor dem Bloom; ob Operatoren der Bibliothek, die verteilen, das selbst tun, geht an NM.
- Auf der GPU ist die Erkennung so gut wie Treiber und Shader-Compiler; der Selbsttest sagt, ob sie wirkt.
- NaN nach Ganzzahl (`round`, `floor`) ergibt nach 6.2 ein festgelegtes Ergebnis mit Warnung. Ist die Zahl danach an ein Gerät unterwegs, fängt die Senke sie nicht mehr. Ports von Geräten nehmen deshalb besser Fließkomma und wandeln selbst.

**Vorgaben an andere Gruppen.**
- NM: Formen mit Ersatzwert für die üblichen Ursachen (Division, `normalize`, `sqrt`, `log`, `pow`, `acos`, Teilen durch `tick-dt`); was `min`, `max`, `clamp` und Sortieren mit NaN ergeben; der Name der Angabe (`:nan-guard` prüft auch Unendlich) und ob sie auch an einer einzelnen Zelle stehen kann; Operatoren, die verteilen (Blur, Bloom, Verkleinern), verlangen endliche Eingänge, und der Compiler setzt die Prüfung in den Kernel, der den Eingang schreibt (kein zusätzlicher Pass, Ersatz Schwarz).
- NF: Für "hat sich geändert" (Rechnen nur bei Änderung, `changed?`) wird bitweise verglichen, sonst zählt ein NaN in jedem Tick als Änderung.
- NG, NJ: die Regel für Senken (Punkt 6), auch für den Klang. Der Schutz der Zelle im Sample-Takt gilt pro Block (P9); an den späteren Bau des Sample-Takts (E13).
- Schritt 4: die Herkunft eines NaN finden (festgehaltener Tick, CPU-Referenz für einen Texel).
- Blueprint: Prüfung im schreibenden Kernel; zusätzlicher Pass beim Zeichnen; Zähler mit Zurücklesen; Selbsttest pro Gerät; auf der CPU nur die geänderten Teile einer persistenten Struktur prüfen.

**Offen dazu.** Ob am Bildausgang Schwarz richtig ist oder der Texel des letzten Bilds (Schwarz ist ehrlicher und braucht kein altes Bild); ab welchem Anteil bei einem Raster "die ganze Zelle" gilt (Blueprint).

**Quellen.** WGSL und nicht endliche Werte: https://www.w3.org/TR/WGSL/ (Abschnitt Floating Point Evaluation), erläutert in der Testsuite: https://kdab.searchfox.org/firefox-main/source/dom/webgpu/tests/cts/checkout/docs/fp_primer.md . Unity HDRP, NaN und Bloom, "Stop NaNs": https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.0/manual/Post-Processing-Propagating-NaNs.html ; Post-Processing-Stack: https://docs.unity3d.com/Packages/com.unity.postprocessing@3.4/api/UnityEngine.Rendering.PostProcessing.PostProcessLayer.stopNaNPropagation.html

### 6.6 Überlast und Hänger (zweite Fassung; entschieden am 02.12.2026)

**Entscheidung.** Johannes am 02.12.2026 zur zweiten Fassung: "ja". Es gilt der Vorschlag in der zweiten Fassung. Ausdrücklich genannt waren die Änderung an E13 (auch `:exact` lässt aus) und die Ergänzung von E19 Regel 5 (ein überfälliger Tick wird für einen bereiten Swap gestrichen), dazu die sieben Befunde Z1 bis Z7, die Alternative und die Punkte unter "Klein". In der Antwort nicht einzeln genannt und danach ausdrücklich nachgereicht: `:max-dt` gilt dann auch in `:exact` (Punkt 3); gesperrt wird erst beim Zehnfachen der Grenze, wenn alles in der Island an dem Ausdruck hängt (Punkt 4); bei Speicher, der wegen des eigenen Zustands einer Island fehlt, greift die Leiter aus 6.2 (Punkt 9); Schleifen in GPU-Körpern brauchen eine Obergrenze (Punkt 7); Vorschau, Probelauf und Fork kommen im Vorrang zuletzt (Punkt 10). Damit ist Schritt 2 abgeschlossen.

**Frage.** Was geschieht, wenn Rechnen länger dauert, als Zeit ist, oder mehr Speicher braucht, als da ist: Ein Tick kommt zu spät, eine Island schafft ihren Takt dauerhaft nicht, ein Tick endet praktisch nie, ein Wert wird riesig. Wo liegt die Grenze zwischen langsam und hängt, was tut der Host von selbst, und scheitert irgendetwas an der Uhr?

**Ausgangslage.**
- E13 (entschieden): Rückstand. `:exact` rechnet alle Ticks nach; sonst `:on-overrun :catch-up` oder `:skip`; der Bildtakt braucht nichts. `tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick und außerhalb von `:exact` durch `:max-dt` begrenzt (100 ms). Verpasste Klang-Blöcke werden gezählt. N19: Beim Nachrechnen wird nur verspätetes Bild und verspäteter Klang verworfen; `send` läuft.
- 6.1 (entschieden): Grund (c) für den Rückfall ist ein Hänger, "ein Tick oder ein Bild über einer harten Zeitgrenze"; gewöhnlicher Rückstand nimmt nichts zurück. 6.1a F7 und 6.1b G4, G10: In `:develop` wird zuerst der Verursacher gesperrt; zurückgenommen wird erst, wenn der Host selbst keine Eingriffe mehr annimmt; der Weg für Eingriffe darf nicht an der überlasteten GPU hängen.
- Offen aus ND: ob anhaltender Rückstand in der Bewährungszeit zählt.
- 6.3 (entschieden): Bekommt ein Ausgang kein neues Bild, hält er und geht nach seiner Kette.
- 6.4 (entschieden): Punkt 9 (keine Zeitgrenze, die in `:exact` ein Ergebnis ändert); L3 (ein Pass über zwei Sekunden löst den Reset des Treibers aus; ein Verdächtiger wird nie von selbst wieder versucht); L8 und L13 (Vorgaben hierher).
- 6.2, Teil A, Tabelle: "Rekursionstiefe, Zeitgrenze im Tick: ja, eine Grenze". Vorüberlegung (unten): "Interpretierter Code prüft die Zeitgrenze und scheitert daran."
- N1 (entschieden): Die Schrittfunktion ist rein; Eingänge sind ihr Argument, Wirkungen ihr Ergebnis.
- v0.2: Innerhalb eines Ticks ist die Sprache nicht Turing-vollständig; "daraus folgen garantierte Frame-Zeiten"; "lange Rechnungen laufen über mehrere Ticks oder in einem Actor-`task`"; "Simulation geht vor Bildqualität; `:max-catchup`; `:on-overload :follow-anchors`"; Preflight misst Kosten.
- Korpus `37`: `Budget` mit einem Control des Systems für die Qualität; die Bildzeit ist ein Messwert von außen und steht als Wert im Journal (N37.1); feste Stufen statt stufenloser Größe (N37.2); N37.4: auslassen, langsamer werden oder Qualität senken, pro Island; N37.6: ein Budget für VRAM und eine Anzeige, wer wie viel hält.
- Blueprint v4: ein Engine-Thread für alle Island-Ticks; ein Ausgabe-Thread pro Fenster; Wächter in der Installation.

**Befund (erste Prüfung).**
1. v0.2 behauptet zu viel. Ein Tick in Fuga endet immer (keine unbegrenzte Schleife, Rekursion begrenzt), aber nicht in garantierter Zeit: Zwei verschachtelte `for-each` über eine Million Elemente sind endlich und dauern Stunden. Ein nativer Aufruf kann wirklich hängen.
2. Ein Tick, der nicht endet, sperrt aus. Ein Swap wirkt am nächsten Tick der Island (E19 Regel 5), und der kommt nicht. Ohne einen Weg, den laufenden Tick zu beenden, bleibt nur, den Host zu töten. Beim Live-Coden genügt dafür ein Tippfehler: `(range 0 1000000000)`.
3. Die Vorüberlegung (ein Ausdruck scheitert an der Zeitgrenze) macht die Schrittfunktion von der Uhr abhängig. Das widerspricht N1 und 5.2a (Modus und Werkzeug ändern nie, was ein Tick rechnet); in `:exact` braucht es P12. Dazu kommt: Der Ausdruck, der beim Ablauf der Zeit gerade rechnet, ist oft nicht der schuldige.
4. Ein Tick, der an der Grenze nur beendet wird, läuft im nächsten wieder an die Grenze. Beenden allein hilft nicht; es muss sich etwas ändern.
5. Die Wanduhr ist das falsche Maß für die Schuld: Hält das Betriebssystem den Thread eine Sekunde an, träfe es, wer gerade rechnet.
6. Blueprint v4 lässt alle Islands in einem Thread ticken. Dann hält eine überlastete Bild-Island die Welt, den Klang und die Geräte auf.

**Befund der zweiten Prüfung (02.12., nach "nochmal tief, wirklich tief durchdenken").** Der Grundsatz hält. An den Regeln um den Hänger waren drei Dinge falsch entworfen, und vier fehlten.

Designfehler der ersten Fassung:
- Z1, Klippe bei wachsender Last. Die erste Fassung sperrte, sobald ein Tick die Grenze überschritt. Beispiel: Julia malt neunzig Minuten, die Zahl der Striche wächst, der Ausdruck, der sie zeichnet, wird langsam teurer. Am Tag, an dem er die Sekunde erreicht, wäre das Bild gesperrt worden, statt mit einem Bild pro Sekunde weiterzulaufen. Ein Hänger ist aber nicht "langsam", sondern "unerwartet endlos". Jetzt: Gesperrt wird nur, was weit über seiner eigenen üblichen Zeit liegt oder noch nie gelaufen ist (Punkt 4). Dasselbe Muster zeigt Unreal mit seiner festen Schrittgrenze: Nutzer bekommen dort "Endlosschleife" gemeldet, sobald ihre Karten größer werden.
- Z2, gleichmäßige Last. "Der Ausdruck mit dem größten Teil der Zeit" findet auch dann jemanden, wenn zwanzig Ausdrücke je sechzig Millisekunden brauchen. Die Regel hätte dann einen nach dem anderen gesperrt, jeden mit einem gestrichenen Tick, bis die Island knapp unter der Grenze liegt: willkürlicher Schaden ohne Nutzen. Jetzt: Hänger ist ein Ausdruck, der allein die Grenze überschreitet. Liegt die Last auf vielem, ist es Überlast, und nichts wird gesperrt.
- Z3, wieder versuchen. Jeder Versuch am laufenden Programm kann die Island wieder für die ganze Grenze anhalten; deshalb hatte die erste Fassung in Probe und Show nur eine Taste. Jetzt: Versucht wird im Fork, neben dem laufenden Programm. Rechnet der Ausdruck dort wieder in der Zeit, wird entsperrt. Das stört nichts und darf deshalb in jedem Modus von selbst geschehen (Punkt 5). Für die GPU geht das nicht.

Was fehlte:
- Z4, Rückstand der exakten Welt. E13 sagt: `:exact` rechnet alle Ticks nach. Bei Überlast, die anhält, wächst der Rückstand dann ohne Grenze: Braucht `world` zwölf Millisekunden für einen Tick von gut acht, erscheinen die Striche nach einer Minute zwanzig Sekunden zu spät. Für Projection Painting ist das der wichtigste Überlastfall, und die erste Fassung gab ihn an NL weiter. Jetzt: Punkt 3.
- Z5, Speicher. Die Liste "was scheitern darf" (6.2 Teil A) kennt Rekursionstiefe und Zeit, aber nicht Speicher. Derselbe Tippfehler `(range 0 1000000000)` legt acht Gigabyte an, bevor irgendeine Zeitgrenze greift, und Rust beendet in der Vorgabe den Prozess, wenn das Anlegen scheitert. Dazu kommt Zustand, der nur wächst (Striche, Listen, Elemente eines `for-each`): in einer Installation nach Tagen dasselbe Ende. Jetzt: Punkt 9.
- Z6, der wartende Swap. Befund 2 war nur für das Monster beantwortet. Ist ein Programm gleichmäßig schwer (drei Sekunden pro Tick), wirkt jede Änderung erst am Ende des laufenden Ticks. Und ein Tick, der überfällig ist, hält einen fertigen Fix auf, bis die Grenze erreicht ist. Jetzt: Punkt 6.
- Z7, Schuld auf der GPU. Die gemessene Zeit eines Pass enthält, was andere Programme der Karte inzwischen abverlangt haben (Aufzeichnung, Browser). Einen bewährten Kernel nach einer einzigen Messung zu sperren kann einen Unschuldigen treffen. Und "lief bei zwei Verlusten in Folge" trifft bei einem Kernel, der den größten Teil des Bilds rechnet, auch durch Zufall zu. Jetzt: Punkt 7.

Präzisierungen:
- Z8. Ein gestrichener Tick verliert keine Eingänge: Nach N1 sind sie das Argument der Schrittfunktion und bleiben beim Host, bis ein Tick gilt. Die GPU-Arbeit eines Ticks geht erst hinaus, wenn sein CPU-Teil steht. Ein nativer Aufruf lässt sich nicht streichen, bevor er zurückkommt; native Operatoren bekommen ein Zeichen, das sie abfragen können (an NJ). Eine Sperre übersteht den Neustart des Hosts. Der Zustand des Gesperrten bleibt liegen (wie eingefroren, 6.1a F4). Was der Plan eines Swap angekündigt hat (Umrechnen bei T, E19 Regel 6), ist kein Hänger. Ein Hänger im Probelauf lehnt den Swap ab, bevor er das Publikum erreicht.
- Z9, Wort. "Einen Tick verwerfen" kollidiert mit N23 (verwerfen: der Einreicher zieht einen Swap zurück) und "abbrechen" mit 6.4 (Abbruch: Panic in nativem Code). Der Tick wird gestrichen.
- Z10, erwogen und nicht übernommen: eine Arbeitsgrenze statt der Zeit (siehe "Die Alternative" unten).
- Z11. Überlast, die in einer Installation tagelang anhält, bekommt keinen neuen Automatismus. Dafür gibt es `defhealth` (eine Regel auf die Last, mit der Aktion Zurücksetzen oder Neustart; 6.2, an NK) und das Wartungsfenster aus v0.2.

**Vorschlag (zweite Fassung).**
1. Grundsatz. Zeit ändert nie, was ein Tick rechnet. Sie entscheidet, welche Ticks laufen (E13), und was der Host darum herum tut. Ins Programm kommt Zeit nur als Wert, wie jede Messung von außen (`now`, `tick-dt`, der Messwert eines `Budget`). Kein Ausdruck scheitert an der Uhr.
2. Drei Stufen.

   | Stufe | Was es ist | Was geschieht |
   | --- | --- | --- |
   | zu spät | einzelne Ticks oder Bilder kommen nicht rechtzeitig | nichts; gezählt |
   | Überlast | der Rückstand hält an, gleich wie stark | kein Fehler: nichts scheitert, nichts wird gesperrt (Punkt 3) |
   | Hänger | ein einzelner Ausdruck rechnet unerwartet und praktisch ohne Ende (Punkt 4), ein GPU-Pass kommt in die Nähe der zwei Sekunden des Treibers (Punkt 7), ein nativer Aufruf kommt nicht zurück (Punkt 8) | der Host greift ein |

3. Überlast. Die Island folgt ihrer Angabe (`:on-overrun`, E13), der Ausgang folgt 6.3; gemeldet wird mit den Zeiten je Island, Ausdruck und Pass. Aufholen ist begrenzt (`:max-catchup`, v0.2). Darüber lässt die Island Ticks aus. Das gilt neu auch für `:exact`: Welche Ticks ausgelassen wurden, steht im Journal, `tick-dt` wächst entsprechend (so ist es in E13 schon bestimmt), und `:max-dt` gilt dann auch dort. Kopien und Replay folgen dem Journal. Kein Eingang geht dabei verloren (Zustellregel aus E13: der erste Tick, der noch nicht gerechnet ist). (Erste Fassung: `:exact` lässt nie aus; was bei wachsendem Rückstand geschieht, entscheidet NL.)
4. Hänger in Fuga-Code auf der CPU.
   - Was einer ist: Ein Ausdruck rechnet in einem Tick allein länger als die harte Grenze seiner Island (Vorgabe eine Sekunde, an der Island einstellbar) und weit länger als sonst (Vorgabe das Zehnfache seiner üblichen Zeit; für einen Ausdruck, der noch nie gelaufen ist, zählt nur die Grenze). Gezählt wird Zeit, in der wirklich gerechnet wurde, nicht die Wanduhr.
   - Was der Host tut: Er streicht den Tick (keine Zelle ändert sich, nichts wird gesendet, die Eingänge bleiben) und sperrt den kleinsten solchen Ausdruck. Gesperrt heißt wie in 6.1b G3: ohne Wert; `try` und `:fallback` greifen; im Graph markiert; sein Zustand bleibt liegen. Dann rechnet die Island weiter. Die Sperre ist ein Eintrag des Hosts im Journal; Replay und Kopien folgen dem Eintrag und messen nicht selbst.
   - In der Bewährungszeit eines Swap geht statt der Sperre der Swap zurück (6.1 c), außer in `:develop` (F7, G4).
   - Gesperrt wird nur, wenn dadurch etwas weiterläuft. Hängt alles in der Island an dem Ausdruck, bleibt es bei Überlast, bis der Tick das Zehnfache der Grenze erreicht.

   (Erste Fassung: Hänger ist ein Tick über der Grenze; Verursacher ist der Ausdruck mit dem größten Teil der Zeit.)
5. Entsperren. Der Host versucht den gesperrten Ausdruck im Fork, mit den heutigen Eingängen, mit dem niedrigsten Vorrang und in wachsenden Abständen. Rechnet er dort wieder in der Zeit, wird entsperrt, in jedem Modus von selbst und abschaltbar wie in 6.2 Punkt 7. In `:develop` hebt außerdem jede Änderung an ihm oder an etwas, das er liest, die Sperre auf. Von Hand geht es immer. Die Meldung nennt zwei Auswege im Programm: neben dem Tick rechnen (Punkt 12) oder die Grenze der Island anheben. (Erste Fassung: in Probe und Show nur auf einer Taste, in der Installation am laufenden Programm.)
6. Ein Swap wartet nicht auf einen überfälligen Tick. Ist ein Swap bereit und der laufende Tick deutlich über seiner üblichen Zeit, streicht der Host den Tick und schaltet um. Von Hand gibt es "Tick streichen" in jedem Modus (wer darf, nach N20); das schafft eine Grenze, an der ein Swap wirken kann, auch wenn nichts gesperrt wird. Der Weg dafür hängt nicht am Engine-Thread und nicht an der GPU (G10). (Fehlte in der ersten Fassung.)
7. Hänger auf der GPU. Ein Pass lässt sich nicht beenden. Die Runtime misst jeden Pass.
   - Lag ein Kernel über der Grenze (Vorgabe eine Sekunde, in jedem Fall unter dem Reset des Treibers): in der Bewährungszeit nach 6.1; in `:develop` gesperrt. Bewährter Code wird erst gesperrt, wenn es sich bestätigt: Es wiederholt sich, oder das Bild ist ohne ihn wieder schnell.
   - Nach einem Verlust des Geräts (ergänzt 6.4 L3): Verdacht fällt auch ohne Änderung auf einen Pass, der beim Verlust schon länger als die Grenze lief. Dafür setzt die Runtime je Pass eine Marke, die den Verlust übersteht (Spur). Kann die Spur es nicht sagen, gilt der Verdacht ab dem zweiten Verlust in Folge mit demselben Pass. So läuft eine Installation ohne diesen Kernel weiter, statt aufzugeben. Verdächtige werden nie von selbst wieder versucht (L3).
   - Eine Schleife in einem GPU-Körper braucht eine feste Obergrenze; hängt ihre Länge an Daten, wird sie darauf begrenzt (an NC, NM).
8. Hänger in nativem Code. Ein Aufruf im selben Prozess, der nicht zurückkommt, lässt sich nicht beenden. Der Wächter startet den Host neu (in `:installation` von selbst, sonst nach Venue oder von Hand); die Spur nennt den Aufruf, danach ist er gesperrt (6.4 Punkt 8). Eine WASM-Komponente wird unterbrochen; das ist ein Defekt nach 6.4.
9. Speicher (neu).
   - Größe ist eine Grenze wie die Rekursionstiefe: Ein einzelner Wert über der Größengrenze entsteht nicht, und der Ausdruck scheitert (5.2b). Das lässt sich genau zählen, hängt an keiner Uhr und gehört zur Schrittfunktion. Die Vorgabe ist großzügig, die Island kann sie ändern.
   - Der Speicher des Hosts ist ein Budget (Venue) mit Warnstufen. Wird es knapp, gibt der Host frei, was er darf (Vorrat, alte Stände, Vorschau). Ist es erschöpft, scheitert, was neu anlegen will; gemeldet wird das wie ein Defekt, und in `:exact` steht es im Journal. Der Host stürzt nicht ab. Hält es an, weil der eigene Zustand einer Island zu groß geworden ist, greift die Leiter aus 6.2 ("steckt fest"): Die Einheit beginnt neu, und ihr Speicher wird frei. Das gilt für die Werte der Sprache; für eine fremde Bibliothek kann der Host es nicht zusagen.
   - `check` nennt Zustand, der nur wachsen kann, im Preflight für `:installation` als Warnung.
   - Für die GPU bleibt E18 Regel 10 (eigenes Budget, geprüft vor dem Befehl; 6.4 L2).
10. Eine Island hält keine andere auf. Vorrang bei Überlast: Klang; dann Islands im Raster (Welt, Geräte); dann Bild; zuletzt Vorschau, Probelauf, Fork und die Versuche aus Punkt 5. Vorgabe an den Blueprint (v4 hat einen Engine-Thread für alle). Für die GPU gilt das nicht: Sie ist eine Schlange; ein schwerer Pass bremst alle Ausgänge dieser Karte.
11. Qualität sinkt nur, wo das Programm es sagt: über ein `Budget`, dessen Messwert als Control des Systems im Journal steht (`37`), in festen Stufen. `check` nennt im Preflight je Island die gemessenen Kosten gegen ihren Takt und ob ein Budget wirkt.
12. Lange Rechnungen gehören nicht in einen schnellen Tick. Dafür braucht es eine Form, die neben dem Tick rechnet und ihr Ergebnis mit einem Eintrag `ready` liefert (bis dahin der alte Wert oder keiner), oder eine eigene Island mit langsamem Takt und höherer Grenze. Die Form geht an NF (v0.2 nannte dafür `task`).
13. Rückstand in der Bewährungszeit (offene Frage aus ND). Er nimmt nichts zurück. Er wird mit "seit Swap N" gemeldet, und der Rückfall liegt am Pult auf einer Taste. Ausnahme `:installation`: Ist ein `Budget` deklariert, wurde es vor dem Swap eingehalten und wird es danach über die ganze Bewährungszeit verfehlt (Qualität am unteren Ende und trotzdem über dem Ziel), nimmt der Host den Swap zurück. Die Ausnahme ist ein Zusatz; ohne sie bleibt es bei der Meldung.
14. Klang wartet auf nichts. Ein verpasster Block ist Stille nach 6.3 und wird gezählt (E13).
15. Proben. Überlast, Hänger und knapper Speicher lassen sich auslösen (6.2 Punkt 8).

**Die Alternative: Arbeit zählen statt Zeit messen.** Statt der Uhr ließe sich zählen, wie viele Schritte ein Tick rechnet, und bei einer festen Zahl beenden. Das wäre auf jedem Rechner, im Replay, in Tests und auf jeder Kopie gleich, ohne Eintrag im Journal, und es stünde in der Schrittfunktion wie die Rekursionstiefe. Unreal macht es so (Schrittgrenze pro Frame, Vorgabe eine Million). Nicht übernommen, aus drei Gründen:
- Es zählt nicht, was zählt. Eine Million billiger Schritte dauert Millisekunden, eine Million teurer Minuten. Unreals Nutzer bekommen die Meldung bei fünf harmlosen Schleifen hintereinander und wenn ihre Daten wachsen. Ein Kostenmodell, das es besser macht, wäre mit jeder Version der Engine ein anderes.
- Das eigentliche Problem bleibt: Wer an der Grenze nur beendet wird, läuft im nächsten Tick wieder hin. Sperren und Entsperren braucht es in beiden Fällen.
- Der Preis der Uhr ist klein: ein Eintrag im Journal, wenn gesperrt wird. Auf einem Rechner ist das trivial; im Cluster entscheidet der Server (NL).

Übernommen ist der Gedanke dort, wo er genau ist: bei der Größe von Werten (Punkt 9). Den anderen Weg, an der Zeit scheitern zu lassen, geht Sonic Pi: Ein Thread, der zu weit zurückfällt, endet mit einer Ausnahme. Im Forum trifft das Threads, die selbst gar nicht schwer rechnen, und Vorbereitungen, die einmal ein paar Sekunden brauchen; gefragt wird dort nach einer Form, etwas "ohne Zeit" zu rechnen (hier Punkt 12).

**Durchgespielt.**

| Was geschieht | Was der Host tut | Danach |
| --- | --- | --- |
| `:develop`: Tippfehler `(range 0 1000000000)` in `main` | Der Ausdruck scheitert an der Größengrenze (Punkt 9), sobald sein Wert sie erreicht. Rechnet er vorher schon eine Sekunde, wird der Tick gestrichen und der Ausdruck gesperrt | Das Bild läuft weiter, ohne den Ausdruck. Berichtigen und einreichen genügt. Verloren ist nichts |
| `:develop`, Graph: Ein Node, der ein Mesh drei Sekunden lang umrechnet, hängt am Bildtakt | Tick gestrichen, Node gesperrt; die Meldung nennt "neben dem Tick rechnen" | Mit der Form aus Punkt 12 rechnet der Node daneben und liefert, wenn er fertig ist |
| `:develop`: Das Programm ist gleichmäßig schwer, drei Sekunden pro Tick; jemand reicht eine Änderung ein | Nichts wird gesperrt (Überlast). Der Swap wirkt am Ende des Ticks; ist der Tick überfällig, wird er gestrichen | Die Änderung wirkt nach höchstens einem üblichen Tick |
| `:show`: Julia malt neunzig Minuten; das Zeichnen der Striche wird langsam teurer und erreicht eine Sekunde | Nichts wird gesperrt: Es ist nicht weit über seiner üblichen Zeit. Die Last wird seit langem gemeldet | Das Bild wird langsamer, bleibt aber. Ein `Budget` hätte vorher die Qualität gesenkt |
| `:show`: `world` (`:exact`, 120 Hz) braucht zwölf Millisekunden pro Tick | Bis `:max-catchup` holt sie auf, darüber lässt sie Ticks aus (Journal) | Die Striche bleiben in der Gegenwart; `world` läuft mit etwa 80 Hz; keiner geht verloren |
| `:show`: Cue 7 aktiviert einen Zweig, dessen Liste tausendmal größer ist als in der Probe | Eine Sekunde steht diese Island (der Ausgang hält), dann ist der Zweig gesperrt | Die Show läuft ohne diese Ebene weiter (`try`, `:fallback`). Wird die Liste wieder klein, entsperrt der Versuch im Fork von selbst |
| `:show`: Ein bewährter Kernel braucht plötzlich 1,4 s, weil ein Regler die Zahl der Partikel verhundertfacht hat | Beim zweiten solchen Bild, oder wenn das Bild ohne ihn wieder schnell ist, wird der Kernel gesperrt | Der Rest läuft. Regler zurück, Taste am Pult |
| `:show`: Eine Aufzeichnung auf demselben Rechner bremst die Karte für ein Bild | Ein Pass misst 1,2 s; es wiederholt sich nicht | nichts gesperrt; ein spätes Bild |
| `:installation`: Ein Kernel braucht über zwei Sekunden | Der Treiber setzt zurück, das Gerät wird neu angelegt (6.4). Die Spur zeigt: Der Pass lief schon über der Grenze. Er ist als Verdacht gesperrt | Die Installation läuft ohne ihn; Benachrichtigung |
| `:installation`: Eine Liste wächst seit Tagen | `check` hat es im Preflight genannt. Bei der Warnstufe Benachrichtigung; am Budget scheitert das Anhängen, die Liste bleibt, wie sie ist | Die Installation läuft; neue Einträge fehlen, bis jemand eingreift oder eine `defhealth`-Regel zurücksetzt |
| `world` (`:exact`), in `:develop`: Jemand reicht einen schweren Ausdruck ein | Tick gestrichen, Ausdruck gesperrt (Eintrag im Journal), derselbe Tick noch einmal | Kopien und Replay folgen dem Eintrag |
| Die Bild-Island schafft nur 8 Bilder pro Sekunde; daneben laufen `world` mit 120 Hz und DMX | Nichts wird gesperrt; gemeldet wird die Last | Welt und Geräte halten ihren Takt (Punkt 10); das Bild ruckelt |
| Ein nativer Aufruf kommt nicht zurück | Der Wächter startet den Host neu | Die Spur nennt den Aufruf; er ist gesperrt |
| Das Betriebssystem hält den Thread 1,5 s an | nichts: Gezählt wird Zeit, in der gerechnet wurde | ein spätes Bild, gezählt |

**Was das an Entschiedenem und an den Entwürfen ändert (ausdrücklich).**
- E13 ("`:exact` rechnet alle Ticks nach"): geändert. Auch `:exact` holt nur begrenzt auf und lässt darüber Ticks aus, als Eintrag im Journal; `:max-dt` gilt dann auch dort (Punkt 3). Dazu kommt die harte Grenze als Angabe an der Island.
- E19 Regel 5 ("wechselt an ihrem ersten Tick ab T"): ergänzt. Ein überfälliger Tick wird für einen bereiten Swap gestrichen (Punkt 6).
- 6.2 Teil A, Zeile "Rekursionstiefe, Zeitgrenze im Tick: ja": Die Zeitgrenze entfällt dort; nichts scheitert an der Zeit. Neu in der Liste: die Größe eines Werts (eine Grenze, wie die Rekursionstiefe) und der erschöpfte Speicher des Hosts (wie ein Defekt).
- Vorüberlegung ("Interpretierter Code prüft die Zeitgrenze und scheitert daran"): zurückgenommen (Befunde 3 und 4).
- 6.4 Punkt 9 ("keine Zeitgrenze, die in `:exact` ein Ergebnis ändert"): bleibt in der Sache. Ein Hänger führt zu einem Eintrag des Hosts im Journal (der Sperre), nicht zu einem Ergebnis, das von der Uhr abhängt.
- 6.4 L3: ergänzt um den Verdacht gegen einen Pass, der beim Verlust schon über der Grenze lief (Punkt 7).
- 6.1 (c): unverändert; die "harte Zeitgrenze" ist jetzt bestimmt (Punkt 4). 6.1a F7: unverändert; mit Punkt 6 kann ein Mensch in `:develop` immer eingreifen, solange der Host lebt.
- ND, offene Frage (Rückstand in der Bewährungszeit): beantwortet mit Punkt 13.
- v0.2 "garantierte Frame-Zeiten": gestrichen (Befund 1). v0.2 `task`: Die Aufgabe bleibt, die Form geht an NF.
- Blueprint v4 (ein Engine-Thread): Vorgabe aus Punkt 10.
- N23: neues Wort "einen Tick streichen" (Z9).

**Grenzen.**
- Die GPU ist nicht zu unterbrechen und gehört allen Ausgängen einer Karte. Ein Pass über zwei Sekunden kostet das Gerät, bevor Fuga etwas tun kann; danach gilt 6.4. Welcher Pass beim Verlust lief, lässt sich nur ungefähr sagen; deshalb heißt es Verdacht.
- Ein nativer Aufruf, der hängt, kostet den Host.
- Ein gestrichener Tick ist nicht ganz folgenlos: Undurchsichtiger nativer Zustand, der in diesem Tick schon gerufen wurde, hat einen Schritt mehr gemacht (P10); in `:exact` kommt er aus Snapshot und Replay zurück (6.4 L4).
- Die Regel für den Hänger hat zwei Zahlen (die Grenze, das Vielfache) und beruht auf Messung. Sie kann einen einzelnen wirklich langsamen Ausdruck nicht von einem endlosen unterscheiden, bevor die Grenze erreicht ist; deshalb steht die Island beim ersten Mal so lange.
- Fuga verspricht keine Bildrate. Es verspricht: Überlast macht nichts kaputt, ein Hänger sperrt niemanden aus, und voller Speicher beendet nicht den Host.

**Vorgaben an andere Gruppen.**
- Blueprint: Abgabepunkte im Interpreter (an Schleifen und Blöcken), an denen ein Tick gestrichen werden kann; Rechenzeit je Node und Zeit je Pass immer messen, die übliche Zeit je Ausdruck führen und über einen Neustart behalten; Eingänge erst mit dem Tick verbrauchen, Wirkungen und GPU-Arbeit erst danach hinausgeben; Islands auf eigenen Threads oder mit Vorrang, getrennte Vorräte an Arbeitern; große Compute-Aufgaben in mehrere Dispatches teilen; eine Marke je Pass, die den Verlust des Geräts übersteht (auf D3D12 gibt es dafür DRED, mit Kosten und ohne Gewähr für den genauen Befehl); ein Zähler für den Speicher der Werte, der nein sagen kann; ein Wächter für einen stehenden Host (Wanduhr); die Zahlen und was die Venue einstellt.
- NF: die Form für Rechnungen neben dem Tick. Nachtrag zu E13: die Wörter für die harte Grenze und die Größengrenze an der Island (vorläufig `:max-tick`, `:max-size`), `:max-catchup`.
- NJ: ein Zeichen, das ein nativer Operator abfragen kann, um vorzeitig zurückzukehren; die Angabe, dass ein Aufruf lange dauern darf.
- NC, NM: Obergrenze für Schleifen in GPU-Körpern.
- NK: `Budget` als Form; "Tick streichen" und "entsperren" als Aktionen am Pult; `defhealth`-Regeln auf Last und Speicher. NL: Kopien, die selbst zu langsam sind (`:on-overload :follow-anchors`); wer im Cluster streicht und sperrt (der Server); Budgets der Venue.
- Schritt 3: Vorschau und Beobachten geben bei Überlast zuerst nach. Schritt 4: Kosten je Cue aus dem Durchlauf im Fork; ein Hänger im Probelauf lehnt den Swap ab und nennt den Verursacher. Schritt 5: eine Ursache, eine Meldung; die Anzeige von Last und Speicher (je Island, Node, Pass; "seit Swap N"); voller Datenträger für Journal und Stände.

**Offen dazu.** Die Zahlen (Grenze, Vielfaches, Abstände, Größengrenze); ob die Grenze in `:develop` größer sein soll (sichtbare Einstellung der Werkzeuge); die Ausnahme in Punkt 13. Wörter, vorläufig: Überlast, Hänger (aus 6.1), harte Grenze, übliche Zeit, streichen, Größengrenze.

**Quellen.** Reset des Treibers: wie in 6.4 (Windows TDR). Unreal, Schrittgrenze und ihre Fehlalarme: https://forums.unrealengine.com/t/infinite-loop-error-where-there-isnt-one/1997310 , https://answers.unrealengine.com/questions/879985/view.html , https://forums.unrealengine.com/t/infinite-loop-in-branch-infinite-loop-error-bug/1326323 . Sonic Pi, Zeit-Ausnahme: https://www.cs.kent.ac.uk/people/staff/dao7/talks/farm2014-aaron-orchard-time.pdf , https://in-thread.sonic-pi.net/t/function-is-messing-with-timing-system-and-causing-threads-to-fall-behind/9713 , https://in-thread.sonic-pi.net/t/timing-error-after-long-pre-processing/5389 , https://in-thread.sonic-pi.net/t/long-running-function/6831 . Rust, Abbruch bei fehlendem Speicher: https://doc.rust-lang.org/std/alloc/fn.handle_alloc_error.html . D3D12 DRED: https://devblogs.microsoft.com/directx/dred/ . Aufholen und Todesspirale: https://gafferongames.com/post/fix_your_timestep/ , https://docs.unity3d.com/Manual/time-handling-variations.html

### Vorüberlegungen zu 6.2 bis 6.6 (Stand vor dem jeweiligen Vorschlag)

- 6.2 (eingearbeitet in den Abschnitt 6.2 oben; hier der Stand davor.) Anhaltender Fehler. Vorgabe: nur melden und halten. Von Hand: "Zustand zurücksetzen" (E6, N23) für Zelle oder Region, am Fehler angeboten; "Swap zurücknehmen". Von selbst zurücksetzen ist heikel: Den Zustand zurückzusetzen, von dem der Ursprung liest, kann Unschuldiges zerstören (`(at! liste 5)` scheitert, weil `liste` kurz ist; `liste` zu leeren hilft nicht und löscht Daten). Sicherer Umfang: der eigene Zustand eines nativen Operators nach einem Defekt (v0.2: "bei Wiederholung wird der Node-State zurückgesetzt"; Schnittstelle "zurücksetzen" in `kern.md` 4.1 Nummer 9); Zellen, die mit dem Ursprung im Kreis hängen (Zelle braucht den Ursprung, Ursprung braucht die Zelle); oder der Kontext, in dem der Ursprung liegt, als Angabe an der Island oder an der Stelle (`try` mit einer Angabe zum Zurücksetzen nach einer Dauer), mit Grenze für die Zahl der Versuche (Erlang). Exakter und geschützter Zustand nie von selbst (N20). Dazu aus N17: Fällt etwas auch unter der bewährten Fassung aus, liegt der Stand von T bereit.
- 6.3 (eingearbeitet in den Abschnitt 6.3 oben; hier der Stand davor.) Aus 6.1b (G6): Die Frage gilt für alle Senken, nicht nur für Bild und Klang; bei einem Strom heißt Halten weiter senden; wo Halten falsch oder gefährlich ist (Laser, Motoren, Nebel, gehaltene Noten), nennt die Deklaration, was nach welcher Zeit gilt. Bild: Der Ausgang hält; die Kette `:fallback` an der Ausgangsstufe sagt, wie lange und was danach (v0.2: "greift nur bei technischem Ausfall"; zu klären, ob eine Kette für beides gilt; Vorgabe eher "halten ohne Ende", weil ein stehendes Bild meist besser ist als ein Notbild). Klang: Halten gibt es nicht; in wenigen Millisekunden auf null, beim Wiederkommen über einen Block ein (W9: der Ton blendet über einen Block).
- 6.4 (eingearbeitet in den Abschnitt 6.4 oben; hier der Stand davor.) Aus 6.1b (G4): In `:develop` wird der Verursacher gesperrt und ist eine Baustelle, statt dass Graph und laufendes Programm auseinanderfallen; zu klären ist, wie er benannt wird und wann ein zweiter Versuch erlaubt ist. Defekt in nativem Code: ein Fehler nach 5.2b; der Zustand des Operators gilt danach als verdächtig. Späte GPU-Fehler: Bestand zurück auf den letzten gültigen Stand, flüchtiger Zustand beginnt neu (NE4); in der Bewährungszeit Grund (b). Verlust des Geräts: neu anlegen, Pipelines aus dem Vorrat; Bestand aus dem letzten Snapshot, wie oft der gezogen wird, ist offen; der verursachende Kernel wird gesperrt (v4). Eine Kopie: heilen. P12: Ein Fehler in einer `:exact`-Island, der nicht aus Zustand, Eingängen, Werten und Fassung folgt, steht im Journal.
- 6.5 (eingearbeitet in den Abschnitt 6.5 oben und dort in der Richtung umgekehrt; hier der Stand davor.) NaN ist ein Wert. v0.2 ersetzt beim Schreiben von Zustand NaN durch den alten Wert (`:nan-guard`, Vorgabe an); das ist versteckte Semantik und kostet auf der GPU einen Pass pro Zustand. Richtung: kein stiller Ersatz; im Programm `(finite x ersatz)` (E8); `check` warnt bei Rückkopplung auf der GPU ohne `finite`; die Runtime zählt NaN in Zellen (CPU immer, GPU stichprobenweise in `:develop` und `:rehearsal`) und meldet es als Warnung.
- 6.6 (eingearbeitet in den Abschnitt 6.6 oben; der Satz "scheitert daran" ist dort zurückgenommen; hier der Stand davor.) Aus 6.1b (G4, G10): Hänger in `:develop`: der langsamste neue Kernel wird gesperrt; der Weg für Eingriffe darf nicht an der überlasteten GPU hängen. Gewöhnlicher Rückstand ist kein Fehler (E13: `:on-overrun`); gemeldet wird er. Harte Zeitgrenze pro Tick: Interpretierter Code prüft sie und scheitert daran (in `:exact`-Islands damit P12); auf der GPU lässt sich nichts abbrechen, dort wird gemessen und gemeldet, in der Bewährungszeit ist es Grund (c). Dazu aus 6.4 (02.12.): Scheitert etwas an einer Zeitgrenze, weil neuer Code die Last erhöht hat, zählt das als Hänger, nicht als Fehler in einer unberührten Island (L8). Viele Abbrüche in einem Tick sind Überlast; die Runtime darf den Aufruf drosseln (L13). Eine Schleife in einem GPU-Körper braucht eine feste Obergrenze, sonst lässt ein Wert von außen die GPU hängen, und der Treiber wird nach zwei Sekunden zurückgesetzt (L3). Ein hängender nativer Aufruf im selben Prozess lässt sich nicht abbrechen (Neustart des Hosts); eine WASM-Komponente lässt sich unterbrechen. In `:exact` gibt es keine Zeitgrenze, die ein Ergebnis ändert (6.4 Punkt 9).

## 7 Schritt 3: Live ansehen (entschieden am 02.12.2026: zweite Fassung mit dem Zusatz zu Show und Installation und den Berichtigungen P1 bis P19)

**Entscheidung (02.12.2026).** Johannes: "Passt". Es gilt der Vorschlag unten in zweiter Fassung, mit dem Zusatz zu `:show` und `:installation`, dem Debug-Ausgang in `:rehearsal` und den Berichtigungen P1 bis P19. Eingetragen in `nd-abschluss.md` (Nachträge; neunte Invariante zu N1), `kern.md` (4.1 Nummer 6, 6.3 Nummer 4 zu `readback`, 10.3), `abgleich.md` (2.19, 3.4, 3.5, 3.6, 3.11 und Abschnitt 6), `korpus/befunde.md` und `korpus/stand.md`. An Schritt 4 gehen: der festgehaltene Tick mit Debug-Ausgang, ob ein Fork mit Debug-Ausgang auf dem Rechner der Show rechnen darf, der Verlauf vor dem Hinsehen, der Probelauf ohne Blicke. An Schritt 5: Zähler und letztes Event je Port; was an einem Blick scheitert, ist keine Meldung der Show.

**Frage.** Was heißt es, den Wert eines Ausdrucks im laufenden Programm anzusehen: Was darf es am Programm ändern, woher kommt der Wert, welche Instanz ist gemeint, und was kostet es die Show?

**Ausgangslage.**
- Entwurf NE8 Punkt 1 (Abschnitt 4, 01.12.): Der Wert jedes Ausdrucks lässt sich live ansehen, ohne das Programm zu ändern; neunte Invariante "Beobachten ändert kein Ergebnis"; auf der CPU und in `:exact` auf das Bit; "auf der GPU übersetzt der Debug-Ausgang die Gruppe neu; dort darf sich höchstens ändern, was auch zwei Rechner unterscheidet"; Vorgabe an NF: Ob eine Zelle weiterläuft, darf nicht davon abhängen, ob jemand ihren Wert braucht oder ansieht.
- v0.2, Kapitel 22: "Inspector (Bereich, Einheit, Herkunft), Live-Werte und Textur-Vorschau"; Showbook mit Live-Ansichten; "Diagnosen erscheinen in Presence, auch aus der Ferne"; das LLM "sieht dieselben … Live-Daten wie Menschen".
- Blueprint v4: §5 "Schedule: … nur Steps, die von Senken, Effekten oder aktiven Inspektoren erreichbar sind". §4 "`observer`-Nodes sind nur Roots, wenn ihre Ansicht sichtbar ist; `bypass` reicht den primären Input durch". §6 C "Inspektion eines fusionierten Drahts fügt dem Kernel einen Debug-Ausgang hinzu (`rgba32f` bzw. kleiner Buffer für Listen) und kompiliert nur diese Gruppe neu. Anzeige für Menschen per MSDF-Text auf der GPU (Vorschau, Pixel-Peeper, Listentabelle, HUD auf der Projektion), für das LLM als Statistik per Reduktion und Readback". "Readback nie blockierend, Ergebnis mit Frame und Alter". §11 "Live-Werte an Drähten". §12 `inspect_pin`, `capture_viewport`. Dazu das Budget "kein Compile während der Show".
- Kern: `kern.md` 4.1 Nummer 6 (Zustand läuft, wenn sein Kontext aktiv ist, sonst friert er ein); E7 ("Was bestimmt, ob ein Teil läuft, ist eine Form und kein Operator; Argumente eines Operators werden immer berechnet"); E9 Regel 10 (jeder Ausdruck auf der GPU bedeutet ein fertiges Raster); N1 (reine Schrittfunktion, Invarianten 1 bis 8); W1 (Handles); NE9 Punkt 2 (wie ein Ausdruck genannt wird).
- Aus Schritt 2: 6.1a (auf der Seite bauen und umstecken); 6.1b G2 ("wird vorbereitet"); 6.6 (Vorrang: Vorschau zuletzt); die Gründe für "ohne Wert" (5.2b, Baustelle, gesperrt).
- `abgleich.md` hat zu den beiden Sätzen des Blueprints über erreichbare Steps und `observer`-Nodes kein Urteil.

**Befund.**
1. Kern und Blueprint widersprechen sich, ohne dass es festgehalten ist. Nach dem Kern läuft Zustand, wenn sein Kontext aktiv ist; ob jemand den Wert braucht, kommt nicht vor. Nach Blueprint v4 läuft nur, was von einer Senke, einer Wirkung oder einem aktiven Inspektor erreichbar ist. Ein Zähler in einem Node, der noch an nichts hängt, liefe danach nur, solange jemand hinsieht.
2. Das ist das Modell von TouchDesigner: Der offene Viewer steht dort auf der Liste der Gründe, aus denen ein Operator gerechnet wird. Ein Patch verhält sich dann anders, wenn man ihn ansieht.
3. Beim Patchen wird auf der Seite gebaut und dann umgesteckt (6.1a). Was auf der Seite steht, muss sich ansehen lassen, bevor es an einem Ausgang hängt. "Unbenutzt heißt inaktiv" scheidet deshalb aus: Dann sähe man nichts, oder das Hinsehen schaltete ein.
4. "Der Wert unter dem Zeiger" ist nicht eindeutig. Ein Ausdruck im Text hat zur Laufzeit keine, eine oder viele Instanzen: Aufrufe eines Operators, Elemente eines `for-each`, Texel, Durchläufe, Rechner. Unreal verlangt deshalb, die Instanz zu wählen; ohne Wahl bewegen sich die Werte nicht, und im Forum ist das eine ständige Quelle von Verwirrung.
5. Oft gibt es keinen Wert: inaktiver Zweig, Fehler, Baustelle, gesperrt, wird vorbereitet. Dann ist der Grund die Auskunft.
6. Hinsehen kostet Rechenzeit, und im Bildtakt ist die Zeit ein Eingang (`tick-dt`). "Ändert nichts" lässt sich deshalb nur für die Schrittfunktion zusagen, nicht für die Uhr.

**Erste Fassung, Einwand von Johannes, zweite Fassung (02.12.).** Die erste Fassung verbot, einen laufenden Kernel fürs Hinsehen zu tauschen ("Was läuft, wird fürs Hinsehen nicht ausgetauscht"), und ließ Zwischenwerte stattdessen in einem eigenen Kernel daneben noch einmal rechnen. Gründe damals: gleiche Bits der Show auch auf der GPU, kein Übersetzen im laufenden Weg, kein voller `rgba32f`-Ausgang pro Draht.

Johannes dazu: Gerade beim Ansehen von GPU-Inhalt ist es in Ordnung, wenn der Wert (als SDF-Typo gerendert) oder die Textur erst ein paar Frames später erscheint, weil der Shader dafür erst geändert werden muss. Sobald Ressourcen und Shader gebaut sind, sind sie in Echtzeit da. Der Debug-Ausgang wird also erst angelegt, wenn er gebraucht wird.

Das ist richtig und besser als die erste Fassung. Der Debug-Ausgang im laufenden Kernel (Blueprint §6 C) zeigt den Wert, den die Show wirklich rechnet. Die Rechnung daneben zeigt eine Kopie, und sie versagt genau dort, wo es schwierig wird:
- gezeichnete Geometrie (`draw`): Ein Zwischenwert im Fragment-Teil ließe sich nur sehen, indem noch einmal gezeichnet wird;
- Abtasten mit Ableitungen (Wahl der Mip-Stufe): Ein Kernel, der nur an einzelnen Pixeln rechnet, hat keine;
- Streuen und Atomics: Die Reihenfolge ist nicht wiederholbar, die Kopie käme anders heraus als das Original;
- Zustand, der in place geschrieben wird: Nach dem Lauf sind die Eingänge weg.
Dazu rechnet sie alles bis zum angesehenen Punkt doppelt. Der Preis des Debug-Ausgangs ist kleiner, als die erste Fassung annahm: Er existiert nur, solange jemand hinsieht, und seine Größe richtet sich nach dem Bedarf (ein Wert, eine Vorschau, volle Auflösung für den Texel unter dem Zeiger).

**Zusatz von Johannes (02.12.).** In Show und Installation soll der Debug-Ausgang nicht funktionieren, außer er leitet einen Wert ausdrücklich aus; Beispiel: wie viele Partikel noch übrig sind. "Aber das leite ich bewusst aus." Damit entfällt die Ausnahme der ersten beiden Fassungen ("mit dem Recht zu ändern"): In `:show` und `:installation` wird fürs Hinsehen nichts gebaut, auch nicht für den, der dort ändern darf. Das Budget "kein Compile während der Show" gilt fürs Hinsehen wieder ohne Ausnahme (übersetzt wird dort nur, wenn jemand einen Swap einreicht, im Hintergrund), und was in der Show zu sehen sein soll, steht im Programm und ist damit geprobt (Punkte 8 und 10).

Was vom Bedenken bleibt, sind zwei Bedingungen (Punkt 1 b und Punkt 8) und eine ehrliche Grenze: Ein zusätzlicher Gebrauch eines Zwischenwerts kann ändern, wie der Shader-Compiler rechnet (ob er Multiplikation und Addition zusammenzieht). Auf das Bit lässt sich "ändert nichts" deshalb nur auf der CPU und in `:exact` zusagen; auf der GPU gilt, was der Entwurf NE8 schon sagte.

**Prüfung vom 02.12. (Johannes: "Prüfe nochmal gründlich"; zur Probe: "Ja, bei Probe darf Debug-Ausgang sein").** Die Wurzel hält. Vier Dinge waren falsch oder widersprachen sich; sie sind unten eingearbeitet.
- P1, in Regel 1 a fehlte etwas. Dort stand, Unbenutztes ohne Zustand "darf" die Runtime auslassen. Dann hinge an der Runtime, ob ein Fehler in so einem Ausdruck gemeldet wird. Jetzt: Es wird nicht gerechnet, außer für einen Blick; ein Fehler darin existiert nicht, bis jemand den Wert braucht.
- P2, Widerspruch zwischen Regel 1 a und dem Ausleiten. Ein Wert, den sonst nichts braucht, würde nach Regel 1 a in der Show gar nicht gerechnet, läge also nicht vor. Es geht trotzdem auf, aber nur aus einem bestimmten Grund: `readback` ist Zustand (E10: mit Startwert, zählt wie `prev`) und läuft deshalb mit seinem Kontext. Ausleiten ist also genau `readback`; der Hinweis `^materialize` genügt nicht. Eine neue Form braucht es nicht.
- P3, zu weit gefasst: "auf der CPU liegt jeder Wert vor, die Runtime hält ihn fest". Das ist nicht umsonst: Eine große flache Sammlung, die in place geändert wird, müsste für den Blick in jedem Tick ganz kopiert werden (E8), und Zwischenwerte einer verschmolzenen Kette über eine Sammlung gibt es gar nicht. Jetzt: In `:show` und `:installation` liest Hinsehen nur; zugesagt ist dort, was Zustand, Schnittstelle oder ausgeleitet ist (Punkt 8). Festhalten und Anlegen auf der CPU gibt es wie den Debug-Ausgang nur in `:develop` und `:rehearsal`.
- P4, Fehler: "was an einem Blick scheitert, sperrt nichts". Ein Kernel, der nur für einen Blick läuft (eine schwere Kette auf der Seite), kann die GPU hängen lassen wie jeder andere. Der Schutz aus 6.6 gilt für alles, was läuft; und auf der CPU muss die Rechnung für einen Blick hinter dem Tick liegen, damit ein Blick keine Island aufhält.
- Präzisierungen: Eine Kette auf der Seite wird für ihre Vorschau in voller Größe gerechnet, weil Größen zur Bedeutung gehören (P5). Zwei weitere Gründe für "kein Wert": wird nicht gebraucht; in diesem Modus nicht zu sehen (P6). "Aus demselben Tick" gilt innerhalb einer Island; über Islands hinweg nach der Show-Zeit (P7). Macht ein Kernel mit Debug-Ausgang Schwierigkeiten, läuft wieder der ohne, und ein Swap geht vor (P8). Der Wechsel nach `:show` wartet, bis die Kernel ohne Debug-Ausgang laufen (P9). Das Werkzeug zeigt schon in `:develop` und `:rehearsal`, welche Blicke in der Show dunkel wären (P10). In der Show ist der Editor ein eigener Prozess; Raster kommen dort herauskopiert und einige Bilder später an, direkt auf der GPU angezeigt wird nur im selben Prozess (P11). Im Text geht man von einem Aufruf aus in die Definition hinein (P12).
- Zweiter Durchgang derselben Prüfung, am Wortlaut von E7, E10, 6.1 L8, 6.4, 6.6 und Blueprint v4:
  - P13, Zurechnung. Ein Kernel mit Debug-Ausgang ist ein neu gebauter Kernel und kann wie jeder neue den Treiber zu Fall bringen (6.4). Nennt die Spur beim Ausfall des Geräts einen solchen Kernel, gilt der Verdacht zuerst dem Debug-Ausgang: Er wird entfernt und nicht von selbst wieder gebaut, und kein Swap wird deswegen zurückgenommen (sonst träfe 6.1 L8 den Falschen). Das ist zugleich der technische Grund für die Regel von Johannes: In der Show gibt es dieses Risiko nicht.
  - P14, Rückkopplung. Rundet der Kernel mit Debug-Ausgang anders, bleibt das bei Zustand auf der GPU nicht in den letzten Bits: Ein System, das kleine Unterschiede verstärkt (Fluid, Partikel mit Kollision), läuft sichtbar anders weiter, so wie auf einem zweiten Rechner. Dasselbe gilt für einen CPU-Wert, der über `readback` von der GPU kommt. Invariante und Grenzen sagen es jetzt.
  - P15, "gebraucht" war nicht bestimmt. Jetzt: Von einer Senke, einer Wirkung oder einer Zelle führt im Programm ein Weg dorthin. Ob etwas gerechnet wird, dessen Leser in diesem Tick alle inaktiv sind, geht an NF (daran hängt, ob ein Fehler darin gemeldet wird).
  - P16, Verlauf in der Show. "Nur lesen, selten" heißt: Ein Verlauf zeigt dort, was gelesen wurde, und nicht, was dazwischen geschah. Für Events braucht es deshalb Zähler und das letzte Event, die immer vorliegen (Schritt 5).
  - P17, "kein Compile während der Show". Das Budget meint das laufende Programm (`check --show`, Pipeline-Manifest). Hinsehen übersetzt dort nie; ein eingereichter Swap übersetzt weiter im Hintergrund.
  - P18, offen für Schritt 4: ob auf dem Rechner der Show ein Fork mit Debug-Ausgang rechnen darf. Nach dem Zusatz liegt nahe: nein, nur auf einem anderen Rechner oder nach dem Wechsel des Modus.
  - P19, was sich ausleiten lässt. `readback` steht auf oberster Ebene (E10); ausleiten lässt sich deshalb, was dort ein Wert ist: eine Zahl, eine Sammlung, ein Raster. Ein Zwischenwert im Körper eines `for-each` oder eines Pixel-Delegates muss dafür als Feld oder als eigenes Raster herausgegeben werden. Für einen Wert der CPU, den sonst nichts braucht, fehlt das Gegenstück: Er muss an einer Senke hängen, die ihn zeigt, oder in einer Zelle gehalten werden. Welche Senken es gibt und ob es eine eigene kleine Form braucht, geht an NK.
  - Dazu Vorgaben: Der Kernel ohne Debug-Ausgang bleibt gebaut, solange es den mit gibt (dann braucht weder die Rückkehr noch der Wechsel des Modus ein Übersetzen); Zeiten mit Debug-Ausgang zählen nicht in die übliche Zeit eines Kernels (6.6); ein Probelauf, der Last misst, läuft ohne Blicke (Schritt 4); Blick auf Klang (NG).

**Vorschlag (zweite Fassung; so entschieden).**
1. Neunte Invariante (zu N1): Hinsehen ändert nichts. Bei gleichen Eingängen hängt kein Zustand, keine Wirkung und kein Wert des Programms davon ab, ob, wie oft oder von wem etwas angesehen wird. Für alles, was auf der CPU gerechnet wird, und in `:exact` gilt das auf das Bit; auf der GPU so genau, wie zwei Rechner übereinstimmen, und das gilt auch für einen Wert, der über `readback` von dort auf die CPU kommt. Daraus drei Regeln:
   - (a) Was läuft, hängt nie am Hinsehen und nie am Gebrauch. Zustand läuft mit seinem Kontext (`kern.md` 4.1 Nummer 6), auch wenn sein Wert nirgends hingeht. Was keinen Zustand hat und nirgends gebraucht wird, wird nicht gerechnet, außer für einen Blick (Punkt 8). Gebraucht heißt: Von einer Senke, einer Wirkung oder einer Zelle führt im Programm ein Weg dorthin. Ein Fehler in etwas, das nicht gebraucht wird, existiert deshalb nicht, bis jemand den Wert braucht; der Blick zeigt, dass der Ausdruck scheitern würde. (Vor der Prüfung: "darf die Runtime auslassen".)
   - (b) Was fürs Hinsehen gebraucht wird, entsteht erst, wenn es gebraucht wird, und verschwindet danach wieder. In `:develop` und `:rehearsal` darf die Runtime einem laufenden Kernel dafür einen Debug-Ausgang hinzufügen (in `:show` und `:installation` nicht, Punkt 8): Sie übersetzt die Gruppe im Hintergrund mit dem zusätzlichen Ausgang und tauscht sie an einer Bildgrenze. Das ändert keine Zelle und keine Wirkung, ist kein Swap (die Fassung bleibt dieselbe) und steht nicht im Journal. Lässt sich der Kernel mit Debug-Ausgang nicht bauen, läuft der alte weiter, und der Blick sagt es. (Erste Fassung: Kein laufender Kernel wird fürs Hinsehen neu übersetzt.)
   - (c) Hinsehen verbraucht nichts: keine Events, keine Frames einer Quelle, keine Zufallszahlen; es führt keine Wirkung aus.
2. Woher der Wert kommt. Vier Fälle; das Werkzeug sagt, welcher gilt. Der zweite und der dritte Fall gibt es nur in `:develop` und `:rehearsal` (Punkt 8).

   | Fall | Was | Wann zu sehen |
   | --- | --- | --- |
   | liegt vor | Zellen, also aller Zustand, auch ein `readback`; Ports und Quellen mit ihrem Status; Events und Wirkungen des Ticks; Ausgänge. Dazu, was die Runtime ohnehin hat: Werte an den Grenzen von Kernels und Werte der CPU, die nicht überschrieben wurden | sofort |
   | über einen Debug-Ausgang | Zwischenwerte in einem verschmolzenen Kernel, im Körper eines `for-each` oder eines Pixel-Delegates, im Fragment-Teil eines `draw`. Auf der CPU dasselbe ohne Übersetzen: Die Runtime hält einen Wert fest, den sie sonst überschriebe, oder legt den Zwischenwert einer verschmolzenen Kette über eine Sammlung an | einige Bilder nach dem ersten Hinsehen ("wird vorbereitet", 6.1b G2), danach in jedem Bild |
   | wird nur fürs Hinsehen gerechnet | Unbenutztes ohne Zustand, etwa eine Kette, die noch auf der Seite steht; in voller Größe, denn Größen gehören zur Bedeutung | ebenso; ist der Blick zu, wird es nicht gerechnet |
   | nicht zu sehen | das Innere eines nativen Operators | nur Eingänge und Ausgang |

   Im selben Prozess wird direkt auf der GPU angezeigt (ein Wert als SDF-Text, ein Raster als Bild), ohne Umweg über die CPU. Werkzeuge außerhalb und Agenten bekommen Werte der GPU per Readback, einige Bilder später, mit Tick und Alter. Scheitert etwas, das nur fürs Hinsehen gerechnet wird (Fehler, zu groß), steht das am Blick: Es ist keine Meldung der Show und zählt nicht für 6.1 und 6.2. Der Schutz gegen Hänger gilt dagegen für alles, was läuft. Auf der CPU rechnet die Runtime für einen Blick nach dem Tick und mit eigener Grenze, sodass ein Blick keine Island aufhält. Auf der GPU wird ein Kernel, der nur für einen Blick läuft und über der Grenze liegt, gesperrt wie jeder andere (6.6 Punkt 7). Macht ein Kernel mit Debug-Ausgang Schwierigkeiten (er lässt sich nicht bauen, meldet einen Fehler, ist zu langsam), läuft wieder der ohne; ein Swap, der inzwischen eintrifft, geht vor. Nennt die Spur beim Ausfall des Geräts einen Kernel mit Debug-Ausgang (6.6 Punkt 7), gilt der Verdacht zuerst dem Debug-Ausgang: Er wird entfernt und nicht von selbst wieder gebaut, und kein Swap wird deswegen zurückgenommen (6.1 L8); erst wenn es ohne ihn wieder geschieht, gilt 6.1.
3. Was unter dem Zeiger steht: der Wert, oder der Grund, warum es keinen gibt, und seit wann. Gründe: Zweig nicht aktiv (mit dem Wert der Bedingung); läuft gerade nicht (`every-when`, mit der Zeit, seit der der Wert hält); ohne Wert nach einem Fehler (mit dem Ursprung); Baustelle; gesperrt; wird vorbereitet; Quelle nicht bereit (ihr Status); wird nicht gebraucht (nichts liest den Wert); in diesem Modus nicht zu sehen.
4. Welche Instanz. Der Zeiger meint die Instanz, durch die man hineingegangen ist: Der Weg vom Körper der Island durch Aufrufe, Elemente, Zweige und Durchläufe ist der Kontext (NE9 Punkt 2). Im Text geht man von einem Aufruf aus in die Definition hinein; sie zeigt dann diese Instanz. Ohne Weg (eine Definition im Texteditor, ein Agent) gibt es keine stille Wahl: bei genau einer Instanz ihr Wert, sonst die Zahl der Instanzen, eine Zusammenfassung (Anzahl, kleinster und größter Wert) und die Auswahl. Ein `for-each` zeigt alle Elemente als Tabelle oder Statistik und eines nach Schlüssel; ein Raster ein Bild und den echten Texel unter dem Zeiger (die Vorschau darf verkleinern, der Texel nicht); ein Pool Tabelle oder Statistik und ein Element nach Platz. Im Cluster gehört der Rechner zum Weg (NL).
5. Zeit. Jeder Wert trägt seinen Tick und sein Alter. Innerhalb einer Island lassen sich Blicke auf denselben Tick ausrichten (Werte von der GPU kommen später an; die Anzeige wartet dann auf sie); über Islands hinweg nach der Show-Zeit. Für Werte, die sich mit jedem Bild ändern, gibt es Verlauf und Statistik (`inspect_pin`: kleinster, größter, mittlerer Wert, Zahl der nicht endlichen) und die stehende Anzeige: Die Anzeige bleibt stehen, das Programm läuft weiter (das ist nicht das Festhalten eines Ticks aus Schritt 4). Ein Verlauf beginnt mit dem Hinsehen. Events erscheinen als Liste der letzten, mit ihren Ticks.
6. Ein angehefteter Blick gehört dem Werkzeug, nicht dem Programm. Er steht nicht im Programmtext, löst keinen Swap aus und folgt seinem Ausdruck über Swaps (W1); verschwindet der Ausdruck, sagt er es. Die `observer`-Nodes aus Blueprint v4 entfallen als Nodes. Was auf einem Ausgang erscheinen soll, ist kein Ansehen, sondern Programm: `hud`, oder der Ausgang wird umgesteckt (eine Geste, 6.1a).
7. Kosten. Ein Debug-Ausgang kostet seinen Ausgang, solange er gebraucht wird; nach einer kurzen Frist ohne Blick verschwindet er wieder (damit der Zeiger nicht bei jeder Bewegung neu übersetzen lässt). Hinsehen hat den niedrigsten Vorrang (6.6): Reicht die Zeit nicht, wird der Blick seltener oder setzt aus, nie die Show. Die Werkzeuge zeigen, was ein Blick kostet. Zustand, der läuft und nirgends gebraucht wird, zeigen `explain` und der Graph als "läuft, unbenutzt" mit seinen Kosten; `check` nennt ihn im Preflight. Wer ihn anhalten will, schaltet ihn mit einer Form ab: Ein inaktiver Zweig friert ein (E14).
8. Modi (zweite Fassung mit dem Zusatz von Johannes).

   | | `:develop` | `:rehearsal` | `:show`, `:installation` |
   | --- | --- | --- | --- |
   | ansehen, was vorliegt | ja | ja | ja, nur lesen |
   | Debug-Ausgang bei Bedarf; auf der CPU festhalten und anlegen | ja | ja | nein |
   | Unbenutztes nur fürs Hinsehen rechnen | ja | ja | nein |

   In `:show` und `:installation` liest Hinsehen nur: Es löst keine Rechnung, kein Festhalten und kein Übersetzen aus, und kein laufender Kernel wird getauscht, gleich wer fragt. Die einzige Arbeit ist das Herauskopieren, verkleinert, selten und mit dem niedrigsten Vorrang. Zugesagt ist dort: Zellen, Ports und Quellen, Events, Wirkungen mit den Werten, die sie lesen, Ausgänge und was ausgeleitet ist (Punkt 10). Was die Runtime darüber hinaus ohnehin hat, zeigt das Werkzeug; darauf ist kein Verlass. Für eine Fassung steht fest, was das ist; deshalb kann das Werkzeug es vorher zeigen. Ein Verlauf zeigt dort, was gelesen wurde, und nicht, was dazwischen geschah; für Events liegen Zähler und das letzte Event vor (Schritt 5). Über etwas, das nicht vorliegt, sagt der Blick: "in diesem Modus nicht zu sehen", und nennt die beiden Wege: ausleiten (Punkt 10) oder am festgehaltenen Tick im Fork ansehen (Schritt 4). Ansehen, was vorliegt, darf in jedem Modus, wer die Sitzung sehen darf, auch aus der Ferne. Für Agenten gilt dasselbe (`inspect_pin`, `capture_viewport`), mit dem Weg statt einer Node-ID. In `:rehearsal` bleibt der Debug-Ausgang an, weil dort gesucht wird (von Johannes bestätigt); solange jemand hinsieht, läuft dort ein anderer Kernel als in der Show. Der Wechsel nach `:show` oder `:installation` wartet, bis überall die Kernel ohne Debug-Ausgang laufen. Das Werkzeug zeigt schon in `:develop` und `:rehearsal`, welche Blicke in der Show dunkel wären, und nennt sie beim Wechsel noch einmal. (Erste und zweite Fassung: in Probe, Show und Installation mit dem Recht, dort zu ändern.)
9. Ansehen setzt nichts. Einen Wert ändern ist W8 (Literale, Controls) oder Zustand von Hand (N18) und gehört nicht zum Blick.
10. Ausleiten (nach der Prüfung genauer). Was in jedem Modus zu sehen sein soll, sagt das Programm. Für einen Wert der GPU gibt es die Form dafür schon: `(readback g start)` (E10). Es holt eine Zahl, ein Array oder, mit `:scale`, ein verkleinertes Bild auf die CPU. `readback` ist Zustand: Es hält den zuletzt angekommenen Wert und hat einen Startwert. Nach Regel 1 a läuft es deshalb mit seinem Kontext, auch wenn sonst nichts den Wert braucht, und liegt in jedem Modus vor. Der Hinweis `^materialize` aus dem Blueprint genügt dafür nicht: Ein Raster ohne Zustand, das sonst nichts braucht, wird nach Regel 1 a nicht gerechnet. Ausgeleitetes ist Programm: Es kostet immer, `explain` zeigt es (E10), es ist geprobt, und es während der Show hinzuzufügen ist ein Swap mit allen Regeln. `readback` steht auf oberster Ebene; ausleiten lässt sich deshalb, was dort ein Wert ist: eine Zahl, eine Sammlung, ein Raster. Einen Zwischenwert im Körper eines `for-each` oder eines Pixel-Delegates gibt man dafür als Feld des Elements oder als eigenes Raster heraus; wie der Compiler das rechnet (eigener Kernel oder zweiter Ausgang), zeigt `explain`. In einer `:exact`-Island steht kein `readback` (E10); dort gibt es keine Werte der GPU. Für einen Wert der CPU heißt ausleiten: ihn einer Senke geben, die ihn zeigt, oder ihn in einer Zelle halten; ohne das wird er, wenn ihn sonst nichts braucht, nach Regel 1 a nicht gerechnet. Welche Senken es dafür gibt und wohin sie anzeigen (Pult, `hud` auf einem Ausgang, Presence, eine `defhealth`-Regel), geht an NK.

**Durchgespielt.**

| Was geschieht | Was man sieht | Was es die Show kostet |
| --- | --- | --- |
| Patchen: eine Kette ohne Zustand steht auf der Seite, ihre Vorschau ist offen | die Vorschau; die Kette wird nur dafür gerechnet | ihre Rechenzeit, solange die Vorschau offen ist; danach nichts |
| Dieselbe Kette wird an den Ausgang gesteckt | dasselbe Bild wie in der Vorschau | ab jetzt gehört sie zum Programm |
| Eine Kette mit Rückkopplung steht auf der Seite | ihr Wert liegt vor; der Graph zeigt "läuft, unbenutzt, 3 ms" | 3 ms, ob jemand hinsieht oder nicht |
| Zeiger über einem Draht mitten in einem verschmolzenen Kernel | erst "wird vorbereitet"; ein paar Bilder später der Wert als Text oder das Bild, dann in jedem Bild | ein zusätzlicher Ausgang, solange hingesehen wird |
| Zeiger weg | nichts | nach kurzer Frist läuft wieder der Kernel ohne Debug-Ausgang |
| Der Operator `funke` ist an drei Orten aufgerufen; seine Definition ist im Texteditor offen, der Zeiger steht über `alter` | "3 Instanzen, 0,2 bis 4,1" und die Auswahl | nichts |
| Im Graph über `szene` in `funke-links` hineingegangen, Zeiger über `alter` | der Wert dieser Instanz | nichts |
| `for-each` über 200 Striche, Zeiger im Körper | Statistik über alle, ein Strich nach Schlüssel | wenig |
| Zeiger über einem Ausdruck im inaktiven Zweig | "nicht aktiv seit 12 s; `(> pegel 0.5)` ist falsch (0,31)" | nichts |
| Zeiger über einem Ausdruck hinter einem Fehler | "ohne Wert seit Tick 8812: `(at! palette 7)` in `farbe`" | nichts |
| `:show`, Überlast | Vorschauen werden seltener oder stehen, mit ihrem Alter | der Ausgang bleibt unberührt |
| `:show`, jemand sieht aus der Ferne zu | Zellen, Werte an den Grenzen, was ausgeleitet ist | fast nichts |
| `:show`: Zeiger über einem Draht mitten in einem verschmolzenen Kernel | "in diesem Modus nicht zu sehen", mit den beiden Wegen: ausleiten, oder am festgehaltenen Tick im Fork | nichts; kein Kernel wird getauscht |
| Die Zahl der übrigen Partikel soll in der Show zu sehen sein | das Programm schreibt `(readback n 0)` unter einem Namen; der Wert liegt vor, in jedem Modus, einige Bilder alt | das Zurücklesen, immer; geprobt |
| `:develop`: Die Kette auf der Seite, deren Vorschau offen ist, erweist sich als viel zu schwer | ihr Kernel wird gesperrt wie jeder andere (6.6); der Blick sagt es | ein spätes Bild; der Ausgang läuft weiter |
| Ein Ausdruck ohne Zustand, den nichts braucht, enthält `(at! palette 7)` bei vier Einträgen | keine Meldung, kein Fehler; ein Blick darauf zeigt "würde scheitern: `at!` außerhalb" | nichts |
| `:show`: Zeiger über einer großen Sammlung der CPU, die in place geändert wird | "in diesem Modus nicht zu sehen"; in der Probe hätte die Runtime sie für den Blick festgehalten | nichts |
| `:rehearsal`: Ein Swap ist in der Bewährungszeit; das Gerät fällt aus, und die Spur nennt einen Kernel mit Debug-Ausgang | der Debug-Ausgang wird entfernt und nicht von selbst wieder gebaut; der Swap bleibt | die Bilder des Ausfalls (6.4) |
| `:rehearsal`: Blick auf einen Zwischenwert in einer Fluid-Simulation | der Wert; die Simulation kann von da an anders verlaufen als ohne Blick (Rundung), so wie auf einem zweiten Rechner | einen Ausgang; kein Fehler |
| `:show`: Die Zahl der Striche in einem Pool der CPU soll zu sehen sein, und sonst braucht sie nichts | ohne Senke wird `(count striche)` nicht gerechnet; mit `hud` oder einer Anzeige am Pult liegt sie vor | die Rechnung, immer; geprobt |
| `:installation`: Ein Fehler zeigt sich nur dort | zu sehen ist, was vorliegt; für mehr wird ein Tick festgehalten und anderswo im Fork mit Debug-Ausgang gerechnet (Schritt 4), oder jemand wechselt bewusst den Modus | nichts am laufenden Kernel |
| Wechsel von `:rehearsal` nach `:show`, zwei Blicke sind angeheftet, einer auf einem Zwischenwert | das Werkzeug nennt den Blick, der dunkel wird, und bietet an, ihn auszuleiten | die Debug-Ausgänge sind vor dem Wechsel entfernt |
| Ein Agent ruft `inspect_pin` ohne Weg auf einen Ausdruck mit vielen Instanzen | die Liste der Instanzen, keine stille Wahl | nichts |

**Was das an Entschiedenem und an den Entwürfen ändert (ausdrücklich).**
- N1: dazu die neunte Invariante.
- `kern.md` 4.1 Nummer 6 und E7: bleiben; dazu steht jetzt ausdrücklich, dass Gebrauch und Hinsehen nicht bestimmen, ob Zustand läuft.
- Entwurf NE8 Punkt 1: bleibt, auch im Satz zur GPU ("höchstens, was auch zwei Rechner unterscheidet").
- Blueprint v4 §6 C (Debug-Ausgang im Kernel der Gruppe): bleibt, mit drei Zusätzen: angelegt erst bei Bedarf und wieder entfernt; kein Swap und kein Eintrag im Journal; nur in `:develop` und `:rehearsal`. Das Budget "kein Compile während der Show" (`check --show`) gilt damit für das laufende Programm und fürs Hinsehen ohne Ausnahme; ein eingereichter Swap übersetzt weiter im Hintergrund.
- E10 (`readback`): unverändert; es ist zugleich das Ausleiten (Punkt 10). Der Hinweis `^materialize` aus Blueprint v4 bleibt, was er war, und leitet nichts aus.
- Blueprint v4 §5 ("nur Steps, die von Senken, Effekten oder aktiven Inspektoren erreichbar sind"): geändert. Wurzeln sind Senken, Wirkungen und Zellen; ein Blick fügt nur Schritte ohne Zustand hinzu.
- Blueprint v4 §4 (`observer`-Nodes als Roots, solange sichtbar): entfällt; Blicke sind Sache des Werkzeugs. `bypass` geht an NF und die Werkzeuge: Eine Geste, die abschaltet oder überbrückt, ist eine Änderung am Programm.
- Die Vorgabe an NF aus dem Entwurf ist hier entschieden; NF regelt noch, wann etwas ohne Zustand gerechnet wird (Raten, Rechnen nur bei Änderung).
- v0.2 Kapitel 22 (Live-Werte, Textur-Vorschau, Showbook, Presence) und `inspect_pin`, `capture_viewport`: bleiben, mit diesen Regeln.

**Vergleich.** TouchDesigner rechnet nach Bedarf, und ein sichtbarer Viewer ist Bedarf; die übliche Empfehlung ist, Viewer zu schließen, und im Perform-Modus zählen sie nicht. Das ist billig, aber das Verhalten hängt am Hinsehen. Unreal Blueprint zeigt Werte einer Instanz, die man im Editor wählen muss ("Debug Object"); ohne Wahl bleibt die Anzeige stehen oder zeigt die erste Instanz. Der Vorschlag nimmt von dort die Pflicht zur Wahl und vermeidet die stille Vorgabe.

**Grenzen.**
- Auf der GPU kann ein Debug-Ausgang die Rundung dessen ändern, was das Programm rechnet, weil der Shader-Compiler mit einem zusätzlichen Gebrauch anders zusammenziehen darf. Zugesagt ist dort gleiche Bedeutung; gleiche Bits gibt es für das, was auf der CPU gerechnet wird, und in `:exact`. Bei Zustand auf der GPU bleibt es nicht bei den letzten Bits: Eine Rückkopplung, die kleine Unterschiede verstärkt (Fluid, Partikel mit Kollision), läuft mit einem Blick sichtbar anders weiter als ohne, so wie auf einem zweiten Rechner. Die Engine soll gleiche Bits anstreben (Vorgabe an den Blueprint). In `:show` und `:installation` gibt es die Frage nicht.
- Ein Kernel mit Debug-Ausgang ist ein neu gebauter Kernel. Im schlimmsten Fall bringt er wie jeder neue den Treiber zu Fall (6.4); dann fehlen Bilder. Dasselbe gilt für nativen Code in einer Kette, die nur fürs Hinsehen gerechnet wird. In `:develop` und `:rehearsal` ist das der Preis des Hinsehens; in `:show` und `:installation` gibt es ihn nicht.
- Über die Zeit kann Hinsehen wirken: Es kostet Rechenzeit, und im Bildtakt ist die Zeit ein Eingang. Dagegen steht nur der niedrigste Vorrang. Auf einem Rechner teilen sich Blick und Show die GPU; ein spätes Bild ist damit nicht ausgeschlossen.
- Zustand, der läuft und nirgends gebraucht wird, kostet, bis man ihn abschaltet. Das ist der Preis dafür, dass Hinsehen nichts ändert.
- In `:show` und `:installation` ist nur zugesagt, was Zustand, Schnittstelle oder ausgeleitet ist. Ob ein Zwischenwert darüber hinaus zu sehen ist, hängt daran, wie die Runtime rechnet; das Werkzeug zeigt es vorher an.
- Die Vergangenheit eines Werts gibt es erst ab dem Hinsehen (sonst Schritt 4).
- Native Operatoren bleiben innen dunkel.
- Ausleiten lässt sich nur, was auf oberster Ebene ein Wert ist. Wer einen Zwischenwert im Körper eines `for-each` oder eines Pixel-Delegates in der Show sehen will, muss das Programm dafür umschreiben.

**Vorgaben an andere Gruppen.**
- NF: wann etwas ohne Zustand gerechnet wird (Raten, nur bei Änderung); ob etwas gerechnet wird, dessen Leser in diesem Tick alle inaktiv sind (daran hängt, ob ein Fehler darin gemeldet wird); Abschalten und Überbrücken (`bypass`) als Gesten.
- Blueprint: Wurzeln des Schedules (Senken, Wirkungen, Zellen); Debug-Ausgang bei Bedarf, im Hintergrund übersetzt und an einer Bildgrenze getauscht, mit einer Frist, nach der er wieder verschwindet; Größe und Format nach Bedarf (ein Wert, eine Vorschau, volle Auflösung); Anzeige auf der GPU ohne Readback; gleiche Bits mit und ohne Debug-Ausgang anstreben (kein Zusammenziehen von Multiplikation und Addition, wo es die Backends erlauben; Spike); auf der CPU festhalten statt überschreiben, nur in `:develop` und `:rehearsal`; die Rechnung für einen Blick nach dem Tick, mit eigener Grenze; die Anzeige, welche Blicke in `:show` dunkel wären; der Wechsel des Modus wartet auf die Kernel ohne Debug-Ausgang; Readback mit Tick und Alter; der Weg zum Editor entkoppelt und in der Rate begrenzt; der Kernel ohne Debug-Ausgang bleibt gebaut, solange es den mit gibt; die Spur kennzeichnet Kernel mit Debug-Ausgang; ihre Zeiten zählen nicht in die übliche Zeit (6.6).
- NL: der Rechner als Teil des Wegs; Ansehen aus der Ferne. NK: wohin Ausgeleitetes angezeigt wird (Pult, `hud`, Presence, `defhealth`); Vorschau und Multiviewer als Teil der Show bleiben dort; die Senken, die einen ausgeleiteten Wert zeigen, auch für Werte der CPU, und ob es dafür eine eigene kleine Form braucht.
- NG: Blick auf Klang (Pegel, Verlauf) als Abgriff an einer Blockgrenze; im Inneren eines Klang-Kernels wie ein Debug-Ausgang und nie im Klang-Thread übersetzt.
- Schritt 4: Ein festgehaltener Tick lässt sich mit Debug-Ausgang noch einmal rechnen (NE9 Punkt 5); das ist in `:show` und `:installation` der Weg, etwas zu sehen, das nicht vorliegt, und Schritt 4 muss sagen, was das Festhalten dort kosten darf. Ein Verlauf vor dem Hinsehen. Ob auf dem Rechner der Show ein Fork mit Debug-Ausgang rechnen darf (nach dem Zusatz von Johannes liegt nahe: nein). Ein Probelauf, der Last misst, läuft ohne Blicke. Schritt 5: Was an einem Blick scheitert, ist keine Meldung der Show; Zähler und letztes Event je Port liegen immer vor.

**Offen dazu.** Wörter, vorläufig: Blick, anheften, liegt vor, ausleiten, stehende Anzeige. Ob in `:develop` jeder Node eine Vorschau zeigt (Werkzeug). Die Frist, nach der ein Debug-Ausgang verschwindet. Ob auf dem Rechner der Show ein Fork mit Debug-Ausgang rechnen darf (Schritt 4). Ob das Ausleiten eines CPU-Werts eine eigene Form braucht (NK).

**Quellen.** TouchDesigner, was einen Operator rechnen lässt: https://docs.derivative.ca/Cook , https://forum.derivative.ca/t/stop-cooking-of-an-operator-but-keep-its-output-active/996630 . Unreal, Debug Object: https://dev.epicgames.com/documentation/unreal-engine/blueprint-debugging-example-in-unreal-engine , https://forums.unrealengine.com/t/blueprint-simulation-bug/324972 , https://forums.unrealengine.com/t/how-to-see-values-in-run-time/1407269

## 8 Schritt 4: Festhalten, wiederholen, Tick für Tick

Zwei Teile, beide am 03.12.2026 entschieden. 8.1: was die Runtime von einem Tick festhält, wie er noch einmal gerechnet wird und wo der Debugger rechnen darf (Entwurf NE8 Punkte 2 bis 4 und NE9 aus Abschnitt 4). 8.2: die Werkzeuge für die Probe, die darauf aufbauen (Trockenlauf, Abdeckung, Kosten je Abschnitt, Probelauf im MVP nach N24 Punkt 7).

### 8.1 Festhalten und Wiederholen (entschieden am 03.12.2026: zweite Fassung mit D1 bis D16, T1 bis T15 und den Nachträgen aus der Prüfung auf Vollständigkeit)

**Entscheidung (03.12.2026).** Johannes: "passt". Es gilt der Vorschlag unten in zweiter Fassung. Mit entschieden sind die vier Punkte, an denen es auf ihn ankam: In `:show` und `:installation` wird von selbst festgehalten (der CPU-Teil und kleiner GPU-Zustand bis zu einer Größe aus der Venue, abschaltbar); die Mitschrift ist in `:develop` und `:rehearsal` an (abschaltbar, großer GPU-Zustand nur auf Wunsch); `:develop` kann die laufende Sitzung anhalten; "Noch einmal gleich" ist die zehnte Invariante. Eingetragen in `nd-abschluss.md` (Nachträge), `kern.md` (10.3 und die Vorgaben an NG, NI, NJ, NK, NL, NM), `abgleich.md` (2.7, 2.16, 2.19, 3.5, 3.11, 3.16 und Abschnitt 6), `korpus/befunde.md` und `korpus/stand.md`. An 8.2 gehen: die Aufzeichnung und die Frage, ob die Show die Eingänge der nicht exakten Islands immer aufzeichnet; der Probelauf eines Swap auf den festgehaltenen Ticks (T9); die Phasen. An Schritt 5: die Operanden in der Meldung, die Obergrenze in `:installation`, wie lange festgehaltene Ticks bleiben.

**Frage.** Was hält die Runtime von einem Tick fest, wann und zu welchem Preis; wie lässt er sich noch einmal rechnen; und wo darf das geschehen, während die Show läuft?

**Ausgangslage.**
- v0.2 Kap. 7: "Alles, was auf den Zustand einer Island wirkt, ist ein Eintrag im Log; daraus folgen Replay, Aufzeichnung, Bake, Late Join und Failover." Kap. 16, Fork: "Start mit dem Zustand bei Tick N; Modi `:follow` (gleiche Live-Inputs), `:frozen` (Zeit steht), `:ahead`"; "Effekte nach außen gesperrt und nur aufgezeichnet". Kap. 22: Showbook mit "Replay mit Log-Scrubber"; das LLM arbeitet "im Show-Modus nur in Forks". Modi: `:rehearsal` mit "Probennotizen am Log; Cue-to-Cue; NaN-Zählung".
- Blueprint v4 §5: "Replay: Startsnapshot plus Journal ergibt dieselbe Session, bitgleich für `:exact`-Islands, visuell gleich für `:visual`"; "Lokale Snapshots in festen Abständen; sie dienen Device-Lost-Recovery, Seek und Replay". §3: ein Engine-Thread für "Island-Ticks, Interpreter, Aufbau des `GpuFrame`"; §6: "`GpuFrame` als Daten". §7: Fork als "Kopie des Island-Zustands bei Tick N, eigener Log-Zweig, Effekte nach außen gesperrt". §11: Showbook mit Scrubber nach dem MVP, rerun als Vorlage. §12: Skill `debugging` ("`why`, `inspect_pin`, `check --plan`, Replay, minimaler Patch"). §15: "Journal mit Replay und lokalen Snapshots" im MVP, Forks danach. §16: CPU-Referenz als Orakel für den GPU-Codegen; "Replay | Journal gegen Live-Session".
- ND: N1 (reine Schrittfunktion; Invariante 3 "Wiedergabe gleich" für `:exact`; Invariante 4 "Abzweigung stört nicht"), N13 (native Operatoren im Fork; Geräte und Streams werden nie abgezweigt), N18 (Stände, Schnitt, Stand von T), N19 Punkt 3 (im Replay wird nichts ausgeführt), N23 (Replay, Aufholen, Fork, Probelauf). E19 Regel 3: Ein Fork rechnet "CPU billig durch persistente Werte, GPU eine Generation Texturen zusätzlich".
- NE: Entwurf NE8 Punkte 2 bis 5 und NE9 (Abschnitt 4, vom 01.12., vor den Schritten 1 bis 3 geschrieben). Schritt 1: Eine Zelle behält ihren Wert bis zum Ende des Ticks (5.2b, X3); in einem GPU-Körper scheitert nichts. Schritt 2: Rückfall (6.1), Defekte und die Spur (6.4), nicht angenommene Werte (6.5), der gestrichene Tick eines Hängers und der Versuch im Fork zum Entsperren (6.6); in `:develop` wirkt jede Geste nach kurzer Frist (6.1b); in `:develop` hält ein Ausgang immer (6.3). Schritt 3: In `:show` und `:installation` liest Hinsehen nur; offen blieb, ob dort ein Fork mit Debug-Ausgang rechnen darf (P18). Vorgemerkt in 5.3: Rekursion (P4), der Fork ab dem Stand von T, nativer Zustand ohne Snapshot, was der Debugger bei einem Fehler zeigt.

**Befund.**
1. Der Entwurf ist im Kern richtig und folgt aus N1: Steht das Argument eines Ticks, lässt er sich überall noch einmal rechnen. Er sagt aber nicht, was das Festhalten kostet und was davon in der Show erlaubt ist. Nach Schritt 3 ist das die eigentliche Frage.
2. Der Entwurf behandelt zwei Dinge gleich, die verschieden viel kosten. Festhalten heißt Werte behalten, die es ohnehin gibt. Rechnen (wiederholen, durchgehen, Debug-Ausgang, CPU-Referenz) kostet Rechenzeit und Übersetzen. Das erste verträgt die Show, das zweite nach dem Zusatz von Johannes zu Schritt 3 nicht.
3. Schritt 1 macht das rückwirkende Festhalten besser, als der Entwurf annahm: Am Ende eines Ticks sind die Werte aller Zellen davor noch da, auch bei einem `prev` mit nur einem Leser.
4. Der gestrichene Tick eines Hängers (6.6) ist ein fertiges Argument: Nichts ist geschrieben, die Eingänge sind noch da. Der Entwurf kannte ihn nicht.
5. Blueprint v4 verspricht für `:visual` zu viel ("visuell gleich"). Eine Island mit eigenem Zustand auf der GPU lässt sich nur von einem Stand aus und nur mit ihren Eingängen von damals noch einmal rechnen; ohne beides hat sie keine Vergangenheit.
6. Der Entwurf lässt offen, ob `:develop` die laufende Sitzung selbst anhalten kann, und nennt es "nicht nötig". Wer von vvvv kommt, erwartet es (Pause und Einzelbild).
7. Eine Bedingung des Werkzeugs, die in jedem Tick an der laufenden Show geprüft wird (NE9 Punkt 8), ist eine Rechnung fürs Hinsehen und nach Schritt 3 in `:show` nicht erlaubt.
8. Wörter: Der Entwurf sagt "Lücken" (vergeben, E14), "verworfen" (vergeben, N23) und "Fehlerbericht" ("Bericht" ist vergeben, N23).

**Prüfung vom 03.12. (Johannes: "durchdenke das nochmal gründlich").** Die Wurzel hält und wird einfacher. An der ersten Fassung vom 02.12. war Folgendes falsch, zu weit oder fehlte; es ist unten eingearbeitet.
- D1, falsch: "Rückwirkend ist auf der CPU alles da." Das gilt für Zellen. Nativer Zustand, der in place geändert wird, ist am Ende des Ticks schon der danach; ihn gibt es nur, wenn vor dem Tick ein Snapshot genommen wurde (von Hand, Mitschrift).
- D2, an der falschen Sache festgemacht. Die erste Fassung hing das Festhalten in der Show an eine Reserve und an "das vorige Raster". Entscheidend ist etwas anderes: Jeder Fehler zur Laufzeit entsteht auf der CPU (Schritt 1: In einem GPU-Körper scheitert nichts), und der CPU-Teil eines Ticks ist fertig, bevor seine Befehle an die GPU gehen (v4: der `GpuFrame` als Daten). Daraus dreierlei. Erstens: Für jeden Anlass von der CPU ist der CPU-Teil des festgehaltenen Ticks vollständig, kostet nichts und genügt, um den Fehler zu wiederholen. Zweitens: Der Zustand der GPU davor ist in diesem Moment noch da, auch der in place geschriebene; ihn zu behalten kostet einen Tausch (frei) oder eine Kopie (Zeit). Drittens: Die Reserve ist keine Grundlage mehr, sondern eine Angabe der Venue für den GPU-Teil.
- D3, fehlte: Was erst nach der GPU bekannt wird (ein nicht endlicher Texel, ein später GPU-Fehler, der Verlust des Geräts), lässt sich rückwirkend nicht festhalten. Festgehalten wird dann der nächste Tick. Hält es an, zeigt er dasselbe (die Zelle behält ja ihren alten Wert, 6.5); ein einmaliges Ereignis erreicht nur die Mitschrift mit GPU-Teil.
- D4, fehlte: Die Werte des Ticks selbst sind an seinem Ende zum großen Teil noch da. Bleiben sie mit stehen, zeigt ein festgehaltener Tick ohne jede Rechnung, was die Operanden waren. Das ist in der Show der Weg, auf der Bühne etwas zu verstehen.
- D5, fehlte: In `:show` und `:installation` darf man einen festgehaltenen Tick lesen. Verboten ist dort nur das Rechnen.
- D6, zu weit: "Für eine `:exact`-Island genügt die Nummer des Ticks." Das stimmt nur, solange Snapshot und Journal bis dorthin noch da sind (eine Installation räumt alte Journale). Einfacher: Auch dort bleibt der Stand stehen; es kostet nichts.
- D7, Widerspruch: Anhalten in `:develop` gegen 6.1b ("jede Geste wirkt nach kurzer Frist"). Steht die Uhr, kann eine Geste an keinem Tick wirken. Regel jetzt in Punkt 9.
- D8, Begründung fehlte, warum Anhalten nicht in `:rehearsal` geht: Dort sind Ersatz am Ausgang, Neubeginn und Rückfall scharf, und eine stehende Uhr sähe für sie aus wie ein Ausfall.
- D9, zu grob: "in einem eigenen Prozess". Es gibt zwei Orte. Der Fork rechnet im Prozess des Hosts (billig, weil er Werte teilt; er teilt aber auch dessen Schicksal). Die Sitzung ohne Echtzeit rechnet in einem eigenen Prozess oder auf einem anderen Rechner. Ein Tick mit einem Defekt in nativem Code wird im Fork nie frisch gerechnet. Ein Reset des Treibers trifft beide Prozesse.
- D10, zu viel versprochen: "die Eingänge jedes Ticks" sind nur für die CPU billig. Bilder von Geräten und GPU-Werte anderer Islands gehören zum GPU-Teil. Ohne GPU-Teil zeigt die Mitschrift Werte der CPU und keine Bilder. Dazu als Werkzeug: der Ausgang der letzten Sekunden, verkleinert, um den Tick zu finden.
- D11, Wort: "Rückblick" steht neben Rückfall, Rückstand und Rückgängig. Jetzt "Mitschrift" (der Entwurf sagte schon "mitschreiben").
- D12, ein Modell statt dreier Dinge: Punkt 2.
- D13, Voraussetzung der zehnten Invariante: Die CPU rechnet unabhängig von der Aufteilung auf Threads gleich (für Aggregate entschieden: "feste Reihenfolge im Baum", `kern.md` 5.3). Ausgenommen ist auf der GPU, was an der Reihenfolge gleichzeitiger Schreiber hängt.
- D14, Grenze fehlte: Nach einem Absturz des Hosts gibt es keinen festgehaltenen Tick. Es bleiben die Spur und für die exakte Welt Snapshot und Journal; dafür müssen die Eingänge im Journal stehen, bevor der Tick rechnet.
- D15, fehlte: In `:develop` sind Fehler häufig. Dort gibt es einen Ring der letzten festgehaltenen Ticks statt "je Ursache einmal für immer".
- D16, fehlte: Ein festgehaltener Tick aus fremder Hand enthält eine Fassung. Ihn zu wiederholen heißt, ein Programm auszuführen (Vorgabe an den Blueprint).

**Am Korpus durchgespielt (03.12., Johannes: "versuche es an Beispielen durchzuspielen").** Die Wurzel hält an jedem Beispiel. Ein Punkt war falsch (T1), eine Regel zu grob (T3), eine zu streng (T6), einiges fehlte. Alles ist unten eingearbeitet. Die Fälle mit "angenommen" stehen so nicht im Korpus.

| Programm | Fall | Was 8.1 daraus macht | Ergebnis |
| --- | --- | --- | --- |
| `01` (Welt exakt, `main` ohne Zustand) | `:show`: angenommen, `strokes` erreicht nach Stunden die Größengrenze und `append` scheitert in `world` | CPU-Teil: die Liste davor (ein Verweis), die Stift-Events des Ticks, `brush-color`. Auf der Bühne lesbar: Zahl der Striche und die Grenze. Je Ursache einmal, obwohl es mit jedem Strich wieder scheitert | hält |
| `01` | nach der Show: "bei Minute 12 sah der Strich falsch aus" | Replay der Welt und der Controls (Island `show`) bis dorthin. `main` hat keinen Zustand; das Bild lässt sich zu jedem Zeitpunkt neu rechnen. Nicht `pen-overlay`: Es liest das Gerät in einer Island, die nicht mitgeschrieben wird | hält; T2 |
| `01` | `:develop`: "eben hat es geflackert" | Die Mitschrift der CPU genügt für das ganze Bild: Die Eingänge von `main` sind `strokes` (ein Verweis), die Controls und `now` | hält; T2 |
| `01` | angenommen, ein Swap bringt einen quadratischen `fold` in `world` | gestrichener Tick, Rückfall; das Argument ist vollständig. Woanders mit höherer Grenze wiederholt, hält der Debugger im `remove-where` an | hält |
| `02` (Pool mit 100 000 Plätzen auf der GPU, in place, 2,4 MB; `readback n`) | `:rehearsal`: `gravity` springt, `vel` wird unendlich, die Felder nehmen den Wert nicht an | bekannt wird es Ticks später; festgehalten wird der nächste Tick, mit einer Kopie des Pools. Das Partikel hält seine alten Werte, der Ausdruck wird dort wieder unendlich; "woher" zeigt `(* f dt)` und den Wert von `gravity` | hält (D3). War es nur eine Spitze, zeigt der nächste Tick nichts mehr; die Mitschrift der CPU zeigt aber die Spitze in `gravity` (T12) |
| `02` | `:show`: soll der Pool von selbst mit festgehalten werden? | 2,4 MB zu kopieren ist nicht messbar | "nur von Hand oder mit Reserve" war zu grob: Es geht nach Größe (T3) |
| `02` | Bedingung eines Werkzeugs in `:rehearsal`: `n` über 90 000 | `n` kommt über `readback`, also verspätet; festgehalten wird der nächste Tick | hält (T14) |
| `20a`, `20b` (Liste auf der CPU, Operator mit Zustand, Feedback `trail`) | `:show`, Swap in der Bewährungszeit; angenommen, die neue Fassung enthält `(at! palette (int (* level 8)))` | CPU-Teil mit den Operanden: Index 8 bei 8 Einträgen, `level` 1,02. Rückfall nach 6.1; der festgehaltene Tick gehört zur neuen Fassung und bleibt lesbar | hält, wenn die Operanden im Moment des Scheiterns festgehalten werden (T4) |
| `20a` | `:develop`: anhalten, `0.96` auf `0.90` ändern | "den gehaltenen Tick wiederholen" geht nicht: Sein Zustand davor ist beim Anhalten schon überschrieben | Fehler in Punkt 9 (T1) |
| `19` (Kamera, WebSocket, Film, Feedback mit `blur`) | `:installation`: Kamera weg, Datei fehlt, kaputtes JSON | alles ist gefangen oder kommt als Status; kein Anlass, nichts wird festgehalten | hält; was gemeldet wird, ist Schritt 5 |
| `19` | `:show`: "das Bild stimmt nicht", von Hand festhalten | GPU-Teil: `fb` in Größe des Ausgangs (4K: 66 MB) und das Bild der Kamera. Das kann ein Bild kosten, und das Werkzeug sagt es | hält |
| `23` (`barcode` als WASM, `lbm-step` ohne Snapshot auf der GPU) | `barcode` bricht an einem Bild ab | CPU-Teil mit dem zurückgelesenen Bild; frisch wiederholbar, weil WASM eingesperrt ist | "nie im Fork frisch" war zu streng (T6) |
| `23` | `lbm-step` in einem festgehaltenen Tick | sein Zustand fehlt. Sein Ausgang in diesem Tick lässt sich behalten: Die Runtime weiß vor dem GPU-Teil, dass festgehalten wird | fehlte (T5) |
| `26` (Pool mit 20 000 Plätzen, zwei Buffer, 320 KB) | Festhalten | Tausch statt Kopie | hält |
| `14` (Ring aus 30 Bildern der Kamera) | `:show`, von Hand | mehrere hundert MB; das Werkzeug nennt Speicher und Bilder, die es kostet | hält; so großer Zustand gehört nie von selbst dazu |
| `18` (Klang, `:tick 48000 :block 256`, Zustand je Stimme) | angenommen, nach einem Swap wird `ic1n` im Filter in einem Sample nicht endlich, und die Zelle nimmt den Wert nicht an | Ein Tick ist hier ein Sample, gerechnet wird in Blöcken. Festgehalten wird der Block: der Zustand der Stimmen am Blockanfang, die Noten mit ihren Positionen, `cutoff`, `reso`. Wiederholt zeigt der Debugger den Block als Verlauf und das erste Sample, in dem es geschieht | die Einheit fehlte (T7) |
| `38` (Cluster: `world` exakt auf allen Rechnern, `bild` je Rechner) | Fehler in `world`; Fehler in `bild` auf Rechner b | bei `:exact` rechnen alle dasselbe, einer hält fest; bei `:visual` der Rechner, auf dem es geschah | an NL (T8) |

- T1, Fehler: Punkt 9 ließ das Werkzeug den "gehaltenen Tick" unter der neuen Fassung wiederholen. Wer anhält, hat den Zustand vor dem letzten Tick aber nicht mehr. Richtig: Angehalten steht die Sitzung vor einem Tick; das Werkzeug rechnet diesen anstehenden Tick im Fork und zeigt ihn in seiner Vorschau; "Tick weiter" rechnet ihn echt.
- T2, einfacher als gedacht: Eine Island ohne Zustand und ohne Eingänge auf der GPU hat keinen GPU-Teil. Sie ist mit dem CPU-Teil ganz festgehalten, samt Bild. Das trifft `main` in `01`, also die Show von Julia.
- T3, zu grob: "GPU-Teil in der Show nur von Hand oder mit Reserve". Es geht nach Größe: Kleiner GPU-Zustand gehört von selbst dazu, großer nur von Hand. Die Größe nennt die Venue.
- T4, fehlte: Die Operanden eines gescheiterten Ausdrucks werden im Moment des Scheiterns festgehalten. Bis zum Ende des Ticks kann ein späterer Leser sie sonst in place überschreiben.
- T5, fehlte: Der Ausgang eines nativen Operators ohne Snapshot gehört zum GPU-Teil des festgehaltenen Ticks.
- T6, zu streng: Ein eingesperrter Operator (WASM) lässt sich überall frisch rechnen, auch im Fork.
- T7, fehlte: Im Sample-Takt ist die Einheit des Festhaltens der Block (Zustand am Blockanfang, Eingänge des Blocks). Die Island hält dafür den Zustand vom Blockanfang bis zum Blockende in einem zweiten Puffer; im Klang-Thread wird nichts angelegt.
- T8, an NL: Im Cluster hält bei einer `:exact`-Island ein Rechner fest, bei einer `:visual`-Island der, auf dem es geschah.
- T9, für 8.2: Der Probelauf eines Swap sollte auch die festgehaltenen Ticks der Sitzung unter der neuen Fassung rechnen. Dann steht vor dem Umschalten fest, ob der Fehler behoben ist. Das gehört zum Swap und ist deshalb auch in der Show erlaubt.
- T10, für Schritt 5: Die Meldung eines Fehlers trägt die Operanden des gescheiterten Ausdrucks. Ein gefangener Fehler löst kein Festhalten aus.
- T11, bestätigt: Für `01` trägt das Journal alles. Die Leinwand ist exakt, das Bild lässt sich zu jedem Zeitpunkt neu rechnen.
- T12, Grenze bestätigt: Ein einmaliges Ereignis auf der GPU ist ohne GPU-Teil der Mitschrift nicht zu erreichen; die Mitschrift der CPU zeigt aber den Eingang, der es auslöste.
- T13, fehlte: In `:installation` gilt "je Ursache einmal" über Neustarts hinweg, mit einer Obergrenze (der erste und der letzte je Ursache bleiben).
- T14, bestätigt: Eine Bedingung über einem Wert der GPU hält den nächsten Tick fest.
- T15, fehlte: Den GPU-Teil in der Show zu lesen heißt herauskopieren, verkleinert und selten (Abschnitt 7 Punkt 8).

**Vollständigkeit (03.12., Johannes: "ist alles drin?").** Abgeglichen mit allem, was an Schritt 4 vorgemerkt war, und mit dem Entwurf Punkt für Punkt.

| Vorgemerkt in | Was | Wo es jetzt steht |
| --- | --- | --- |
| 5.3 | Rekursion (P4); Fork ab dem Stand von T; nativer Zustand ohne Snapshot; was der Debugger bei einem Fehler zeigt | 8.1 Punkte 3, 7 und 8 |
| 6.2 | Abdeckung; "Durchlauf im Fork" (heißt seit 8.2 Trockenlauf) | 8.2 |
| 6.5 | die Herkunft eines NaN | 8.1 Punkt 8 |
| 6.6 | Kosten je Cue; Hänger im Probelauf | 8.2 |
| Abschnitt 7 | der festgehaltene Tick mit Debug-Ausgang; was Festhalten in der Show kostet; Fork auf dem Rechner der Show (P18); Verlauf vor dem Hinsehen | 8.1 Punkte 1, 5 und 6 |
| Abschnitt 7 | ein Probelauf, der Last misst, läuft ohne Blicke | 8.2 |
| N24 Punkt 7 | Probelauf im MVP | 8.2 |
| NE8 Punkte 2 bis 4 | festhalten, wiederholen, anhalten | 8.1 Punkte 3 bis 7 und 9 |
| NE8 Punkt 5 | `explain`, Plan und Bericht, `why`, `hud`, Zeiten pro Pass, `Test` | unverändert |
| NE9 Punkte 1 bis 11 | der Debugger | 8.1 Punkt 8; wo dort nichts steht, unverändert |
| NE9 Punkt 12 | Phasen | 8.2 |

Dabei fehlten in 8.1 fünf Dinge; sie sind unten nachgetragen: was kein Anlass ist (Punkt 4); was bei knappem Speicher mit festgehaltenen Ticks geschieht und wo sie liegen (Punkt 6); für welche Island "Tick weiter" gilt (Punkt 9); dass NE8 Punkt 4 für `:develop` geändert ist; Werkzeuge über MCP und die Version der Engine (Punkt 7, Vorgaben). Eine größere Frage gehört nach 8.2: ob die Show die Eingänge der nicht exakten Islands immer aufzeichnet. Zwei Annahmen über die Engine tragen 8.1 und stehen bei den Vorgaben an den Blueprint: Die Befehle eines Ticks gehen erst nach seinem CPU-Teil an die GPU, und am Ende des CPU-Teils sind die Werte der Zellen davor noch da. Fällt die erste, fehlt beim Festhalten von selbst nur der GPU-Teil.

**Vorschlag (zweite Fassung; so entschieden).**
1. Grundsatz und Arbeitsteilung. Ein Tick, dessen Argument steht, lässt sich beliebig oft und auf jedem Rechner noch einmal rechnen (N1). Festhalten und Rechnen sind getrennt. Festgehalten wird am laufenden Programm, in jedem Modus; lesen darf man das Festgehaltene auch in jedem Modus. Gerechnet (wiederholt, angehalten, durchgegangen, mit Debug-Ausgang) wird in einem Fork oder in einer Sitzung ohne Echtzeit. In `:show` und `:installation` geschieht das nicht auf dem Rechner der Show, auch nicht in einem Fork: Der festgehaltene Tick geht auf einen anderen Rechner, oder er wartet bis nach der Show oder bis zum Wechsel des Modus. Das beantwortet P18 aus Schritt 3. Unberührt bleibt, was die Show selbst braucht und was geprobt ist: der Probelauf eines eingereichten Swap (N23), der Versuch zum Entsperren (6.6), ein Fork als Vorschau (NK).
2. Ein Modell. Ein Tick lässt sich noch einmal rechnen, wenn sein Stand davor und seine Eingänge da sind. Für die exakte Welt sind sie immer da: Snapshots und Journal. Für alles andere gibt es sie in drei Umfängen: der festgehaltene Tick (ein Tick), die Mitschrift (die letzten Sekunden, Punkt 5) und die Aufzeichnung (eine ganze Probe, auf Wunsch; 8.2). Alle drei sind Stände nach N18 und Einträge im Format des Journals.
3. Der festgehaltene Tick. Er gehört einer Island und hat drei Teile.
   - CPU-Teil: die Werte aller Zellen davor (Stände mit dem neuen Grund "festgehalten"); die Eingänge des Ticks (was von anderen Islands gelesen wurde; Werte und Status von Geräten und Quellen; Events; angekommene `readback`; `now`, `tick-dt`, Show-Zeit); die Werte (W8) und die Fassung mit Engine, Rechner und GPU; die Operanden eines gescheiterten Ausdrucks (sie werden im Moment des Scheiterns festgehalten) und die übrigen Werte des Ticks, soweit sie an seinem Ende noch da sind; was geschah (Fehler, Defekte, Einträge des Hosts, die Wirkungen als Daten mit ihren Kennungen nach N19, die Marken der Spur). Bilder aus Dateien stehen als Verweis darin (Datei, Bild, Hash).
   - GPU-Teil: der Zustand der GPU davor; Eingänge, die auf der GPU liegen (Bilder von Geräten, GPU-Werte anderer Islands); die Ausgänge nativer Operatoren ohne Snapshot in diesem Tick. Eine Island ohne Zustand und ohne Eingänge auf der GPU hat keinen GPU-Teil: Sie ist mit dem CPU-Teil ganz festgehalten, samt Bild (`main` in `01`).
   - Nativer Zustand, der in place geändert wird: nur, wenn vor dem Tick ein Snapshot genommen wurde (N13).
   Was fehlt, steht darin. Für mehrere Islands zugleich nimmt die Runtime einen Schnitt (N18) und die Eingänge dazu. Im Sample-Takt (Klang) gehört der festgehaltene Tick einem Block: der Zustand am Blockanfang und die Eingänge des Blocks.
4. Wann festgehalten wird, und was dann da ist.
   - Anlässe von der CPU: der erste Tick eines neuen ungefangenen Fehlers; ein Defekt in nativem Code oder in der Runtime; der gestrichene Tick eines Hängers; eine CPU-Zelle, die zum ersten Mal einen Wert nicht annimmt (6.5); der Tick, der einen Rückfall auslöst. Festgehalten wird am Ende des CPU-Teils. Der CPU-Teil ist dann vollständig, kostet nichts und genügt, um den Fehler zu wiederholen, auch ohne GPU-Teil. Der Zustand der GPU davor ist in diesem Moment noch da, weil die Befehle des Ticks noch nicht abgeschickt sind; ihn zu behalten kostet einen Tausch oder eine Kopie (Punkt 6).
   - Anlässe von der GPU: ein Texel, der zum ersten Mal einen Wert nicht annimmt; ein später Fehler der GPU; der Verlust des Geräts. Sie werden erst Ticks später bekannt. Festgehalten wird der nächste Tick, beim Verlust des Geräts ohne GPU-Teil. Hält es an, zeigt er dasselbe; ein einmaliges Ereignis erreicht nur die Mitschrift mit GPU-Teil.
   - Von Hand: ab dem nächsten Tick, vollständig, mit Snapshots der nativen Instanzen, die einen haben.
   - Auf eine Bedingung, die ein Werkzeug setzt (NE9 Punkt 8): nur in `:develop` und `:rehearsal`.
   - Je Ursache einmal (dieselbe Zählung wie bei den Meldungen, NE6); in `:develop` stattdessen ein Ring der letzten.
   - Kein Anlass sind Überlast (6.6: kein Fehler; dafür gibt es die Zeiten je Pass), ein gefangener Fehler, eine Warnung zur Laufzeit und eine Baustelle. In `:develop` und `:rehearsal` kann ein Werkzeug sie über eine Bedingung zum Anlass machen.
5. Mitschrift. In `:develop` und `:rehearsal` behält die Runtime für die letzten Sekunden den CPU-Teil: die Eingänge jedes Ticks und Stände in Abständen (Zahlen an die Venue; abschaltbar). Den GPU-Teil (Stände der GPU in Abständen, Bilder von Geräten, GPU-Werte anderer Islands) behält sie bis zu einer Größe von selbst (Punkt 6), darüber nur auf Wunsch, weil er kopiert werden muss. Mit der Mitschrift geht "zurück" im Fork auch für Islands mit nicht exaktem Zustand, über Swaps hinweg mit der Folge der Fassungen. Ohne GPU-Teil zeigt sie die Werte der CPU der letzten Sekunden und keine Bilder. Sie gibt ihren Speicher als Erstes frei (6.6). In `:show` und `:installation` gibt es sie nicht; dort bleiben das Journal der exakten Welt, die Snapshots in Abständen (`:keep`, `:resume`) und der Stand von T.
6. Kosten und Modi.

   | | `:develop` | `:rehearsal` | `:show`, `:installation` |
   | --- | --- | --- | --- |
   | von selbst festhalten, CPU-Teil | ja | ja | ja; abschaltbar |
   | GPU-Teil dazu | ja, nach Budget | ja, nach Budget | bis zu einer Größe aus der Venue; darüber nur von Hand |
   | von Hand festhalten | ja | ja | ja, wer bedienen darf (N20) |
   | Mitschrift | ja | ja | nein |
   | Bedingung eines Werkzeugs | ja | ja | nein |
   | einen festgehaltenen Tick lesen | ja | ja | ja |
   | rechnen: wiederholen, durchgehen, Debug-Ausgang, Fork zum Debuggen | ja | ja | nicht auf dem Rechner der Show |
   | die laufende Sitzung anhalten (Punkt 9) | ja | nein | nein |

   Der CPU-Teil kostet das Stehenlassen von Verweisen: Der Speicher wächst um das, was sich seit dem Tick geändert hat, bis der festgehaltene Tick geschrieben oder freigegeben ist; die Zahl der festgehaltenen Ticks ist begrenzt (Venue). Der GPU-Teil kostet Speicher und, wo Zustand in place geschrieben wird, eine Kopie im Bild. Deshalb gehört er in `:show` und `:installation` nur bis zu einer Größe von selbst dazu, die die Venue nennt (Vorgabe klein: der Pool aus `02` mit 2,4 MB ja, ein Feedback in 4K mit 66 MB nein). Dafür legt die Runtime beim Start eine Reserve beiseite. Was größer ist, kommt nur dazu, wenn jemand von Hand festhält; das Werkzeug sagt vorher, wie viel Speicher und wie viele Bilder es kostet. Den GPU-Teil in der Show zu lesen heißt herauskopieren, verkleinert und selten (Abschnitt 7 Punkt 8). Festhalten übersetzt nie etwas. Festgehaltene Ticks liegen bei der Sitzung, neben dem Journal. Auf die Platte geschrieben wird mit dem niedrigsten Vorrang oder nach der Show. Wird der Speicher knapp, werden sie zuerst geschrieben und dann freigegeben; geht das nicht, fallen die ältesten weg, und es wird gemeldet. `check` nennt im Preflight, was ein festgehaltener Tick in der Show enthielte. In `:rehearsal` läuft das Festhalten von selbst auf demselben Weg wie in der Show, damit es geprobt ist. Was die Show darüber hinaus von selbst festhalten soll, sagt das Programm: "Festhalten" als Aktion am Pult und aus einer `defhealth`-Regel (NK).
7. Wiederholen. Zwei Orte. Der Fork rechnet im Prozess des Hosts auf geteilten Werten (E19 Regel 3) und beginnt sofort; er teilt das Schicksal des Hosts. Die Sitzung ohne Echtzeit rechnet einen festgehaltenen Tick in einem eigenen Prozess oder auf einem anderen Rechner; ein Absturz dort ist ein Befund, kein Ausfall (ein Reset des Treibers trifft auf demselben Rechner trotzdem beide). Heraus kommen der Wert jedes Ausdrucks, die Fehler, die Wirkungen als Daten und die Befehle an die GPU als Daten; ausgeführt wird nichts (N19 Punkt 3). Ohne GPU-Teil zeigt die Wiederholung alles, was auf der CPU liegt, und welche Kernel mit welchen Werten gelaufen wären. Auf der CPU stimmt es auf das Bit (zwischen verschiedenen Rechnern, soweit die Mathematik der Island deterministisch ist; für `:exact` ist sie es, NL), auf der GPU so genau, wie zwei Rechner übereinstimmen. Ein nativer Operator ohne Snapshot wird nicht noch einmal gerechnet; er liefert, was er damals geliefert hat, soweit es festgehalten ist, sonst seinen letzten Wert (N13). Einen Defekt von damals setzt der Debugger wie geschehen ein; frisch rechnet er ihn nur in einer Sitzung im eigenen Prozess, nie im Fork. Ausgenommen ist ein eingesperrter Operator (WASM): Er lässt sich überall frisch rechnen. Dazu die zehnte Invariante zu N1, "Noch einmal gleich": Ein Tick, dessen Argument steht, ergibt bei jeder Wiederholung dieselben Werte, Fehler und Wirkungen. Ausgenommen sind native Operatoren ohne Snapshot, Defekte und auf der GPU, was an der Reihenfolge gleichzeitiger Schreiber hängt. Als Test: In den Testläufen werden Ticks festgehalten und wiederholt; das findet versteckten Zustand und versteckte Eingänge. Eine andere Version der Engine rechnet einen festgehaltenen Tick womöglich anders; er nennt seine Version, und das Werkzeug sagt es.
8. Der Debugger. NE9 gilt mit diesen Änderungen:
   - Er rechnet im Fork oder in einer Sitzung ohne Echtzeit, mit einer Uhr von Hand. Für das, was der Host von selbst tut, gilt dort `:develop`: Nichts beginnt von selbst neu, kein Swap wird zurückgenommen. Er zeigt, was im Original geschah und was der Modus des Originals getan hätte.
   - Im Tick zeigt der Gang zu einem gescheiterten Ausdruck den Fehler, was seinetwegen aussetzt und welche Zellen ihren Wert behalten (5.2b). Zu einer Zelle, die einen Wert nicht annimmt, zeigt er den Wert und den ersten Ausdruck, der aus endlichen Eingängen etwas nicht Endliches macht (6.5).
   - Die harte Grenze (6.6) gilt auch dort, verstellbar. Erreicht ein Ausdruck sie, hält der Debugger an und zeigt den Kontext, in dem gerade gerechnet wird. So wird aus dem gestrichenen Tick eines Hängers die Antwort auf die Frage, wo es hängt.
   - Zu NE9 Punkt 2 (P4): Bei Rekursion trägt der Weg ein Segment je Aufruf.
   - Zu NE9 Punkt 5: Der Zustand des zweiten Laufs mit Debug-Ausgang wird "nicht übernommen" (statt "verworfen"). Die CPU-Referenz für einen Texel oder ein Element sieht nicht, was andere Elemente im selben Pass schreiben; der Debugger sagt es und zeigt den Wert der GPU daneben.
   - Zu NE9 Punkt 7: Ab dem Stand von T hat nur die geänderte Island einen echten Stand; mit der Mitschrift haben in `:develop` und `:rehearsal` auch die anderen einen, für ihren CPU-Teil.
   - Zu NE9 Punkt 8: Bedingungen eines Werkzeugs an der laufenden Show gibt es nur in `:develop` und `:rehearsal`.
   - Zu NE9 Punkt 10: Die beiden offenen Fragen (wer in `:show` festhalten darf; Fork zum Debuggen in der Show) sind durch die Punkte 1 und 6 beantwortet.
9. Die laufende Sitzung anhalten (neu gegenüber dem Entwurf). In `:develop` lässt sich die laufende Sitzung anhalten und Tick für Tick weiterrechnen, wie Pause und Einzelbild in vvvv: Die Uhr steht, die Ausgänge halten ihr Bild (6.3), Klang schweigt, und ein Tick, der gerechnet wird, führt seine Wirkungen aus. Zurück geht dort nicht; dafür gibt es den Fork. "Tick weiter" gilt für eine gewählte Island, ohne Wahl für die im Bildtakt; die anderen rechnen, was bis dahin fällig ist (NE9 Punkt 3). Geräte verhalten sich wie in 6.3, wenn kein neuer Wert kommt. "Weiter, bis eine Bedingung gilt" läuft in Echtzeit und hält dann an. Angehalten steht die Sitzung vor einem Tick: Sein Zustand und die Eingänge, die anliegen, stehen. Zu 6.1b: Eine Geste wirkt dann am nächsten Tick, den jemand auslöst. Bis dahin rechnet das Werkzeug diesen anstehenden Tick im Fork unter der neuen Fassung (kein Zustand, keine Wirkung; E19 Regel 3) und zeigt ihn in seiner Vorschau. Die Ausgänge halten, denn ein Fork geht nie auf einen Ausgang der Bühne (v0.2 Kap. 16). "Tick weiter" rechnet ihn echt. So lässt sich am stehenden Bild arbeiten. (Vor dem Durchspielen stand hier, das Werkzeug wiederhole den gehaltenen Tick. Das geht nicht: Dessen Zustand davor ist beim Anhalten schon überschrieben, T1.) In `:rehearsal` gibt es das Anhalten nicht, weil dort Ersatz am Ausgang, Neubeginn und Rückfall scharf sind und eine stehende Uhr für sie wie ein Ausfall aussähe; wer in der Probe anhalten will, wechselt bewusst nach `:develop`.
10. Wörter, vorläufig: festhalten, festgehaltener Tick, CPU-Teil und GPU-Teil, wiederholen (einen Tick; "Replay" bleibt die exakte Welt aus Snapshot und Journal), Mitschrift (nicht "Rückblick": zu nah an Rückfall, Rückstand, Rückgängig), Aufzeichnung (8.2), Reserve, Gang (durch einen Tick), "Tick weiter" und "im Tick weitergehen" (nicht "Schritt"), anhalten.

**Durchgespielt.**

| Was geschieht | Was festgehalten ist | Was man damit tut |
| --- | --- | --- |
| `:show`: `(at! palette 7)` scheitert in `main` zum ersten Mal | der CPU-Teil, ganz: Zellen davor, Eingänge, die Werte des Ticks; kostet nichts | in der Show lesen: Index 7 bei vier Einträgen, der Index kommt aus dem Control `farbe`. Nach der Show oder auf einem zweiten Rechner wiederholen. In der Show selbst greifen `try` oder der Rückfall |
| `:rehearsal`: dasselbe | dazu der Zustand der GPU davor (Tausch oder Kopie) | im Fork wiederholen, zum Ausdruck gehen, das Bild dazu ansehen |
| `:show`: ein Tick hängt und wird gestrichen (6.6) | der CPU-Teil, ganz; er genügt, der Hänger liegt auf der CPU | woanders wiederholen mit höherer Grenze; der Debugger hält im `for-each` über `xs` an und zeigt die Größe |
| `:rehearsal`: ein Texel im Feedback nimmt NaN nicht an; bekannt wird es drei Ticks später | der nächste Tick, mit GPU-Teil | der Texel hält seinen alten Wert, das NaN entsteht dort also wieder: "woher" zeigt den ersten Ausdruck mit nicht endlichem Ausgang; hinein in den Texel mit der CPU-Referenz. Ein einmaliges NaN nur mit Mitschrift samt GPU-Teil |
| `:develop`: "eben hat es geflackert" | die Mitschrift; dazu der Ausgang der letzten Sekunden, verkleinert | am Film den Tick finden; die Werte der CPU zu diesem Tick ansehen; Raster nur, wenn der GPU-Teil eingeschaltet war |
| `:develop`: der Autor hält an und ändert einen Shader | nichts nötig: Die Sitzung steht vor einem Tick | das Werkzeug rechnet den anstehenden Tick im Fork unter der neuen Fassung und zeigt ihn in der Vorschau; "Tick weiter" rechnet ihn echt |
| `:installation`: nachts ein Fehler, den es nur dort gibt | der CPU-Teil des ersten Ticks je Ursache, später auf der Platte | die Technik liest ihn aus der Ferne und wiederholt ihn bei sich |
| `:show`: jemand will kurz im Fork auf dem Rechner der Show nachsehen | – | lesen ja, rechnen nein; das Werkzeug nennt die Wege: anderer Rechner, nach der Show, Modus wechseln |
| Verlust des GPU-Geräts | der CPU-Teil des laufenden Ticks, die Spur | zeigt, welcher Pass lief; der Zustand der GPU fehlt |
| Eine `:exact`-Island rechnet falsch | der Stand davor und die Eingänge; kostet nichts | wiederholen; weiter zurück per Replay, solange Snapshot und Journal reichen |
| Der Host stürzt ab | nichts | die Spur (6.4); für die exakte Welt Snapshot und Journal bis zum Tick davor |
| Nach der Show: "bei Minute 12 sah der Strich falsch aus" | das Journal der exakten Welt mit den Strichen; für das Bild nur Snapshots in Abständen | Replay der exakten Welt bis dorthin; das Bild wird daraus neu gerechnet, eigener Zustand der Bild-Island (Feedback) beginnt beim letzten Snapshot oder frisch |

**Was das an Entschiedenem und an den Entwürfen ändert (ausdrücklich).**
- N1: dazu die zehnte Invariante "Noch einmal gleich". Invariante 4 gilt für alles, was neben dem laufenden Programm rechnet (Fork, Probelauf, Wiederholung, Versuch zum Entsperren, Trockenlauf), nicht nur für den Probelauf.
- N18: neuer Grund eines Stands, "festgehalten".
- 6.1b ("in `:develop` wirkt jede Geste spätestens nach einer kurzen Frist"): gilt nicht, solange die Sitzung angehalten ist (Punkt 9).
- Entwurf NE8 Punkt 4 ("nur in einem Fork oder ohne Echtzeit, nie an einem Ausgang der Bühne"): für `:develop` geändert (Punkt 9); in den anderen Modi bleibt es dabei.
- Entwurf NE8 Punkte 2 bis 4 und NE9: gelten mit den Punkten 1 bis 9. NE9 Punkt 12 (Phasen) bleibt ein Vorschlag für Blueprint §15 und wird mit 8.2 vorgelegt.
- Blueprint v4 §5 ("visuell gleich für `:visual`"): genauer. Ohne eigenen Zustand: aus der exakten Welt neu gerechnet. Mit eigenem Zustand: nur ab einem Stand und mit den Eingängen von damals.
- v0.2 Kap. 16 (Fork) und Kap. 22 (Showbook mit Scrubber): bleiben. Dazu: kein Fork zum Debuggen auf dem Rechner der Show in `:show` und `:installation`.
- Schritt 3 (Abschnitt 7): P18 ist beantwortet; die Bedingung eines Werkzeugs folgt der Regel "in der Show nur lesen".

**Vergleich.** RenderDoc hält die Befehle eines Bildes an die GPU fest und spielt sie zur Untersuchung wieder ab, üblich auf demselben Rechner, über das Netz auch auf einem anderen. Seine Dokumentation nennt die Grenze: Was an Zeit, Rechner oder Treiber hängt, zeigt sich woanders nicht sicher, und Mitschnitte lassen sich zwischen GPUs verschiedener Hersteller nicht übertragen. Sein Shader-Debugger rechnet einen Pixel in Software nach; ein Vortrag über die Arbeit damit nennt als Grenzen, dass sich Fehler zwischen zwei Bildern nicht untersuchen lassen und dass ein Hänger kaum festzuhalten ist. Der Vorschlag hält statt der Befehle das Argument der Schrittfunktion fest (Zustand, Eingänge, Programm). Das lässt sich auf einen anderen Rechner tragen, weil dort neu übersetzt wird; es reicht über Ticks hinweg; und der gestrichene Tick eines Hängers ist festgehalten. Dafür stimmt die GPU woanders nur ungefähr, und ein Fehler des Treibers zeigt sich nur auf dem Rechner, auf dem er auftrat. Für solche Fälle bleibt RenderDoc selbst das Werkzeug.

**Grenzen.**
- Fehler in der Zeit (Rückstand, Latenz) zeigt eine Wiederholung nicht. Was ein Tick wegen der Zeit gelesen hat, steht aber in seinen Eingängen (NE9 Punkt 10).
- Ein Fehler, der am Treiber oder am Gerät hängt, zeigt sich auf einem anderen Rechner nicht unbedingt. Dafür bleibt der Rechner der Show nach der Show.
- Was erst nach der GPU bekannt wird, ist rückwirkend nicht festzuhalten. In der Show fehlt ohne Reserve der GPU-Teil; ein falsches Bild lässt sich dort nur untersuchen, wenn jemand von Hand festhält.
- Nach einem Absturz des Hosts gibt es keinen festgehaltenen Tick.
- Nativer Zustand, der in place geändert wird, ist rückwirkend nie dabei. Native Operatoren bleiben innen dunkel.
- Islands mit nicht exaktem Zustand haben in der Show keine Vergangenheit außer festgehaltenen Ticks, Snapshots und ihren Ständen. Ob die Show ihre Eingänge immer aufzeichnet, steht in 8.2.
- Ein festgehaltener Tick mit GPU-Teil kann groß sein und enthält Bilder der Show; wer ihn weitergibt, gibt Inhalte weiter.

**Vorgaben an andere Gruppen.**
- Blueprint: Format eines festgehaltenen Ticks (Stände, Eingänge, Verweise auf Dateien, was geschah), dasselbe Format für Mitschrift und Aufzeichnung wie für das Journal; die Befehle eines Ticks gehen erst nach seinem CPU-Teil an die GPU, und Tausch oder Kopie fürs Festhalten stehen davor; die Operanden eines gescheiterten Ausdrucks werden im Moment des Scheiterns festgehalten, die übrigen Werte des Ticks bleiben mit stehen; die Reserve und die Größe, bis zu der GPU-Zustand von selbst mit festgehalten wird; bei Klang hält die Island den Zustand vom Blockanfang bis zum Blockende in einem zweiten Puffer, und im Klang-Thread legt Festhalten nichts an; Schreiben auf die Platte mit dem niedrigsten Vorrang; Eingänge stehen im Journal, bevor der Tick rechnet; Wiederholen im eigenen Prozess; die CPU rechnet unabhängig von der Aufteilung auf Threads gleich; die CPU-Referenz für GPU-Körper als Teil des Debuggers; Ticks festhalten und wiederholen als Test der zehnten Invariante; der Ausgang der letzten Sekunden, verkleinert, als Werkzeug in `:develop`; ein festgehaltener Tick aus fremder Hand ist ein Programm (Vertrauen wie bei einem Projekt); festhalten, lesen und wiederholen als Werkzeuge über MCP, im Recht der Person; der Skill `debugging` nennt den festgehaltenen Tick, der Skill `reporting` nimmt ihn als Anhang einer Meldung an die Entwickler.
- NI: die Uhr von Hand (Tick weiter, bis eine Bedingung gilt); was `tick-dt` nach dem Anhalten ist; was eine Uhr von außen nach dem Anhalten bedeutet. NG: Events, die eintreffen, während die Sitzung angehalten ist; aufgezeichnete Eingänge als Quelle.
- NK: "Festhalten" als Aktion am Pult und aus `defhealth`. NL: Reserve, Mitschrift und die Zahl festgehaltener Ticks als Angaben der Venue; im Cluster gehört der Rechner zum festgehaltenen Tick; bei einer `:exact`-Island hält ein Rechner fest, bei einer `:visual`-Island der, auf dem es geschah. NJ: Ein Snapshot einer nativen Instanz vor dem Tick ist die Bedingung dafür, dass sie in einem festgehaltenen Tick steht. NM: `Test` nimmt einen festgehaltenen Tick als Anfang (schon in NE9 Punkt 11).
- 8.2: Trockenlauf, Abdeckung, Kosten je Abschnitt, Probelauf im MVP; die Aufzeichnung einer Probe; die Phasen aus NE9 Punkt 12; der Probelauf eines Swap rechnet auch die festgehaltenen Ticks der Sitzung unter der neuen Fassung und meldet, ob der Fehler noch auftritt (T9).
- Schritt 5: Die Meldung eines Fehlers trägt die Operanden des gescheiterten Ausdrucks; ein gefangener Fehler löst kein Festhalten aus; in `:installation` gilt "je Ursache einmal" über Neustarts hinweg, mit einer Obergrenze (der erste und der letzte je Ursache bleiben).

**Offen dazu.** Zahlen (Dauer der Mitschrift, Abstand der Stände, Zahl der festgehaltenen Ticks, Reserve, die Größe für GPU-Zustand). Die vier Punkte, an denen es auf Johannes ankam, sind mit der Entscheidung oben so entschieden, wie sie vorgeschlagen waren.

**Quellen.** RenderDoc, Grenzen und Übertragbarkeit: https://renderdoc.org/docs/getting_started/gotchas_known_issues.html , https://renderdoc.org/docs/getting_started/features.html , https://renderdoc.org/docs/getting_started/faq.html ; Shader-Debugger: https://renderdoc.org/docs/how/how_debug_shader.html ; Vortrag "Dissecting and fixing Vulkan rendering issues in drivers with RenderDoc": https://www.slideshare.net/slideshow/dissecting-and-fixing-vulkan-rendering-issues-in-drivers-with-renderdoc/251761687

### 8.2 Proben: Aufzeichnung, Trockenlauf, Abdeckung, Kosten, Probelauf (entschieden am 03.12.2026: zweite Fassung mit V1 bis V21)

**Entscheidung (03.12.2026).** Johannes: "ja". Es gilt der Vorschlag unten in zweiter Fassung. Mit entschieden: Das Journal schreibt in jedem Modus mit, was nicht exakte Islands von außerhalb lesen, soweit es leicht ist, samt Zustellung und Grenzwerten; Phase 3 bekommt den CPU-Probelauf (N24 Punkt 7); das Wort Trockenlauf. Nach der Entscheidung berichtigt, weil "Plan" nach N23 heißt, was ein Swap tun wird: Das Skript eines Trockenlaufs heißt hier Drehbuch (vorher "Plan"). Eingetragen in `nd-abschluss.md` (Nachträge), `kern.md` (7 Nummer 6, 10.3 und die Vorgaben an NG, NI, NK, NL, NM), `abgleich.md` (2.7, 2.18, 2.19, 3.1, 3.4, 3.13 und Abschnitt 6), `korpus/befunde.md` und `korpus/stand.md`. NE Schritt 4 ist damit abgeschlossen. An Schritt 5 gehen: der Bericht eines Trockenlaufs und eines Probelaufs; wie lange Aufzeichnungen und festgehaltene Ticks bleiben; der volle Datenträger; die Operanden in der Meldung.

**Frage.** Woran sieht man vor der Show, was geprobt ist und was nicht; wie prüft man nach einer späten Änderung, ob die Show von gestern noch hält; was davon läuft ohne Zutun mit; und was prüft der Probelauf eines Swap, auch im MVP?

**Ausgangslage.**
- v0.2, Modi: `:rehearsal` mit "Strukturedits mit Auto-Commit; Probennotizen am Log; Cue-to-Cue; NaN-Zählung". Preflight "beim Wechsel in `:show` und bei `show freeze`: Ausgänge, nächste Cues warm, nichts geparkt, Programmer leer, Versionen gleich, Timecode, Uhren, Kosten pro Viewer im Budget. Rot fragt nach, blockiert nie." Lebenszyklus: "Entwickeln → Probe → `show freeze` … → Show … → Aufzeichnung (Log mit Commit und Venue) → Nachlese". Kap. 7: aus dem Log "folgen Replay, Aufzeichnung, Bake, Late Join und Failover". Streams: "`record` speichert die Zuordnung Tick ↔ Zeitstempel für synchrones Replay. Im Bake laufen Streams nicht in Echtzeit: Quellen aus Dateien, Uhr aus dem Log". Fork mit `:ahead` ("Zustand nach dem nächsten GO"). Tests: "Golden Images, Determinismus-CI"; "`deftest` in der Sprache folgt".
- Blueprint v4: Leitentscheidung 3 ("Jede zustandswirksame Änderung ist ein Eintrag"); §4 Delta-Format mit `:dry-run`; §6 E ("Vorwärmen beim Laden, Vorladen der nächsten Szene; `check --show`"); §11 Lebenszyklus mit "Replay im Showbook; Bake in höherer Qualität"; §15: im MVP "Journal mit Replay und lokalen Snapshots", Phase 3 "Erste Show: Stabilisieren, Replay, Proben mit Julia", Forks und Showbook nach dem MVP; §16: "Replay von Julias Journalen" in der Prüfstufe für jeden PR, Orakel "Replay | Journal gegen Live-Session".
- ND: E19 Regel 3 (Probelauf: einige Ticks auf einem Fork, "CPU billig durch persistente Werte, GPU eine Generation Texturen zusätzlich", ohne Wirkung nach außen, "Zeitmessung unter geteilter Last nur als Schätzung", "Beim Entwickeln aus, bei gesperrter Show an", Tests "als Schranke"); B1 Regel 5 (der Probelauf vergleicht Wirkungen); N23 (Probelauf wahlweise; ablehnen nach dem Probelauf; in `:show` an); N24 Punkt 7 (Probelauf im MVP, offen); E18 Regel 7 (alle Pipelines entstehen vor dem Umschalten, mit unsichtbarem Probe-Draw); N16 (ein GO steht mit seinem Ziel im Journal); N17 (ein Fehler in einem Zweig, der erst nach der Bewährungszeit aktiv wird); W8 (vier Ebenen der Änderung: Struktur, Werte, Inhalte, Bedienung; "Slider und `set_pin` wirken sofort", W2 Regel 5).
- Kern: `kern.md` 7 Nummer 6 ("Zustellung: erster Tick des Empfängers nach der Sendezeit, der noch nicht gerechnet ist; in `:exact`-Islands steht er im Journal"). "Durchlauf" heißt in 5.2b und NE9 ein Durchlauf von `fold` oder `iterate`.
- NE: 6.2 Punkt 8 (Störungen proben); 6.2 Punkt 11 (Abdeckung; "Durchlauf im Fork"); 6.6 Punkt 11 (`check` nennt im Preflight die gemessenen Kosten je Island gegen ihren Takt) und die Vorgabe "ein Hänger im Probelauf lehnt den Swap ab"; Abschnitt 7 (Messungen mit Blicken zählen nicht); 8.1 (ein Modell aus Stand und Eingängen in drei Umfängen; T9).
- Korpus: `Test` mit `:ticks`, `:tick-rate`, `:run`, `:expect (fn [trace] …)` (`08`); Cues mit `:then` (`01`); ein Abend als Automat mit Notfall und Pause (`16`); `Budget` und `:preload :on-cue` (`37`).
- Anlass (Johannes zu 6.2): "derzeit in vvvv teste ich es vorher und hoffe, dass es hält ... aber in fuga will ich es besser haben".

**Befund.**
1. Vier Risiken bleiben nach einer Probe, und für jedes fehlt ein Werkzeug. (a) Ein Teil des Programms ist nie gelaufen: ein Zweig, ein Cue, ein Ersatz für den Fehlerfall (N17). (b) Eine späte Änderung bricht, was in der Probe ging. (c) Etwas wird erst über die Dauer teuer oder groß. (d) Ein Swap in der Show scheitert in seinem ersten Tick oder hängt.
2. Vier Wörter stehen für vier Dinge (N23 merkt "Probe und Probelauf" schon vor): die Probe (Menschen, Echtzeit, `:rehearsal`); der Probelauf (ein Fork für einige Ticks, der einen Swap prüft); das Replay (die exakte Welt aus Snapshot und Journal, dieselben Fassungen); und ohne Namen: die ganze Show ohne Echtzeit gerechnet, auch unter einer anderen Fassung.
3. Die Aufzeichnung, die v0.2 und der Blueprint voraussetzen (Nachlese, Bake, "Replay von Julias Journalen"), ist für `01` fast vollständig, weil dort fast alles durch exakte Islands läuft. Für ein Programm, das ein Gerät in einer nicht exakten Island liest (`mic` in `20a`, `touches` in `26`, Kamera und WebSocket in `19`), fehlen im Journal genau diese Eingänge. Weder v0.2 noch der Blueprint sagen das.
4. Seit 8.1 steht fest: Jeder Fehler zur Laufzeit entsteht auf der CPU. Ein Lauf, der nur die CPU rechnet, findet also jeden Fehler auf dem Weg, den er nimmt.
5. Für Kontexte mit Zustand führt die Runtime ohnehin Buch darüber, ob sie aktiv sind (E7). Für reine Zweige, etwa in einem Delegate, tut sie es nicht.
6. Kosten misst die Runtime ohnehin je Island und Pass (6.6). Es fehlt die Zuordnung zu einem Abschnitt der Show.

**Prüfung vom 03.12. (Johannes zu den beiden Punkten: "ich glaube ja"; dazu: "durchdenke alles nochmal ganz genau ... such nach Lücken oder Designfehlern").** Beide Punkte halten. An der ersten Fassung war Folgendes falsch, zu knapp oder fehlte; es ist unten eingearbeitet.
- V1, Wort (Fehler): "Durchlauf" ist vergeben (5.2b, NE9: ein Durchlauf von `fold` oder `iterate`). Jetzt "Trockenlauf". Das betrifft auch 8.1 (Invariante 4) und ist dort berichtigt; dort stand außerdem einmal "Durchlauf" für einen Pass der GPU. Der Blueprint nennt `:dry-run` die Abfrage des Plans; das ist etwas anderes (Vorgabe).
- V2, falsch: "Abdeckung führt die Runtime ohnehin." Das gilt nur für Kontexte mit Zustand. Richtig: eine Marke je Zweig im Programmtext, nicht je Instanz, geprüft bei jeder Ausführung. Das kostet fast nichts, aber nicht nichts. Dazu drei Zustände statt zwei (Punkt 4).
- V3, zu knapp: "Der Probelauf braucht nur den Fork für CPU-Islands." Er braucht mehr (Punkt 7). Die Empfehlung bleibt.
- V4, fehlte in der Wurzel: Was eine nicht exakte Island von einer anderen Island sieht, hängt in Echtzeit daran, welcher Thread zuerst fertig war. Die Zustellung muss deshalb auch für sie ins Journal, als Nummer des sendenden Ticks.
- V5, fehlte: was ein schwerer Eingang, der nicht aufgezeichnet ist, im Trockenlauf liefert (Punkt 3).
- V6, neu und besser: Aufgezeichnet wird auch an der Grenze von schwer nach leicht, so wie bei `readback`. In `20a` ist das `(rms (port ohr mic))`: Der Block ist schwer, sein `rms` eine Zahl. Damit lässt sich das Bild von `20a` ohne Tonaufnahme nachrechnen.
- V7, fehlte: welche Einträge einer Aufzeichnung einen Trockenlauf gegen eine andere Fassung treiben. Bedienung und Geräte ja; die Swaps und Wertänderungen von damals nein (W8).
- V8, Fehler: "Wirkungen gegen die der Aufzeichnung". Die Wirkungen und Bilder der Probe sind nirgends gespeichert. Verglichen wird gegen einen zweiten Trockenlauf mit den Fassungen der Aufzeichnung, auf demselben Rechner.
- V9, fehlte: Der Trockenlauf mit Störungen ist ein eigener Lauf ohne Vergleich; nach einer Störung ist der Zustand ein anderer.
- V10, fehlte: `Stored` gehört im Trockenlauf dem Trockenlauf (eine eigene Kopie).
- V11, fehlte: Der Probelauf misst die gerechnete Zeit je Tick, alt gegen neu. Ein Tick, der knapp unter der harten Grenze bleibt, wäre sonst "bestanden" und ließe die Show danach stehen.
- V12, fehlte: Der Probelauf gilt für Eingereichtes. Slider und `set_pin` wirken sofort (W2 Regel 5).
- V13, fehlte: Der Probelauf rechnet die Islands, die der Swap berührt (6.4 L8). Ein neuer Fehler in einem festgehaltenen Tick lehnt ebenfalls ab. Der festgehaltene Tick gehört zu einer früheren Fassung; der Planer ordnet von ihr zur neuen zu.
- V14, Grenze: Hängt nativer Code im Probelauf, wird der Swap abgelehnt; der Thread bleibt bis zum nächsten Neustart liegen.
- V15, Grenze: Chaotischer Zustand auf der GPU (Fluid, Schwarm) läuft auf einem anderen Rechner anders weiter. Für die Nachlese zählt dann der Rechner der Show oder ein Snapshot nahe am Zeitpunkt.
- V16, Grenze: Einen Fehler beim Anlegen einer Pipeline findet kein CPU-Trockenlauf; dafür gibt es den Probe-Draw auf dem Rechner der Show.
- V17, Grenze: Bei einer Änderung in einem GPU-Körper (der Delegate `:offset` in `01`) sagt der CPU-Trockenlauf nichts. Da hilft nur der volle, und dort urteilt das Auge.
- V18, fehlte: Typen ohne feste Größe (Text, Listen) brauchen eine Obergrenze je Eintrag.
- V19, zu eng: Nicht nur Geräte. Aufgezeichnet wird alles, was eine nicht exakte Island von außerhalb liest: auch `Stored`, Einträge `ready`, die Uhr.
- V20, zu früh festgelegt: Das Skript eines Trockenlaufs ist nicht notwendig ein `Test`. Er braucht Schritte mit Zeit oder Bedingung (`16`: "warte, bis `betrieb` Standby ist"). Form an NM und NI.
- V21, zu weit: Kosten "je aktivem Zweig" gibt es nur für Kontexte mit Zustand.

**Vorschlag (zweite Fassung; so entschieden).**
1. Wörter. Probe: Menschen, Echtzeit, Modus `:rehearsal`. Probelauf: ein Fork für einige Ticks, der einen Swap prüft (N23, bleibt). Replay: die exakte Welt aus Snapshot und Journal mit denselben Fassungen (N23, bleibt). Neu: Trockenlauf, die Show oder ein Teil davon, ohne Echtzeit und ohne Geräte gerechnet, getrieben von einem Drehbuch oder einer Aufzeichnung, auch unter einer anderen Fassung. Aufzeichnung: die Eingänge einer Sitzung. Drehbuch: das Skript eines Trockenlaufs. "Durchlauf" bleibt ein Durchlauf von `fold` oder `iterate`, "Plan" bleibt, was ein Swap tun wird (N23).
2. Aufzeichnung (die Wurzel dieses Teils). Das Journal schreibt in jedem Modus mit, was eine nicht exakte Island von außerhalb liest, soweit es leicht ist:
   - die Zeiten ihrer Ticks;
   - die Zustellung von anderen Islands, als Nummer des sendenden Ticks (der Wert entsteht beim Nachrechnen neu);
   - was Geräte als Werte und Events zustellen; Wechsel im Status von Quellen; Einträge `ready`; gelesene Inhalte von `Stored`;
   - wann ein `readback` ankam und, wenn er leicht ist, sein Wert;
   - Grenzwerte: den ersten leichten Wert, der auf der CPU aus einem schweren Eingang entsteht (`(rms block)`, die Liste aus `barcode`).
   Leicht und schwer entscheidet der Typ, nicht eine Messung: Zahlen, Records, Events und kleine Arrays fester Größe sind leicht; Blöcke, Bilder, Streams und große Arrays sind schwer; für Typen ohne feste Größe (Text, Listen) gilt eine Obergrenze je Eintrag, darüber steht nur ein Vermerk mit Länge und Hash, und es wird gezählt. Schwere Eingänge stehen nur darin, wo das Programm es sagt (`record` am Gerät oder Stream, v0.2). `check` sagt deshalb vor der Show je Island, ob sie sich nachrechnen lässt: ganz, nur ihr CPU-Teil, oder nicht, und woran es hängt. Für Eingänge nicht exakter Islands lässt sich das Aufzeichnen je Gerät abschalten; für exakte Islands bleibt das Journal, was es ist.
   Damit gilt: Eine Sitzung lässt sich später noch einmal rechnen. Exakt für die exakte Welt (Replay). Für alles andere so genau, wie 8.1 es für die Wiederholung sagt, ab dem Start oder ab einem Snapshot, soweit schwere Eingänge fehlen dürfen, aufgezeichnet sind oder durch Grenzwerte ersetzt werden. Die Mitschrift aus 8.1 schrumpft auf Stände in Abständen und schwere Eingänge für die letzten Sekunden.
3. Trockenlauf. Eine Sitzung ohne Echtzeit mit einer Uhr von Hand. Geräte werden nicht geöffnet. Wirkungen sind Daten und werden nie ausgeführt (Invariante 4); `Stored` ist eine eigene Kopie.
   - Zwei Antriebe. Nach Drehbuch: Schritte mit Zeit oder Bedingung, die Bedienung und Eingänge liefern (Form an NM und NI). Mit Aufzeichnung: Aus ihr zählen Bedienung und Geräte; Struktur, Werte und Inhalte kommen aus der Fassung, die geprüft wird (W8). Ein GO trägt sein Ziel (N16) und trifft deshalb auch nach einem eingefügten Cue denselben. Was sich nicht mehr zuordnen lässt, nennt der Bericht. Ab einer Marke der Probe: Snapshot der Aufzeichnung, dann ein Swap auf die geprüfte Fassung wie bei einem Start mit geändertem Programm (ND).
   - Schwere Eingänge, die fehlen: Sie liefern einen Platzhalter in Typ und Größe; ihr Status kommt aus der Aufzeichnung. Aufgezeichnete Grenzwerte und Werte von `readback` gelten statt der Rechnung, solange der Ausdruck dahinter unverändert ist. Ist er geändert, rechnet der volle Trockenlauf neu, der CPU-Trockenlauf nimmt den Startwert, und der Bericht nennt, was davon abhängt.
   - Zwei Stufen. CPU-Trockenlauf: Die Befehle an die GPU entstehen als Daten und werden nicht ausgeführt. Er läuft auf jedem Rechner, in Minuten für Stunden, und findet jeden Fehler zur Laufzeit auf seinem Weg, dazu Hänger, wachsenden Zustand, die Größe der GPU-Ressourcen gegen das Budget und alle Wirkungen. Voller Trockenlauf: mit GPU, jedes Bild; dazu nicht endliche Werte in Rastern und, auf dem Rechner der Show und ohne andere Last, die Kosten.
   - Vergleich. Gegen einen zweiten Trockenlauf mit den Fassungen der Aufzeichnung, auf demselben Rechner: Fehler, Wirkungen (B1 Regel 5), Bilder an den Marken mit Toleranz. Was sich absichtlich geändert hat, steht als Unterschied im Bericht; ein Mensch urteilt. Gespeicherte Bilder als Referenz gibt es nur in Tests (Golden Images).
   - Mit Störungen (zu 6.2 Punkt 8): ein eigener Lauf, ohne Vergleich. Er lässt nacheinander jede Quelle einmal ausfallen und jeden `try` einmal scheitern und prüft nur: kein ungefangener Fehler, kein Hänger. Danach stehen die Ersatzwege in der Abdeckung.
   - Für das, was der Host von selbst tut, gilt der Modus, den man prüft (meist `:show`), anders als im Debugger.
   - Wo: nie auf dem Rechner der Show, während `:show` oder `:installation` läuft (8.1 Punkt 1).
4. Abdeckung. Je Zweig im Programmtext hält die Runtime in jedem Modus fest, wann er zum ersten Mal ausgeführt wird, als Vermerk im Journal (kein Eingang; ein Replay braucht ihn nicht): der Zweig eines `if` oder `match`, der Körper eines `every-when`, der Ersatz eines `try`, der Körper eines `for-each` (mit mindestens einem Element), ein `reset-when`, das auslöst, ein Schritt eines Ablaufs (NI), ein Ersatz am Ausgang (6.3). Der Vermerk nennt die Instanz, in der es zuerst geschah. Für die Show-Engine steht es schon im Journal (jedes GO mit seinem Ziel). Die Abdeckung einer Fassung ist die Vereinigung über die Sitzungen, getrennt nach Probe und Trockenlauf. Drei Zustände: nie gelaufen; gelaufen, aber seither hat sich der Zweig oder etwas, das er aufruft, geändert; gelaufen unter dieser Fassung. Der Editor zeigt es; der Preflight nennt die ersten beiden und fragt nach, blockiert aber nie (v0.2).
5. Kosten je Abschnitt. Die Messungen der Runtime (Zeit je Island und Pass, Speicher) lassen sich nach den Marken des Journals schneiden: Cue, Zustand, Swap und, für Kontexte mit Zustand, der aktive Zweig. Der Preflight nennt je Abschnitt das Schlechteste gegen Takt und `Budget` und sagt, woher die Zahl stammt (Probe; voller Trockenlauf auf diesem Rechner; mit Blicken gemessen zählt nicht). Für Zustand, der wächst, nennt er die Rate und, als Schätzung, wann die Größengrenze erreicht wäre.
6. Probelauf eines Swap (zu E19 Regel 3, N23, T9).
   - Er gilt für Eingereichtes: Struktur-Swaps und getippte Wertänderungen. Slider und `set_pin` wirken sofort (W2 Regel 5).
   - Er rechnet die neue Fassung auf der CPU, für die Islands, die der Swap berührt (geändert, oder sie lesen von einer geänderten): einige Ticks im Fork neben dem laufenden Programm, mit dessen Eingängen; dazu die festgehaltenen Ticks der Sitzung aus diesen Islands, vom Planer von ihrer Fassung zur neuen zugeordnet.
   - Er lehnt ab bei einem neuen ungefangenen Fehler (nur wegen Neuem, 6.1), auch in einem festgehaltenen Tick, und bei einem Hänger. Er nennt den Ausdruck. Die Show verliert dabei keinen Tick.
   - Er misst die gerechnete Zeit je Tick, alt gegen neu. Liegt die neue über dem Takt der Island, fragt der Swap nach (wer bestätigt: N20). Abgelehnt wird deshalb nie: Überlast ist kein Fehler (6.6).
   - Der Bericht nennt außerdem: Unterschiede in den Wirkungen (B1 Regel 5); zu jedem festgehaltenen Tick, ob sein Fehler unter der neuen Fassung noch auftritt; was nicht gerechnet wurde (alles auf der GPU; was an einem geänderten `readback` hängt).
   - Was auf der GPU schiefgehen kann, ist kein Fehler im Sinn von Schritt 1, sondern ein Defekt, eine Last oder ein nicht endlicher Wert. Dafür bleiben der Probe-Draw vor T (E18 Regel 7), der Rückfall nach T (6.1), 6.4, 6.5 und 6.6.
   - In `:develop` ist er aus, in `:rehearsal`, `:show` und `:installation` an; je Swap lässt er sich auslassen (N23: wahlweise). Er läuft ohne Blicke und mit dem niedrigsten Vorrang, und er kann schon rechnen, während die Pipelines noch vorbereitet werden.
   - Ein Probelauf mit GPU ("eine Generation Texturen zusätzlich") bleibt möglich, kommt aber nach dem MVP.
7. Der Probelauf im MVP (N24 Punkt 7, zu entscheiden). Vorschlag: Phase 3 bekommt den Probelauf aus Punkt 6. Er braucht: den Zustand der berührten Islands als Fork (billig, persistente Werte); die Zuordnung auf die neue Fassung (dieselbe wie beim Umschalten); die Eingänge an beide zugestellt (sie stehen im Journal); den Vergleich und den Bericht. Alle Teile gibt es in Phase 3; es ist trotzdem eigene Arbeit. Nach Befund 4 ist er keine Notlösung: Er deckt alle Fehler zur Laufzeit in den Ticks, die er rechnet. Sichere Teilmenge nach N24 Punkt 4, falls er später kommt: Dann sagt der Bericht in `:show` bei jedem Swap, dass ungeprüft umgeschaltet wird, und es bleiben Probe-Draw, Bewährungszeit und Rückfall.
8. Phasen (Vorschlag für Blueprint §15; entschieden wird mit v5).

   | Was | Phase |
   | --- | --- |
   | Aufzeichnung der leichten Eingänge; Stände; festgehaltener Tick (CPU-Teil); Wiederholen in einer Sitzung ohne Echtzeit; `Test`; die Vermerke für die Abdeckung | 1, mit Journal und Testläufer |
   | Mitschrift; Anhalten in `:develop`; Gang durch den Tick im Editor; Abfragen über MCP; GPU-Teil des festgehaltenen Ticks; Anzeige der Abdeckung | 2, mit dem Editor |
   | CPU-Trockenlauf nach Drehbuch und mit Aufzeichnung; Kosten je Abschnitt; Preflight; CPU-Probelauf; Replay der exakten Welt an jeden Tick | 3, erste Show |
   | voller Trockenlauf mit Vergleich; Trockenlauf mit Störungen; Debugger am Fork der laufenden Sitzung; Probelauf mit GPU; Vorschau des nächsten Cue (`:ahead`); Scrubber im Showbook | nach dem MVP |

**Durchgespielt.** Fälle mit "angenommen" stehen so nicht im Korpus.

| Programm | Fall | Was 8.2 daraus macht | Ergebnis |
| --- | --- | --- | --- |
| `01` | Nach der Generalprobe ändert Johannes den Delegate `:offset` in `draw-strokes`. Hält die Probe von gestern? | Trockenlauf mit der Aufzeichnung gegen die Fassung von heute: Stift, GO (mit Ziel) und Controls kommen aus dem Journal. Der CPU-Trockenlauf findet nichts, weil in einem GPU-Körper nichts scheitert. Der volle zeigt die Bilder an den Marken neben denen der alten Fassung | hält; für diese Änderung urteilt das Auge (V17) |
| `01` | `(pen-overlay huion)` liest das Gerät in `main` | die Position des Stifts ist leicht und steht jetzt im Journal; in 8.1 war das die Ausnahme | hält |
| `01` | Cue 3 "Aufloesen" mit `:then [(Send world cmd (Clear))]` wurde in der Probe nie ausgelöst | Abdeckung: Cue 3 nie gelaufen; der Zweig `(FromCmd (Clear))` im Delegate des `fold` nie gelaufen. Das ist ein reiner Zweig; die Runtime führte darüber bisher nicht Buch | hält mit der Marke je Zweig (V2) |
| `01` | in der Probe gab es drei Swaps und zwei Slider-Züge an einem Literal | der Trockenlauf gegen die Fassung von heute lässt beides weg; Bedienung und Stift bleiben | fehlte (V7) |
| `16` | `(Alarm)` und damit `(Notfall)` wurden nie geprobt | Abdeckung nennt die Zweige in `on-cmd`, `level` und `pic`. Ein Trockenlauf nach Drehbuch mit `(Alarm)` und `(Entwarnung)` deckt sie, ohne dass im Saal das Licht angeht | hält |
| `16` | Das Intro wechselt nach 20 s von selbst; das Finale wartet auf `ton-fertig` | Im Trockenlauf vergehen 20 s in Millisekunden. Das Drehbuch braucht einen Schritt mit Bedingung ("bis `betrieb` Standby ist"), keine feste Zeit. `ton-fertig` kommt aus der Island `klang`, die mitgerechnet wird | hält; das Drehbuch braucht Bedingungen (V20) |
| `19` | Fällt die Kamera aus, soll `freeze-last` greifen; fehlt der Film, das Testbild | Trockenlauf mit Störungen, als eigener Lauf. Danach zeigt die Abdeckung die Ersatzwege als gelaufen. Den Zweig `(Err _)` für kaputtes JSON deckt keine Störung; dafür schickt das Drehbuch einen kaputten Text | hält (V9) |
| `19` | Trockenlauf mit Aufzeichnung, die Kamera ist nicht aufgezeichnet | `(texture live)` liefert einen Platzhalter, `(ok? live)` den Status von damals. Der Weg auf der CPU ist derselbe wie in der Probe; das Bild ist es nicht, und der Bericht sagt es | fehlte (V5) |
| `20a` | nach der Show: "wie sah Minute 12 aus?" | `(rms (port ohr mic))` steht als Grenzwert im Journal. `main` lässt sich vom Start an nachrechnen, ohne Tonaufnahme. `trail` ist ein Feedback, das verblasst; es stimmt nach kurzer Zeit auch ohne Snapshot | hält erst mit V6 |
| `23` | `barcode` liest ein zurückgelesenes Bild | das Bild ist schwer, die Liste der Treffer ein Grenzwert | hält mit V6 |
| `26` | nach der Show für den Schwarm | `touches` sind Events und stehen im Journal. Der Schwarm ist chaotisch: Auf einem anderen Rechner läuft er anders weiter | Grenze (V15) |
| `38` | zwei Rechner, `bild` je Rechner, `world` unter Last verspätet | welchen Stand von `strokes` ein Bild sah, hing am Thread; ohne die Zustellung im Journal rechnete der Trockenlauf ein anderes Bild | fehlte (V4) |
| `02` | angenommen, ein Cue setzt `rate` auf 5000. Hält das Bild den Takt? | Kosten je Abschnitt aus der Probe: seit diesem Cue 19 ms bei 16,6 ms. Der Preflight nennt es; der Ausweg ist ein `Budget` (`37`) | hält |
| `01` | angenommen, in der Show bringt ein Swap einen quadratischen `fold` in `world` | Probelauf: Der Tick im Fork überschreitet die harte Grenze. Der Swap wird abgelehnt, der Ausdruck genannt, die Show verliert keinen Tick. Trifft der langsame Weg erst später ein Event, greifen Bewährungszeit und Rückfall | hält, mit dieser Grenze |
| `01` | angenommen, der neue `fold` braucht 0,9 s je Tick statt 1 ms | unter der harten Grenze, also kein Hänger. Der Probelauf zeigt die Zeit gegen den Takt von 8,3 ms, und der Swap fragt nach | fehlte (V11) |
| `01` | in der Show zieht Johannes den Regler `wobble` | kein Probelauf; der Wert wirkt sofort | fehlte (V12) |
| `20b` | angenommen, in der Show ist ein Fehler festgehalten, und der Autor reicht die Korrektur ein | Der Probelauf rechnet den festgehaltenen Tick unter der neuen Fassung, vom Planer zugeordnet. Im Bericht steht: tritt nicht mehr auf. Scheitert dort etwas Neues, wird abgelehnt | hält (V13) |

**Was das an Entschiedenem und an den Entwürfen ändert (ausdrücklich).**
- Blueprint v4, Leitentscheidung 3 ("Jede zustandswirksame Änderung ist ein Eintrag"): erweitert um das, was nicht exakte Islands von außerhalb lesen, soweit es leicht ist, und um die Vermerke für die Abdeckung.
- `kern.md` 7 Nummer 6 ("in `:exact`-Islands steht [die Zustellung] im Journal"): Sie steht auch für andere Islands im Journal, dort als Nummer des sendenden Ticks. Die Zusage von `:exact` (auf das Bit, repliziert) ändert sich nicht.
- 8.1: Die Mitschrift schrumpft (Punkt 2). Eine Island mit nicht exaktem Zustand hat in der Show jetzt eine Vergangenheit: Sie lässt sich nach der Show ab dem Start oder ab einem Snapshot nachrechnen. In 8.1 heißt es "Trockenlauf" statt "Durchlauf" (Invariante 4) und "im selben Pass" statt "im selben Durchlauf" (Punkt 8).
- E19 Regel 3 und B1 Regel 5 (Probelauf): genauer, was er rechnet, wann er ablehnt, wann er nachfragt und was im Bericht steht (Punkt 6). "Tests als Schranke" bleibt.
- N24 Punkt 7: entschieden, wenn Punkt 7 gilt.
- N23: neue Wörter Trockenlauf und Aufzeichnung; "Probe" heißt nur die Probe mit Menschen. 6.2 Punkt 11 und 6.6 sagen noch "Durchlauf im Fork"; gemeint ist der Trockenlauf.
- v0.2: Preflight um Abdeckung, Kosten je Abschnitt und "lässt sich nachrechnen" erweitert; "Aufzeichnung" und "Bake" stehen damit auf einer Regel. Blueprint §16: "Replay von Julias Journalen" ist ein Trockenlauf mit Aufzeichnung. Blueprint §4: `:dry-run` fragt den Plan ab und ist kein Trockenlauf.
- Entwurf NE9 Punkt 12 (Phasen): ersetzt durch Punkt 8.

**Grenzen.**
- Abdeckung sagt, dass ein Zweig lief, nicht, dass er richtig lief oder mit jedem Wert läuft. Sie zählt je Zweig im Text, nicht je Instanz. In einem GPU-Körper gibt es keine Zweige, die sie sieht.
- Ein Trockenlauf mit Aufzeichnung spielt die Eingänge von damals ab. Hätte ein Mensch auf ein anderes Bild anders reagiert, zeigt er es nicht.
- Der CPU-Trockenlauf sieht kein Bild, keine Last der GPU und keinen Fehler beim Anlegen einer Pipeline. Zu einer Änderung in einem GPU-Körper sagt er nichts. Kosten gelten nur für den Rechner, auf dem gemessen wurde.
- Was an einem geänderten `readback` oder Grenzwert hängt, rechnet nur der volle Trockenlauf.
- Chaotischer Zustand auf der GPU läuft auf einem anderen Rechner anders weiter (wie in Abschnitt 7 beim Debug-Ausgang).
- Was aus schweren Eingängen im Bild folgt, die nicht aufgezeichnet sind, fehlt beim Nachrechnen. Dateien müssen noch da sein.
- Der Probelauf rechnet einige Ticks. Was später scheitert, fangen die Bewährungszeit und der Rückfall. Hängt nativer Code im Probelauf, bleibt ein Thread bis zum Neustart liegen.
- Ein nativer Operator ohne Snapshot beginnt in jedem Trockenlauf frisch.

**Vorgaben an andere Gruppen.**
- NM: das Drehbuch eines Trockenlaufs (Schritte mit Zeit oder Bedingung, Anfang frisch oder aus einem Stand, der Modus, Erwartungen an Fehler, Wirkungen, Bilder und Kosten, Störungen) und sein Verhältnis zu `Test`. NG: welche Typen leicht und welche schwer sind; `record` am Gerät oder Stream; Geräte und Platzhalter in einer Sitzung ohne Echtzeit; Antworten auf Wirkungen in einem Trockenlauf. NI: die Uhr von Hand; Medien ohne Echtzeit; Schritte mit Bedingung; Cue-to-Cue und Springen. NK: Marken und Notizen der Probe am Journal; die Vorschau des nächsten Cue; der Preflight als Liste. NL: Aufzeichnen im Cluster (je Rechner für seine Islands); wie lange Journale bleiben (mit Schritt 5).
- Blueprint: das Journal mit Zustellung, leichten Eingängen, Grenzwerten und den Vermerken für die Abdeckung; die Obergrenze je Eintrag; der CPU-Trockenlauf (Befehle an die GPU als Daten, Größen gegen das Budget); der Probelauf in Phase 3 nach Punkt 7; Messungen, die sich nach Marken schneiden lassen; §15 nach Punkt 8; `:dry-run` und Trockenlauf im Code auseinanderhalten.
- Schritt 5: der Bericht eines Trockenlaufs und eines Probelaufs; wie lange Aufzeichnungen bleiben; was bei vollem Datenträger geschieht.

**Offen dazu.** Zahlen (wie viele Ticks ein Probelauf rechnet; die Obergrenze je Eintrag). Die Form des Drehbuchs (NM, NI). Die Punkte, an denen es auf Johannes ankam, sind mit der Entscheidung oben entschieden.

## 9 Schritt 5: Meldungen, Zähler, Aufbewahren (entschieden am 03.12.2026: zweite Fassung mit M1 bis M17 und den Berichtigungen a bis e vom Eintragen)

**Entscheidung (03.12.2026).** Johannes: "ja". Es gilt der Vorschlag unten in zweiter Fassung. Mit entschieden sind die drei Punkte, an denen es auf ihn ankam: Eine Meldung ist ein Zustand je Ursache, mit den Folgen darin und den drei Zuständen offen, ruhend, geschlossen; das Pult ist in `:rehearsal` und `:show` gleich und zeigt als Liste, was offen ist, und in `:installation` meldet nur eine `defhealth`-Regel nach außen; bei vollem Datenträger läuft die Show weiter, und für das Journal und den nächsten Snapshot ist Platz vorab angelegt. Beim Eintragen am Wortlaut von 5.2b und 8.1 und an den Wörtern der anderen Schritte abgeglichen und in fünf Punkten berichtigt (a bis e unten; Johannes ausdrücklich genannt). Eingetragen in `nd-abschluss.md` (Nachträge), `kern.md` (10.3, 10.4), `abgleich.md`, `korpus/befunde.md` und `korpus/stand.md`. Damit ist Schritt 5 abgeschlossen und mit ihm NE (Abschnitt 10).

**Frage.** Was erfährt wer, wenn zur Laufzeit etwas geschieht: wie viele Meldungen entstehen aus einer Ursache, wo erscheinen sie in welchem Modus, was erfährt das Programm selbst; was wird aufbewahrt, wie lange, und was geschieht, wenn der Platz ausgeht?

**Ausgangslage.**
- v0.2 Kap. 8: "Ein Fehler hält nie den Frame an: Islands behalten den letzten guten Wert und machen den Fehler sichtbar"; "Error | letzter guter Wert | Node rot, Diagnose mit Fix"; "Wiederholte Fehler sind eine Diagnose mit Zähler"; "Diagnosen erscheinen in Presence, auch aus der Ferne"; zum `:nan-guard`: "in `:develop` und `:rehearsal` zählt er mit und meldet die Quelle". Kap. 3: "Journale sind Aufzeichnungen, keine Quelle: eine Datei pro Session … Probennotizen sind eigene Einträge mit Tick-Bezug." Betrieb: Leitprinzip 7 ("Mechanismen, keine Pflichten. Betriebliches (Fallback, Redundanz, Health, Panic) ist opt-in"); `defhealth` ("Watch-Regeln auf Presence-Daten, Benachrichtigung, Ruhe im Wartungsfenster; Watchdog"); `:installation` mit "Health aktiv"; das Recht `:view [:health]`.
- Blueprint v4 §4: "Jede Diagnose hat ID, Code, Meldung, Ursachenkette, Kandidaten und Fixes als Delta-Operationen, als Text und als JSON." §12: `scene://stats` ("Zeiten pro Pass und Fusionsgruppe, VRAM pro Node, Kompilierzeiten, Cache-Treffer"); Skill `reporting` ("minimaler Patch, Journal-Ausschnitt, Version, Venue"). §14: tracing und OpenTelemetry für "Telemetrie, Watchdog". §16: Die Engine "protokolliert … in jeder Probe die Zeit vom OS-Zeitstempel eines Stift-Events bis zum Present sowie Present-Zeitstempel, verlorene und doppelte Frames pro Ausgang. Ein Bericht nach der Probe erzeugt Issues, wenn ein Budget überschritten ist."
- Korpus: `(port system errors)` mit `e.where` und `e.text` (`19`); `(emit (Info …))` und `(emit (Warn …))` (`21`, `39`); `(send (Warn …) -> pult)` (`19`, `35`); `try` um ein Zeitlimit, dessen Ersatz selbst meldet (`21`).
- ND: als Fehler im Sinn des Rückfalls zählt einer, "dessentwegen eine Zelle, eine Wirkung, ein Ausgang oder ein Port ohne Wert bleibt" (Nachtrag zu N17). E14: ein inaktiver Zweig ist Pause.
- NE: Entwurf NE6 (was ein Fehler trägt; "Gleiche Fehler in Folge sind eine Meldung mit Zähler") und NE7 (drei Orte: Journal, Meldungen, Telemetrie; `emit` ist `send` an `system`). Entschieden: 5.2b (ein gefangener Fehler "wird gezählt und im Editor an der Form gezeigt; ob und wie er gemeldet wird, klärt Schritt 5"; "Fehlt das Ergebnis des Körpers für ein Element, fehlt das Ergebnis des `for-each`"); 6.1 ("nur wegen Neuem"); 6.1 bis 6.6 sagen rund dreißigmal "wird gemeldet", ohne zu sagen, wo und wie laut; die Übersicht der Modi nennt "wie laut gemeldet wird (Schritt 5)". Vorgemerkt: eine Ursache, eine Meldung (N19.8, 6.1b); Zähler nicht angenommener Werte (6.5); Last, Speicher, "seit Swap N", voller Datenträger (6.6); Zähler und letztes Event je Port, und was an einem Blick scheitert, ist keine Meldung der Show (Abschnitt 7); die Operanden in der Meldung, die Obergrenze in `:installation`, wie lange festgehaltene Ticks bleiben (8.1); die Berichte von Trockenlauf und Probelauf, wie lange Aufzeichnungen bleiben (8.2).

**Befund.**
1. "Diagnose" steht in v0.2 und im Blueprint für zweierlei: was der Compiler zum Text sagt (mit Fix als Delta) und was zur Laufzeit geschieht. Die Texte von NE sagen für das zweite "Meldung".
2. "Gleiche Fehler in Folge sind eine Meldung mit Zähler" reicht nach Schritt 1 nicht. Scheitert ein Ausdruck, bleiben viele andere ohne Wert, in jedem Tick, und in einem `for-each` je Element. Ohne Regel macht eine Ursache eine Flut.
3. Zur Laufzeit ist eine Meldung kein Ereignis, sondern ein Zustand: Sie beginnt, hält an, endet (6.2 sagt "hält an", 6.5 "seit wann, wie oft"). Die alten Dokumente führen eine Liste von Ereignissen.
4. Unter "Loggen" liegen drei Dinge mit verschiedenem Zweck: was zum Nachrechnen gehört (das Journal, entschieden in 8.2), was ein Mensch erfahren soll (Meldungen), und laufende Zahlen (Zähler und Messungen). Nur das erste ist Teil der Wahrheit.
5. Das Programm soll von Fehlern erfahren (N19.8), darf seinen eigenen Fehler aber nicht im selben Tick sehen.
6. Journal, festgehaltene Ticks, Stände, Messungen und Aufzeichnungen schreiben alle; nirgends steht, was geschieht, wenn der Platz ausgeht.
7. `emit` in einem Ausdruck, der in jedem Tick läuft, ergibt sechzig Meldungen je Sekunde. NE7 nennt es "das falsche Mittel", eine Regel fehlt.
8. "Bericht" heißt nach N23, was die Runtime zu einem Swap feststellt; der Blueprint nennt auch den "Bericht nach der Probe" so.

**Prüfung vom 03.12. (Johannes: "durchdenke nochmal gründlich, versuche Designfehler zu erkennen, spiele es theoretisch an ein paar Beispielen durch").** Die Wurzel hält. An der ersten Fassung waren drei Dinge falsch (M1, M3, M6), anderes zu eng oder fehlte. Alles ist unten eingearbeitet; die Beispiele stehen unter "Durchgespielt".
- M1, falsch: "Die Meldung schließt, wenn ein Swap ihren Ausdruck ändert." Dann stünde nach einem Versuch, der nicht half, eine neue Meldung da, und 6.1 hielte denselben Fehler für neu. Richtig: Die Meldung folgt ihrem Ausdruck über Swaps (dieselbe Zuordnung wie beim Blick). Scheitert er weiter, bleibt sie offen und nennt den Swap.
- M2, zu eng: Die Ursache ist nicht immer ein Ausdruck. Fehlt eine Datei, die an fünf Orten gespielt wird, sind das nicht fünf Ursachen. Ursache ist dann das Ding außerhalb des Programms.
- M3, Designfehler: Ein gefangener Fehler war ein Hinweis und am Pult nur eine Zahl. In `19` hieße das: An der Wand steht das Testbild "Film fehlt", am Pult steht "1 Hinweis". Jetzt ist er eine Warnung, und am Pult steht alles, was offen ist.
- M4, fehlte: ein dritter Zustand. Liegt der Ausdruck in einer Szene, die verlassen wurde, wird er nicht mehr ausgewertet. Mit "offen, bis er wieder liefert" bliebe sein Fehler für immer am Pult stehen. Jetzt: ruhend.
- M5, fehlte: Entprellen. Eine Ursache, die in jedem zweiten Tick kommt und geht, ließe die Meldung am Pult flackern und flutete `(port system errors)`.
- M6, Designfehler: Die Reihenfolge beim vollen Datenträger half nicht. Füllt eine Aufzeichnung die Platte bis auf null, scheitert das Journal im selben Moment, auch wenn die Aufzeichnung dann endet. Jetzt: Für das Journal ist Platz vorab angelegt, und es gibt Warnstufen vorher.
- M7, fehlte: die Stufe bei gemischtem Fang. Wird ein Fehler an einem Leser gefangen und an einem anderen nicht, ist er ein Fehler. "Ungefangen" heißt wie in ND: Eine Zelle, eine Wirkung, ein Ausgang oder ein Port bleibt ohne Wert.
- M8, zu weit: "bis jemand die Sitzung löscht" für jede Sitzung füllt beim Entwickeln die Platte. Sitzungen in `:develop` rollen. Was nach erklärter Regel rollt, ist kein Verlust und ergibt keine Warnung.
- M9, fehlte: Die Folgen stehen beim Übersetzen fest. Die Meldung nennt davon Zellen, Wirkungen, Ports und Ausgänge, nicht jeden Ausdruck.
- M10, fehlte: Liest das Programm eine Messung, kommt sie als Eingang ins Journal (wie der Messwert eines `Budget`, 6.6).
- M11, fehlte: Zusammengefasst wird nach Show-Zeit, nicht nach der Uhr; sonst verhielte sich ein Trockenlauf anders.
- M12, fehlte: Im Trockenlauf entstehen die Meldungen neu. Aufgezeichnet ist nur ihre Zustellung, wie zwischen Islands (8.2), und was von außerhalb des Programms kam.
- M13, fehlte: eine Obergrenze für die Zahl verschiedener Ursachen je Sitzung.
- M14, Doppelung: `21` fängt ein Zeitlimit und meldet im Ersatz selbst (`emit (Warn …)`). Die Runtime meldet den gefangenen Fehler auch. Ein gefangener Fehler, der sofort wieder schließt, wird am Pult deshalb nur gezählt; kurz gezeigt wird die Meldung des Programms. (Berichtigt beim Eintragen, siehe a und b: Das Beispiel trug nicht, und "nur gezählt" vertrug sich nicht mit der Haltezeit.)
- M15, für den Korpus: Die Schleife in `19`, die jeden Fehler ans Pult schickt, braucht es nicht mehr. `(port system errors)` bleibt für Programme, die reagieren.
- M16, bestätigt an `18`: Scheitern drei von 16 Stimmen, fehlt nach 5.2b der ganze `for-each`, und der Klang schweigt. Die Folgen in der Meldung zeigen, warum; der Ausweg steht darin.
- M17, fehlte: Der Preflight nennt vor dem Wechsel nach `:show`, was offen ist. Snapshots kommen beim vollen Datenträger zusammen mit dem Journal zuletzt. Die Leiter aus 6.2 rechnet mit der Dauer der offenen Meldung.

**Berichtigt beim Eintragen (03.12., nach der Entscheidung; Johannes ausdrücklich genannt).** Abgeglichen am Wortlaut mit 5.2b, mit 8.1 und mit den Wörtern der anderen Schritte.
- a, zwei Beispiele standen in der Form des Korpus, der noch nicht nachgezogen ist. Nach 5.2b (Folgen 1, 4 und 6) ist ein fehlender Film der Status einer Quelle mit `:else` am Lesen, und ein Zeitlimit ist ein Wert (`Option`). Beides ist dann kein gefangener Fehler. Für `19` ändert das am Ergebnis nichts: "Quelle nicht bereit" ist eine Warnung mit der Datei als Ursache. In `21` meldet die Runtime dann nichts; es erscheint nur die Meldung des Programms. Die beiden Zeilen unter "Durchgespielt" sagen das jetzt. Die Regel aus M3 bleibt (ein gefangener Fehler ist eine Warnung): Nach 5.2b fängt ein `try` nur, was das Programm selbst scheitern lässt (`raise`, `!`, eine Größe, eine Grenze), oder einen Defekt. Dann läuft ein Ersatzweg, und den soll man am Pult sehen.
- b, M14 vertrug sich nicht mit der Haltezeit. "Was sofort wieder schloss, wird nur gezählt" setzt voraus, dass man im Moment des Fehlers weiß, ob er bleibt. Es gilt die Haltezeit ohne Ausnahme: Auch ein gefangener Fehler, der nur einmal auftritt, steht die Haltezeit über in der Liste und wird danach gezählt. Am Pult ist das dasselbe wie "kurz gezeigt". In der Tabelle von Punkt 4 entfällt "und was sofort wieder schloss". Ein `try`, dessen Ersatz selbst meldet, ergibt für die Haltezeit zwei Zeilen; ob das Pult sie als eine zeigt, geht an NK (Vorschlag dorthin: Die Meldung des Programms trägt die Warnung als die, aus der sie folgt).
- c, Wörter. "Stufe" heißt in NE schon die Stufen der Leiter (6.2), der Überlast (6.6) und des Trockenlaufs (8.2), dazu Warnstufe und Ausgangsstufe. "Fehler" heißt zweierlei: woran ein Ausdruck scheitert (5.2b), und die oberste der drei Stufen; ein gefangener Fehler ist im zweiten Sinn keiner. "Folge" heißt in K4 die Folge von Ausdrücken. "Offen" sagen die Texte auch von Geräten und von Fragen. Alle vier gehen an die Schlussprüfung (Abschnitt 10). Fünf Sätze sind umformuliert, weil sie Wörter mit fester Bedeutung im Alltagssinn benutzten: "festgehalten" und "sperrt" (Punkt 4), "vermerkt" (Punkt 2), "an letzter Stelle" (M17), "der Operator" für den Menschen am Pult (Beispiel `01`).
- d, klargestellt: Der Bericht eines Trockenlaufs ist der Bericht seiner Sitzung (Punkt 10), dazu der Vergleich aus 8.2 Punkt 3; der eines Probelaufs steht in 8.2 Punkt 6. Welche Stufen `(port system errors)` trägt, sagt NG mit den Namen.
- e, zu 8.1 Punkt 4 ("je Ursache einmal") und der Tabelle in Punkt 8 ("der erste und der letzte"): Von selbst festgehalten wird, wenn die Meldung öffnet, nicht in jedem Tick, in dem sie offen ist; aufbewahrt werden je Ursache der erste und der letzte festgehaltene Tick. In `:develop` bleibt es beim Ring. "Kein Anlass ist eine Warnung zur Laufzeit" in 8.1 meint die vierte Art aus 5.2b (festgelegtes Ergebnis). Die Anlässe zählt 8.1 einzeln auf, nicht nach Stufe: Die Zelle, die einen Wert nicht annimmt, ist eine Warnung und trotzdem ein Anlass.

**Vorschlag (zweite Fassung; so entschieden, mit a bis e).**
1. Wörter. Diagnose: was `check` und der Compiler zum Text sagen (statisch, mit Code und Fix; Blueprint §4). Meldung: was zur Laufzeit geschieht und ein Mensch erfahren soll. Zähler und Messung: laufende Zahlen der Runtime. Journal: was zum Nachrechnen gehört (8.2). Bericht: ein Wert, den die Runtime zu einem Vorgang feststellt; nach N23 zu Swap, Zurücknehmen und Wiederaufnahme, dazu jetzt zu Probelauf, Trockenlauf und zur Sitzung.
2. Eine Meldung ist ein Zustand (die Wurzel dieses Schritts). Sie hat eine Ursache, drei Zustände und Zähler.
   - Ursache ist der Ausdruck im Programmtext, an dem es entsteht, oder das Ding außerhalb des Programms (ein Gerät, eine Quelle, eine Datei, ein Port ohne Wert, die GPU, der Platz), jeweils mit der Art. Scheitern mehrere Ausdrücke am selben Ding, ist das Ding die Ursache. Instanzen eines Operators und Elemente eines `for-each` stehen in der Meldung ("in 3 von 16 Elementen, zuerst Schlüssel 64") und machen keine eigenen.
   - Folgen. Was wegen der Ursache ohne Wert bleibt, steht in ihr und ist keine eigene Meldung. Es steht beim Übersetzen fest; genannt werden Zellen, Wirkungen, Ports und Ausgänge, ein Ausgang mit seinem Ersatz (6.3).
   - Zustände. Offen: Der Kontext des Ausdrucks ist aktiv, und seine letzte Auswertung scheiterte; oder das Ding fehlt. Ruhend: Der Kontext ist nicht aktiv (Pause nach E14); ob es wieder ginge, ist nicht bekannt. Geschlossen: Der Ausdruck hat wieder einen Wert geliefert, er ist entfernt, sein Kontext ist beendet, oder das Ding ist zurück. Geschlossen wird erst nach einer Haltezeit in Show-Zeit. Kommt die Ursache wieder, öffnet dieselbe Meldung und zählt die Male.
   - Über Swaps folgt die Meldung ihrem Ausdruck (Zuordnung nach E16). Scheitert er weiter, bleibt sie offen und nennt den Swap. "Neu" im Sinn von 6.1 ist eine Ursache, die es unter der alten Fassung nicht gab.
   - Sie trägt: Stufe und Art; einen festen Code; den Text; den Ausdruck mit Island und Fassung (genannt nach NE9 Punkt 2) oder das Ding; ersten und letzten Tick, Show-Zeit und Uhrzeit, die Zahl der Ticks und der Male; die Operanden beim ersten und beim letzten Mal, gekürzt; die Folgen; die Meldung, aus der sie folgt, falls es eine gibt; was die Runtime getan hat (Rückfall, Neubeginn, gesperrt, Ersatz); den festgehaltenen Tick (8.1); Auswege, wo es welche gibt.
   - Je Sitzung gibt es eine Obergrenze für die Zahl verschiedener Ursachen; darüber wird je Island gezählt, und das wird gemeldet.
   - Dasselbe gilt für Diagnosen: Ein fehlendes Modul ist eine Diagnose mit allem, was daran hängt (6.1b).
3. Drei Stufen, bestimmt durch das, was geschehen ist.
   - Fehler: Etwas Zugesagtes fehlt. Eine Zelle, eine Wirkung, ein Ausgang oder ein Port bleibt ohne Wert (ungefangen, 5.2b; auch wenn derselbe Fehler an einem anderen Leser gefangen ist), darunter Defekte (6.4), der gestrichene Tick und der gesperrte Ausdruck eines Hängers (6.6); oder der Betrieb kann eine Zusage nicht halten (das Journal lässt sich nicht schreiben).
   - Warnung: Es läuft weiter, aber auf einem Ersatzweg oder nahe an einer Grenze. Ein gefangener Fehler (mit dem Fehler, den `try` fing); ein Wert wurde nicht angenommen (6.5); ein festgelegtes Ergebnis statt eines Fehlers (voller Pool, Ganzzahl-Division durch null, verpasste Frist eines `readback`); eine Quelle ist nicht bereit; Überlast; knapper Speicher oder Platz; etwas fiel wegen einer Grenze weg; `(emit (Warn …))`.
   - Hinweis: Etwas ist geschehen und vorbei. Was die Runtime von selbst getan hat (Swap umgeschaltet, abgelehnt, zurückgenommen; Einheit neu begonnen; entsperrt); ein Gerät kam oder ging; `(emit (Info …))`.
4. Wo eine Meldung erscheint. In jedem Modus entsteht jede Meldung und wird aufbewahrt; der Modus bestimmt nur, wo sie erscheint.

   | Weg | `:develop` | `:rehearsal` und `:show` | `:installation` |
   | --- | --- | --- | --- |
   | am Ausdruck im Editor (rot; an den Folgen "ohne Wert, weil …") | alles, sofort | alles | alles |
   | Liste in Werkzeugen, Presence und über MCP, auch aus der Ferne | alles | alles | alles |
   | am Pult | alles | als Liste, was offen ist (Fehler zuerst, dann Warnungen); kurz gezeigt: Eingriffe der Runtime und `(emit (Warn …))`; als Zahl: Hinweise, Ruhendes und Geschlossenes | wie die Show, falls jemand hinsieht |
   | nach außen (Nachricht an Menschen) | nie | nur nach einer `defhealth`-Regel | nur nach einer `defhealth`-Regel |
   | auf einem Ausgang | nie von selbst; nur, was das Programm dorthin legt (`hud`) | ebenso | ebenso |

   `:rehearsal` und `:show` sind gleich, weil man fährt, was man geprobt hat (wie in 6.2). Die Liste ist kurz, weil es je Ursache eine Meldung gibt. Am Pult gibt es nie einen Dialog, der die Bedienung aufhält. Was das Pult darüber hinaus zeigt und wie man quittiert, sagt die Show (NK). Der Preflight nennt vor dem Wechsel nach `:show`, was offen ist. Für `:installation` warnt er, wenn keine Regel einen offenen Fehler nach außen meldet: Dann erfährt es niemand.
5. Was das Programm erfährt (N19.8). `(port system errors)` liefert Events, wenn eine Meldung öffnet, ruht oder schließt (entprellt wie in Punkt 2), mit Stufe, Art, Code, Ort und Text; dazu gibt es die offenen Meldungen als Wert (Namen und Typen an NG). Eine Island sieht eine Meldung frühestens im Tick nach dem, in dem sie entstand, auch ihre eigene (`kern.md` 7 Nummer 6); in einer `:exact`-Island kommt sie durchs Journal. Meldungen aus einem Blick, einem Fork, einem Probelauf oder einem Trockenlauf gehören deren Lauf: Das laufende Programm sieht sie nicht, und ein Trockenlauf sieht seine eigenen, neu entstanden. Meldungen des Programms selbst (`emit`) erscheinen in diesem Port nicht. Zähler sind als Werte lesbar: je Zelle (6.5), je Island "hält an" (6.2), je Port Zahl und letztes Event (Abschnitt 7), je Quelle der Status. Liest das Programm eine Messung, kommt sie als Eingang ins Journal.
6. Meldungen des Programms. `(emit m)` ist `(send m -> system)` und eine Wirkung nach außen: Textreihenfolge (K4), nie zweimal und nicht im Replay (N19), im Probelauf und Trockenlauf Daten. Sie trägt von selbst Ausdruck, Island, Tick und Fassung. `Info` ist ein Hinweis, `Warn` eine Warnung; einen Fehler meldet das Programm nicht, es löst ihn aus (`raise`). Eine solche Meldung ist ein Ereignis, kein Zustand; einen Zustand meldet das Programm über eine Regel (`defhealth`, NK). Meldet derselbe Ausdruck öfter als eine Zahl je Sekunde Show-Zeit (Venue), werden seine Meldungen zu einer mit Zähler, erstem und letztem Text. `check` gibt einen Hinweis bei `emit` an einem Ort, der in jedem Tick läuft: Dafür gibt es das Ansehen und `hud`. `(send (Warn …) -> pult)` ist ein gewöhnliches `send` und wird nie zusammengefasst.
7. Zähler und Messungen. Ohne Zutun, in jedem Modus, und sie liegen vor (Abschnitt 7): je Meldung Zahl und Zeiten; je Zelle nicht angenommene Werte; je Port Zahl der Events und das letzte; je Island gerechnete, ausgelassene und gestrichene Ticks, übliche und schlechteste Zeit; je Pass die Zeit; je Ausgang gezeigte, verlorene und doppelte Bilder und die Zeit im Ersatz; je Gerät die Wechsel im Status; Speicher von CPU und GPU je Besitzer; freier Platz; die Zeit vom Eingang bis zum Bild (Blueprint §16). Messungen sind Telemetrie des Hosts und gehören nicht zur Sprache (NE7). Eine Meldung wird aus ihnen nur über eine Schwelle: die der Runtime (Überlast, Speicher und Platz, 6.6) oder die des Programms (`Budget`, `defhealth`). "Seit Swap N" und "seit Cue n" sind Schnitte nach Marken (8.2 Punkt 5). Die Leiter aus 6.2 rechnet mit der Dauer, die eine Meldung offen ist.
8. Aufbewahren. Grundsatz: Nichts verschwindet still. Was unerwartet wegen einer Grenze wegfällt, ergibt eine Warnung mit dem, was fehlt. Was nach erklärter Regel rollt, ist kein Verlust.

   | Was | Wo | Wie lange (Zahlen aus der Venue) |
   | --- | --- | --- |
   | Journal mit Eingängen und Vermerken (8.2) | je Sitzung eine Datei (v0.2) | Sitzungen in `:rehearsal` und `:show`: bis jemand sie löscht. In `:develop`: rollend. In `:installation`: rollend innerhalb der Sitzung, Abschnitte vor dem ältesten Snapshot, den noch etwas braucht, fallen weg |
   | Meldungen | je Sitzung, neben dem Journal | wie das Journal |
   | festgehaltene Ticks (8.1) | je Sitzung | je Ursache der erste und der letzte, auch über Neustarts hinweg; begrenzt nach Zahl und Größe |
   | Messungen | je Sitzung | in voller Auflösung kurz; darüber verdichtet je Abschnitt |
   | Stände und Snapshots | nach N18 | nach N18 |
   | schwere Aufzeichnungen (`record`) | Dateien | von Hand |

9. Wenn der Platz ausgeht. Die Show läuft weiter. Für das Journal und den nächsten Snapshot ist Platz vorab angelegt; alles andere endet, bevor dieser Platz angetastet wird. Vorher gibt es Warnstufen ("reicht noch n Minuten"), wie beim Speicher (6.6). Nicht mehr geschrieben wird in dieser Reihenfolge: Messungen; die GPU-Teile festgehaltener Ticks; schwere Aufzeichnungen; festgehaltene Ticks; Meldungen; zuletzt Journal und Snapshots. Jeder Schritt ist eine Warnung. Lässt sich auch das Journal nicht mehr schreiben, ist das ein Fehler: Es bleibt im Speicher, solange dessen Budget reicht; danach fallen die ältesten Teile weg, und Wiederaufnahme (`:resume`) und Nachrechnen reichen nur bis zum letzten geschriebenen Snapshot. Gelöscht wird von selbst nur, was als rollend erklärt ist. Der Preflight nennt den freien Platz gegen die erwartete Rate ("reicht für n Stunden"). Im Cluster hält ein anderer Rechner das Journal (NL).
10. Der Bericht der Sitzung (zu Blueprint §16). Am Ende und auf Abruf, als Wert für Editor, Agent und Tests: die Meldungen mit Zahl und Dauer; was die Runtime von selbst getan hat (Rückfälle, gestrichene Ticks, Sperren, Neubeginne, Ersatz an Ausgängen mit Dauer); nicht angenommene Werte; die Abdeckung (neu gelaufen, nie gelaufen); Kosten je Abschnitt gegen Takt und `Budget`; verlorene und doppelte Bilder und die Zeit vom Eingang bis zum Bild; Speicher (Höchststand, Wachstum); festgehaltene Ticks; was nicht aufgezeichnet wurde; der Platz. Probelauf und Trockenlauf haben ihre eigenen Berichte (8.2).
11. Was keine Meldung ist: eine Baustelle (6.1a); etwas, das an einem Blick scheitert (Abschnitt 7); ein Vermerk für die Abdeckung (8.2); ein Wert, der sich in jedem Tick ändert (dafür Ansehen, `hud`, `readback`).

**Durchgespielt.** Fälle mit "angenommen" stehen so nicht im Korpus.

| Programm | Was geschieht | Was daraus wird | Ergebnis |
| --- | --- | --- | --- |
| `19`, `:show` | Der Film wird während der Show gelöscht. `(try (play film) :else (testbild "Film fehlt"))` fängt in jedem Tick | Ursache ist die Datei, nicht der Ausdruck. Eine Warnung, offen, solange der Ersatz läuft; am Pult in der Liste: "`film`: Datei fehlt, seit 21:14, Ersatz in `bild`". An der Wand steht das Testbild | hält erst mit M2 und M3; die erste Fassung zeigte am Pult nur "1 Hinweis". Nach 5.2b ist es der Status der Quelle mit `:else` am Lesen und kein gefangener Fehler; das Ergebnis ist dasselbe (a) |
| `19` | Die Kamera wird gezogen und gesteckt, zehnmal in fünf Sekunden | eine Warnung "Kamera `cam` nicht bereit", zehn Male; sie schließt erst, wenn die Kamera die Haltezeit über da ist. Das Programm bekommt ein Event zum Öffnen und eines zum Schließen | hält erst mit M5 |
| `19` | `(for-each [e (port system errors)] (send (Warn …) -> pult))` | schickt dieselben Meldungen noch einmal ans Pult, die dort schon stehen | die Schleife entfällt im Korpus (M15) |
| `01`, `:show` | angenommen, `append` scheitert in `world` an der Größengrenze, bei jedem neuen Strich | Der `fold` fehlt, die Zelle `strokes` behält ihren Wert, das `send` setzt aus. Ein Fehler, Ursache `append`, Operanden: 100 000 Striche und die Grenze; Folgen: Zelle `strokes`, Port `strokes`. Offen auch zwischen den Strichen, weil der Kontext aktiv ist. `world` ist exakt, also geschieht nichts von selbst (6.2). Am Pult wird Cue 3 ausgelöst, `(Clear)` leert die Liste, der nächste Strich gelingt, die Meldung schließt nach der Haltezeit: "14 min, 37 Male" | hält |
| `16` | angenommen, im Akt Malen scheitert ein Ausdruck in `akt-bild`; `ablauf` liest `(port system errors)` und geht in `(Notfall)` | Der Fehler öffnet. `ablauf` ist exakt und bekommt das Event durchs Journal, einen Tick später. `pic` zeigt Weiß, der Zweig mit dem Fehler ist nicht mehr aktiv, die Meldung ruht. Ein Programm, das bei "nicht mehr offen" zurückkehrte, spränge hin und her; `16` bleibt in `(Notfall)` bis `(Entwarnung)` | ohne den Zustand "ruhend" stünde der Fehler für immer offen (M4) |
| `18` | angenommen, im Filter scheitert etwas in 3 von 16 Stimmen, in jedem Sample | Nach 5.2b fehlt der ganze `for-each`, also `mix`, also das `send` an `audio`: Der Klang schweigt. Eine Meldung: Ursache der Ausdruck im Filter, "in 3 von 16, zuerst Note 64"; Folgen: `mix`, Wirkung `audio` (Stille). Ausweg: das Element überspringen (`try` im Körper) | hält; ohne die Folgen wüsste niemand, warum alles schweigt (M16) |
| `21` | `(try (wait-for (port ohr beat) :timeout 5.0) :else (emit (Warn "kein Schlag, weiter ohne")))` | Nach 5.2b ist das Zeitlimit ein `Option` und kein Fehler: Die Runtime meldet nichts, kurz gezeigt wird "kein Schlag, weiter ohne". In der Form mit `try` stünde die Warnung des gefangenen Fehlers die Haltezeit über daneben | berichtigt (a, b); M14 trug nicht |
| beliebig | angenommen, eine Datei fehlt, und ein Swap ändert den Pfad auf einen, der auch nicht stimmt | dieselbe Meldung bleibt offen: "besteht weiter nach Swap 12". Für 6.1 ist der Fehler nicht neu, also kein Rückfall | hält erst mit M1 |
| beliebig | angenommen, `(emit (Info (format "x {}" x)))` läuft in jedem Bild | eine zusammengefasste Meldung mit Zähler; im Trockenlauf dieselbe, weil nach Show-Zeit gezählt wird | hält mit M11 |
| `02`, `:develop` | Felder im Pool nehmen NaN nicht an | eine Warnung an der Zelle `ps` mit Zahl und Beginn, dazu die Marke im Graph (6.5) | hält |
| `03`, `:installation` | nachts scheitert ein Ausdruck in einer Szene, die von eins bis fünf läuft | Fehler offen ab 02:13, festgehaltener Tick auf der Platte. Eine Regel "offen länger als fünf Minuten" schickt eine Nachricht. Ab fünf Uhr ruht die Meldung; am Morgen steht da: "ruhend seit 05:00, 2 h 47 min offen". Ohne Regel hätte der Preflight gewarnt | hält; die Regel rechnet mit der Dauer, weil die Meldung ein Zustand ist |
| `14`, `:show` | angenommen, die Kamera wird mit `record` aufgezeichnet, und die Platte läuft voll | Warnung "reicht noch zehn Minuten"; dann enden die Messungen und die Aufzeichnung der Kamera, je mit einer Warnung. Das Journal schreibt in seinen vorab angelegten Platz weiter | hält erst mit M6 |
| Show | ein Probelauf lehnt einen Swap ab | der Bericht des Swap geht an den, der eingereicht hat; am Pult kurz ein Hinweis | hält |

**Was das an Entschiedenem und an den Entwürfen ändert (ausdrücklich).**
- Entwurf NE6: ersetzt durch Punkt 2.
- Entwurf NE7: bleibt in der Sache (drei Orte), mit den Punkten 4 bis 9 ausgeführt; "Meldungen" und "Telemetrie" heißen hier Meldungen und Messungen.
- 5.2b ("ob und wie ein gefangener Fehler gemeldet wird"): als Warnung (Punkt 3). 8.1 ("je Ursache einmal"): Ursache ist die aus Punkt 2.
- 6.1 ("nur wegen Neuem"): "neu" ist eine Ursache, die es unter der alten Fassung nicht gab (Punkt 2). 6.2 ("hält an"; "das Pult meldet es"): die Dauer der offenen Meldung; die kurze Anzeige aus Punkt 4. 6.1 bis 6.6 ("wird gemeldet"): Stufe nach Punkt 3, Ort nach Punkt 4.
- v0.2 Kap. 8 ("Wiederholte Fehler sind eine Diagnose mit Zähler"; "Diagnosen erscheinen in Presence"): bleibt, mit dem Wort Meldung für die Laufzeit. "In `:develop` und `:rehearsal` zählt er mit": gezählt wird in jedem Modus (schon 6.5).
- v0.2 `defhealth` und Leitprinzip 7: bleiben; dazu die Warnung im Preflight für `:installation`.
- Blueprint v4 §4 (Diagnose mit Code und Fix): bleibt für den Text; Meldungen der Laufzeit bekommen dieselbe Gestalt ohne Fix, mit Zustand, Zähler und Dauer. §16 ("Bericht nach der Probe"): ist der Bericht der Sitzung.
- N23: "Bericht" gilt für jeden Vorgang, auch für Probelauf, Trockenlauf und Sitzung.
- Korpus `19`: die Schleife, die Fehler ans Pult schickt, entfällt.

**Grenzen.**
- Eine Meldung je Ursache fasst Instanzen und Elemente zusammen; wer die einzelnen sehen will, braucht den festgehaltenen Tick.
- Zwei Dinge mit derselben tieferen Ursache außerhalb (ein Netz fällt aus, drei Geräte melden sich ab) bleiben drei Meldungen.
- Eine ruhende Meldung sagt nicht, ob der Fehler behoben ist. Das zeigt erst der nächste Eintritt oder ein Trockenlauf.
- Das Programm erfährt von einem Fehler einen Tick später; im selben Tick kann es nur `try`.
- Jedes `try`, das fängt, ist eine Warnung. Wer mit Fehlschlägen rechnet, nimmt `Option` oder `Result` (6.2), sonst wird die Liste laut.
- Ohne `defhealth`-Regel erfährt in einer Installation niemand etwas, der nicht nachsieht.
- Ist auch der vorab angelegte Platz aus, endet das Nachrechnen am letzten geschriebenen Snapshot.

**Vorgaben an andere Gruppen.**
- NG: die Ports von `system` (Events für Öffnen, Ruhen und Schließen, offene Meldungen als Wert, Zähler), ihre Typen und welche Stufen `(port system errors)` trägt; `emit` als `send` an `system`. NK: was das Pult zeigt und wie man quittiert, auch ob ein gefangener Fehler und die Meldung aus seinem Ersatz als eine Zeile erscheinen; `defhealth`-Regeln über Meldungen, ihre Dauer und Zähler; Notizen der Probe. NL: Zahlen der Venue (Haltezeit, Aufbewahren, Raten, Platz); Meldungen im Cluster; wer sie aus der Ferne sieht. NM: `Test` kann Meldungen erwarten; ob ein `try` seine Warnung unterdrücken kann.
- Blueprint: Meldungen als Zustand mit Code, als Text und als JSON; ihre Zuordnung über Swaps; der vorab angelegte Platz für Journal und Snapshot und die Reihenfolge beim vollen Datenträger; der Bericht der Sitzung; Messungen über tracing, getrennt vom Journal; Skill `reporting` nimmt Meldung, festgehaltenen Tick und Ausschnitt des Journals.
- Korpus: `19` nachziehen (die Schleife ans Pult entfällt; dazu aus 5.2b Folge 6 der Film mit `:else` am Lesen und die Kamera ohne `freeze-last`); `21` mit dem Zeitlimit als `Option`.

**Offen dazu.** Zahlen (Haltezeit, Obergrenze der Ursachen, Raten für `emit`, Aufbewahren, vorab angelegter Platz, Warnstufen); sie gehen an die Venue und den Blueprint. Die drei Punkte, an denen es auf Johannes ankam, sind mit der Entscheidung oben so entschieden, wie sie vorgeschlagen waren. Wörter, vorläufig: Meldung, Diagnose, Stufe, Fehler, Warnung, Hinweis, Folge, offen, ruhend, geschlossen, Haltezeit, Messung, rollend; zu "Stufe", "Fehler", "Folge" und "offen" siehe c.

## 10 Abschluss von NE (03.12.2026)

NE ist in fünf Schritten durchgegangen und entschieden. Dieser Abschnitt fasst zusammen und ändert nichts; es gilt der Wortlaut der Abschnitte 5.2b bis 9. Abschnitt 4 (Entwurf NE6 bis NE9) und der Anhang sind kein geltender Text.

**Die fünf Schritte.**

| Schritt | Abschnitt | Entschieden | Kern |
| --- | --- | --- | --- |
| 1 Grundlage | 5.2b | 02.12. | Scheitert ein Ausdruck, setzt nur aus, was seinen Wert braucht. `catch` ist die siebzehnte Kernform, `try` eine Umschreibung. Vier Arten: Daten als Werte, Status einer Quelle, Fehler, Warnung zur Laufzeit mit festgelegtem Ergebnis. In einem GPU-Körper scheitert nichts. Eine Zelle behält ihren Wert, bis der neue feststeht (X3) |
| 2 Wiederholung und Ausfall | 6.1 bis 6.6 | 02.12. | Ein Swap geht nur wegen Neuem zurück, und nur, wenn er berührt, was scheitert. Gesten sind Zwischenstände mit Löchern und Baustellen. Hält ein Fehler an, greift die Leiter. `:fallback` ist eine Kette für jede Ursache. Defekte; NaN und Unendlich bleiben im Tick; Überlast und Hänger |
| 3 Live ansehen | 7 | 02.12. | Hinsehen ändert nichts. Zustand läuft mit seinem Kontext. Debug-Ausgang nur in `:develop` und `:rehearsal`; in `:show` und `:installation` liest Hinsehen nur. Ausleiten ist Programm |
| 4 Festhalten, Wiederholen, Proben | 8.1, 8.2 | 03.12. | Noch einmal gleich. Der festgehaltene Tick mit CPU-Teil und GPU-Teil. Gerechnet wird im Fork oder in einer Sitzung ohne Echtzeit. Aufzeichnung im Journal, Trockenlauf, Abdeckung, Kosten je Abschnitt. CPU-Probelauf in Phase 3 (N24 Punkt 7) |
| 5 Meldungen, Zähler, Aufbewahren | 9 | 03.12. | Eine Meldung ist ein Zustand je Ursache. Drei Stufen. Das Pult zeigt, was offen ist; nach außen meldet nur `defhealth`. Nichts verschwindet still; bei vollem Datenträger läuft die Show weiter |

**Was sich an N1 geändert hat.** Zwei Invarianten sind dazugekommen, beide als Test: 9 "Hinsehen ändert nichts" (Abschnitt 7) und 10 "Noch einmal gleich" (8.1). Invariante 4 gilt für alles, was neben dem laufenden Programm rechnet: Fork, Probelauf, Wiederholung, Versuch zum Entsperren, Trockenlauf. Zu den Invarianten 5 bis 7 steht eine Präzisierung aus 6.1a in `nd-abschluss.md` (Nachtrag zu Schritt 2, erster Teil, Punkt 12). Der Grundsatz dahinter (5.2a, 6.6): Modus und Zeit ändern nie, was ein Tick rechnet. Sie ändern, welche Ticks laufen, was der Host darum herum tut und wo etwas erscheint.

**Die Befunde der Gruppe.**

| Befund | Antwort | Wo |
| --- | --- | --- |
| N19.1, zwei Arten Fehler | vier Arten, mit der Grenze: Daten sind Werte, eine Quelle hat einen Status, das Programm scheitert, eine Grenze ergibt ein festgelegtes Ergebnis | 5.2b, Folge 1 |
| N19.2, fehlende Datei | `check` nennt sie vor dem Start; zur Laufzeit liefert die Quelle einen Wert und ihren Status, der Ersatz steht mit `:else` am Lesen | 5.2b, Folgen 1 und 6; 6.1b |
| N19.3, N40.4, Status eines Geräts | Der Status steht als Wert neben dem Wert; eine Quelle hält ihren letzten gültigen Wert, `freeze-last` entfällt. Welche Angaben der Status trägt (`ok?`, `ready?`, Alter) und wie sie heißen, sagt NG | 5.2b, Folgen 1 und 6; 6.2 |
| N19.5, ein `Err` geht still verloren | folgt aus dem Entschiedenen, siehe unten | 5.2b; 9 Punkt 6 |
| N19.6, N31.8, Zugriff außerhalb | `at` und `get` liefern `Option`; `at` mit Randregel; scheitern nur mit `!` | 6.2 |
| N19.7, was fließt nach einem Fehler | Es setzt nur aus, was den Wert braucht; der Tick ist keine Transaktion | 5.2b |
| N19.8, Fehler müssen ankommen | `(port system errors)`, frühestens einen Tick später; am Pult steht ohne Zutun des Programms, was offen ist | 9, Punkte 4 und 5 |
| N21.4, Zeitlimit | ein Wert (`Option`); die Form des Wartens an NI | 5.2b, Folge 4 |
| N37.3, noch nicht geladen | "wird vorbereitet": Platzhalter und Status, kein Fehler und kein Warten | 6.1b G2 |
| X3, In-place | erledigt | 5.2b, Folge 5 |

**N19.5 hatte keine eigene Antwort.** In `19` behält `((Err _) last)` den alten Wert, und niemand erfährt, dass die Daten kaputt sind. Aus dem Entschiedenen folgt: Ein `Result` ist ein Wert (5.2b); was das Programm damit tut, ist seine Sache, und die Runtime meldet nichts. Sichtbar macht es das Programm: mit `(emit (Warn …))` im Zweig, zusammengefasst nach 9 Punkt 6, oder mit einer `defhealth`-Regel auf das Alter des Werts (NK). Die Abdeckung zeigt, dass der Zweig lief (8.2). Weitergereicht an NM, zusammen mit den Operatoren zu `Result` und `Option`: ob die Runtime je Ausdruck zählt, wie oft er `Err` lieferte (Vorschlag: ja, als Zähler nach 9 Punkt 7 und im Bericht der Sitzung, nie als Meldung), und ob `check` einen Hinweis gibt, wenn ein Muster den Fehlerwert mit `_` fallen lässt.

**Wie die Schritte zusammenhängen.**
1. Eine Ursache (9 Punkt 2) ist überall dieselbe: für die Meldung, für das Festhalten (8.1 Punkt 4), für "neu" beim Rückfall (6.1) und für die Dauer, mit der die Leiter rechnet (6.2).
2. "Ungefangen" heißt überall: Eine Zelle, eine Wirkung, ein Ausgang oder ein Port bleibt ohne Wert. Das ist die Stufe Fehler, der Grund (a) für den Rückfall, ein Anlass zum Festhalten und der Anfang der Leiter.
3. Die Stufe einer Meldung bestimmt, wo sie erscheint. Ob etwas einen Swap zurücknimmt, festgehalten wird oder neu beginnt, steht in 6.1, 8.1 und 6.2 und hängt am Ereignis, nicht an der Stufe.
4. Was an einem Blick, in einem Fork, einem Probelauf oder einem Trockenlauf scheitert, gehört diesem Lauf: keine Meldung der Show, kein Rückfall, keine Leiter (7, 8.2, 9). Die einzige Wirkung auf die Show: Ein Probelauf lehnt seinen Swap ab.
5. Was der Host von selbst tut, steht als Eintrag im Journal und ist ein Hinweis. Im Replay stehen diese Einträge wie die eines Menschen (6.2); ein Trockenlauf entscheidet neu, nach dem Modus, den man prüft (8.2).

**Was sich zwischen den Modi ändert (Übersicht; es gilt der Wortlaut der Abschnitte).**

| Was | `:develop` | `:rehearsal` | `:show` | `:installation` | Wo |
| --- | --- | --- | --- | --- | --- |
| neuer ungefangener Fehler in der Bewährungszeit | bleibt stehen; Rückfall nur auf Wunsch, am Swap einstellbar | Rückfall | Rückfall | Rückfall | 6.1 |
| Absturz, Verlust des GPU-Geräts, Hänger in der Bewährungszeit | zuerst wird der Verursacher gesperrt; Rückfall erst, wenn sich keiner benennen lässt oder der Host keine Eingriffe mehr annimmt | Rückfall | Rückfall | Rückfall | 6.1, 6.1b, 6.6 |
| ein Ausgang, eine Wirkung oder ein Port hängt an einer Baustelle | wartet | abgelehnt | abgelehnt | abgelehnt | 6.1a |
| ein Swap fragt vorher | nie | nach N20 | nach N20 | nach N20 | 6.1a |
| Frist für Gesten, Schonfrist für Geräte | ja | nein | nein | nein | 6.1b |
| ein Fehler hält an | nichts von selbst, alles angeboten | von selbst nur, was nur in Bild oder Klang wirkt; abschaltbar | wie Probe | von selbst, bis zum Neustart des Hosts; Stand von T von selbst; benachrichtigt wird über `defhealth` | 6.2 |
| Ausgang ohne neuen Wert | hält immer | hält ohne Ende; mit `:fallback` die Kette | wie Probe | hält 30 Sekunden, dann Schwarz; mit `:fallback` die Kette | 6.3 |
| Hinsehen | Debug-Ausgang bei Bedarf | Debug-Ausgang bei Bedarf | liest nur | liest nur | 7 |
| von selbst festhalten | CPU-Teil, GPU-Teil nach Budget; Ring der letzten | CPU-Teil, GPU-Teil nach Budget | CPU-Teil, abschaltbar; GPU-Teil bis zu einer Größe aus der Venue | wie Show | 8.1 |
| Mitschrift; Bedingung eines Werkzeugs | ja | ja | nein | nein | 8.1 |
| wiederholen, durchgehen, Fork zum Debuggen | ja | ja | nicht auf dem Rechner der Show | nicht auf dem Rechner der Show | 8.1 |
| die laufende Sitzung anhalten | ja | nein | nein | nein | 8.1 |
| Probelauf vor dem Umschalten | aus | an, je Swap auslassbar | an, je Swap auslassbar | an, je Swap auslassbar | 8.2 |
| Trockenlauf | ja | ja | nicht auf dem Rechner der Show | nicht auf dem Rechner der Show | 8.2 |
| Pult | alles | Liste des Offenen; kurz gezeigt: Eingriffe der Runtime und `(emit (Warn …))`; sonst Zahlen | wie Probe | wie Show, falls jemand hinsieht | 9 |
| Nachricht nach außen | nie | nur `defhealth` | nur `defhealth` | nur `defhealth`; der Preflight warnt, wenn keine Regel da ist | 9 |
| Sitzung aufbewahren | rollend | bis jemand sie löscht | bis jemand sie löscht | rollend | 9 |

In jedem Modus gleich: was aussetzt (5.2b); sperren nach einem Defekt und nach einem Hänger außerhalb der Bewährungszeit (6.4, 6.6); NaN und Unendlich (6.5); die Aufzeichnung im Journal, die Abdeckung und die Zähler (8.2, 9); Ursache, Stufe und Zustand einer Meldung (9).

**Was aus dem Entwurf in Abschnitt 4 geworden ist.** NE6: ersetzt durch 9 Punkt 2. NE7: gilt in der Sache, ausgeführt in 9, Punkte 4 bis 9. NE8 Punkt 1: entschieden als Abschnitt 7. NE8 Punkte 2 bis 4 und NE9: gelten mit den Änderungen aus 8.1 (dort Punkt 8 und der Abgleich "Vollständigkeit"). NE8 Punkt 5: unverändert. NE9 Punkt 12 (Phasen): abgelöst durch den Vorschlag in 8.2 Punkt 8; entschieden wird mit Blueprint v5, fest steht nur der CPU-Probelauf in Phase 3.

**Weitergereicht.** An die Gruppen: `kern.md` 10.3 sammelt je Gruppe, was aus NE kommt (NF, NG, NI, NJ, NK, NL, NM, Einzeln). An den Blueprint: die Vorgaben in 6.1a, 6.1b, 6.4, 6.5, 6.6, 7, 8.1, 8.2 (Punkt 8: Phasen) und 9. An den Korpus: `kern.md` 10.4.

**Für die Schlussprüfung.**
- Wörter, vorläufig, nach Schritt. 6.1: Loch, Baustelle, Zwischenstand, Entwurf, Geste, Schonfrist, beiseitelegen, "wird vorbereitet", sperren. 6.2: Einheit, Leiter, "steckt fest", "hält an". 6.4: Defekt, unbrauchbar, Verdacht, Spur, berührt. 6.5: endlich, "nimmt einen Wert nicht an". 6.6: Überlast, Hänger, harte Grenze, übliche Zeit, "einen Tick streichen", Größengrenze. 7: Blick, anheften, liegt vor, ausleiten, stehende Anzeige, Debug-Ausgang. 8.1: festhalten, festgehaltener Tick, CPU-Teil, GPU-Teil, wiederholen, Mitschrift, Reserve, Gang, "Tick weiter", anhalten. 8.2: Trockenlauf, Aufzeichnung, Drehbuch, leicht und schwer, Grenzwert, Abdeckung, Vermerk. 9: Meldung, Diagnose, Stufe, Fehler, Warnung, Hinweis, Folge, offen, ruhend, geschlossen, Haltezeit, Messung, rollend.
- Wörter mit mehr als einer Bedeutung (9, Berichtigung c): "Stufe" (Leiter, Überlast, Trockenlauf, Meldung; dazu Warnstufe und Ausgangsstufe); "Fehler" (woran ein Ausdruck scheitert; die oberste Stufe); "Folge" (K4: Folge von Ausdrücken; 9: was wegen einer Ursache ohne Wert bleibt); "offen" (Meldung; Gerät; Frage). Dazu "Warnung zur Laufzeit" (5.2b, die vierte Art) als Teil der Stufe Warnung; "anhalten" (8.1, die Sitzung) neben "hält an" (6.2, ein Fehler); "Operator" nur für den Operator der Sprache, nie für den Menschen am Pult.
- Zahlen, alle an Venue oder Blueprint: Bewährungszeit, Frist für Gesten, Wartezeiten und Grenzen der Leiter, Zeit bis Schwarz, harte Grenze und Größengrenze, Dauer der Mitschrift, Zahl und Größe festgehaltener Ticks, Ticks eines Probelaufs, Obergrenze je Eintrag der Aufzeichnung, Haltezeit, Obergrenze der Ursachen, Raten für `emit`, Aufbewahren, vorab angelegter Platz.
- Arbeitskennungen (P, F, G, R, L, Z, D, T, V, M und a bis e) stehen nicht in Spezifikation v0.3.

## Anhang: verworfene Fassungen

Damit nichts still verschwindet. Die erste Fassung von 6.2 vom 02.12.2026, von Johannes nicht angenommen; ersetzt durch die zweite Fassung in Abschnitt 6.2.

### A1 6.2 in der ersten Fassung

**Frage.** Was tut die Runtime, wenn ein ungefangener Fehler in laufendem Code nicht weggeht: nach der Bewährungszeit, oder in `:develop`, wo 6.1 nichts zurücknimmt. Nach 5.2b hält dann alles, was den Wert braucht; ein Ausgang auf dem Weg steht.

**Ausgangslage.**
- 5.2a, Ort 3 (entschieden): an der Island "wenige Optionen mit Vorgabe pro Modus", als Beispiele "nur melden, Zustand zurücksetzen (nur fester und flüchtiger), Ersatz zeigen"; für uns "Probe laut, Show leise und selbstheilend". Die Einzelheiten hat 5.2a hierher verwiesen.
- N16: Von selbst ersetzt wird nur, was sich neu rechnen lässt (die exakte Welt, durch Replay) oder was nur Bild ist (flüchtiger Zustand). Fester und geschützter Zustand wird nie von selbst ersetzt.
- B1: Fest ist alles, was die Logik erreichen kann (CPU-Zellen; GPU-Zustand mit Weg in die Logik). Anlass von B1: In `32` kann ein neu beginnendes `rising` ein `Go` schicken; in `16` fällt der Automat `betrieb` still auf `(Aus)`.
- N17 Punkt 1, Frage an NE: Fällt eine Island nach einem Rückfall auch unter der alten Fassung aus, liegt ihr ganzer Stand von T bereit; ob er genommen wird, entscheidet NE.
- E6 und N23: "Zustand zurücksetzen" gibt es als Aktion für Zelle oder Region, im Editor und über MCP, in `:exact`-Islands als Befehl im Journal.
- v0.2: Leitprinzip 7 ("Mechanismen, keine Pflichten. Betriebliches (Fallback, Redundanz, Health, Panic) ist opt-in"); `defhealth` mit Watch-Regeln und Watchdog; für native Nodes "bei Wiederholung wird der Node-State zurückgesetzt" (das gehört zu 6.4).

**Vier Arten, und wem Zurücksetzen hilft.** Der Compiler kennt, wovon ein Ursprung abhängt: Eingänge (Ports, Geräte, Zeit, Controls) und Zellen (über `prev`). Die Schrittfunktion ist rein: Ändert sich davon nichts, scheitert der Ursprung wieder.

| Art | Beispiel | Woran die Runtime sie erkennt | Hilft Zurücksetzen |
| --- | --- | --- | --- |
| kommt und geht | `(at! palette (mod schritt 5))` bei vier Einträgen | scheitert nicht bei jeder Auswertung | nein; `(try … :hold …)` |
| hängt an einem Eingang | Control steht auf 0, Division; Sensor außerhalb des Bereichs | scheitert bei jeder Auswertung; der Ursprung hängt von einem Eingang oder der Zeit ab | nein; es löst sich, wenn der Eingang sich ändert |
| steckt fest | eine Zelle hält einen Index außerhalb der Liste, und ihr neuer Wert braucht den Zugriff, der scheitert | scheitert bei jeder Auswertung; der Ursprung hängt nur von Zellen ab, die sich ohne ihn nicht mehr ändern | ja, und nur das (oder neuer Code) |
| scheitert immer | ein Zweig mit einem Fehler wird mit Cue 7 zum ersten Mal aktiv | scheitert bei jeder Auswertung; der Ursprung hängt von nichts ab, das sich ändert | nein; anderer Code, anderer Cue, Ersatz am Ausgang (6.3) |

Zurücksetzen hilft also genau einer von vier Arten, und für diese lässt sich streng sagen, dass sie sich nie von selbst löst.

**Wurzelfrage: Darf die Runtime von selbst Zustand zurücksetzen?**

Dafür: Ein Ausgang, der in einer Installation wochenlang steht, ist der schlimmste sichtbare Fehler; ein Mensch am Pult täte nach zwei Sekunden dasselbe; Erlang macht es so (der Supervisor startet neu, mit einer Grenze für die Zahl der Versuche).

Dagegen:
1. Was ein Ursprung lesen kann, ist in aller Regel fester, exakter oder geschützter Zustand, nie bloß Bild: Fehler entstehen in der Logik, und B1 nennt alles fest, was die Logik erreicht. Flüchtiger Zustand (Texturen ohne Weg in die Logik) steht fast nie vor einem Fehler. Ein Zurücksetzen "nur für Flüchtiges" liefe leer.
2. Festen Zustand zurückzusetzen kann nach außen wirken: Ein Automat beginnt in seinem Startzustand und sendet, was dazu gehört. B1 Regel 4 nimmt die Kanten heraus (ein neu beginnendes `rising` feuert nicht), nicht die Pegel. Deshalb sagt N16: nie von selbst.
3. Ein Versuch lässt sich nicht sauber zurücknehmen: Der alte Wert bliebe als Stand liegen (N18), aber was der Neubeginn gesendet hat, ist geschehen (N19).
4. In `:develop` will man den Fehler mit seinem Zustand sehen.
5. Erlang kann es, weil dort ein Prozess seinen Zustand mit niemandem teilt und der Supervisor weiß, was er neu startet. Hier wüsste die Runtime nur, welche Zellen der Ursprung liest, nicht, welche davon der Autor für entbehrlich hält.

Empfehlung: nein, in keinem Modus. Wer es will, sagt es an: im Programm oder im Betrieb. Das weicht von 5.2a ab, soweit dort eine Vorgabe pro Modus für das Zurücksetzen gemeint war (ausdrücklich, siehe unten).

**Vorschlag.**
1. Von selbst setzt die Runtime nie Zustand zurück, in keinem Modus. Ohne Zutun gilt: melden und halten (5.2b).
2. Die Runtime stellt fest, ob ein Fehler anhält (der Ursprung scheitert seit einer Dauer bei jeder Auswertung; Vorgabe eine Sekunde, Einstellung der Werkzeuge), und welcher Art er ist. Die Meldung nennt, wovon der Ursprung abhängt (Eingänge und Zellen mit ihrer Klasse), seit wann und wie oft, und was seinetwegen wartet (5.2b Regel 9). Bei "steckt fest" sagt sie es so: Das löst sich nicht von selbst.
3. "Zustand zurücksetzen" (E6) wird am Fehler angeboten, mit einem Umfang: die Zellen, von denen der Ursprung abhängt, in einem Element eines `for-each` nur dessen Zellen; wahlweise die Region oder die Island. Das Werkzeug zeigt vorher, was neu beginnt, und warnt, wenn eine der Zellen Events faltet oder eine Wirkung nach außen steuert (der Compiler leitet es ab, wie in N16 für das Zurückholen eines Stands). Der alte Wert bleibt als Stand liegen (N18, Grund "von Hand ersetzt") und lässt sich zurückholen. Die Aktion steht im Journal. Wer sie auslösen darf, folgt N20: festen Zustand ein Mensch oder ein Agent mit Recht, exakten und geschützten ein Mensch.
4. Nach einem Rückfall (6.1): Hält der Fehler auch unter der bewährten Fassung an, bietet das Werkzeug als Erstes den ganzen Stand von T der Island an. Von selbst wird er nicht genommen. Das beantwortet die Frage aus N17 Punkt 1.
5. Ansagen im Programm. Wer will, dass etwas bei anhaltendem Fehler neu beginnt, schreibt es um die Region, die neu beginnen darf: mit `catch`, `prev` und `reset-when` geht es schon (Skizze unten); eine Kurzform dafür ist eine Umschreibung und geht an NM. Im Graph ist es eine Region wie die Try-Region. Dazu gehören eine Wartezeit und eine Grenze für die Zahl der Versuche; danach hält sie und meldet, dass sie aufgibt. Das ist Programmtext, gilt in jedem Modus gleich und ist im Replay dasselbe.
6. Ansagen im Betrieb (an NK und NL). "Zurücksetzen" ist eine Aktion wie GO: bindbar an eine Taste, auslösbar aus einer Regel von `defhealth`. Dafür ist der Zustand "hält an seit, Art" pro Island von außen lesbar. Eine Installation, die ohne Menschen läuft, bekommt ihre Selbstheilung so: als Regel, die jemand geschrieben hat.
7. `check`, als Hinweis: im Preflight für `:installation` und `:show` die Islands, in denen eine ungefangene Stelle auf dem Weg zu einem Ausgang liegt und von Zustand abhängt, ohne dass 5 oder 6 etwas vorsehen ("hielte bei einem Fehler an, bis jemand eingreift").
8. Zwischen den Modi ändert sich am Zustand nichts. Was sich ändert, steht woanders: der Rückfall (6.1), der Ersatz am Ausgang (6.3), wie laut gemeldet wird (Schritt 5).

**Skizze zu Punkt 5** (nur um zu zeigen, dass der Kern reicht; ob `raise` einen Fehlerwert weiterreichen darf, ist eine Frage an NM):

```lisp
;; k beginnt neu, wenn es zwei Sekunden lang keinen Wert hatte
(let [r   (catch (reset-when (prev neu false) k))
      aus (match r
            ((Ok _)  0.0)
            ((Err _) (if (prev neu false) 0.0 (+ (prev aus 0.0) tick-dt))))
      neu (> aus 2.0)]
  (match r ((Ok v) v) ((Err f) (raise f))))
```

**Durchgespielt.**
- `:develop`, eine Simulation auf der CPU läuft aus ihrer Liste und steckt fest: Die Meldung sagt "steckt fest, hängt an der Zelle `teilchen` (fest)". Die Werte sind zu sehen. Ein Klick setzt `teilchen` zurück; sonst nichts.
- `:show`, dasselbe: Die Ebene steht. Am Pult liegt "Zurücksetzen" auf einer Taste, oder der Ausgang zeigt nach seiner Kette `:fallback` etwas anderes (6.3). Hat der Autor die Region markiert, beginnt sie nach zwei Sekunden von selbst neu.
- Installation ohne Menschen: Ohne Ansage steht das Bild, bis jemand kommt; `check` hat das vorher gesagt. Mit einer Regel in `defhealth` oder einer markierten Region heilt sie sich.
- `(at! palette (mod schritt 5))`: "kommt und geht, jedes fünfte Mal". Nichts zu tun, außer `try`.
- Control auf 0, Division: "hängt an Control `tempo`". Löst sich mit dem Regler.
- Cue 7 macht einen Zweig mit einem Fehler aktiv: "scheitert immer, seit Eintritt in `(Sturm)`". Zurücksetzen wird nicht angeboten, weil es nichts gäbe, was neu beginnen könnte. Nächster Cue oder Ausgangsstufe. Vorgabe an die Werkzeuge: Vor einem Auftritt lässt sich zeigen, welche Zweige noch nie gelaufen sind (N17 Punkt 3: bewährt heißt nicht, dass jeder Zweig gelaufen ist).
- Ein Element von 500 steckt fest: Die Meldung fasst zusammen ("3 von 500"); zurückgesetzt wird das Element. Dazu die Kurzform "gescheitertes Element überspringen" (5.2b, an NM).
- `:exact`-Island, ein `fold` scheitert an einem Event: Der Tick hat für diese Zelle keinen Wert, im nächsten Tick sind die Events andere; das ist "hängt an einem Eingang". Steckt die exakte Welt wirklich fest, entscheidet ein Mensch: zurücksetzen (Befehl im Journal) oder Swap zurücknehmen.
- Automat `betrieb` in `16` steckt fest: Das Werkzeug warnt vor dem Zurücksetzen, dass er über `saal-level` das Saallicht steuert; sein Startzustand ist `(Aus)`. Genau diesen Fall dürfte eine Runtime nicht von selbst entscheiden.
- Agent über MCP in `:develop`: liest Art und Umfang als Daten, darf festen Zustand zurücksetzen (N20), exakten und geschützten nicht.

**Was das an Entschiedenem ändert (ausdrücklich).**
- 5.2a, Ort 3: Für das Zurücksetzen gibt es keine Vorgabe pro Modus. Die "wenigen Optionen an der Island" sind: nichts (Vorgabe überall), eine Region, die neu beginnen darf (Programmtext), eine Regel im Betrieb. Die Vorgabe pro Modus bleibt für den Rückfall (6.1) und kommt für den Ersatz am Ausgang (6.3) und die Lautstärke der Meldungen (Schritt 5). "Show leise und selbstheilend" heißt damit: `try` an der Stelle, Rückfall, Ersatz am Ausgang, und Neubeginn dort, wo ihn jemand angesagt hat.
- N17 Punkt 1: Der Stand von T wird angeboten, nicht genommen.
- Unverändert: N16, N18, N20, B1, E6. v0.2 zu nativen Nodes: 6.4.

**Offen dazu.** Das Wort für die Kurzform und für die Aktion im Betrieb; die Dauer, ab der ein Fehler "anhält"; ob "hält an" auch im Programm lesbar sein soll (bisher nicht nötig, weil `catch` es hergibt).
