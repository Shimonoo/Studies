from pathlib import Path

from assembler import parse
from isa import ISA


CASES = [
    (1, "asm", [(26, 28, 43), (46, 9, 55), (49, 238, 60, 20), (59, 23, 65)]),
    (2, "json", [(24, 38), (46, 309), (38,), (61, 180, 1)]),
    (3, "csv", [(143, 635), (227, 517), (251, 32), (48, 739)]),
]

for task, extension, expected in CASES:
    source = Path(f"examples/spec{task}.{extension}").read_text()
    program = parse(task, source)
    assert [(ISA[task][op].opcode, *args) for op, args in program] == expected
    print(f"Задача {task}: поля всех 4 команд совпали")
