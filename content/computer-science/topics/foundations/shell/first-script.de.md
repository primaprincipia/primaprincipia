---
title: "Praxis: ein erstes Skript"
original: "3365d66d"
---

::: figure goal
caption: Das fertige Werkzeug.
:::

::: figure setup
caption: Einen Ordner zum Arbeiten vorbereiten.
:::

::: figure first
caption: top-errors, erste Version.
:::

::: figure run
caption: Die erste Version ausführen.
:::

::: figure shebang
caption: top-errors sagt jetzt, welches Programm es ausführt.
:::

::: figure execute
caption: Das Skript ausführbar machen.
:::

::: figure mistake
caption: Herausfinden, woher die falsche Zeile kommt.
:::

::: figure level
caption: top-errors sucht nur noch nach der Stufe.
:::

::: figure argument
caption: top-errors für beliebige Dateien.
:::

::: figure names
caption: Dasselbe Skript mit zwei verschiedenen Dateien.
:::

::: figure count
caption: top-errors, auf Wunsch mit einer Anzahl von Zeilen.
:::

::: figure counts
caption: Mit und ohne zweites Argument.
:::

::: figure usage
caption: top-errors, vollständig.
:::

::: figure help
caption: Das Skript ohne Argumente ausführen.
:::

::: figure install
caption: Das Skript aus jedem Ordner benutzen.
:::

::: show goal step=1

In der [Lektion über Pipes](lesson:cs-base-shell/pipes) haben wir einen Befehl gebaut, der die Fehler in einer Logdatei zählt. Er funktioniert, aber er ist lang, und niemand möchte ihn jeden Tag eintippen. In dieser Lektion machst du daraus ein kleines eigenes Werkzeug.

Das hier ist eine praktische Lektion, also mach jeden Schritt an deinem eigenen Computer mit. Du brauchst ein Terminal unter Linux oder macOS. Unter Windows kannst du das Windows-Subsystem für Linux (WSL) benutzen.

> Wenn du einen Kasten wie diesen siehst, bist du dran. Führe die Befehle aus und vergleiche das Ergebnis mit der Abbildung. Die Abstände und der Wortlaut von Fehlermeldungen können etwas abweichen.

::: show setup step=0-3

## Vorbereitung

Du brauchst Daten, mit denen du arbeiten kannst. Diese Logdatei stammt von einem erfundenen Server und umfasst einen Tag.

> Lade [server.log](file:cs-base-shell/server.log) herunter. Lege dann einen Ordner für diese Lektion an und verschiebe die Datei dorthin. Falls dein Browser Downloads woanders speichert, passe den Pfad im dritten Befehl an.

::: show setup step=3-5

Sieh dir deine Daten immer an, bevor du ein Werkzeug dafür schreibst. Es sind 400 Zeilen. Jede besteht aus einer Uhrzeit, einer Stufe und einer Meldung, getrennt durch Leerzeichen, und es gibt drei Stufen: `info`, `warning` und `error`.

::: show first

## Vom Befehl zur Datei

Ein **Skript** ist eine Textdatei, in der Befehle stehen. Die Shell führt sie von oben nach unten aus, als hättest du sie eingetippt.

Das hier ist die Pipeline aus der letzten Lektion, auf mehrere Zeilen verteilt, damit man sie besser lesen kann. Wenn eine Zeile mit `|` endet, weiß die Shell, dass der Befehl noch nicht fertig ist, und macht mit der nächsten Zeile weiter. Die Leerzeichen am Anfang der Zeilen sind nur für den Leser da.

> Erstelle in deinem Ordner eine Datei namens `top-errors` mit diesem Text. Jeder Texteditor ist dafür geeignet, eine Textverarbeitung wie Word aber nicht. Im Terminal kannst du `nano top-errors` benutzen: Mit Strg+O und Enter speicherst du, und mit Strg+X verlässt du den Editor.

::: show run step=0-1

> Führe das Skript mit `bash top-errors` aus.

Das startet eine neue Shell, die ihre Befehle aus der Datei liest statt von der Tastatur. Du solltest neun Zeilen sehen. Wenn stattdessen eine Fehlermeldung kommt, vergleiche deine Datei Zeichen für Zeichen mit der vorigen Abbildung. Bei Leerzeichen und Anführungszeichen ist die Shell sehr genau.

Eine der neun Zeilen sieht merkwürdig aus. Darauf kommen wir gleich zurück.

::: show shebang lines=1-2

## Ein richtiger Befehl

