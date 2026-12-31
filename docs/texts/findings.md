---
type: page
title: "Fehler und Hinweise in ganzen Sätzen"
---
# Fehler und Hinweise in ganzen Sätzen

So erklärt Fugator, was der Prüfer meldet ([[ADR-0191]]). Unter jedem Code steht zuerst, was los ist, und im Absatz darunter, was man tun kann. Beide lassen sich hier frei ändern; das Fenster nimmt sie beim nächsten Bau, und eine Kopie dieser Datei im Ordner `texte` neben dem Programm gilt beim nächsten Start. Es sind Erklärungen: Was gilt, sagen die Regeln, und wo eine Erklärung ihnen widerspricht, gelten die Regeln.

Ein Code, der hier fehlt, erscheint im Fenster ohne Satz. Zwischen den Überschriften steht nur einfacher Text, mit `Code` in Backticks, ohne Verweise und ohne Listen.

## Wo Fugator anhält

### unknown-name

Diesen Namen kennt Fugator nicht.

Oft ist es ein Tippfehler. Ein eigener Name muss im selben `let` oder weiter außen stehen.

### loss

Die neue Fassung hat keinen Platz mehr für etwas, das sich das laufende Programm merkt.

Nimm sie trotzdem, dann beginnt dieser Teil von vorn. Oder gib dem Namen, der sich geändert hat, seinen alten zurück.

## Lesen und Schreibweise

### E-READ-01

Hier lässt sich der Text nicht lesen.

