from dataclasses import dataclass


@dataclass(frozen=True)
class Field:
    shift: int
    width: int
    signed: bool = False

    @property
    def mask(self):
        return (1 << self.width) - 1

    def fits(self, value):
        if not self.signed:
            return 0 <= value <= self.mask
        limit = 1 << (self.width - 1)
        return -limit <= value < limit


@dataclass(frozen=True)
class Spec:
    opcode: int
    size: int
    fields: tuple


ISA = {
    1: {
        "li": Spec(26, 6, (Field(6, 7), Field(13, 27, True))),
        "ld": Spec(46, 6, (Field(6, 7), Field(13, 7))),
        "st": Spec(49, 6, (Field(6, 15), Field(21, 7), Field(28, 7))),
        "abs": Spec(59, 6, (Field(6, 7), Field(13, 7))),
    },
    2: {
        "push": Spec(24, 2, (Field(6, 8),)),
        "ld": Spec(46, 5, (Field(6, 31),)),
        "st": Spec(38, 1, ()),
        "pow": Spec(61, 4, (Field(6, 11), Field(17, 11))),
    },
    3: {
        "li": Spec(143, 5, (Field(8, 31, True),)),
        "ld": Spec(227, 3, (Field(8, 11),)),
        "st": Spec(251, 5, (Field(8, 31),)),
        "sgn": Spec(48, 5, (Field(8, 31),)),
    },
}
OP_BITS = {1: 6, 2: 6, 3: 8}
