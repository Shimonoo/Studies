from pathlib import Path

from assembler import parse
from codec import decode, encode

CASES = [
    (1, "asm", [(26, 28, 43), (46, 9, 55), (49, 238, 60, 20), (59, 23, 65)],
     ["1A 67 05 00 00 00", "6E E2 06 00 00 00", "B1 3B 80 47 01 00", "FB 25 08 00 00 00"]),
    (2, "json", [(24, 38), (46, 309), (38,), (61, 180, 1)],
     ["98 09", "6E 4D 00 00 00", "26", "3D 2D 02 00"]),
    (3, "csv", [(143, 635), (227, 517), (251, 32), (48, 739)],
     ["8F 7B 02 00 00", "E3 05 02", "FB 20 00 00 00", "30 E3 02 00 00"]),
]

for task, extension, expected_fields, expected_bytes in CASES:
    from isa import ISA

    source = Path(f"examples/spec{task}.{extension}").read_text()
    program = parse(task, source)
    assert [(ISA[task][op].opcode, *args) for op, args in program] == expected_fields
    assert list(encode(task, program)) == [bytes.fromhex(value) for value in expected_bytes]
    raw = b"".join(encode(task, program))
    pc = 0
    for expected in program:
        op, args, pc = decode(task, raw, pc, len(raw))
        assert (op, args) == expected
    assert pc == len(raw)
    print(f"Задача {task}: поля и все 4 последовательности байтов совпали")