Um `ls` oder `grep` zu starten, musst du nicht `bash` davorschreiben, und bei deinen eigenen Programmen musst du das auch nicht. Dafür sind zwei Änderungen nötig.

Erstens muss in der Datei stehen, welches Programm sie ausführen soll. Dafür ist die erste Zeile da. Sie beginnt mit `#!`, oft **Shebang** genannt, und bedeutet hier: „Suche `bash` und führe diese Datei damit aus.“

Die zweite Zeile ist ein **Kommentar**. Sie beginnt mit `#`, und die Shell ignoriert sie. Du kannst darin also erklären, was das Skript macht. In einem halben Jahr wirst du froh darüber sein.

> Füge diese Zeilen am Anfang deiner Datei ein. Der Shebang funktioniert nur in der allerersten Zeile.

::: show execute step=0-3

Zweitens muss das System wissen, dass diese Datei ein Programm ist. Dateien, die du anlegst, sind zuerst nur Daten und lassen sich nicht ausführen. `chmod +x` ändert das und gibt der Datei die Berechtigung, **ausgeführt** (*executed*) zu werden.

> Versuche, das Skript vor und nach `chmod +x` auszuführen.

Warum `./top-errors` und nicht einfach `top-errors`? Wenn du nur einen Namen eintippst, sucht die Shell in einer festen Liste von Ordnern nach dem Programm, und deiner steht nicht darin. `./` bedeutet „in diesem Ordner“. Am Ende werden wir es los.

::: show mistake step=0-1

## Finde den Fehler

Jetzt zu der merkwürdigen Zeile. Laut unserem Skript gehört „backup finished, 0 errors“ zu den häufigsten Fehlern. Dabei ist das eine gute Nachricht und überhaupt kein Fehler.

> Suche diese Zeilen im Log.

Ihre Stufe ist `info`. Wir haben `grep` nach Zeilen gefragt, die „error“ enthalten, und das tun sie, denn „error“ steckt in „errors“. Das Skript hat genau das getan, was wir gesagt haben, aber nicht das, was wir gemeint haben.

Solche Fehler übersieht man leicht, weil nichts abbricht. Das Ergebnis stimmt nur einfach nicht. Überlege deshalb immer, ob ein Ergebnis sinnvoll ist, vor allem, wenn du es zum ersten Mal siehst.

::: show level lines=4-4

Vor und nach der Stufe steht immer ein Leerzeichen, also können wir nach ` error ` mit den Leerzeichen suchen. Die Anführungszeichen sagen der Shell, dass die Leerzeichen zum gesuchten Text gehören.

> Ändere die Zeile in deinem Skript und führe es noch einmal aus. Jetzt sollten es acht Zeilen sein.

Perfekt ist das nicht. Eine Meldung, in der „error“ als einzelnes Wort vorkommt, würde immer noch gefunden, egal, welche Stufe sie hat. In diesem Log gibt es keine, also reicht es uns erst einmal.

::: show argument lines=4-6

## Für beliebige Dateien

Das Skript liest immer `server.log`. Damit es auch für andere Dateien nützlich ist, sollte es den Namen als Argument bekommen, so wie `grep` und `cat`.

In einem Skript ist `$1` das erste Argument, `$2` das zweite und so weiter. Wir speichern es in einer **Variablen** namens `file`, weil ein Name mehr sagt als eine Nummer. Vor und nach dem `=` darf kein Leerzeichen stehen. Um die Variable zu benutzen, schreibst du ein `$` vor ihren Namen.

> Ändere dein Skript entsprechend.

::: show names step=0-3

> Führe das Skript mit `server.log` aus und dann mit einer Kopie, die ein Leerzeichen im Namen hat.

Beides klappt, und zwar wegen der Anführungszeichen um `"$file"`. Die Shell setzt zuerst den Wert der Variablen ein und teilt das Ergebnis dann in Wörter auf. Ohne Anführungszeichen würden aus `old server.log` zwei Wörter, und `grep` würde nach zwei Dateien suchen, `old` und `server.log`.

Gewöhne dir an, Variablen in Anführungszeichen zu setzen. Sie zu vergessen, ist der häufigste Fehler in Shell-Skripten, und oft fällt er erst auf, wenn jemand einen Dateinamen benutzt, mit dem du nicht gerechnet hast.

::: show count lines=5-12

## Wie viele Zeilen?

Eine lange Liste wollen wir auch nicht. `head` kürzt sie, und ein zweites Argument sagt, auf wie viele Zeilen.

