# Kernel Boot Contract

## Status and scope

This document records the boot environment currently measured for FerrOS when launched in QEMU using the `raspi4b` machine model and QEMU's direct ELF `-kernel` loader.

It is deliberately specific to that configuration. It is **not** a statement of the Raspberry Pi 4 firmware-to-kernel handoff contract. The physical Pi boot chain and its handoff still need to be investigated and verified.

Four kinds of statements are distinguished:

- **Observed:** measured in the current QEMU/GDB setup or read from the built ELF.
- **Defined by FerrOS:** behavior implemented by the current linker script or startup code.
- **Source-derived expectation:** inferred from published firmware/emulator implementation or protocol documentation, pending measurement on the selected configuration.
- **Not yet verified:** questions that remain open and must not be treated as boot guarantees.

## QEMU launch configuration

The regular QEMU invocation is:

```sh
qemu-system-aarch64 \
    -machine raspi4b \
    -display none \
    -serial stdio \
    -monitor none \
    -kernel target/aarch64-unknown-none/debug/ferros
```

The VS Code debugging task uses the same machine and kernel image, with the GDB stub enabled and the CPU initially paused (the `-S` and `-gdb tcp::1234` options).

This uses QEMU's Raspberry Pi 4 machine model and direct ELF loading. It does **not** run the physical Raspberry Pi boot sequence (SoC Boot ROM, EEPROM bootloader, and VideoCore firmware) before entering FerrOS.

The observed QEMU version during this investigation was `10.2.1 (Debian 1:10.2.1+ds-1ubuntu3.3)`.

## Historical ELF image and linker layout

The measurements in this section describe the original boot-contract investigation, before the stack was separated from BSS. For the current layout and verification, see [Memory layout](memory-layout.md).

The built image was inspected with:

```sh
readelf -h target/aarch64-unknown-none/debug/ferros
readelf -l target/aarch64-unknown-none/debug/ferros
nm -n target/aarch64-unknown-none/debug/ferros
```

### ELF header

Observed:

- ELF type: `EXEC` (executable).
- Machine: AArch64.
- Entry point: `0x80000`.

The entry point agrees with the linker script's `ENTRY(_start)` and the linked address of `_start`.

### Program headers

The final ELF contains three `LOAD` segments and one `GNU_STACK` header:

| Segment | Virtual / physical address | File size | Memory size | Flags |
| --- | ---: | ---: | ---: | --- |
| `.text` | `0x80000` | `0x460` | `0x460` | R E |
| `.rodata` | `0x81000` | `0x2da` | `0x2da` | R |
| `.bss` | `0x812e0` | `0` | `0x4000` | R W |

All three `LOAD` segments report identical virtual and physical addresses. The ELF segment alignment reported by `readelf` is `0x10000`.

The BSS segment has no corresponding bytes in the ELF file (`FileSiz = 0`) but reserves `0x4000` bytes (16 KiB) in memory (`MemSiz = 0x4000`). This is the expected ELF representation for a memory-only BSS allocation. FerrOS startup also explicitly clears the BSS range before entering Rust; it does not rely solely on loader zero-fill behavior.

The `GNU_STACK` program header describes stack-related ELF metadata. It is **not** the actual 16 KiB runtime stack allocation; that allocation is in `.bss`.

### Linker symbols

Observed symbol addresses:

| Symbol | Address | Meaning |
| --- | ---: | --- |
| `_start` | `0x80000` | Assembly entry point |
| `__bss_start` | `0x812e0` | Beginning of BSS |
| `__stack_top` | `0x852e0` | Initial stack pointer value |
| `__bss_end` | `0x852e0` | End of BSS |

The BSS allocation is therefore:

```text
0x812e0  __bss_start   stack allocation begins
   |     16 KiB
   |
0x852e0  __stack_top == __bss_end
```

AArch64 stacks grow downward. FerrOS sets `sp = __stack_top`, so the reserved stack range is `[0x812e0, 0x852e0)`. At present, the stack is the only BSS allocation, which is why `__stack_top` and `__bss_end` coincide.

The BSS start and end are 16-byte aligned, and the current assembly clears the range in 8-byte stores. The stack top is 16-byte aligned as required by the AArch64 procedure-call standard.

