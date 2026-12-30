---
id: cs-os-isolation
title: Isolation
needs: [cs-os-processes]
helps:
  cs-os-syscalls: how a program asks the kernel for its own view of the system
---

How the kernel gives a program a system of its own, and limits what it can do
there.

- Users and permissions, and what they don't protect
- Namespaces: what a process can see
- Control groups: what it may use
- Capabilities, and filters for system calls
- How this differs from a virtual machine
- Practical: build a container by hand
