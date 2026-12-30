---
title: Programme verbinden
original: "7f9c3b37"
---

::: figure files
caption: Ausgabe in eine Datei schreiben und etwas anhängen.
:::

::: figure streams
caption: Die drei Standardkanäle eines Programms und womit sie verbunden sind.
:::

::: figure errors
caption: Fehlermeldungen nehmen einen anderen Weg als Ergebnisse.
:::

::: figure pipeline
caption: Drei Programme, die gleichzeitig laufen und durch zwei Pipes verbunden sind. Wähle, wonach grep sucht.
:::

::: figure build
caption: Zählen, wie oft jeder Fehler vorkam, ein Programm nach dem anderen.
:::

::: figure filters
caption: Programme, die oft in Pipelines vorkommen.

| Programm | Was es mit seiner Eingabe macht |
|---|---|
| `grep wort` | Behält die Zeilen, die `wort` enthalten |
| `head -n 5` | Behält die ersten fünf Zeilen |
| `tail -n 5` | Behält die letzten fünf Zeilen |
| `cut -d ' ' -f 2` | Behält das zweite Feld jeder Zeile |
| `sort` | Sortiert die Zeilen |
| `uniq` | Fasst gleiche Zeilen zusammen, die aufeinander folgen |
| `wc -l` | Zählt die Zeilen |
| `tr a-z A-Z` | Ersetzt Zeichen, hier durch Großbuchstaben |
| `tee kopie.txt` | Gibt alles weiter und speichert eine Kopie |
:::

::: show files step=0-1

Die meisten Programme für die Kommandozeile sind klein. `cat` gibt Dateien aus, `grep` findet Zeilen, `sort` sortiert sie. Für sich allein kann keines davon viel. Ihre Stärke zeigt die Shell, wenn du sie verbindest: So lassen sich Aufgaben lösen, an die keiner ihrer Autoren gedacht hat.

Als Beispiel nehmen wir eine Logdatei. `cat app.log` gibt sie aus: Jede Zeile besteht aus einer Uhrzeit, einer Stufe und einer Meldung. Echte Logs haben Tausende von Zeilen, und niemand möchte sie alle lesen. Am Ende dieser Lektion haben wir einen einzigen Befehl, der uns sagt, welche Fehler aufgetreten sind und wie oft.

::: show streams step=0

## Drei Kanäle

Ein Programm weiß normalerweise nicht, dass es in einem Terminal läuft. Es liest von einer Stelle und schreibt an eine andere, und das System legt fest, welche Stellen das sind. Jedes Programm startet mit drei solchen Verbindungen, den **Standardkanälen** (*standard streams*):

- **Standardeingabe** (*standard input*): Von hier liest das Programm. Normalerweise ist das deine Tastatur.
- **Standardausgabe** (*standard output*): Hierhin gehen die Ergebnisse. Normalerweise ist das dein Bildschirm.
- **Standardfehlerausgabe** (*standard error*): Hierhin gehen Fehlermeldungen. Normalerweise ist auch das dein Bildschirm.

Für Programme haben sie Nummern: 0, 1 und 2. Die werden wir gleich brauchen.

Wenn du `grep error` ausführst, ohne eine Datei anzugeben, scheint nichts zu passieren. Das Programm hängt aber nicht. Es liest von der Standardeingabe und wartet darauf, dass du etwas eintippst. Jede Zeile, die „error“ enthält, gibt es noch einmal aus. Mit Strg+D in einer leeren Zeile sagst du, dass keine Eingabe mehr kommt, und das Programm endet.

::: show streams step=1

## Ein- und Ausgabe umleiten

Die Shell kann diese Kanäle mit etwas anderem verbinden, bevor sie das Programm startet. Das nennt man **Umleitung** (*redirection*). Mit `< app.log` kommt die Standardeingabe aus einer Datei statt von der Tastatur.

Du könntest auch `grep error app.log` schreiben und bekämst dieselben Zeilen. Es gibt trotzdem einen Unterschied. Hier ist `app.log` ein Argument, und `grep` öffnet die Datei selbst. Bei `<` öffnet die Shell sie, und `grep` sieht nur einen Strom von Text und weiß nicht, woher er kommt.

::: show streams step=2

Mit `> errors.txt` geht die Standardausgabe in eine Datei. Gibt es die Datei noch nicht, legt die Shell sie an. Auch davon merkt `grep` nichts. Es schreibt seine Ergebnisse wie immer in die Standardausgabe.