## CPU state observed at `_start`

The primary core was stopped at the first instruction of `_start` using GDB. The register observations below were made before executing the corresponding startup instructions.

| Property | Observed value | Interpretation |
| --- | --- | --- |
| Entry PC | `0x80000` | Matches ELF entry point |
| `CurrentEL` | `0xC` | EL3; bits [3:2] encode exception level 3 |
| `SCTLR_EL3.M` (bit 0) | `0` | MMU disabled |
| `SCTLR_EL3.C` (bit 2) | `0` | Data cache disabled |
| `SCTLR_EL3.I` (bit 12) | `0` | Instruction cache disabled |
| `DAIF` | `0xF` | Debug, SError, IRQ, and FIQ masks set |
| `x0`–`x3` | all zero | Values alone do not establish an argument convention |

The `DAIF` state was captured before the `msr daifset, #0xf` instruction in FerrOS startup. FerrOS subsequently sets all four masks again. The initial mask state is therefore an observation of the QEMU handoff, not an effect of that FerrOS instruction.

The general-purpose register values were captured at the entry breakpoint, before startup overwrites `x0` with `mrs x0, mpidr_el1`. The observed zero value does not establish whether address zero is a valid device-tree pointer. The observation is limited to `x0`–`x3`: it does not prove that no device tree is available elsewhere or through another mechanism.

## Current FerrOS early-startup behavior

The current `boot/boot.S` performs the following operations:

1. Set all four `DAIF` exception masks on every entering core.
2. Read `MPIDR_EL1` and mask the low affinity byte to identify the core.
3. Allow core 0 to continue; park a core with a nonzero masked value in `secondary_park`.
4. Clear the linker-defined BSS range in 8-byte stores.
5. Set `sp` to `__stack_top`.
6. Call `kernel_main`.

The Rust entry point installs exception vectors, explicitly initializes the PL011 UART, writes diagnostic text, and then spins. Physical UART clock and wiring verification remains outstanding.

## Primary-core selection and secondary-core parking

FerrOS uses a single-core initialization model. Every core entering `_start` explicitly masks debug exceptions, SError, IRQ and FIQ before reading `MPIDR_EL1`. Core selection uses Aff0 (bits 7:0), relying on the BCM2711 single-cluster topology. Only core 0 clears BSS, establishes a stack and enters `kernel_main`.

Secondary cores enter the stackless `secondary_park` WFE/branch loop. Returning from WFE unconditionally branches back to the beginning of the loop. This path performs no shared-memory accesses or stack operations.

### QEMU verification — 2026-12-25

Using QEMU 10.2.1, raspi4b, direct ELF boot:

- All four cores were observed at startup. Single-stepping the MRS instruction exposed MPIDR_EL1 values 0x80000000 through 0x80000003, confirming distinct Aff0 values.
- Only core 0 established a stack and reached Rust; secondary cores retained their original stack pointers and remained parked.
- Explicit DAIF masking was verified on a secondary core by clearing the masks through GDB and stepping the new first instruction.
- Repeated breakpoints in the parking loop during an experiment involving SEV confirmed that returning from WFE does not escape the loop.

The event experiment establishes parking-loop control flow, not that SEV caused the wakeups or that QEMU faithfully models hardware event delivery. Final three-boot regression testing and host tests were confirmed successful by the maintainer.

### Limitations

- Physical Raspberry Pi 4 startup and parking behavior remain unverified.
- Aff0 alone is insufficient for arbitrary multi-cluster processor topologies.
- Secondary-core release, per-core stacks and multicore synchronization are not implemented.

## What this investigation establishes

For the measured QEMU direct-ELF configuration:

- The linked image is an AArch64 ELF executable with entry point `0x80000`.
- The entry point, linker entry declaration, and `_start` symbol agree.
- The original ELF included RX text, read-only data, and a 16 KiB RW BSS segment. The current stack is separate from BSS; see [Memory layout](memory-layout.md).
- The primary core enters at EL3 with the MMU and instruction/data caches disabled.
- The exception masks are already set on entry.
- `x0`–`x3` are zero at the entry breakpoint.
- A clean build boots through the current startup path and reaches the Rust kernel, which produces serial output in QEMU.

