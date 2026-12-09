# Fehlerkorpus

Programme, die `check` ablehnen oder bemängeln muss. Jede Datei nennt die erwartete Art, einen festen Code und den Sinn der Meldung. Die Codes sind Vorschläge.

| Datei | Art | Code | Meldung |
| --- | --- | --- | --- |
| `F01-kreis-ohne-prev.fuga` | Fehler | `E-KAUSAL-01` | Kreis ohne prev: a -> b -> a. Vorschlag: an einer Stelle (prev …) einsetzen. |
| `F02-vorwaerts-ausserhalb-prev.fuga` | Fehler | `E-NAME-01` | Name 'cur' wird vor seiner Definition benutzt. Das ist nur innerhalb von prev erlaubt. |
| `F03-prev-im-delegate.fuga` | Fehler | `E-REIN-01` | prev in einem Delegate (fn). Delegates sind rein. Zustand gehoert vor den Aufruf oder in ein for-each. |
| `F04-send-im-delegate.fuga` | Fehler | `E-REIN-02` | send in einem Delegate (fn). Effekte pro Element gehoeren in ein for-each. |
| `F05-startwert-ohne-typ.fuga` | Fehler | `E-TYP-01` | Der Startwert (list) hat keinen Elementtyp. Schreibe (list Stroke). |
| `F06-groessen-ungleich.fuga` | Fehler | `E-GROESSE-01` | Groessen ungleich: (rel 1.0) und (rel 0.5). Vorschlag: (resize b (size-of a)). |
| `F07-exact-auf-gpu.fuga` | Fehler | `E-EXAKT-01` | Island 'welt' ist :exact, haelt aber Zustand auf der GPU (prev fb). Moeglich: :visual oder :authoritative. |
| `F08-prev-ueber-events.fuga` | Fehler | `E-ZUSTAND-01` | Zustand im Koerper eines for-each ueber Events. Events leben einen Tick. Sammle sie mit fold in eine Liste im prev. |
| `F09-if-ueber-textur.fuga` | Fehler | `E-LIFT-01` | Bedingung von if ist eine Textur. if wird nicht geliftet. Nimm (select maske a b) oder generate. |
| `F10-iterate-until-ohne-max.fuga` | Fehler | `E-SCHLEIFE-01` | iterate-until ohne :max. Die Obergrenze ist Pflicht. |
| `F11-zustand-geliftet.fuga` | Fehler | `E-LIFT-02` | Operator 'hysterese' hat Zustand und wird nicht ueber Texturen geliftet. Mach ihn generisch oder arbeite mit prev auf der Textur. |
| `F12-kreis-ueber-operator.fuga` | Fehler | `E-KAUSAL-02` | Kreis ueber die Operatoren 'traege' und 'antrieb'. Dass 'traege' intern verzoegert, zaehlt nicht. Setze (prev …) an den Kreis. |
| `F13-prev-zwei-startwerte.fuga` | Hinweis | `W-HINWEIS-02` | Zwei (prev lvl …) mit verschiedenen Startwerten (0.0 und 1.0). Es ist dieselbe Zelle; erlaubt, aber meist ein Versehen. |
| `F14-key-auf-gpu.fuga` | Fehler | `E-GPU-01` | :key an einem for-each ueber eine GPU-Sammlung. Dort gilt der Platz. |
| `F15-float-als-schluessel.fuga` | Fehler | `E-TYP-02` | Schluessel vom Typ Float. Erlaubt sind Ganzzahl, String, ID und Enum. |
| `F16-gpu-wert-steuert-passes.fuga` | Fehler | `E-GPU-02` | Die Schrittzahl von iterate ueber Texturen haengt an einem GPU-Wert. Die Zahl der Passes muss auf der CPU feststehen. Nimm readback oder eine feste Zahl. |
| `F17-shared-im-gpu-delegate.fuga` | Fehler | `E-GPU-03` | Feld 'curve' hat wechselnde Groesse und ist im GPU-Delegate nicht lesbar. Lesbar sind id, color, width, born. |
| `F18-liste-im-gpu-koerper.fuga` | Fehler | `E-GPU-04` | Eine Folge (Seq) soll in einem Record-Feld gespeichert werden. Im Koerper auf der GPU kann nichts angelegt werden. Nimm fold oder ein Aggregat. |
| `F19-rekursion-mit-zustand.fuga` | Fehler | `E-REKURSION-01` | Operator 'echo' ruft sich selbst auf und enthaelt prev. Rekursion ist nur fuer reine Operatoren erlaubt. |
| `F20-zwei-schreiber.fuga` | Fehler | `E-PORT-01` | Zwei Islands senden auf denselben Wert-Port 'pegel'. Ein Wert-Port hat genau einen Schreiber. Fuer mehrere Quellen: Events oder ein Control. |
| `W01-zustand-in-mehreren-zweigen.fuga` | Warnung | `W-ZUSTAND-01` | Derselbe Operator mit Zustand (shimmer) steht in zwei Zweigen. Das sind zwei Instanzen; beim Wechsel springt der Wert. Zieh ihn vor das match. |
| `W02-index-bei-wechselnder-laenge.fuga` | Warnung | `W-ZUSTAND-02` | Zustand im for-each ohne :key ueber eine Liste wechselnder Laenge. Der Zustand haengt am Index. |
| `W03-textur-pro-element.fuga` | Warnung | `W-KOSTEN-01` | Im for-each ueber eine Liste entsteht eine Textur pro Element. Nimm einen Zeichen-Operator mit Delegate. |
| `W04-prev-ohne-namen.fuga` | Warnung | `W-ZUSTAND-03` | prev ueber einem Ausdruck ohne Namen. Der Zustand ueberlebt Umbauten des Programms nicht. Gib dem Ausdruck einen Namen. |
| `W05-key-ohne-zustand.fuga` | Hinweis | `W-HINWEIS-01` | :key ist ueberfluessig: der Koerper hat keinen Zustand. |
| `W06-vergessener-zustand.fuga` | Warnung | `W-ZUSTAND-04` | 'gesendet' haengt an (prev strokes …), gesendet wird aber der Zwischenwert 'drawn'. Die Kommandos wirken nur einen Tick. |

Anmerkung zu W06: Das ist der Fehler aus der ersten Fassung von Korpus 01 (K2). `check` kann ihn nur vermuten: gesendet wird ein Wert, der aus einem `prev` folgt, während das `prev` auf einen früheren Zwischenwert zeigt. Das Programm kann auch so gemeint sein, deshalb Warnung und kein Fehler.
