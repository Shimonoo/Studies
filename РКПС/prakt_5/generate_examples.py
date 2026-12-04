import csv
import json
import sys
from pathlib import Path


EXT = {1: "asm", 2: "json", 3: "csv"}
INPUT = {1: 1000, 2: 180, 3: 1000}
OUTPUT = {1: 1100, 2: 200, 3: 1100}


def write(task, name, rows):
    path = Path("examples") / f"{name}{task}.{EXT[task]}"
    if task == 1:
        with path.open("w", encoding="utf-8") as file:
            for op, *args in rows:
                file.write(f"{op} " + ", ".join(map(str, args)) + "\n")
    elif task == 2:
        path.write_text(json.dumps(rows, indent=2) + "\n", encoding="utf-8")
    else:
        with path.open("w", newline="", encoding="utf-8") as file:
            csv.writer(file, lineterminator="\n").writerows(rows)


def initialize(task, values):
    base = INPUT[task]
    rows = [("li", "r0", base)] if task == 1 else []
    for i, value in enumerate(values):
        if task == 1:
            rows.extend([("li", "r1", value), ("st", i, "r0", "r1")])
        elif task == 2:
            rows.extend([("push", base + i), ("push", value), ("st",)])
        else:
            rows.extend([("li", value), ("st", base + i)])
    return rows


def copy_program(task, values):
    rows = initialize(task, values)
    src = INPUT[task]
    dst = OUTPUT[task]
    for i in range(len(values)):
        if task == 1:
            rows.extend([
                ("li", "r2", src + i), ("ld", "r3", "r2"),
                ("li", "r4", dst), ("st", i, "r4", "r3"),
            ])
        elif task == 2:
            rows.extend([("push", dst + i), ("ld", src + i), ("st",)])
        else:
            rows.extend([("li", src), ("ld", i), ("st", dst + i)])
    return rows


def create_copies():
    for task in EXT:
        write(task, "copy", copy_program(task, [7, 0, 4]))


if __name__ == "__main__":
    create_copies()


def alu_program(task, values, exponent=153):
    rows = initialize(task, values)
    src = INPUT[task]
    if task == 2:
        exponent_address = 190
        rows.extend([("push", exponent_address), ("push", exponent), ("st",)])
    for i in range(len(values)):
        if task == 1:
            rows.extend([
                ("li", "r2", src + i), ("ld", "r3", "r2"),
                ("li", "r4", OUTPUT[task] + i), ("abs", "r4", "r3"),
            ])
        elif task == 2:
            rows.extend([
                ("push", src), ("push", exponent_address - 1),
                ("ld", src + i), ("pow", i, 1),
            ])
        else:
            rows.extend([("sgn", src + i), ("st", src + i)])
    return rows


def create_alu():
    write(1, "alu", alu_program(1, [-7]))
    write(2, "alu", alu_program(2, [2], 3))
    write(3, "alu", alu_program(3, [-7]))


if __name__ == "__main__":
    create_alu()


VECTORS = {
    1: [[-8, -3, 0, 1, -1, 7, -21, 42],
        [1, 2, 3, 4, 5, 6, 7, 8],
        [-1, -2, -3, -4, -5, -6, -7, -8]],
    2: [[0, 1, 2, 3, 4, 5, 6, 7],
        [8, 7, 6, 5, 4, 3, 2, 1],
        [1, 1, 0, 0, 2, 2, 3, 3]],
    3: [[-7, 0, 8, -2, 3],
        [-1, -4, -9, -10, 0],
        [1, 2, 0, 4, 5]],
}


def create_vectors():
    for task, vectors in VECTORS.items():
        for number, vector in enumerate(vectors, 1):
            write(task, f"vector{number}_", alu_program(task, vector))


if __name__ == "__main__":
    create_vectors()
