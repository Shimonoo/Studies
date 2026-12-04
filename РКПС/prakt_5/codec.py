from isa import ISA


def encode(task, program):
    for op, args in program:
        spec = ISA[task][op]
        word = spec.opcode
        for value, field in zip(args, spec.fields):
            word |= (value & field.mask) << field.shift
        yield word.to_bytes(spec.size, "little")