Meistens möchtest du über diese Zahl gar nicht nachdenken. `${2:-5}` bedeutet „das zweite Argument, oder 5, wenn es keines gibt“. Werte, die gelten, solange du nichts anderes sagst, nennt man **Standardwerte** (*defaults*).

> Übernimm beide Änderungen. Vergiss das `|` nach `sort -rn` nicht.

::: show counts step=0-2

> Führe das Skript einmal mit und einmal ohne Zahl aus.

Das ist das Werkzeug, das wir haben wollten. Im Rest der Lektion sorgen wir dafür, dass man es gern benutzt.

::: show usage lines=4-7

## Hilf denen, die es benutzen

Was passiert, wenn du `./top-errors` ohne Dateinamen ausführst? Dann ist `$1` leer, und `grep` beschwert sich, dass es eine Datei ohne Namen nicht finden kann. Das ist verwirrend, selbst wenn du das Skript selbst geschrieben hast.

Besser ist es, das vorher zu prüfen. `$#` ist die Anzahl der Argumente, und `-lt` steht für „kleiner als“ (*less than*). Wenn es also weniger als ein Argument gibt, sagt das Skript, wie man es benutzt, und endet. Die Leerzeichen innerhalb der Klammern sind Pflicht.

Zwei Details sind hier wichtig. `>&2` schickt die Meldung in die [Standardfehlerausgabe](concept:standard-streams), damit sie nicht zusammen mit den Ergebnissen in einer Datei oder einem anderen Programm landet. Und `exit 1` beendet das Skript und meldet, dass etwas schiefgegangen ist.

> Baue die Prüfung in dein Skript ein.

::: show help step=0-2

Jedes Programm meldet am Ende eine Zahl, seinen **Exit-Status**. 0 bedeutet, dass alles geklappt hat, und jede andere Zahl, dass etwas schiefgegangen ist. `$?` ist der Status des letzten Befehls.

Du selbst siehst ihn dir selten an, aber andere Programme tun es. Bei `a && b` zum Beispiel führt die Shell `b` nur aus, wenn `a` erfolgreich war.

> Führe das Skript ohne Argumente aus und sieh dir den Exit-Status an.

::: show install step=0-4

## Überall benutzen

Eines fehlt noch: Wir wollen das `./` loswerden. Die Ordner, in denen die Shell nach Programmen sucht, stehen in einer Variablen namens `PATH`. Für deine eigenen Programme ist üblicherweise `~/.local/bin` gedacht.

> Kopiere das Skript dorthin und führe es aus deinem persönlichen Ordner aus.

Wenn die Shell es nicht findet, steht der Ordner noch nicht in deinem `PATH`. Füge diese Zeile in die Datei `~/.bashrc` ein, unter macOS in `~/.zshrc`, und öffne ein neues Terminal: `export PATH="$HOME/.local/bin:$PATH"`

::: show usage

## Was du gebaut hast

Es sind nur 17 Zeilen, aber sie haben alles, was gute Programme für die Kommandozeile ausmacht: Argumente, sinnvolle Standardwerte, eine hilfreiche Meldung und einen Exit-Status. Weil das Skript einfachen Text in die Standardausgabe schreibt, kannst du es wie jedes andere Programm in einer [Pipeline](concept:pipe) verwenden.

Genauso wichtig ist, wie wir hierhergekommen sind. Wir haben mit einem Befehl angefangen, der funktionierte, immer nur eine Kleinigkeit geändert und das Skript nach jeder Änderung ausgeführt. Wenn dann etwas kaputtgeht, weißt du, welche Änderung schuld ist.

Für die folgenden Fragen brauchst du dein Skript und die Logdatei.

::: quiz
Wie viele verschiedene Fehler gibt es in `server.log`? Finde es mit deinem Skript heraus.
answer: 8
hint: Ohne weitere Angabe zeigt das Skript nur fünf. Verlange mehr, als es geben kann.
why: `./top-errors server.log 100` gibt acht Zeilen aus. Wenn es bei dir neun sind, zählt dein Skript noch die Meldung über Backups mit.
see: Wie viele Zeilen?
:::

::: quiz
Mach eine Kopie deines Skripts, die Warnungen statt Fehler anzeigt. Wie oft kommt die häufigste Warnung vor?
answer: 22
hint: Du musst nur eine Zeile ändern. Die Stufe heißt im Log `warning`.
why: „slow response“ kommt 22-mal vor. Wenn du weitermachen möchtest: Die Stufe könnte auch ein Argument sein, dann brauchst du keine zwei Skripte.
see: Finde den Fehler
:::