These findings describe this QEMU setup only. They should not be generalized into assumptions about physical Raspberry Pi firmware.

## Source-derived boot contracts — 2026-12-30

The following expectations come from published source and documentation, not new hardware measurements. The accepted [loader and image-format decision](../decisions/boot-loader-and-image-format.md) retains the existing firmware loader and canonical ELF build artifact, derives a raw deployment image, and evaluates raw QEMU boot for fidelity. Direct ELF remains a development option. Kernel execution level is a separate decision: EL2 is a candidate, not a permanent commitment. The current working development path remains direct ELF boot at EL3.

### Physical Raspberry Pi 4

The published [AArch64 ARM stub](https://github.com/raspberrypi/tools/blob/master/armstubs/armstub8.S) is a reference for the standard firmware handoff. Its BCM2711 path prepares non-secure EL2 execution, masks DAIF, configures the generic timer frequency to 54 MHz, passes the DTB address in x0 with x1–x3 zero, and parks secondary cores in a spin-table release loop. MMU and caches are expected disabled at kernel entry. These expectations depend on the actual firmware/stub configuration; the installed firmware version and actual register state still require verification.

The [firmware configuration reference](https://www.raspberrypi.com/documentation/computers/config_txt.html) describes arm_64bit, kernel, kernel_address, armstub, device_tree and device_tree_address. Rather than rely on version-dependent load-address defaults, the proposed physical configuration explicitly matches the linker:

```ini
arm_64bit=1
kernel=kernel8.img
kernel_address=0x80000
```

Use the standard stub and retain firmware device-tree support. Firmware selects a base tree and applies overlays and configuration before handing it to the kernel. The [Linux AArch64 boot protocol](https://docs.kernel.org/arch/arm64/booting.html) provides a useful target convention: x0 is the physical DTB address, x1–x3 are zero, DTB alignment is eight bytes, DTB size is at most 2 MiB, and the MMU is off. These are protocol requirements, not universal ARM architectural guarantees.

### QEMU image-format distinction

The version-matched [QEMU ARM boot loader](https://github.com/qemu/qemu/blob/v10.2.1/hw/arm/boot.c) distinguishes ELF images from raw Linux-style images in arm_setup_direct_kernel_boot(). The direct ELF path sets the PC to the ELF entry point without executing the Linux boot stub. It can place the DTB at RAM base when space permits, but does not establish the Linux x0 argument convention. Thus the measured x0=0 and DTB at address zero do not establish a passed pointer.

| Property | QEMU direct ELF (observed) | Physical standard stub (expected) | QEMU raw image (expected, untested) |
| --- | --- | --- | --- |
| Entry EL | EL3 | Non-secure EL2 | EL2 if enabled by machine boot configuration |
| MMU/caches | Disabled | Disabled | Verify |
| DAIF | Masked | Masked | Verify |
| x0 | Zero, not an established DTB argument | DTB physical address | DTB physical address |
| x1–x3 | Zero | Zero | Zero |
| Secondary cores | Enter FerrOS directly | Stub parks them | QEMU board boot machinery; verify |
| CNTFRQ_EL0 | 62.5 MHz | 54 MHz in published BCM2711 stub | Measure |
| Load address | ELF entry 0x80000 | Explicitly configure 0x80000 | Expected 0x80000 for headerless image; verify |

The [raspi4b board source](https://github.com/qemu/qemu/blob/v10.2.1/hw/arm/raspi4b.c) is also relevant to the machine-specific boot configuration. Raw-image behavior is a source-derived hypothesis, not a measured contract.

### Proposed raw-image experiment

Retain the ELF for symbols and generate a raw image (requires rust-objcopy, e.g. cargo-binutils and llvm-tools-preview):

```sh
rust-objcopy -O binary target/aarch64-unknown-none/debug/ferros kernel8.img
qemu-system-aarch64 -machine raspi4b -display none -serial stdio -monitor none -kernel kernel8.img -S -gdb tcp::1234
```

Load the original ELF in GDB for symbols. Inspect the actual entry PC, CurrentEL, SP selection, SCTLR at the current EL, DAIF, x0–x3, DTB header, CNTFRQ_EL0 and secondary-core state before continuing. Confirm the raw image's first instruction corresponds to _start and its load address agrees with the linker. Raw images do not carry ELF entry or NOBITS allocation metadata; FerrOS must clear BSS and reserve its full linked memory footprint itself.

Do not run the existing kernel through exception initialization at EL2: it currently accesses VBAR_EL3 and the EL3 exception-reporting registers, which are inaccessible from EL2. Decide the kernel execution level independently, then migrate the exception implementation and regression tests deliberately before making raw boot the default. Retain the working ELF path during investigation. If retaining EL3 entry support, an explicit EL3-to-EL2 transition is required; EL2 cannot access EL3 registers to perform that transition.

### Boot argument preservation

Current boot.S overwrites x0 and x1. Use other scratch registers for core selection, BSS clearing and stack setup, and pass the original x0–x3 into the Rust entry point as integer values. Verify preservation with sentinel values at _start and kernel_main. Interpret x0 as a DTB address only for a verified boot protocol. Do not create Rust references or slices from address zero; physical address zero and Rust null-pointer validity are distinct concerns.

### Device tree and memory observations

The original QEMU ELF boot DTB was dumped from physical address 0. Its magic is 0xd00dfeed and total size is 0x206fe (132,862 bytes). The root memory node describes [0, 0x3c000000), or 960 MiB. The FDT reservation map reserves [0, 0x1000); a 64 MiB reusable CMA region is described separately. Four Cortex-A72 CPUs have spin-table release addresses 0xd8, 0xe0, 0xe8 and 0xf0. Those addresses overlap the observed DTB placement; do not infer actual release behavior from the tree alone. The GIC-400 is described in the tree; PCIe, RNG200, thermal and GENET nodes were removed/disabled by QEMU in the observed configuration.

Protect the entire DTB range [0, 0x206fe) while needed, not just the first reserved page. Also reserve the kernel image, BSS, stack, firmware reservations and any live boot data. Treat the remaining RAM as unclassified until the memory and reservation descriptions have been interpreted. Reusable CMA is not equivalent to a fixed permanent reservation. Peripheral bus addresses must be translated using the applicable ranges properties. See the [Devicetree specification](https://devicetree-specification.readthedocs.io/en/stable/) and [BCM2711 peripheral specification](https://datasheets.raspberrypi.com/bcm2711/bcm2711-peripherals.pdf). Runtime parsing belongs to issue #6; allocator policy belongs to the memory-management milestone.

## Outstanding investigation

The following items remain open:

1. **Physical Pi 4 handoff:** determine the actual firmware-to-kernel entry level, register convention, exception-mask state, MMU/cache state, and image-loading expectations.
2. **RAM and reserved-memory map:** establish usable RAM bounds and regions reserved by firmware or devices. The ELF segment addresses alone do not define the complete RAM map.
3. **Device tree and boot arguments:** preserve x0–x3, verify raw-image handoff and physical firmware handoff; implement validated parsing in #6.
4. **Secondary cores:** QEMU core selection, parking and repeatability verified above; physical hardware behavior remains outstanding.
5. **ELF loader behavior:** if FerrOS later relies on loader-provided zero-fill or other ELF loading details, verify those details directly. The current startup code explicitly clears BSS.
6. **UART initialization:** explicit PL011 initialization is implemented; physical clock and wiring verification remains outstanding.
7. **Execution level and raw image:** validate the proposed raw-image boot path, decide the kernel execution level, adapt EL3-specific exception handling accordingly, and rerun boot, panic and exception regressions before switching the default.

## References and related project files

- [FerrOS README](../../README.md)
- [FerrOS roadmap](../../ROADMAP.md)
- [Issue #1: Document and verify the kernel boot contract](https://github.com/dad9r/FerrOS/issues/1)
- [QEMU Raspberry Pi boards documentation](https://www.qemu.org/docs/master/system/arm/raspi.html)
- [Linux AArch64 boot protocol](https://docs.kernel.org/arch/arm64/booting.html) — useful as a reference for one AArch64 handoff convention, but not evidence that QEMU's direct-ELF loader or Raspberry Pi firmware uses that convention for FerrOS.
