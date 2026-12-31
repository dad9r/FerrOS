# ADR: Kernel execution level and boot-time normalization

- Status: Accepted; implementation and validation pending
- Date: 2026-12-30
- Related: [Boot contract](../architecture/boot-contract.md), [Loader ADR](boot-loader-and-image-format.md), [issue #1](https://github.com/dad9r/FerrOS/issues/1)

## Decision

FerrOS runs its Rust kernel at EL1h. Early assembly startup is responsible for normalizing supported EL3 and EL2 entry environments to EL1, and accepting a compatible EL1 entry environment without accessing higher-level registers. Preserve incoming x0–x3 across startup. EL0 is reserved for future userspace; EL2 remains available for future virtualization. Do not assume ownership of higher exception levels when entered from a hypervisor.

## Rationale

EL1 is the conventional operating-system privilege level and provides the facilities needed for memory management, interrupts and process isolation. Running the kernel at EL2 or supporting multiple runtime exception levels adds complexity without a current requirement. Normalize at the boot boundary instead.

## Evidence and consequences

QEMU direct ELF entry has been observed at EL3; raw image entry with an explicitly supplied Raspberry Pi 4 DTB has been observed at EL2h, x0=0x08000000, x1–x3=0, DAIF masked, primary PC=0x80000 and secondary PCs=0x30c. Without a supplied DTB, raw boot passes ATAGs at 0x100. Physical firmware handoff remains unverified.

Implement and verify EL2-to-EL1 and EL3-to-EL2 transitions, stack selection, exception routing, timer access, trap controls and relevant architectural state. Migrate exception vectors and reporting to EL1. Verify normal boot, panic and exception regressions on supported paths. Exact register settings and compatible EL1 entry prerequisites remain to be established; acceptance of this ADR does not establish that every possible higher-level environment is supported.
