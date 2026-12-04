import csv
import json
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

from generate_examples import EXT, OUTPUT

DUMP_EXT = {1: "xml", 2: "csv", 3: "json"}


def check(task, name, start, expected):
    out = Path("out")
    out.mkdir(exist_ok=True)
    source = Path("examples") / f"{name}{task}.{EXT[task]}"
    binary = out / f"{source.stem}.bin"
    dump = out / f"{source.stem}.{DUMP_EXT[task]}"
    for script, *args in [
        ("assembler.py", task, source, binary),
        ("interpreter.py", task, binary, dump, start, start + len(expected) - 1),
    ]:
        subprocess.run([sys.executable, script, *map(str, args)], check=True, stdout=subprocess.PIPE)
    if task == 1:
        actual = {int(cell.attrib["address"]): int(cell.text) for cell in ET.parse(dump).getroot()}
    elif task == 2:
        with dump.open(newline="") as file:
            actual = {int(row["address"]): int(row["value"]) for row in csv.DictReader(file)}
    else:
        actual = {int(addr): value for addr, value in json.loads(dump.read_text()).items()}
    wanted = dict(enumerate(expected, start))
    if actual != wanted:
        raise AssertionError(f"{dump}: {actual} != {wanted}")
    print(f"{dump}: OK — {list(actual.values())}")


def copies():
    for task in EXT:
        check(task, "copy", OUTPUT[task], [7, 0, 4])


if __name__ == "__main__":
    copies()


def alu():
    from generate_examples import INPUT

    check(1, "alu", OUTPUT[1], [7])
    check(2, "alu", INPUT[2], [8])
    check(3, "alu", INPUT[3], [-1])


if __name__ == "__main__":
    alu()