Nur die Ausgabe ist umgezogen. Fehlermeldungen erscheinen weiterhin auf dem Bildschirm.

::: show files step=1-3

Deshalb gibt der zweite Befehl hier nichts aus. Seine Ausgabe ist in `errors.txt` gelandet, wie `cat` danach zeigt.

Sei vorsichtig mit `>`: Gibt es die Datei schon, wird ihr Inhalt ohne Warnung ersetzt. Die Shell leert die Datei, *bevor* das Programm startet. Deshalb sortiert `sort names.txt > names.txt` die Datei nicht. Wenn `sort` sie liest, steht schon nichts mehr darin.

::: show files step=3-5

Wenn du den bisherigen Inhalt behalten möchtest, nimm `>>`. Damit wird am Ende der Datei angehängt. `echo` gibt seine Argumente aus und ist deshalb ein einfacher Weg, eine Zeile hinzuzufügen.

::: show errors step=0-2

## Fehler gehen ihren eigenen Weg

Warum gibt es zwei Kanäle für die Ausgabe, wenn beide auf dem Bildschirm landen? Dieses Beispiel zeigt den Grund. `cat` kann mehrere Dateien aneinanderhängen, aber eine von diesen gibt es nicht.

Die Ergebnisse werden nach `copy.txt` umgeleitet, aber die Fehlermeldung erreicht dich trotzdem. Gäbe es nur einen Kanal, wäre die Meldung mitten in der Kopie gelandet. Dort würdest du sie vielleicht übersehen, und ein anderes Programm könnte sie für Daten halten.

::: show streams step=3

Fehler kannst du getrennt umleiten, und zwar mit der Nummer des Kanals: `2>` bedeutet „schicke Kanal 2 in diese Datei“. Ein einfaches `>` ist die Kurzform von `1>`. Jetzt geht gar nichts mehr auf den Bildschirm.

::: show errors step=2-4

Das ist das Beispiel von vorhin, mit der Fehlermeldung in einer eigenen Datei.

Wenn du die Meldungen überhaupt nicht sehen willst, schick sie nach `/dev/null`. Das ist eine besondere Datei, die alles verwirft, was man in sie schreibt: `2> /dev/null`. Mach das nur, wenn du weißt, mit welchen Fehlern du rechnen musst.

::: show streams step=4

Manchmal möchtest du wirklich alles in einer Datei haben, zum Beispiel, um die gesamte Ausgabe eines Programms aufzuheben. `2>&1` bedeutet „schicke Kanal 2 dorthin, wo Kanal 1 gerade hingeht“.

Das Wort *gerade* ist wichtig, denn die Shell geht Umleitungen von links nach rechts durch. Bei `> all.txt 2>&1` geht zuerst Kanal 1 in die Datei, und Kanal 2 folgt ihm. Bei `2>&1 > all.txt` wird Kanal 2 mit dem Bildschirm verbunden, denn dorthin geht Kanal 1 zu diesem Zeitpunkt noch. Erst danach wird Kanal 1 in die Datei umgeleitet, und die Fehler bleiben auf dem Bildschirm.

::: show pipeline step=0

## Pipes

Angenommen, wir möchten wissen, wie viele Fehler es gibt. Wir könnten sie in einer Datei speichern und dann mit `wc -l` die Zeilen dieser Datei zählen. Aber dann haben wir eine Datei, die wir eigentlich nicht brauchen, und müssen sie wieder löschen.

Eine **Pipe** (englisch für Rohr) spart uns die Datei. `|` verbindet die Standardausgabe eines Programms mit der Standardeingabe des nächsten. `cat app.log | grep error | wc -l` ist eine **Pipeline** aus drei Programmen. Jedes liest einfach seine Eingabe und schreibt seine Ausgabe, und keines weiß von den anderen.

(Eigentlich brauchen wir `cat` hier nicht, denn `grep` kann die Datei selbst öffnen. Es ist nur dabei, damit man den ersten Schritt sieht.)

::: show pipeline step=0-3

Die Shell startet alle drei Programme gleichzeitig. Sobald `cat` etwas geschrieben hat, kann `grep` damit arbeiten, während `cat` mit dem Rest weitermacht.

Die erste Zeile enthält kein „error“, also gibt `grep` sie nicht weiter. Die zweite schon, und sie wandert weiter zu `wc`.

::: show pipeline step=3-9

