define stack-fill
    python
inferior = gdb.selected_inferior()
previous_language = gdb.parameter("language")

try:
    gdb.execute("set language c", to_string=True)
    ss = int(gdb.parse_and_eval("(unsigned long)&__stack_bottom"))
    se = int(gdb.parse_and_eval("(unsigned long)&__stack_top"))
finally:
    gdb.execute(
        f"set language {previous_language}",
        to_string=True
    )

inferior.write_memory(ss, b"\x5a" * (se - ss))

print(f"Filled {se - ss} bytes at {ss:#x} with 0x5a")
    end
end

document stack-fill
Fill the reserved kernel stack with a watermark pattern.
Only use before startup establishes and uses the stack.
end

define stack-usage
    python
inferior = gdb.selected_inferior()
previous_language = gdb.parameter("language")

try:
    gdb.execute("set language c", to_string=True)
    ss = int(gdb.parse_and_eval("(unsigned long)&__stack_bottom"))
    se = int(gdb.parse_and_eval("(unsigned long)&__stack_top"))
finally:
    gdb.execute(
        f"set language {previous_language}",
        to_string=True
    )

stack = bytes(inferior.read_memory(ss, se - ss))

first_modified = next(
    (i for i, b in enumerate(stack) if b != 0x5a),
    len(stack)
)

lowest_modified = ss + first_modified
used = se - lowest_modified
capacity = se - ss

print(f"Stack bottom:        {ss:#x}")
print(f"Stack top:           {se:#x}")
print(f"Lowest modification: {lowest_modified:#x}")
print(f"Used span:           {used} bytes")
print(f"Untouched prefix:    {capacity - used} bytes")
print(f"Utilization:         {100 * used / capacity:.2f}%")
    end
end

document stack-usage
Report the observed stack watermark.
Requires stack-fill before kernel execution.
end