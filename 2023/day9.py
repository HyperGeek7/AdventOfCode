def process_line(line: list[int]) -> int:
    all_layers: list[list[int]] = [
        line,
    ]

    while not all(num == 0 for num in all_layers[-1]):
        last_layer = all_layers[-1]
        all_layers.append(
            [last_layer[i + 1] - last_layer[i] for i in range(len(last_layer) - 1)]
        )

    all_layers[-1].append(0)
    for i, layer in enumerate(reversed(all_layers)):
        if i == 0:
            continue

        layer.append(layer[-1] + all_layers[-i][-1])

    return all_layers[0][-1]


"""
lines = [
    "0 3 6 9 12 15",
    "1 3 6 10 15 21",
    "10 13 16 21 30 45",
]
"""

with open("day9.input.txt", "r") as fin:
    lines = [line.strip() for line in fin]

input_lines = [[int(num) for num in line.split()] for line in lines]

print(input_lines)

processed_lines = [process_line(line) for line in input_lines]

print(processed_lines)
print(sum(processed_lines))
