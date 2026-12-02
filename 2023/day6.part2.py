import re
from math import ceil, floor, prod, sqrt

def calculate_solutions(this_time: int, this_target: int) -> int:
    solutions: list[float] = []

    solutions.append((-this_time + sqrt((this_time**2) + (4 * -this_target))) / -2)
    if solutions[0] == int(solutions[0]):
        solutions[0] += 1

    solutions.append((-this_time - sqrt((this_time**2) + (4 * -this_target))) / -2)
    if solutions[1] == int(solutions[1]):
        solutions[1] -= 1

    int_solutions: tuple[int, int] = (
        ceil(min(solutions)),
        floor(max(solutions))
    )

    possible_solutions = int_solutions[1] - int_solutions[0] + 1
    print("Race", race_num + 1, "has", possible_solutions, "solutions")

    return possible_solutions

with open('day6.input.txt', 'r') as fin:
    lines = [line.strip() for line in fin]

times = [int(match) for match in re.findall(r'\d+', lines[0])]
targets = [int(match) for match in re.findall(r'\d+', lines[1])]

the_grand_time = int(''.join(str(time) for time in times))
the_grand_target = int(''.join(str(target) for target in targets))

print('Surprise! The race is actually', the_grand_time, 'seconds long, distance is', the_grand_target)

all_solution_counts: list[int] = []

for race_num in range(len(times)):
    this_time = times[race_num]
    this_target = targets[race_num]

    all_solution_counts.append(calculate_solutions(this_time, this_target))

print(prod(all_solution_counts))

print('But the actual number of solutions is',calculate_solutions(the_grand_time, the_grand_target))