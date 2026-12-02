from collections import Counter, deque
from math import lcm
import re
from typing import NamedTuple

class MapNode(NamedTuple):
    left: str
    right: str

full_map: dict[str, MapNode] = {}

node_re = re.compile(r'(\w+) = \((\w+), (\w+)\)')

with open('day8.input.txt', 'r') as fin:
    lines = [line.strip() for line in fin]

directions = deque(lines[0])

for line in lines:
    if match := node_re.match(line):
        full_map[match[1]] = MapNode(match[2], match[3])

step_count = 0
current_node = 'AAA'

current_nodes: list[str] = [node for node in full_map.keys() if node[-1] == 'A']
starting_nodes = current_nodes[:]

print("Starting locations are:")
print(current_nodes)

loop_lengths: list[int] = []

original_directions = directions.copy()

for i in range(len(current_nodes)):
    nodes_visited: list[str] = []
    while True:
        current_node = current_nodes[i]
        if directions[0] == 'L':
            next_node = full_map[current_node].left
        elif directions[0] == 'R':
            next_node = full_map[current_node].right
        else:
            raise Exception(f"We're off the map now! Direction was {directions[0]}.")
        
        nodes_visited.append(next_node)
        exits = Counter([node for node in nodes_visited if node[-1] == 'Z'])
        exits_visited = exits.most_common(1)
        if len(exits_visited) > 0 and exits_visited[0][1] > 1:
            print("Path",i,"hits exit",exits_visited[0][0],"2 times!")
            exit_points = [i for i, node in enumerate(nodes_visited) if node == exits_visited[0][0]]
            loop_lengths.append(exit_points[1] - exit_points[0])
            break
        
        current_nodes[i] = next_node
        directions.rotate(-1)

    
    directions = original_directions.copy()
    
print(lcm(*loop_lengths))
