from collections import defaultdict
import re


class Lens:
    label: str
    power: int

    def __init__(self, label: str, power: int = 0):
        self.label = label
        self.power = power

    def __eq__(self, other):
        if not isinstance(other, Lens):
            raise NotImplementedError("What are you even doing?")

        return self.label == other.label

    def __str__(self):
        return f"[{self.label} {self.power}]"


def hash_string(input_str: str) -> int:
    final_value = 0

    for char in input_str.encode("ascii"):
        final_value += char
        final_value *= 17
        final_value %= 256

    return final_value


boxes: defaultdict[int, list[Lens]] = defaultdict(lambda: [])

with open("day15.input.txt", "r") as fin:
    input_str = fin.read()

for instr in input_str.split(","):
    matches = re.match(r"(\w+)([=-])(\d+)?", instr)
    if not matches:
        continue
    label, operation, power = matches.groups()

    box_no = hash_string(label)

    if operation == "-":
        try:
            boxes[box_no].remove(Lens(label))
        except ValueError:
            pass
    else:
        power = int(power)
        new_lens = Lens(label, power)

        try:
            i = boxes[box_no].index(new_lens)
            boxes[box_no][i] = new_lens
        except ValueError:
            boxes[box_no].append(new_lens)

lens_powers: list[int] = []

for box, lenses in boxes.items():
    if len(lenses) == 0:
        continue
    print("Box", box, "[", ", ".join(str(lens) for lens in lenses), "]")

    for i, lens in enumerate(lenses):
        lens_powers.append((box + 1) * (i + 1) * (lens.power))

print(lens_powers)
print(sum(lens_powers))
