# Kernel Memory Layout

## Overview

FerrOS currently uses a statically linked physical memory layout on AArch64. The MMU is disabled, and the kernel executes directly at its linked addresses.

The linker script (`linker.ld`) is the source of truth for kernel section placement, alignment, stack reservation, and memory boundaries.

## Kernel load address

The kernel is linked at physical address `0x80000` (512 KiB), consistent with the conventional Raspberry Pi 64-bit kernel load address.

The ELF entry point, `_start`, is required to match this address through a linker assertion.

This placement has been verified using QEMU's Raspberry Pi 4 direct ELF boot mechanism. Physical Raspberry Pi firmware loading remains subject to boot-contract verification.

## Memory regions

Regions are arranged in ascending address order:

| Region | Purpose | Alignment |
|---|---|---|
| `.text` | Executable instructions, boot code, exception vectors | 4096 bytes |
| `.rodata` | Read-only constants and static data | 4096 bytes |
| `.data` | Initialized writable data | 4096 bytes |
| `.bss` | Zero-initialized static data | 16 bytes |
| `.stack` | Primary-core kernel stack | 16 bytes |

The `.bss` and `.stack` sections are marked `NOLOAD` and represented as `NOBITS` sections in the ELF. They reserve memory without requiring corresponding initialized payload bytes.

ELF segment permissions describe the intended memory access permissions but are not enforced by the CPU while the MMU is disabled.

## Linker symbols

All region end addresses are exclusive.

| Symbol | Meaning |
|---|---|
| `__kernel_start` | Beginning of the kernel image |
| `__kernel_end` | End of the intended kernel memory reservation |
| `__text_start`, `__text_end` | Executable region boundaries |
| `__rodata_start`, `__rodata_end` | Read-only data boundaries |
| `__data_start`, `__data_end` | Initialized writable data boundaries |
| `__bss_start`, `__bss_end` | Zero-initialized data boundaries |
| `__stack_bottom`, `__stack_top` | Reserved stack boundaries |

Future physical memory management must reserve the kernel's occupied memory and account for any additional allocated ELF sections, firmware reservations, and boot-time data structures.

## BSS initialization

The primary core clears the BSS before establishing its stack pointer or entering Rust.

The startup assembly iterates over the half-open range `[__bss_start, __bss_end)`, storing eight zero bytes per iteration.

The linker guarantees that:

- The BSS end is not below its start.
- The BSS start is aligned to eight bytes.
- The BSS length is a multiple of eight bytes.

A zero-length BSS is supported because the loop checks its termination condition before performing a store.

The stack is excluded from BSS initialization.

## Kernel stack

The primary-core stack is reserved directly by the linker script using `STACK_SIZE`, currently 16 KiB.

The stack grows downward from `__stack_top` toward `__stack_bottom`.

Startup initializes SP to `__stack_top` before calling `kernel_main`.

Both stack boundaries are aligned to 16 bytes, satisfying the AArch64 stack alignment requirements at kernel entry.

The stack does not require zero initialization.

Secondary cores remain parked in assembly and do not use the primary-core stack.

## Link-time invariants

Linker assertions enforce:

- The expected kernel entry address.
- Ordered BSS boundaries.
- BSS alignment and clearing granularity.
- Stack boundary alignment.
- A nonempty stack reservation.
- The configured stack size.
- Non-overlap between BSS and stack.
- 2048-byte exception vector table alignment.

Invalid configurations are rejected during linking rather than discovered during kernel execution.

## Verification

Verification performed on December 24, 2026, using QEMU 10.2.1 with the Raspberry Pi 4 machine configuration and an AArch64 debug build.

### Representative ELF layout

| Region | Start | Exclusive end | Size |
|---|---|---|---:|
| `.text` | `0x80000` | `0x84370` | 17,264 B |
| `.rodata` | `0x85000` | `0x85c16` | 3,094 B |
| `.data` | `0x86000` | `0x86000` | 0 B |
| `.bss` | `0x86000` | `0x86010` | 16 B |
| `.stack` | `0x86010` | `0x8a010` | 16,384 B |

These addresses describe the tested build and may change as the kernel evolves.

The complete kernel address span was 40,976 bytes, including alignment gaps.

### BSS clearing experiment

Before executing startup assembly:

- The entire BSS was filled with `0xa5`.
- The entire stack was filled with `0x5a`.
- Sentinel values were written immediately before BSS and after the stack.

Execution stopped at the first instruction of `kernel_main`, before the Rust function prologue.

Results:

- All 16 BSS bytes were zero.
- All 16,384 stack bytes retained their original watermark.
- Both boundary sentinels remained unchanged.
- SP matched `__stack_top` at `0x8a010`.

This demonstrates that startup explicitly initializes BSS independently of loader initialization and does not clear the stack.

### Stack watermark measurements

The stack was filled with a known byte pattern before startup. After each execution path, the lowest modified byte was identified.

| Execution path | Observed stack span | Utilization |
|---|---:|---:|
| Normal boot | 384 B | 2.34% |
| Deliberate Rust panic | 1,136 B | 6.93% |
| Deliberate synchronous exception | 1,552 B | 9.47% |

The reusable GDB commands in `scripts/stack-watermark.gdb` support these measurements.

Watermarking measures the deepest observable stack write, not necessarily the minimum historical SP. These results are not guaranteed upper bounds on stack usage.

The 16 KiB stack reservation is retained.

### Negative linker tests

The following deliberately invalid configurations were rejected:

- A stack size of 16,385 bytes.
- A zero-length stack.
- A BSS length not divisible by eight.
- A kernel entry point displaced from the expected load address.

The valid configuration was restored, followed by a clean build, host unit tests, and normal QEMU boot verification.

## Known limitations

- No runtime stack overflow detection.
- No guard pages or hardware-enforced memory permissions.
- No dedicated exception stack.
- No secondary-core stacks.
- No guaranteed maximum stack usage analysis.
- No automated validation of all possible orphan ELF sections.
- Physical Raspberry Pi memory layout and startup behavior remain unverified.

These limitations are intentional during early kernel bring-up.