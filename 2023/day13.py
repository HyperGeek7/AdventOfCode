from typing import Optional

with open("day13.input.txt", "r") as fin:
    lines = [line.strip() for line in fin]


def smudge_compare(lines_above: list[str], lines_below: list[str]) -> bool:
    total_diffs = 0

    for i in range(len(lines_above)):
        this_above = int(lines_above[i].replace(".", "0").replace("#", "1"), 2)
        this_below = int(lines_below[i].replace(".", "0").replace("#", "1"), 2)

        comparison = this_above ^ this_below
        total_diffs += bin(comparison).count("1")

    return total_diffs == 1


def process_pattern(pattern: list[str]) -> Optional[int]:
    for i in range(1, len(pattern)):
        lines_above = pattern[:i][::-1]
        lines_below = pattern[i:]
        mirror_length = min(len(lines_above), len(lines_below))
        # if lines_above[:mirror_length] == lines_below[:mirror_length]:
        if smudge_compare(lines_above[:mirror_length], lines_below[:mirror_length]):
            return i * 100

    return None


def process_rotated_pattern(pattern: list[str]) -> Optional[int]:
    rotated_pattern: list[str] = []

    for i in range(len(pattern[0])):
        rotated_pattern.append("".join(line[i] for line in pattern))

    processed_val = process_pattern(rotated_pattern)

    if processed_val is not None:
        return processed_val // 100
    return None


mirror_columns: list[int] = []
current_pattern: list[str] = []
for line in lines:
    if len(line):
        current_pattern.append(line)
    else:
        mirror_row = process_rotated_pattern(current_pattern)
        if mirror_row is not None:
            mirror_columns.append(mirror_row)
        mirror_column = process_pattern(current_pattern)
        if mirror_column is not None:
            mirror_columns.append(mirror_column)

        current_pattern = []

if len(current_pattern):
    mirror_row = process_rotated_pattern(current_pattern)
    if mirror_row is not None:
        mirror_columns.append(mirror_row)
    mirror_column = process_pattern(current_pattern)
    if mirror_column is not None:
        mirror_columns.append(mirror_column)


print(mirror_columns)
print(sum(mirror_columns))
