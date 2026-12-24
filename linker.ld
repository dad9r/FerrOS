ENTRY(_start)

KERNEL_LOAD_ADDRESS = 0x80000;
STACK_SIZE = 16K;

SECTIONS
{
	. = KERNEL_LOAD_ADDRESS;
    __kernel_start = .;

	.text : ALIGN(4096)
	{
		__text_start = .;
        KEEP(*(.text.boot))
        *(.text .text.*)
        __text_end = .;
	}

	.rodata : ALIGN(4096)
	{
		__rodata_start = .;
		*(.rodata .rodata.*)
		__rodata_end = .;
	}

	.data : ALIGN(4096)
	{
		__data_start = .;
		*(.data .data.*)
		__data_end = .;
	}

	.bss (NOLOAD) : ALIGN(16)
	{
		__bss_start = .;
		*(.bss .bss.*)
		*(COMMON)
		. = ALIGN(16);
		__bss_end = .;
	}

	.stack (NOLOAD) : ALIGN(16)
	{
		__stack_bottom = .;
		. += STACK_SIZE;
		__stack_top = .;
	}

	__kernel_end = .;

	/DISCARD/ :
	{
		*(.eh_frame*)
		*(.comment*)
	}
}

ASSERT(
	_start == KERNEL_LOAD_ADDRESS,
	"Kernel entry point is not at the expected load address"
)

ASSERT(
	__bss_end >= __bss_start,
	"Invalid BSS boundaries"
)

ASSERT(
	(__bss_start % 8) == 0,
	"BSS start must be 8-byte aligned"
)

ASSERT(
	((__bss_end - __bss_start) % 8) == 0,
	"BSS size must be a multiple of 8 bytes"
)

ASSERT(
	(__stack_bottom % 16) == 0,
	"Stack bottom must be 16-byte aligned"
)

ASSERT(
	(__stack_top % 16) == 0,
	"Stack top must be 16-byte aligned"
)

ASSERT(
	STACK_SIZE > 0,
	"Stack must not be empty"
)

ASSERT(
    (__stack_top - __stack_bottom) == STACK_SIZE,
    "Unexpected stack size"
)

ASSERT(
    __stack_bottom >= __bss_end,
    "Stack overlaps BSS"
)

ASSERT(
    (exception_vectors % 2048) == 0,
    "Exception vector table must be 2048-byte aligned"
)