::: quiz
In welcher Stunde gab es die meisten Fehler? Antworte mit den ersten beiden Ziffern der Uhrzeit.
answer: 14
hint: Die Stunde ist das erste Feld, wenn du die Zeilen an jedem `:` teilst, also mit `cut -d : -f 1`.
why: So geht es: `grep ' error ' server.log | cut -d : -f 1 | sort | uniq -c | sort -rn | head -n 1`. Das ist dieselbe Pipeline mit einem anderen Feld.
see: Vom Befehl zur Datei
:::

::: quiz
In einem Bash-Skript steht `rm $file`, ohne Anführungszeichen. Was passiert, wenn `file` den Wert `my notes.txt` hat?
- [ ] Es löscht `my notes.txt`.
- [x] Es versucht, zwei Dateien zu löschen, `my` und `notes.txt`.
- [ ] Die Shell meldet einen Fehler, weil der Name ein Leerzeichen enthält.
hint: Was macht die Shell, nachdem sie den Wert der Variablen eingesetzt hat?
why: Der Wert wird am Leerzeichen geteilt. Falls es zufällig eine Datei namens `notes.txt` gibt, ist sie weg. Mit `rm "$file"` bleibt der Name in einem Stück.
see: Für beliebige Dateien
:::

::: quiz
Jemand führt `top-errors > result.txt` aus und vergisst den Namen der Logdatei. Warum ist es gut, dass die Meldung in die Standardfehlerausgabe geht?
- [ ] Die Standardfehlerausgabe ist schneller als die Standardausgabe.
- [x] So erscheint die Meldung auf dem Bildschirm und wird nicht für ein Ergebnis gehalten.
- [ ] Sonst würde das Skript nicht enden.
hint: Wohin geht die Standardausgabe bei diesem Befehl?
why: `>` leitet nur die Standardausgabe um. Eine Meldung, die dorthin geht, würde in `result.txt` landen, und auf dem Bildschirm wäre nichts zu sehen.
see: Hilf denen, die es benutzen
:::

::: card
Wofür ist die erste Zeile eines Skripts da, zum Beispiel `#!/usr/bin/env bash`?
- [ ] Sie gibt der Datei das Recht, ausgeführt zu werden.
- [x] Sie sagt, welches Programm die Datei ausführen soll.
- [ ] Sie ist nur ein Kommentar für die, die das Skript lesen.
why: Diese Zeile heißt Shebang. Das Recht zum Ausführen ist ein eigener Schritt, mit `chmod +x`.
see: Ein richtiger Befehl
:::

::: card
Mit welchem Befehl erreichst du, dass du die Datei `tool` als `./tool` ausführen kannst?
- [x] `chmod +x tool`
- [ ] `bash tool`
- [ ] `echo tool`
why: Neue Dateien sind zuerst nur Daten. `chmod +x` gibt ihnen das Recht, ausgeführt zu werden.
see: Ein richtiger Befehl
:::

::: card
Was enthält `$#` in einem Skript?
- [ ] Das letzte Argument.
- [x] Die Anzahl der Argumente.
- [ ] Den Exit-Status des letzten Befehls.
why: `$1` ist das erste Argument, `$#` sagt, wie viele es sind, und `$?` ist der Exit-Status des letzten Befehls.
see: Hilf denen, die es benutzen
:::

::: card
Welcher Exit-Status bedeutet, dass ein Programm erfolgreich war?
answer: 0
why: Alles andere bedeutet, dass es fehlgeschlagen ist, und die Zahl kann sagen, warum.
see: Hilf denen, die es benutzen
:::

::: card
Was macht `a && b`?
- [ ] Es führt `a` und `b` gleichzeitig aus.
- [x] Es führt `b` nur aus, wenn `a` erfolgreich war.
- [ ] Es schickt die Ausgabe von `a` an `b`.
why: `&&` achtet auf den Exit-Status von `a`. Um die Ausgabe weiterzugeben, brauchst du eine Pipe, `|`.
see: Hilf denen, die es benutzen
:::

::: card
In welcher Variablen stehen die Ordner, in denen die Shell nach Programmen sucht?
- [ ] `HOME`
- [x] `PATH`
- [ ] `SHELL`
why: Wenn ein Programm in keinem dieser Ordner liegt, musst du sagen, wo es ist, wie bei `./tool`.
see: Überall benutzen
:::
