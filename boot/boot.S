.section .text.boot, "ax"
.global _start
.type _start, %function

_start:
    // Mask debug exceptions, SError, IRQ and FIQ on every core.
    msr daifset, #0xf

    // The BCM2711 has a single cluster of four Cortex-A72 cores.
    // MPIDR_EL1.Aff0 (bits 7:0) identifies the core within it.
    mrs x0, mpidr_el1
    and x0, x0, #0xff

    // Only core 0 initializes FerrOS.
    cbz x0, .lprimary

secondary_park:
    // Secondary cores have no stack and must not access
    // mutable kernel state. Events may wake WFE, but
    // execution always returns to the parking loop.
    wfe
    b secondary_park

.lprimary:
    // Clear .bss in 8-byte chunks.
	ldr x0, =__bss_start
	ldr x1, =__bss_end

1:
	cmp x0, x1
	b.hs 2f
	str xzr, [x0], #8
	b 1b

2:
	// establish a 16-byte-aligned stack.
	ldr x0, =__stack_top
	mov sp, x0

	// Enter Rust. This function should never return.
	bl kernel_main

3:
	wfe
	b 3b

.size _start, . - _start
