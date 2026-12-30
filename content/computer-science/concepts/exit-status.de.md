---
title: Exit-Status
original: "eec2c723"
---

Eine Zahl, die jedes Programm am Ende meldet. 0 bedeutet, dass alles geklappt hat,
und jede andere Zahl, dass etwas schiefgegangen ist.

Andere Programme können danach entscheiden, was sie als Nächstes tun. In der Shell ist
`$?` der Status des letzten Befehls, und `a && b` führt `b` nur aus, wenn `a` geklappt
hat.