Meist fehlt eine Klammer oder ein Anführungszeichen, oder eine Klammer schließt eine andere Art, etwa `(` mit `]`. In einem Text steht ein Backslash nur vor `"`, `\`, `n`, `r` und `t`.

### E-BLATT-01

Das beginnt wie eine Zahl, ist aber keine.

Schreib Zahlen mit Punkt und gewöhnlichem Minus, etwa `-0.5`. Ein Name darf nicht mit einer Ziffer beginnen.

### E-FORM-02

Dieses `if` hat nicht genau zwei Zweige.

Schreib beide hin: `(if bedingung dann sonst)`. Soll nur manchmal etwas geschehen, nimm `when`.

### E-FORM-03

Das ist nicht so geschrieben, wie es diese Form verlangt.

Oft fehlt ein Teil, oder eine Angabe mit Doppelpunkt ist unbekannt, steht zweimal oder hat keinen passenden Wert. Für viele Knoten zeigt die Knotenliste ein Beispiel.

### E-FORM-04

Das darf nur ganz außen im Programm stehen.

Zieh es aus den Klammern heraus. Das gilt für `defop`, `defrecord`, `defenum`, `defisland`, `use` und ihre Verwandten.

## Namen

### E-NAME-01

Dieser Name kommt hier erst später.

Verschiebe seine Zeile nach oben. Soll es sein Wert vom letzten Tick sein, schreib `(prev name startwert)`.

### E-NAME-02

Diesen Namen gibt es schon.

Gib einem der beiden einen anderen Namen. Auch Typen wie `Int` und `Pool` sind vergeben.

### E-NAME-03

Es ist nicht klar, welchen Namen dieses `prev` meint: Einer steht weiter außen, einer weiter unten.

Gib einem der beiden einen anderen Namen.

### E-NAME-04

So darf das nicht heißen.

Operatoren beginnen mit einem kleinen Buchstaben, Records, Enums und ihre Fälle mit einem großen. Wörter wie `let`, `if` und `prev` sind vergeben.

### E-NAME-05

`main`, `show` und `system` sind schon vergeben.

Wähle für diese Island oder dieses Gerät einen anderen Namen.

### E-NAME-06

Zwei Module bringen diesen Namen mit, und es ist nicht klar, welcher gemeint ist.

Gib einem Modul mit `:as` einen Vorsatz und schreib den Namen dann mit ihm, etwa `farbe/mischen`.

### E-NAME-07

Diesen Namen gibt es, aber dieses Modul sieht ihn nicht.

Hol das andere Modul mit `use` herein. Ein Vorsatz wie in `farbe/mischen` braucht `:as farbe`. Vielleicht hält das andere Modul den Namen auch mit `:private` für sich.

## Kreise und Rekursion

### E-KAUSAL-01

Hier braucht ein Wert sich selbst, um berechnet zu werden.

Setz an einer Stelle des Kreises ein `prev` ein: Dann nimmt er dort den Wert vom letzten Tick. Eine Funktion, die sich selbst aufruft, schreibst du als `defop` statt als `fn`.

### E-REKURSION-01

Ein Operator, der sich selbst aufruft, darf sich nichts merken und nichts senden.

Zieh das `prev` oder das `send` aus ihm heraus.

## Aufrufe

### E-AUFRUF-01

Die Angaben passen nicht zu diesem Aufruf.

Es fehlt eine, es ist eine zu viel, oder ein Wort mit Doppelpunkt gibt es hier nicht. Die Knotenliste zeigt, was hineingeht.

### E-AUFRUF-02

So wird dieser Wert nicht gebaut.

Er steht in Klammern: `(None)` statt `None`. Ein Fall eines Enums nimmt seine Werte der Reihe nach, wie `(Kreis 0.5)`, ein Record mit den Namen seiner Felder, wie `(Punkt :x 1.0 :y 2.0)`.

## Typen

### E-TYP-01

Aus dem Text geht nicht hervor, was für ein Wert das ist.

Benutze den Wert an einer Stelle, die es festlegt. Einer leeren Liste gibst du ein Element, einem Parameter seinen Typ.

### E-TYP-02

Das taugt nicht als Schlüssel.

Hinter `:key` und in einer Map steht eine ganze Zahl, ein Text, eine `Id` oder ein Enum.

### E-TYP-03

Diesen Typ gibt es nicht.

Achte auf die Schreibweise: Typen beginnen groß, wie `Float`, `Int`, `Vec2`. Vielleicht fehlt auch das `defrecord` dazu.

### E-TYP-04

Bei diesem Record fehlt ein Feld, oder eines gehört nicht dazu.

Schreib jedes Feld mit seinem Namen und einem Wert hin, auch eines mit `:else`.

### E-TYP-05

Was sich dieses `prev` merkt, passt nicht zu seinem Startwert.

Beide müssen vom selben Typ sein. Zu einem Wert wie `0.5` gehört der Startwert `0.0`, nicht `0`.

### E-TYP-06

Hier wird ein einzelner Wert gebraucht, es kommt aber eine ganze Liste an.

Rechne für jedes Element: `(for-each [x liste] …)`. Oder nimm eines heraus, etwa mit `at`.

### E-TYP-07

Hier wird eine Liste gebraucht, es kommt aber ein einzelner Wert an.

Setz eckige Klammern darum: `[x]`. Aus einer Map wird mit `(entries m)` eine Liste.

### E-TYP-08

Mit diesem Wert geschieht nichts.

Vor dem letzten Ausdruck steht nur, was etwas tut, etwa `send`. Gib dem Wert mit `let` einen Namen, oder nimm ihn heraus.

### E-TYP-09

Hier wird ein anderer Typ gebraucht, als ankommt.

Für eine Kommazahl schreib `1.0` statt `1` oder `(float n)`, für eine ganze Zahl `(int x)`, für einen Text `(str x)`. Hinter `if` steht zuerst etwas, das wahr oder falsch ist, und beide Zweige geben denselben Typ.

### E-TYP-10

Dieser Name wird an zwei Stellen verschieden gebraucht, etwa einmal als Kommazahl und einmal als ganze Zahl.

Leg eine Zahl fest, etwa mit `1.0`, und wandle sie an der anderen Stelle um, mit `int` oder `float`. Eine Funktion für zwei Arten von Werten schreibst du als `defop` statt als `fn`.

### E-TYP-11

Dieses Feld gibt es hier nicht.

Schau nach, welche Felder der Wert hat. Ein `Vec2` hat `x` und `y`, eine Farbe `r`, `g`, `b` und `a`.

### E-TYP-12

Mit diesem Typ geht das nicht.

Überblenden und glätten geht nur mit Kommazahlen: Schreib `1.0` statt `1`. Ein eigener Record braucht dafür `(derive Lerp Name)`, zum Vergleichen `(derive Eq Name)` und zum Sortieren `(derive Ord Name)`.

### E-TYP-13

Dieser Operator rechnet etwas, das nicht jeder Typ kann, und sagt das nicht dazu.

Wer `t` mischt, schreibt `:where [(Lerp t)]` dazu. Zum Vergleichen braucht es `Eq`, zum Ordnen `Ord`.

### E-TYP-14

Das ist für diesen Typ schon festgelegt.

Lass nur eine `instance` oder ein `derive` davon stehen. Zahlen und Enums können sich von selbst vergleichen.

### E-TYP-15

Dieser Typ enthält sich selbst und wäre damit unendlich groß.

Setz ihn in eine Liste, etwa `(kinder (List Zweig))`.

### E-TYP-16

Diese Instanz passt nicht zu ihrem Interface.

Schreib jede seiner Methoden genau einmal, mit gleich vielen Parametern. `Eq`, `Ord` und `Hash` gibt es nur über `derive`.

## Funktionen

### E-FUNKTION-01

Eine Funktion kann man hier nicht auswählen.

Nur `let` und `fn` geben eine Funktion weiter. Schreib die Entscheidung in die Funktion hinein: `(fn [x] (if a (sin x) (cos x)))`.

### E-FUNKTION-02

Hier darf keine Funktion stehen.

Man kann sie nicht merken, speichern oder als Ergebnis zeigen. Ruf sie auf und nimm ihren Wert.

### E-FUNKTION-03

Eine Funktion geht hier nicht.

Gib einen gewöhnlichen Wert hinein, oder ruf die Funktion schon hier auf, wie in `(f 1.0)`.

### E-FUNKTION-04

Zwei Funktionen kann man nicht vergleichen.

Vergleiche, was sie ergeben, oder merke dir mit einem Enum, welche gemeint ist.

## Muster

### E-MUSTER-01

Das ist kein Muster.

Hier steht ein Fall wie `(Kreis r)`, ein Name oder `_`. Eine Zahl vergleichst du mit `if` oder `cond`.

### E-MUSTER-02

Diesen Fall gibt es hier nicht, oder er hat andere Werte.

Schau in das `defenum`: Der Fall muss dort stehen, mit gleich vielen Werten.

### E-MUSTER-03

Ohne Klammern ist das ein neuer Name und passt auf alles.

Setz Klammern um den Fall: `(Malen)` statt `Malen`.

### E-MUSTER-04

Ein bloßer Name geht als Zweig von `xfade` nicht.

Schreib den Fall in Klammern, etwa `(Malen)`, oder `_` für alle übrigen.

## Zustand und Wirkung

### E-ZUSTAND-01

Mit einzelnen Ereignissen lässt sich nichts merken, denn jedes kommt nur einmal.

Merke dir außerhalb, was sie bewirken: zählen, die Zeit nehmen, oder den letzten Wert mit `hold-when` halten.

### E-ZUSTAND-02

Diesem `prev` fehlt der Startwert.

Schreib dahinter, was ganz am Anfang gilt: `(prev x 0.0)`.

### E-ZUSTAND-03

Dieser Startwert ist unendlich groß.

Schreib eine kleinere Zahl. Eine Kommazahl reicht bis etwa `3.4e38`.

### E-REIN-01

Diese Funktion darf sich nichts merken.

Zieh `prev`, `smooth` und alles, was über die Zeit weiterläuft, aus dem `fn` heraus. Für jedes Element einer Liste merkt sich ein `for-each` etwas.

### E-REIN-02

Diese Funktion darf nichts senden.

Lass sie nur rechnen, und sende das Ergebnis außerhalb.

### E-REIN-03

Eine Deklaration, etwa ein Clip einer Timeline, darf sich nichts merken und nichts senden.

Zieh `prev`, `smooth` und alles, was über die Zeit weiterläuft, heraus, und rechne damit dort, wo du die Spur mit `track` liest.

### E-REIN-05

Ein Startwert darf sich selbst nichts merken.

Nimm eine feste Zahl oder einen Namen, der schon berechnet ist.

### E-REIN-06

Dieser Operator ist mit `:pure` angekündigt, merkt sich aber etwas oder sendet.

Nimm `:pure` weg, oder merk es dir außerhalb und gib es als Parameter hinein. Lesen darf er.

### E-FREI-01

Hier darf nichts gelesen, gemerkt oder gesendet werden, was sich mit der Show ändert.

Das gilt für feste Werte wie hinter `:default` und für die Methoden einer `instance`. Rechne nur mit festen Zahlen und den eigenen Parametern, ohne `now`, `prev`, `control` oder `port`.

### E-TAKT-01

In diesem `every-when` gehen Ereignisse verloren, denn es läuft nicht in jedem Tick.

Sammle sie außerhalb mit `gather` und lies das Gesammelte innen.

### E-ZUFALL-01

So bekommt jeder Bildpunkt dieselbe Zufallszahl.

Gib `random` die Lage des Punkts mit, etwa `(random p.px)`.

## Listen und Schleifen

### E-SAMMLUNG-01

Was soll gelten, wenn die Liste leer ist?

Schreib es dazu: `(mean xs :else 0.0)`. Ebenso bei `min-of` und `max-of`.

### E-SAMMLUNG-03

Über einem Pool braucht `for-each` kein `:key`.

Nimm es weg: Jeder Platz im Pool behält von selbst, was er sich merkt.

### E-SAMMLUNG-04

Ein `for-each` geht nicht über zwei Pools zugleich.

Leg zusammen, was zusammengehört: ein Pool aus Records mit beiden Werten.

### E-SAMMLUNG-05

Ein Pool und Ereignisse stehen in `for-each` immer allein.

Nimm die zweite Sammlung heraus und lies sie im Körper.

### E-SAMMLUNG-06

Hier hilft `:key` nicht, denn diese Liste entsteht erst beim Rechnen.

Nimm `:key` weg, oder geh über eine gewöhnliche Liste.

### E-SAMMLUNG-07

Diese Zusammenfassung nimmt nur eine Liste, keine Funktion dazu.

Rechne zuerst mit `for-each` und fasse dann zusammen: `(sum (for-each [x xs] (* x x)))`.

### E-SAMMLUNG-08

An diese Folge lässt sich nichts anhängen.

Beginne mit einer gewöhnlichen Liste, etwa `[]`, und häng die Folge an sie an.

### E-SCHLEIFE-01

Diese Schleife könnte ewig laufen.

Sag mit `:max`, nach wie vielen Schritten spätestens Schluss ist, etwa `:max 100`.

### E-SCHLEIFE-02

Auf der Grafikkarte braucht jede Schleife eine feste Grenze.

Schreib die Zahl der Schritte direkt hin, oder gib mit `:max` eine Obergrenze.

## Bilder und Größen

### E-GROESSE-01

Diese beiden Bilder sind verschieden groß und lassen sich nicht verrechnen.

Gib beiden dieselbe Größe, oder lies das eine mit `sample` im anderen.

### E-GROESSE-02

Hier steht nicht fest, wie groß das Bild sein soll.

`(rel 1.0)` heißt so groß wie die Ausgabe, und diese Island hat keine. Gib ihr `:size`, oder schreib `(pixels 640 360)`.

### E-GROESSE-03

Hinter `:resize` steht `:nearest` oder `:reset`.

`:nearest` rechnet das gemerkte Bild auf die neue Größe um, `:reset` beginnt von vorn. An einem Wert ohne Bild hat es nichts zu tun.

### E-LIFT-01

Ein Bild oder eine Zahl, die erst auf der Grafikkarte entsteht, kann hier keine Bedingung sein.

Entscheide für jeden Bildpunkt mit `select`, oder hol eine Zahl mit `readback` zurück.

### E-LIFT-02

Was sich etwas merkt, geht nicht auf einem ganzen Bild oder für jeden Bildpunkt.

Merke dir das ganze Bild mit `prev`, etwa für Nachziehen: `(mix (prev bild start) neu 0.1)`.

## Grafikkarte

### E-GPU-01

Über einem Pool auf der Grafikkarte gibt es kein `:key`.

Nimm es weg. Jeder Platz im Pool behält von selbst, was er sich merkt.

### E-GPU-02

Diese Zahl entsteht erst auf der Grafikkarte, hier wird sie aber vorher gebraucht.

Nimm eine feste Zahl, oder hol sie mit `readback` zurück. Dann kommt sie etwas später an.

### E-GPU-03

Auf der Grafikkarte lässt sich nichts lesen, was aus einer Liste mit wechselnder Länge besteht, auch keine Kurve.

Rechne den Wert vorher aus und lies innen nur das Ergebnis.

### E-GPU-04

Auf der Grafikkarte lässt sich das hier nicht anlegen: keine Texte, keine Bilder und keine Listen wechselnder Länge.

Leg es außerhalb an und lies es innen.

### E-GPU-05

Was scheitern kann, geht auf der Grafikkarte nicht.

Rechne alles, was auf `!` endet, vorher aus, und ebenso `try`, `catch` und `raise`.

### E-GPU-06

Auf der Grafikkarte darf sich nichts selbst aufrufen.

Schreib es als Schleife, mit `iterate` und einer festen Zahl von Schritten.

### E-GPU-07

Dieser Operator läuft nicht auf der Grafikkarte.

Rechne außerhalb mit ihm, oder leg den Pool mit `:domain :cpu` auf den Prozessor.

### E-GPU-08

Eine `Id` kann nicht mit auf die Grafikkarte.

Leg den Pool mit `:domain :cpu` an, oder lass das Feld weg.

### E-GPU-09

Über einem Pool auf der Grafikkarte geht `fold` nicht.

Nimm eine fertige Zusammenfassung wie `sum`, `mean` oder `max-of`.

### E-GPU-10

Auf der Grafikkarte geht ein `for-each` nicht über zwei Pools zugleich.

Leg beides in einen Pool, als Record mit beiden Werten.

### E-GPU-12

Auf der Grafikkarte kann ein einzelnes Element nichts senden.

Zähle dort und hol die Zahl mit `readback` zurück. Oder leg den Pool mit `:domain :cpu` an.

### E-GPU-13

So geht `readback` nicht.

Es braucht einen Startwert, `(readback wert 0.0)`, und steht außerhalb von allem, was auf der Grafikkarte rechnet. Hinter `:delay` steht eine ganze Zahl ab 1.

### E-GPU-14

Ganze Zahlen, `Bool` und Enums lassen sich nicht weich abtasten.

Schreib `:filter :nearest` an das `sample`, oder nimm `texel`.

### E-GPU-15

Hier kann sich auf der Grafikkarte nicht jedes Element etwas merken.

Leg einen `pool` an: In ihm hat jedes Element einen festen Platz.

### E-GPU-17

Mit einer `Id` lässt sich auf der Grafikkarte nicht rechnen.

Nimm eine ganze Zahl, etwa die Nummer des Elements.

### E-GPU-18

Ein Volumen lässt sich nicht von der Grafikkarte zurückholen.

Fasse es vorher zusammen, etwa mit `mean`, und hol die Zahl zurück.

### E-GPU-19

Dieser Pool liegt auf der Grafikkarte, die Liste aber nicht.

Hol ihn mit `readback` zurück, bevor du ihn anhängst.

## Zeichnen und Schrift

### E-ZEICHNEN-01

Aus solchen Punkten lässt sich keine Kurve und kein Mesh bauen.

Nimm Punkte wie `(vec2 0.0 1.0)` oder `(vec3 0.0 1.0 0.0)`. Als Typ steht der Punkt dabei: `(Curve Vec2)`.

### E-ZEICHNEN-02

`:size` und `:into` gehen nicht zusammen.

`:size` beginnt ein neues Bild, `:into` zeichnet auf ein vorhandenes, das seine Größe schon hat.

### E-ZEICHNEN-03

Solche Werte lassen sich nicht mischen.

Schreib `:blend :replace` dazu: Dann gilt am Ende der zuletzt gezeichnete Wert.

### E-ZEICHNEN-04

Innerhalb der Rechnung für einen Bildpunkt lässt sich nicht zeichnen.

Zeichne vorher und lies das fertige Bild dort mit `sample`.

### E-ZEICHNEN-05

Hier fehlt, was gezeichnet werden soll.

Ein Strich braucht `curve`, `width` und `color`, ein Text `text`: als Feld des Elements oder als Angabe am Aufruf.

### E-ZEICHNEN-06

Eine Kurve im Raum lässt sich nicht zur Seite versetzen.

Nimm `:offset` weg, oder bau die Kurve aus `Vec2`.

### E-ZEICHNEN-07

Hier passt `:depth` nicht.

Dahinter steht `true` oder `false`, kein Name und keine Rechnung. Mit `:into` braucht das Bild ein Feld `depth`, in dem die Tiefe schon steht.

### E-ZEICHNEN-08

Was `:fragment` hier gibt, passt nicht in das Bild.

Gib eine Farbe zurück, eine Zahl oder einen Record aus solchen. Mit `:into` muss es zu dem Bild passen, auf das du zeichnest.

### E-ZEICHNEN-09

Zeichnen geht nur auf ein flaches Bild, nicht in ein Volumen.

Nimm eine Größe mit Breite und Höhe, etwa `(rel 1.0)`.

### E-ZEICHNEN-10

Diese Art zu mischen gibt es nicht.

Hinter `:blend` steht `:over`, `:add`, `:max` oder `:replace`.

### E-SCHRIFT-01

Dieses Wort gibt es an einem Text nicht.

Schau hinter `:align`, `:anchor` und `:digits` nach einem Tippfehler, etwa `:center`.

## Ports, Regler und Geräte

### E-PORT-01

Zwei Islands geben auf denselben Ausgang aus.

Lass nur eine ausgeben und mische vorher.

### E-PORT-02

Hier fehlt ein Startwert: Am Anfang ist noch nichts angekommen.

Schreib `:init` dazu, etwa `(port sensor wert :init 0.0)`. Ein Control braucht `:default`.

### E-PORT-03

Hier gibt es nichts zu lesen, das so heißt.

Prüfe den Namen des Geräts, der Island oder des Controls und den Namen des Ausgangs dahinter. Einen Trigger liest `fired?`.

### E-PORT-04

Dorthin lässt sich das nicht schicken.

Prüfe den Namen. Bild, Ton und Licht gehen mit `output` hinaus, Nachrichten mit `send`.

### E-QUELLE-01

Dieser Wert liegt nicht in seinem Bereich.

Bei `:range [von bis]` ist `von` kleiner als `bis`, und `:default` liegt dazwischen.

### E-QUELLE-02

So geht `:slew` nicht.

Es braucht ein `:range` am Control und eine Zeit über 0, etwa `:slew 0.3`.

### E-QUELLE-03

`fired?` liest einen Trigger und `control` ein Control, und hier steht etwas anderes.

Prüfe den Namen und ob oben ein `Trigger` oder ein `Control` damit steht.

### E-GERAET-01

Diese Angabe kennt das Gerät nicht.

Schau nach einem Tippfehler, oder ob sie zu einer anderen Art von Gerät gehört.

### E-GERAET-02

Eine Angabe an diesem Gerät hat einen Wert, der nicht geht.

Ein DMX-Kanal liegt zwischen 1 und 512 und gehört nur einer Lampe, ein Port im Netz zwischen 1 und 65535. Hinter `:protocol` steht `:sacn` oder `:art-net`.

### E-GERAET-03

Nach dem Zustand davon lässt sich nicht fragen.

`ready?` und `age` gehen nur bei etwas, das Werte liefert, etwa einer Kamera oder einer Datei, und `ok?` auch bei einem Gerät, das nur ausgibt.

### E-GERAET-04

Zwei Einträge benutzen dasselbe Gerät oder dieselbe Datei.

Leg sie zu einem zusammen, oder gib einem eine andere Adresse.

## Dateien und Speichern

### E-DATEI-01

Mit dieser Datei geht das so nicht.

Prüfe die Endung und den Typ dahinter: Daten kommen aus `.json` und `.csv`, eine Schrift aus `.ttf` oder `.otf`. In einer Zelle einer Tabelle steht nur ein einfacher Wert.

### E-DATEI-02

Der Pfad führt aus dem Ordner des Projekts hinaus.

Leg die Datei neben das Programm und schreib den Pfad von dort aus, etwa `"bilder/meer.jpg"`.

### E-DATEI-03

Hier gibt es keine Datei, die das liefert.

Ein Bild kommt aus `Image` oder `Video`, ein Ton aus `Sound`, eine Schrift aus `Font`. Prüfe, ob der Name dort steht.

### E-SPEICHER-01

Das lässt sich nicht speichern.

Speichere Zahlen, Texte, Listen oder Records. Bilder auf der Grafikkarte, Ton und Ereignisse gehen nicht.

### E-SPEICHER-02

So heißt kein `Stored` im Programm.

Schreib oben eines hin, etwa `(Stored stand :type Int :else 0)`, oder berichtige den Namen.

### E-SPEICHER-03

Zwei Islands speichern in dasselbe `Stored`.

Lass nur eine speichern und schick ihr die Werte der anderen.

## Module

### E-MODUL-01

Dieses Modul gibt es nicht.

Prüfe den Namen hinter `use` und ob seine Datei neben dem Programm liegt.

### E-MODUL-02

Diese Zeile mit `module` oder `use` ist nicht richtig geschrieben.

`(module name)` steht als Erstes in der Datei, klein geschrieben. `:only` und `:as` stehen an einem `use` mit genau einem Modul.

### E-MODUL-03

In einem Modul darf ganz außen nichts gerechnet werden.

Setz es in ein `defop`, oder schreib es in das Hauptprogramm.

## Abläufe, Zustände und Animationen

### E-ABLAUF-01

An dieser Stelle kann ein Ablauf nicht stehen oder nicht warten.

`wait`, `repeat` und `together` stehen als eigener Schritt in einem `sequence`, ein `wait` auch in einem `let` oder `if`, das selbst ein Schritt ist. Mitten in einer Rechnung geht es nicht.

### E-ABLAUF-02

Dieses `repeat` wartet nie und liefe damit endlos auf der Stelle.

Setz einen Schritt mit `wait` hinein.

### E-ABLAUF-03

Was soll gelten, wenn dieser Ablauf zu Ende ist?

Beende ihn mit `(stay wert)`, oder lass ihn mit `repeat` von vorn beginnen.

### E-AUTOMAT-01

Hier ist nicht klar, wessen Zeit `state-time` meint.

Schreib es hinter ein `:when` im `states`, oder gib den Namen an, den ein `let` dem `states` gibt.

### E-AUTOMAT-02

Auf der Grafikkarte gibt es kein `states`.

Rechne den Zustand außerhalb und gib ihn hinein.

### E-ANIMATION-01

Diese Animation hat keinen Schlüssel, oder einer passt nicht.

Ein Schlüssel ist ein Record mit einem Feld `t` vom Typ `Duration`, seiner Zeit, und den Werten daneben.

### E-TIMELINE-01

Dieser Teil der `Timeline` ist nicht richtig geschrieben.

Eine Spur besteht aus `Key` oder aus `Clip`, in der Folge ihrer Zeiten. Zeiten schreibst du als `0:12` oder als Sekunden, und zwei `Loop` überlappen nicht.

### E-TIMELINE-02

Diesen Teil hat die `Timeline` nicht.

Prüfe den Namen vor und nach dem Punkt, etwa `show.licht`.

## Cues und Tasten

### E-CUE-01

Das gibt es schon: Zwei Presets, Cues oder Tasten heißen gleich.

Gib einem einen anderen Namen, eine andere Nummer oder eine andere Taste.

### E-CUE-02

Dieses Preset oder diesen Cue gibt es nicht.

Prüfe den Namen hinter `:recall`, `Go` oder `:cue`.

### E-CUE-03

Das passt nicht an diese Taste oder diesen Regler.

An eine Taste gehört eine Aktion wie `(Go main)` oder ein Trigger, an einen Regler ein Control mit Kommazahl und `:range`.

## Exakte Islands und nativer Code

### E-EXAKT-01

Eine Island mit `:exact` darf nichts benutzen, was sich die Grafikkarte merkt.

Rechne es ohne Grafikkarte, oder nimm `:exact` weg.

### E-EXAKT-02

Dieser fremde Code verspricht nicht, immer dasselbe zu ergeben.

Er braucht `:deterministic` und, wenn er sich etwas merkt, `:snapshot`. Oder nimm `:exact` weg.

### E-NATIV-01

Fugator hat den fremden Code zu diesem `defnative` nicht, oder der Code passt nicht zu dieser Zeile.

Fremder Code muss in Fugator eingebaut sein. Ist er es, vergleiche seinen Namen, seine Parameter und sein Ergebnis mit dieser Zeile.

### E-NATIV-02

Dieser fremde Code darf so kein Bild nehmen oder geben.

Für Bilder braucht er `:domain :gpu`, und dann gibt er auch ein Bild oder einen Pool.

## Hinweise

### W-HINWEIS-01

Dieses `:key` bewirkt nichts, denn hier merkt sich kein Element etwas.

Du kannst es weglassen.

### W-HINWEIS-02

Derselbe Wert wird hier mit verschiedenen Startwerten zurückgelesen.

Das ist erlaubt. Soll überall dasselbe gelten, schreib denselben Startwert hin.

### W-HINWEIS-03

Diese Funktion läuft an einer anderen Stelle, als sie steht, und liest trotzdem, was an ihrem eigenen Platz gilt.

Das trifft `tick-dt`, `entered?`, `random` und `new-id`: Ein `(entered?)` in `f` merkt nichts vom Zweig, in dem du `(f)` rufst. Soll es dort gelten, schreib es dort hin.

### W-HINWEIS-05

Diese Listen sind verschieden lang, und was zu viel ist, fällt weg.

Mit `:wrap true` zählt die erste Liste, und die andere beginnt wieder von vorn.

### W-HINWEIS-06

`:wrap` bewirkt hier nichts, denn es gibt nur eine Liste.

Du kannst es weglassen.

### W-HINWEIS-09

Diese Island läuft langsamer, als ihr `:max-dt` erlaubt.

Ihre Zeit bleibt damit hinter der Uhr zurück. Mach `:max-dt` größer oder den Takt schneller.

### W-HINWEIS-10

Dieses `output` läuft nicht in jedem Tick mit.

Zieh es aus dem `every-when` heraus und lass nur die Rechnung innen.

### W-HINWEIS-11

Ein Bild oder einen Pool von der Grafikkarte zurückzuholen kostet Zeit.

Bei einem Bild hilft `:scale`, etwa `:scale 0.25`, oder hol nur eine Zahl zurück.

### W-HINWEIS-13

Der Takt dieses `every-when` beginnt mit jedem Reset neu und verschiebt sich.

Soll er durchlaufen, berechne ihn außerhalb des `reset-when`.

### W-HINWEIS-14

Dieses `reset-when` kann seinen Auslöser verpassen, weil das `every-when` darum nicht in jedem Tick läuft.

Setz das `reset-when` nach außen und das `every-when` hinein.

### W-HINWEIS-16

Hier bekommt jedes Element dieselbe neue `Id`.

Gib `new-id` etwas mit, worin sich die Elemente unterscheiden, etwa ihre Nummer.

### W-HINWEIS-17

Deine eigene Überblendung gilt hier nicht: `sample` mischt Feld für Feld.

Mit `:filter :nearest` wird gar nicht gemischt, und du kannst selbst überblenden.

### W-HINWEIS-20

Hier können Nachrichten verloren gehen, wenn der Zweig ruht oder das Bild stockt.

Rechne das in einer eigenen Island mit festem Takt, etwa `:tick 120`, ganz außen.

### W-HINWEIS-21

Das gibt es fertig.

Für den Augenblick, in dem etwas wahr wird, nimm `(rising x)`, und wenn sich etwas ändert, `(changed? x)`.

### W-HINWEIS-22

In diesem `every-when` wird nur gemerkt, was gerade da ist, wenn es läuft.

Willst du jeden Tick sehen, setz `history` oder `delay` nach außen.

### W-HINWEIS-23

Dieses Gerät ist noch nicht eingerichtet.

Es fehlt eine Angabe, etwa sein Port. Bis dahin läuft das Programm ohne es.

### W-HINWEIS-24

Diese Datei fehlt oder lässt sich nicht lesen.

Prüfe den Namen und ob sie neben dem Programm liegt.

### W-HINWEIS-25

Hier steht nicht, ob Fugator die Datei auch während der Show neu lesen soll.

Schreib `:watch true` oder `:watch false` dazu.

### W-HINWEIS-26

Was sich hier etwas merkt, lebt nur einen Augenblick und beginnt jedes Mal neu.

Berechne es außerhalb des Ablaufs.

### W-HINWEIS-27

Dieser Schritt kommt nie an die Reihe.

Davor steht ein `stay` oder `repeat` ohne Ende. Gib ihm `:for` oder `:times`, oder lösche, was dahinter steht.

### W-HINWEIS-28

Dieses `Moved` hat seine Arbeit getan.

Du kannst es löschen.

### W-HINWEIS-29

In diesen Zustand kommt das Programm nie.

Es fehlt eine Zeile `(to …)`, die zu ihm führt.

### W-HINWEIS-30

Das kann scheitern, und dann bleibt hier etwas stehen.

Gib einen Ersatz an: `(try … :else 0.0)`.

### W-HINWEIS-31

Hier kann nichts scheitern.

`try` und `catch` kannst du weglassen.

### W-HINWEIS-32

Dieser Ersatz wird in einer Island mit `:exact` gemerkt und wirkt dort weiter.

Prüfe, ob das so gemeint ist.

### W-HINWEIS-33

Mit `:hold` geht dieselbe Nachricht noch einmal hinaus.

Soll nichts gesendet werden, wenn es scheitert, setz das `send` in ein `when`.

### W-HINWEIS-34

Dieses `raise` hält nichts an: Was danach steht, läuft trotzdem.

Setz es an die letzte Stelle, als Zweig dessen, was scheitern soll.

### W-HINWEIS-35

Diese Blende sieht niemand, denn das `xfade` blendet schon selbst.

Nimm `:fade` am Cue weg, oder `:time` am `xfade`.

### W-HINWEIS-36

So kommt die Blende des Cues hier nicht an.

Schreib das Control direkt hinein, ohne einen Namen dazwischen: `(xfade (control szene) …)`.

### W-HINWEIS-37

Diese Welle wird nach Stunden ruckeln, weil die Zahl der Sekunden immer größer wird.

Nimm `(cycle now (seconds 4.0))`: Das läuft alle 4 Sekunden von 0 bis 1 und bleibt genau.

### W-HINWEIS-38

Wenn sich das Tempo ändert, springt das Bild.

Nimm `time-scaled`: Es zählt die Zeit im gewählten Tempo weiter.

### W-HINWEIS-39

Das verklingt mit jedem Bild ein Stück, auf einem schnelleren Bildschirm also früher.

Rechne mit der Zeit, dann dauert es überall gleich lang: Statt `0.9` schreib `(pow 0.9 (* 60.0 (seconds tick-dt)))`.

### W-KOSTEN-01

Hier entsteht für jedes Element ein eigenes Bild.

Das ist erlaubt, kostet aber viel. Zeichne besser alle Elemente in ein Bild.

### W-KOSTEN-02

Das wird in jedem Tick neu gerechnet, weil es von der Zeit oder vom Zufall abhängt.

Bei wenigen Elementen macht das nichts. Sonst zieh heraus, was sich nicht ändert.

### W-KOSTEN-03

Diese Rechnung läuft für jedes Element noch einmal.

Rechne sie einmal vorher und gib das Ergebnis hinein.

### W-NATIV-01

Was sich dieser fremde Code merkt, ist nach einem Neustart weg.

Er bräuchte `:snapshot`, damit es erhalten bleibt.

### W-SPEICHER-01

Dieses `Stored` ist neu, und ein anderes ist verschwunden: Hast du es umbenannt?

Schreib den alten Namen dazu, etwa `:was [besucher]`, dann bleibt das Gespeicherte erhalten.

### W-SWAP-01

Dieser Hinweis, was früher wie hieß, bewirkt nichts.

Prüfe den alten Namen, oder lösche ihn.

### W-ZUSTAND-02

Ohne `:key` weiß Fugator nicht, welches Element welches ist, wenn die Liste wächst oder schrumpft.

Schreib `:key` dazu, etwa `:key x.id`.

### W-ZUSTAND-03

Dieses `prev` hat keinen Namen und verliert seinen Wert leicht, wenn du das Programm änderst.

Gib dem Ausdruck mit `let` einen Namen.
