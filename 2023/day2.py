from collections import defaultdict
from math import prod
import re

cube_regex = re.compile(r'(\d+) (\w+)')

lines = [
    "Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green",
    "Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue",
    "Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red",
    "Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red",
    "Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green",
]

hard_limits = {
    'red': 12,
    'green': 13,
    'blue': 14,
}

possible_total = 0
total_power = 0

with open('day2.input.txt', 'r') as fin:
    for line in fin:
    #for line in lines:
        max_counts: defaultdict[str, int] = defaultdict(lambda: 0)

        game_number, cube_counts = line.split(': ', 1)
        this_game = int(game_number.removeprefix('Game '))

        for cube_count in cube_counts.split('; '):
            for count, color in cube_regex.findall(cube_count):
                if int(count) > max_counts[color]:
                    max_counts[color] = int(count)

        game_possible = True
        for color, hard_limit in hard_limits.items():
            if max_counts[color] > hard_limit:
                game_possible = False
                break
        
        if game_possible:
            #print("Game",this_game,"is possible.")
            possible_total += this_game
        else:
            #print("Game",this_game,"is NOT possible.")
            pass
        
        this_power = prod(max_counts.values())
        #print("Game", this_game, "had power", this_power)
        total_power += this_power


print("Possible games:", possible_total)
print("Total power:", total_power)
