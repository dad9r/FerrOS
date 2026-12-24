.section .text.vectors, "ax"
.balign 2048

.global exception_vectors
.type exception_vectors, %object

.macro vector slot
    mov x0, #\slot
    b exception_entry
    .balign 128
.endm

exception_vectors:

    // Current EL, using SP_EL0.
    vector 0
    vector 1
    vector 2
    vector 3

    // Current EL, using SP_ELx.
    vector 4
    vector 5
    vector 6
    vector 7

    // Lower EL, executing AArch64.
    vector 8
    vector 9
    vector 10
    vector 11

    // Lower EL, executing AArch32.
    vector 12
    vector 13
    vector 14
    vector 15

.size exception_vectors, . - exception_vectors

exception_entry:
    msr daifset, #0xf

    mrs x1, esr_el3
    mrs x2, elr_el3
    mrs x3, spsr_el3
    mrs x4, far_el3

    b exception_report