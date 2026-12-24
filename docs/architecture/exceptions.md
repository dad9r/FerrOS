# AArch64 Exception Handling

## Current implementation

FerrOS installs an EL3 exception vector table during early Rust kernel entry.

The vector table is aligned to 2048 bytes and contains 16 slots of 128 bytes each. Each slot identifies its exception context and category before branching to a common assembly entry point.

The assembly entry point masks DAIF, captures the exception system registers, and transfers control to a non-returning Rust diagnostic handler.

## Register contract

| Register | Handler argument |
|---|---|
| x0 | Vector slot number |
| x1 | ESR_EL3 |
| x2 | ELR_EL3 |
| x3 | SPSR_EL3 |
| x4 | FAR_EL3 |

Arguments follow AAPCS64 conventions.

The interrupted general-purpose registers are not preserved. No recoverable exception frame is constructed, and the handler does not execute ERET.

ESR_EL3 and FAR_EL3 are interpreted only when meaningful for the exception category and syndrome.

## Execution assumptions

- The processor is executing at EL3.
- The active exception stack is valid and aligned to 16 bytes.
- Only the primary core executes kernel code.
- UART diagnostics require successful prior UART initialization.
- Fatal exception and panic handlers never resume normal execution.
- Emergency UART access bypasses normal peripheral ownership.

## Fatal error behavior

Panic and exception reporting share an emergency UART path.

A fatal-entry guard prevents repeated diagnostic attempts after the guard has been reached. If the UART is unavailable or fatal reporting is already active, the processor halts without attempting further output.

## Known limitations

- No exception recovery or context restoration.
- No dedicated exception stack.
- No interrupt dispatch or acknowledgment.
- No complete nested-exception protection.
- UART polling waits are unbounded.
- Exceptions before vector installation are not handled.
- Physical Raspberry Pi exception behavior remains unverified.

These limitations are intentional during early kernel bring-up.