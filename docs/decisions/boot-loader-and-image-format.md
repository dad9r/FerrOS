# ADR: Boot loader and kernel image format

- Status: Accepted (implementation and validation pending)
- Date: 2026-12-30
- Related: [Boot contract](../architecture/boot-contract.md), [issue #1](https://github.com/dad9r/FerrOS/issues/1)
- Revisit: [Deferred loader evaluation](https://github.com/dad9r/FerrOS/issues/7)

## Context

FerrOS targets Raspberry Pi 4. The existing firmware initializes the board and loads a kernel image; QEMU direct ELF boot bypasses parts of that handoff. QEMU's raw-image path prepares a different, Linux-style boot environment. The differences matter for exception level, boot arguments and secondary-core startup, not for the operating system's identity or ABI.

## Decision

- Rely on the existing Raspberry Pi firmware kernel loader and standard ARM stub initially. Do not implement or introduce a second-stage loader merely to support ELF deployment.
- Retain the statically linked ELF as the canonical build artifact for symbols, debugging, inspection and linker-defined layout.
- Derive a raw kernel8.img deployment artifact from that ELF, using the explicitly agreed load address 0x80000.
- Evaluate raw-image QEMU boot as the preferred representative development path, subject to measured compatibility with the physical handoff. Retain direct ELF boot as a useful development/testing option.
- Treat the boot protocol and kernel execution level as separate decisions. A DTB pointer in x0 is a useful loader convention, not a commitment to Linux. EL2 is a candidate initial environment; eventual EL1 execution and any normalization from EL3/EL2 require a separate decision.

## Alternatives

1. FerrOS-owned second-stage ELF loader: richer self-describing executable, control over loading and handoff, educational value; adds a subsystem and its verification burden before core kernel foundations are established.
2. Existing ELF-capable second-stage loader (e.g. U-Boot): avoids writing an ELF loader, but introduces a dependency and another handoff contract.
3. Continue direct ELF boot exclusively in QEMU while deploying raw on hardware: preserves the current workflow but requires maintaining and testing divergent startup environments.

## Consequences

Raw images do not encode entry point, segment permissions, memory-only allocations or debug symbols. Firmware configuration must agree with the linker, and FerrOS must initialize BSS and account for its full memory footprint. The ELF remains available for GDB and inspection. Raw boot does not guarantee identical emulated and physical hardware behavior; verify both. No runtime performance advantage is assumed from the image format itself.

This deliberately defers loader ownership so effort can focus on the kernel. Revisit after reliable physical boot and foundational memory management, or when concrete loader limitations justify the work. A second-stage loader would not necessarily replace the board's firmware initialization.
