---
title: Prüfung
original: "ddad8d74"
---

::: quiz
Was erscheint auf dem Bildschirm, wenn du `grep error app.log | wc -l > count.txt` ausführst?
- [ ] Die Anzahl der Zeilen mit Fehlern.
- [ ] Die Zeilen mit Fehlern.
- [x] Nichts.
why: Die Pipe bringt die Zeilen von `grep` zu `wc`, und `>` schickt die Zahl von `wc` in die Datei.
see: pipes
:::

::: quiz
`names.txt` hat drei Zeilen. Du führst `echo Ada >> names.txt` aus und danach `echo Ben > names.txt`. Wie viele Zeilen hat die Datei jetzt?
answer: 1
why: `>>` hängt eine vierte Zeile an, aber dann ersetzt `>` alles durch eine einzige.
see: pipes
:::

::: quiz
`a.log` hat sechs Zeilen, und `missing.log` gibt es nicht. Was siehst du, wenn du `cat a.log missing.log | wc -l` ausführst?
- [x] Eine Fehlermeldung und die Zahl 6.
- [ ] Nur die Zahl 7, weil die Fehlermeldung mitgezählt wird.
- [ ] Nur eine Fehlermeldung, weil die Pipeline dort abbricht.
why: Durch die Pipe geht nur die Standardausgabe, also landet die Meldung direkt auf dem Bildschirm. `wc` zählt die Zeilen, die `cat` lesen konnte.
see: pipes
:::

::: quiz
In `visitors.txt` steht ein Name pro Zeile. Manche Namen kommen mehrmals vor, an verschiedenen Stellen. Welcher Befehl gibt jeden Namen genau einmal aus?
- [ ] `uniq visitors.txt`
- [ ] `uniq visitors.txt | sort`
- [x] `sort visitors.txt | uniq`
why: `uniq` fasst nur gleiche Zeilen zusammen, die aufeinander folgen. Deshalb müssen sie zuerst sortiert werden.
see: pipes
:::

::: quiz
Welcher Befehl gibt die drei häufigsten Zeilen von `words.txt` aus?
- [ ] `uniq -c words.txt | sort -rn | head -n 3`
- [x] `sort words.txt | uniq -c | sort -rn | head -n 3`
- [ ] `sort words.txt | uniq -c | head -n 3 | sort -rn`
why: Zuerst müssen gleiche Zeilen nebeneinander stehen, dann werden sie gezählt, und dann wird nach der Anzahl sortiert. Erst danach sind die ersten drei auch die häufigsten.
see: pipes
:::

::: quiz
`sort big.log | head -n 1` dauert eine Weile, obwohl nur eine Zeile ausgegeben wird. Warum?
- [ ] `head` liest alle Zeilen, bevor es die erste ausgibt.
- [x] `sort` muss alle Zeilen lesen, bevor es weiß, welche die erste ist.
- [ ] Die Programme laufen nacheinander, und das erste speichert seine Ausgabe auf der Festplatte.
why: Die Zeile, die an den Anfang gehört, könnte die letzte in der Datei sein. Deshalb kann `sort` nichts weitergeben, bevor es alle gesehen hat.
see: pipes
:::

::: quiz
Was gibt dieser Befehl aus? `echo "2024-11-03 anna login" | cut -d ' ' -f 1 | cut -d '-' -f 2`
answer: 11
why: Das erste `cut` behält das Datum, und das zweite teilt es an jedem `-` und behält den Monat.
see: pipes
:::

::: quiz
Du hast ein Skript namens `backup` geschrieben. Mit `./backup` läuft es, aber `backup` allein führt zur Meldung „command not found“. Warum?
- [ ] Die erste Zeile des Skripts fehlt.
- [ ] Der Datei fehlt das Recht, ausgeführt zu werden.
- [x] Ihr Ordner ist keiner von denen in `PATH`.
why: Wenn du nur einen Namen eingibst, sucht die Shell in den Ordnern, die in `PATH` stehen. Mit `./` sagst du, wo die Datei ist, also muss sie nicht suchen.
see: first-script
:::

::: quiz
Ein Skript enthält die Zeile `count=${2:-10}`. Du führst es mit einem einzigen Argument aus, `./show 3`. Welchen Wert hat `count`?
answer: 10
why: `3` ist das erste Argument. Ein zweites gibt es nicht, also gilt der Standardwert.
see: first-script
:::

::: quiz
Das Skript `check` endet mit `exit 1`. Was passiert, wenn du `./check && echo fine` ausführst?
- [ ] `echo` gibt „fine“ aus, sobald das Skript zu Ende ist.
- [x] `echo` wird nicht ausgeführt.
- [ ] Beide laufen gleichzeitig.
why: Jeder Exit-Status außer 0 bedeutet, dass etwas fehlgeschlagen ist, und bei `&&` geht es nur nach einem Erfolg weiter.
see: first-script
:::

::: quiz
Ein Log hat diese drei Zeilen: `08:01 info 0 errors`, `08:02 error disk full` und `08:03 warning many errors`. Wie viele davon findet `grep error`, aber `grep ' error '` nicht?
answer: 2
why: „errors“ enthält „error“, aber nicht mit einem Leerzeichen auf beiden Seiten. Das hat nur die zweite Zeile.
see: first-script
:::

::: quiz
Du führst `./report "old server.log" 3` aus. Welchen Wert hat `$#` im Skript?
answer: 2
why: `$#` ist die Anzahl der Argumente. Die Anführungszeichen halten den Namen der Datei zusammen.
see: first-script
:::
