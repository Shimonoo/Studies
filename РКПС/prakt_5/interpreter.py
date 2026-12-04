import argparse
import csv
import json
import xml.etree.ElementTree as ET
from collections import defaultdict
from pathlib import Path

from codec import decode
from isa import ISA


class Machine:
    def __init__(self, task, binary):
        self.task = task
        self.end = len(binary)
        self.memory = defaultdict(int, enumerate(binary))
        self.regs = [0] * 128
        self.stack = []
        self.acc = 0

    def run(self):
        pc = 0
        while pc < self.end:
            op, args, pc = decode(self.task, self.memory, pc, self.end)
            self.step(op, args)

    def step(self, op, args):
        memory = self.memory
        regs = self.regs
        stack = self.stack
        if self.task == 1:
            if op == "li":
                dst, value = args
                regs[dst] = value
                return
            if op == "ld":
                dst, address_register = args
                regs[dst] = memory[regs[address_register]]
                return
            if op == "st":
                offset, address_register, src = args
                memory[regs[address_register] + offset] = regs[src]
                return
        elif self.task == 2:
            if op == "push":
                stack.append(args[0])
                return
            if op == "ld":
                stack.append(memory[args[0]])
                return
            if op == "st":
                value = stack.pop()
                address = stack.pop()
                memory[address] = value
                return
        else:
            if op == "li":
                self.acc = args[0]
                return
            if op == "ld":
                self.acc = memory[self.acc + args[0]]
                return
            if op == "st":
                memory[args[0]] = self.acc
                return
        raise ValueError(f"Команда {op} вне набора этого этапа")


def dump(task, memory, start, end, path):
    rows = [(address, memory.get(address, 0)) for address in range(start, end + 1)]
    if task == 1:
        root = ET.Element("memory")
        for address, value in rows:
            ET.SubElement(root, "cell", address=str(address)).text = str(value)
        ET.indent(root)
        ET.ElementTree(root).write(path, encoding="utf-8", xml_declaration=True)
    elif task == 2:
        with path.open("w", newline="", encoding="utf-8") as file:
            writer = csv.writer(file)
            writer.writerow(["address", "value"])
            writer.writerows(rows)
    else:
        path.write_text(json.dumps(dict(rows), indent=2) + "\n", encoding="utf-8")


def main():
    cli = argparse.ArgumentParser()
    cli.add_argument("task", type=int, choices=sorted(ISA))
    cli.add_argument("binary", type=Path)
    cli.add_argument("dump", type=Path)
    cli.add_argument("start", type=int)
    cli.add_argument("end", type=int)
    args = cli.parse_args()
    if not 0 <= args.start <= args.end:
        cli.error("Нужно 0 <= start <= end, границы включены")
    try:
        machine = Machine(args.task, args.binary.read_bytes())
        machine.run()
        dump(args.task, machine.memory, args.start, args.end, args.dump)
        print(f"Дамп: {args.dump}")
    except (OSError, ValueError, IndexError, OverflowError) as error:
        cli.exit(1, f"Ошибка выполнения: {error}\n")


if __name__ == "__main__":
    main()
