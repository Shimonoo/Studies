def execute_alu(machine, op, args):
    if machine.task == 1 and op == "abs":
        address_register, source = args
        machine.memory[machine.regs[address_register]] = abs(machine.regs[source])
    elif machine.task == 2 and op == "pow":
        target_offset, exponent_offset = args
        base = machine.stack.pop()
        exponent_address = machine.stack.pop() + exponent_offset
        target = machine.stack.pop() + target_offset
        exponent = machine.memory[exponent_address]
        if exponent < 0:
            raise ValueError("Показатель степени должен быть неотрицательным")
        machine.memory[target] = pow(base, exponent)
    elif machine.task == 3 and op == "sgn":
        value = machine.memory[args[0]]
        machine.acc = (value > 0) - (value < 0)
    else:
        raise ValueError(f"Неизвестная операция {op}")