`wc -l` zählt nur. Das Ergebnis kann es noch nicht ausgeben, denn es könnte immer noch eine Zeile kommen. Wenn `cat` alles geschrieben hat, endet es, und sein Ende der Pipe wird geschlossen. `grep` stellt dann fest, dass keine Eingabe mehr kommt, wird fertig und schließt die nächste Pipe. Jetzt weiß `wc`, dass es alles gesehen hat, und gibt die Zahl aus.

Die Abbildung bewegt die Zeilen einzeln, damit man besser folgen kann. In Wirklichkeit sammeln Programme ihre Ausgabe oft und geben viele Zeilen auf einmal weiter.

::: show pipeline step=9

## Was dazwischen passiert

Eine Pipe ist keine Datei auf der Festplatte. Sie ist ein kleiner Puffer im Arbeitsspeicher, um den sich das Betriebssystem kümmert. Unter Linux passen normalerweise 64 KiB hinein.

Dass sie so klein ist, ist ein Vorteil. Ist der Puffer voll, muss das schreibende Programm warten. Ist er leer, wartet das lesende. So passen sich die Programme aneinander an, und eine Pipeline kann eine Datei verarbeiten, die viel größer ist als der Arbeitsspeicher deines Computers.

Das funktioniert auch in die andere Richtung. `yes` ist ein Programm, das endlos „y“ ausgibt, aber `yes | head -n 3` ist sofort fertig. `head` hört nach drei Zeilen auf und schließt die Pipe. Sobald `yes` das nächste Mal hineinschreiben will, beendet das System es, weil niemand mehr da ist, der liest.

Beachte, dass `|` nur die Standardausgabe verbindet. Fehlermeldungen gehen nicht durch die Pipe. Sie erscheinen weiterhin auf deinem Bildschirm, egal, von welchem Programm der Pipeline sie stammen.

::: show build step=0-2

## Eine Pipeline aufbauen

Zurück zu unserer Frage: Welche Fehler sind aufgetreten, und wie oft? Am besten schreibst du eine Pipeline Programm für Programm und siehst dir nach jedem die Ausgabe an.

Wir fangen mit den Zeilen an, die Fehler enthalten. Uhrzeit und Stufe stören uns, also entfernt `cut` sie. Es teilt jede Zeile in Felder auf. `-d ' '` sagt, dass die Felder durch Leerzeichen getrennt sind, und `-f 3-` behält das dritte Feld und alles danach.

::: show build step=2-4

`uniq -c` fasst gleiche Zeilen zusammen und zählt sie. Es vergleicht aber jede Zeile nur mit der davor, und die beiden Zeilen mit „no network“ stehen nicht direkt untereinander. Deshalb brauchen wir vorher `sort`. Es bringt gleiche Zeilen zusammen.

Anders als `grep` kann `sort` erst etwas weitergeben, wenn es seine gesamte Eingabe gelesen hat. Die Zeile, die an den Anfang gehört, könnte ja als letzte kommen.

::: show build step=4-5

Zum Schluss sortieren wir noch einmal, diesmal nach der Anzahl: `-n` vergleicht Zahlen statt Text, und `-r` kehrt die Reihenfolge um, damit der häufigste Fehler oben steht.

`sort | uniq -c | sort -rn` kannst du immer verwenden, wenn du wissen willst, wie oft etwas vorkommt: Besucher einer Website, Wörter in einem Buch oder die Befehle, die du am häufigsten benutzt.

::: show filters

## Kleine Programme, kombiniert

Das alles klappt, weil sich diese Programme an dieselbe Vereinbarung halten: Text von der Standardeingabe lesen und Text in die Standardausgabe schreiben, Zeile für Zeile. Ein solches Programm nennt man einen **Filter**. Jeder Filter lässt sich mit jedem anderen verbinden, auch mit solchen, die du selbst schreibst, egal in welcher Sprache.

Diese hier solltest du dir merken. Wenn du mehr über einen davon wissen willst, lies seine Anleitung, zum Beispiel mit `man sort`.

::: quiz
Du führst `grep error app.log > result.txt` aus, und auf dem Bildschirm erscheint nichts. Was weißt du jetzt?
- [ ] Keine Zeile enthält „error“.
- [x] Es gab keine Fehlermeldung. Falls Zeilen gefunden wurden, stehen sie in `result.txt`.
- [ ] Der Befehl ist fehlgeschlagen.
hint: Welcher der Kanäle geht noch auf den Bildschirm?
why: Die Standardausgabe geht in die Datei, also könnten nur noch Fehlermeldungen auf dem Bildschirm erscheinen. Ob etwas gefunden wurde, siehst du in der Datei.
see: Ein- und Ausgabe umleiten
:::

