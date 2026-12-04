import argparse
import csv
import io
import json
import re
from pathlib import Path

from codec import encode
from isa import ISA


def rows(task, source):
    if task == 2:
        data = json.loads(source)
        if not isinstance(data, list):
            raise ValueError("Ожидается JSON-массив команд")
        for item in data:
            if not isinstance(item, list) or not item:
                raise ValueError("Команда должна быть непустым JSON-массивом")
            yield item
    elif task == 3:
        for row in csv.reader(io.StringIO(source), strict=True):
            if any(field.strip() for field in row):
                yield [field.strip() for field in row]
    else:
        for line in source.splitlines():
            line = line.split("#", 1)[0].strip()
            if not line:
                continue
            op, *tail = line.split(maxsplit=1)
            yield [op, *[arg.strip() for arg in tail[0].split(",")]] if tail else [op]


REGISTER_ARGS = {"li": {0}, "ld": {0, 1}, "st": {1, 2}, "abs": {0, 1}}


def parse(task, source):
    program = []
    for index, (op, *args) in enumerate(rows(task, source), 1):
        if not isinstance(op, str) or op not in ISA[task]:
            raise ValueError(f"Команда {index}: неизвестная мнемоника {op!r}")
        spec = ISA[task][op]
        if len(args) != len(spec.fields):
            raise ValueError(f"Команда {index}: {op} ожидает {len(spec.fields)} арг.")
        values = []
        for position, (arg, field) in enumerate(zip(args, spec.fields)):
            if task == 1 and position in REGISTER_ARGS[op]:
                if not re.fullmatch(r"r[0-9]+", arg):
                    raise ValueError(f"Команда {index}: ожидался регистр rN")
                arg = arg[1:]
            if task == 2 and type(arg) is not int:
                raise ValueError(f"Команда {index}: JSON-операнд должен быть целым")
            value = int(arg)
            if not field.fits(value):
                raise ValueError(f"Команда {index}: аргумент {value} вне поля")
            values.append(value)
        program.append((op, tuple(values)))
    return program


def show_ir(task, program):
    for op, args in program:
        spec = ISA[task][op]
        values = (spec.opcode, *(value & field.mask for value, field in zip(args, spec.fields)))
        print(", ".join(f"{name}={value}" for name, value in zip("ABCD", values)))


def main():
    cli = argparse.ArgumentParser()
    cli.add_argument("task", type=int, choices=sorted(ISA))
    cli.add_argument("source", type=Path)
    cli.add_argument("output", type=Path)
    cli.add_argument("--test", choices=["ir", "bytes"])
    args = cli.parse_args()
    try:
        program = parse(args.task, args.source.read_text(encoding="utf-8"))
        if args.test == "ir":
            show_ir(args.task, program)
            return
        chunks = list(encode(args.task, program))
        binary = b"".join(chunks)
        args.output.write_bytes(binary)
        print(f"Размер: {len(binary)} байт")
        if args.test == "bytes":
            for chunk in chunks:
                print(", ".join(f"0x{byte:02X}" for byte in chunk))
    except (OSError, ValueError, csv.Error) as error:
        cli.exit(1, f"Ошибка: {error}\n")


if __name__ == "__main__":
    main()
