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


def reverse_process_line(line: list[int]) -> int:
    all_layers: list[list[int]] = [
        line,
    ]

    while not all(num == 0 for num in all_layers[-1]):
        last_layer = all_layers[-1]
        all_layers.append(
            [last_layer[i + 1] - last_layer[i] for i in range(len(last_layer) - 1)]
        )

    all_layers[-1].insert(0, 0)
    for i, layer in enumerate(reversed(all_layers)):
        if i == 0:
            continue

        layer.insert(0, layer[0] - all_layers[-i][0])

    return all_layers[0][0]


with open("day9.input.txt", "r") as fin:
    lines = [line.strip() for line in fin]

input_lines = [[int(num) for num in line.split()] for line in lines]

processed_lines = [process_line(line) for line in input_lines]
reverse_processed_lines = [reverse_process_line(line) for line in input_lines]

print(sum(processed_lines))
print(sum(reverse_processed_lines))
