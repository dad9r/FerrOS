.section .text.vectors, "ax"
.balign 2048

.global exception_vectors
.type exception_vectors, %object

.macro vector handler
    b \handler
    .balign 128
.endm

exception_vectors:

    // Current EL, using SP_EL0.
    vector exception_unhandled
    vector exception_unhandled
    vector exception_unhandled
    vector exception_unhandled

    // Current EL, using SP_ELx.
    vector exception_sync_current_spx
    vector exception_unhandled
    vector exception_unhandled
    vector exception_unhandled

    // Lower EL, executing AArch64.
    vector exception_unhandled
    vector exception_unhandled
    vector exception_unhandled
    vector exception_unhandled

    // Lower EL, executing AArch32.
    vector exception_unhandled
    vector exception_unhandled
    vector exception_unhandled
    vector exception_unhandled

.size exception_vectors, . - exception_vectors

exception_sync_current_spx:
    msr daifset, #0xf
1:
    wfe
    b 1b

exception_unhandled:
    msr daifset, #0xf
2:
    wfe
    b 2b