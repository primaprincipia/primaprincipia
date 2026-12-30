---
id: cs-prog-async
title: Asynchronous programming
needs: [cs-os-concurrency, cs-net-programming]
---

How one program handles thousands of things that mostly wait, such as network
connections, without a thread for each.

- Waiting or computing: when async helps, and when threads are better
- Futures, `async` and `await`
- What a runtime does: an event loop, step by step
- Doing several things at once, timeouts and cancelling
- Common mistakes: blocking the runtime, holding a lock while waiting
- Practical: the chat again, now for thousands of people
