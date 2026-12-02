with open("day11.input.txt", "r") as fin:
    lines = [line.strip() for line in fin if len(line.strip()) > 0]

blank_rows = [y for y, line in enumerate(lines) if "#" not in line]
blank_columns = [
    x for x in range(len(lines[0])) if all(line[x] != "#" for line in lines)
]

galaxy_coords: list[tuple[int, int]] = [
    (x, y) for y, line in enumerate(lines) for x, char in enumerate(line) if char == "#"
]

pair_distances: list[int] = []

for first_galaxy in galaxy_coords[:]:
    galaxy_coords.remove(first_galaxy)
    for second_galaxy in galaxy_coords:
        y_range = range(
            min(first_galaxy[1], second_galaxy[1]),
            max(first_galaxy[1], second_galaxy[1]),
        )
        x_range = range(
            min(first_galaxy[0], second_galaxy[0]),
            max(first_galaxy[0], second_galaxy[0]),
        )

        dist = len(x_range) + len(y_range)

        for row in blank_rows:
            if row in y_range:
                dist += 999999

        for col in blank_columns:
            if col in x_range:
                dist += 999999

        pair_distances.append(dist)

print(sum(pair_distances))
