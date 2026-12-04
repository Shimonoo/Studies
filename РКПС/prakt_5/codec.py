from isa import ISA, OP_BITS


def encode(task, program):
    for op, args in program:
        spec = ISA[task][op]
        word = spec.opcode
        for value, field in zip(args, spec.fields):
            word |= (value & field.mask) << field.shift
        yield word.to_bytes(spec.size, "little")


def decode(task, memory, pc, end):
    opcode = memory[pc] & ((1 << OP_BITS[task]) - 1)
    entries = ISA[task]
    for op, spec in entries.items():
        if spec.opcode == opcode:
            break
    else:
        raise ValueError(f"Неизвестный опкод {opcode} по адресу {pc}")
    if pc + spec.size > end:
        raise ValueError(f"Оборванная команда по адресу {pc}")
    word = int.from_bytes(bytes(memory[i] for i in range(pc, pc + spec.size)), "little")
    args = []
    for field in spec.fields:
        value = (word >> field.shift) & field.mask
        if field.signed and value & (1 << (field.width - 1)):
            value -= 1 << field.width
        args.append(value)
    return op, tuple(args), pc + spec.size
