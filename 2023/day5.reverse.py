from collections import defaultdict
import re # Well that didn't take long.
from typing import NamedTuple

from rich.progress import track

class Mapping(NamedTuple):
    dest_start: int
    source_start: int
    range_length: int

mappings: defaultdict[str, list[Mapping]] = defaultdict(lambda: [])

seeds: list[int] = []
current_source = ''
current_dest = ''

def reverse_lookup(dest_type: str, dest_index: int) -> int:
    for mapping in mappings[dest_type]:
        if dest_index >= mapping.dest_start and dest_index - mapping.dest_start < mapping.range_length:
            return mapping.source_start + (dest_index - mapping.dest_start)
    
    return dest_index

seed_ranges: list[range] = []

with open('day5.input.txt', 'r') as fin:
    for line in fin:
        if line.startswith('seeds:'):
            for seed_range in re.findall(r'(\d+) (\d+)', line):
                start_seed = int(seed_range[0])
                range_length = int(seed_range[1])
                seed_ranges.append(range(start_seed, start_seed + range_length))
            continue


        if match := re.match(r'(\w+)-to-(\w+) map:', line):
            current_source = match.group(1)
            current_dest = match.group(2)
            continue

        if match := re.match(r'(\d+) (\d+) (\d+)', line):
            dest_start = int(match.group(1))
            source_start = int(match.group(2))
            range_length = int(match.group(3))

            mappings[current_dest].append(Mapping(dest_start, source_start, range_length))

valid_locations: list[int] = []

for loc in track(range(100000000)):
    hum = reverse_lookup('location', loc)
    temp = reverse_lookup('humidity', hum)
    light = reverse_lookup('temperature', temp)
    water = reverse_lookup('light', light)
    fertilizer = reverse_lookup('water', water)
    soil = reverse_lookup('fertilizer', fertilizer)
    seed = reverse_lookup('soil', soil)

    if any(seed in seed_range for seed_range in seed_ranges):
        print(loc)
        exit()


print("Mission failed, we'll get 'em next time.")
exit()