::: quiz
Was steht in `names.txt`, nachdem du `sort names.txt > names.txt` ausgeführt hast?
- [ ] Die sortierten Namen.
- [ ] Die Namen in ihrer ursprünglichen Reihenfolge.
- [x] Nichts.
hint: Die Shell richtet Umleitungen ein, bevor sie das Programm startet.
why: Die Shell leert die Datei, um sie für die Ausgabe vorzubereiten, und startet erst dann `sort`. Das findet nichts mehr zu lesen.
see: Ein- und Ausgabe umleiten
:::

::: quiz
Welcher Befehl speichert sowohl die Ergebnisse als auch die Fehlermeldungen von `cat a.txt b.txt` in `all.txt`?
- [ ] `cat a.txt b.txt 2>&1 > all.txt`
- [x] `cat a.txt b.txt > all.txt 2>&1`
- [ ] `cat a.txt b.txt > all.txt`
hint: Umleitungen werden von links nach rechts abgearbeitet.
why: Zuerst geht die Standardausgabe in die Datei. `2>&1` schickt dann die Fehler an dieselbe Stelle.
see: Fehler gehen ihren eigenen Weg
:::

::: quiz
Eine Datei enthält die Zeilen `red`, `blue`, `red`, `red`, in dieser Reihenfolge. Wie viele Zeilen gibt `uniq` aus, wenn du die Datei vorher nicht sortierst?
answer: 3
hint: `uniq` vergleicht jede Zeile nur mit der davor.
why: Nur die letzten beiden Zeilen sind gleich und stehen direkt untereinander. Das Ergebnis ist also `red`, `blue`, `red`.
see: Eine Pipeline aufbauen
:::

::: quiz
Warum kann `grep error big.log | wc -l` eine Datei verarbeiten, die größer ist als der Arbeitsspeicher deines Computers?
- [ ] Das erste Programm speichert seine Ergebnisse in einer temporären Datei auf der Festplatte.
- [ ] Die Shell teilt die Datei auf und führt die Programme für jeden Teil einmal aus.
- [x] Beide Programme laufen gleichzeitig, und in der Pipe ist immer nur ein kleiner Teil der Daten.
hint: Was passiert, wenn die Pipe voll ist?
why: Wenn die Pipe voll ist, wartet `grep`, bis `wc` etwas davon gelesen hat. Keines der beiden muss die ganze Datei im Speicher halten.
see: Was dazwischen passiert
:::

::: card
Welche Nummer hat die Standardfehlerausgabe?
answer: 2
why: Die Standardeingabe ist 0, die Standardausgabe 1 und die Standardfehlerausgabe 2. Deshalb leitet `2>` Fehlermeldungen um.
see: Drei Kanäle
:::

::: card
In `notes.txt` steht schon Text. Was macht `echo hello >> notes.txt`?
- [ ] Es ersetzt den Text durch „hello“.
- [x] Es hängt eine Zeile an.
- [ ] Es fügt am Anfang eine Zeile ein.
why: `>>` hängt etwas ans Ende einer Datei an, während `>` ihren Inhalt ersetzt.
see: Ein- und Ausgabe umleiten
:::

::: card
Was bekommt `b` bei `a | b`?
- [ ] Die Fehlermeldungen von `a`.
- [x] Die Standardausgabe von `a`.
- [ ] Sowohl die Standardausgabe als auch die Fehlermeldungen von `a`.
why: Eine Pipe verbindet nur die Standardausgabe. Fehlermeldungen gehen weiterhin auf den Bildschirm.
see: Was dazwischen passiert
:::

::: card
Warum steht `sort` meistens vor `uniq`?
- [ ] `uniq` bricht mit einem Fehler ab, wenn die Zeilen nicht sortiert sind.
- [x] `uniq` fasst nur gleiche Zeilen zusammen, die aufeinander folgen.
- [ ] Ohne `sort` ist das Ergebnis gleich, aber es dauert länger.
why: `sort` bringt gleiche Zeilen zusammen, sodass `uniq` sie findet.
see: Eine Pipeline aufbauen
:::

::: card
Welches Programm zählt Zeilen, wenn du ihm die Option `-l` gibst?
answer: wc
why: `wc` steht für „word count“. Mit `-l` zählt es nur die Zeilen.
see: Pipes
:::
