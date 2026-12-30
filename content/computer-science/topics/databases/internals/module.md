---
id: cs-db-internals
title: How databases work
needs: [cs-db-basics, cs-alg-structures]
helps:
  cs-os-files: how data gets to the disk, and when it is safe there
---

What happens between a query and the disk, and why nothing is lost when the
power fails.

- Tables as pages on a disk
- B-trees, and what an index really is
- Surviving a crash with a log
- Several transactions at once
- How a query is planned
- Practical: build a small database
