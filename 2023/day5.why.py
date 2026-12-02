from collections import defaultdict
import re # Well that didn't take long.
from typing import NamedTuple
from multiprocessing.pool import Pool

class Mapping(NamedTuple):
    dest_start: int
    source_start: int
    range_length: int

mappings: defaultdict[str, defaultdict[str, list[Mapping]]] = defaultdict(lambda: defaultdict(lambda: []))

seeds: list[int] = []
seed_ranges: list[range] = []
current_source = ''
current_dest = ''

def lookup_mapping(source_type: str, dest_type: str, source_index: int) -> int:
    for mapping in mappings[source_type][dest_type]:
        if source_index >= mapping.source_start and source_index - mapping.source_start < mapping.range_length:
            return mapping.dest_start + (source_index - mapping.source_start)
    
    return source_index

#with open('day5.demoinput.txt', 'r') as fin:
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

            mappings[current_source][current_dest].append(Mapping(dest_start, source_start, range_length))

def find_location(seed: int) -> int:
    soil = lookup_mapping('seed', 'soil', seed)
    fertilizer = lookup_mapping('soil', 'fertilizer', soil)
    water = lookup_mapping('fertilizer', 'water', fertilizer)
    light = lookup_mapping('water', 'light', water)
    temp = lookup_mapping('light', 'temperature', light)
    hum = lookup_mapping('temperature', 'humidity', temp)
    loc = lookup_mapping('humidity', 'location', hum)

    return loc

def main() -> None:
    valid_locations: list[int] = []
    p = Pool()
    for seed_range in seed_ranges:
        valid_locations.append(min(p.imap_unordered(find_location, seed_range,100000)))
        print("Another one bites the soil")
    
    print(min(valid_locations))

if __name__ == '__main__':
    main()