from collections import defaultdict
from math import prod
import re  # He can't keep getting away with this.

"""
lines = [
    "467..114..",
    "...*......",
    "..35..633.",
    "......#...",
    "617*......",
    ".....+.58.",
    "..592.....",
    "......755.",
    "...$.*....",
    ".664.598..",
]
"""

with open("day3.input.txt", "r") as fin:
    lines = [line.strip() for line in fin]

found_numbers: list[int] = []
gears: defaultdict[tuple[int, int], list[int]] = defaultdict(list)

for i in range(len(lines)):
    line = lines[i]
    for number_match in re.finditer(r"\d+", line):
        this_number = int(number_match.group())
        found_symbol = False
        for y in range(i - 1, i + 2):
            if found_symbol:
                break
            if y < 0 or y >= len(lines):
                continue
            for x in range(number_match.start() - 1, number_match.end() + 1):
                if x < 0 or x >= len(line):
                    continue
                if lines[y][x] == "*":
                    gears[(x, y)].append(this_number)
                if lines[y][x] != "." and not lines[y][x].isnumeric():
                    found_numbers.append(this_number)
                    found_symbol = True
                    break

ratio_gears = [prod(this_list) for this_list in gears.values() if len(this_list) == 2]

print(sum(found_numbers))
print(sum(ratio_gears))
