#!/usr/bin/env python3


def parse_input(input_line: str) -> tuple[list[str], list[tuple[int, int]]]:
    result: list[str] = []
    blank_spaces: list[tuple[int, int]] = []
    file_id = 1
    placing_file = True
    pos = 0

    for length_char in input_line:
        file_length = int(length_char)
        if not placing_file:
            placing_file = True
            if file_length > 0:
                result.extend(chr(0) * file_length)
                blank_spaces.append((pos, file_length))
                pos += file_length
            continue

        placing_file = False
        result.extend(chr(file_id) * file_length)
        file_id += 1
        pos += file_length

    return result, blank_spaces


def part1(input_state: list[str], blank_spaces: list[tuple[int, int]]) -> int:
    # We're effectively going to be grabbing chunks off the end of the input,
    # in reverse order, to shove into open spots in the string.
    # This would be relatively easy to get with slice notation (i.e. [:-4:-1])
    # but if I'm maintaining it in a separate variable, I might as well just
    # start with it reversed.
    compressed_input: str = "".join(
        reversed([input_char for input_char in input_state if input_char != chr(0)])
    )

    while len(blank_spaces) and len(compressed_input):
        blank_pos, blank_length = blank_spaces.pop(0)

        if blank_pos > len(input_state):
            break

        insert_string = compressed_input[:blank_length]
        compressed_input = compressed_input[blank_length:]

        while len(insert_string) < blank_length:
            insert_string += chr(0)

        input_state[blank_pos : blank_pos + blank_length] = insert_string
        extra_length = input_state[-blank_length:].count(chr(0))
        input_state = input_state[: -(blank_length + extra_length)]

        # print("".join(input_state))

    print(input_state)
    result = 0
    for i, char in enumerate(input_state):
        if char == chr(0):
            print("Fiesta~!", i)
            break
        result += i * (ord(char) - 1)
    return result


def part1_brute_force(input_state: list[str]) -> int:
    while True:
        while input_state[-1] == chr(0):
            input_state.pop()
        try:
            next_blank = input_state.index(chr(0))
            replace_char = input_state.pop()
            input_state[next_blank] = replace_char
        except ValueError:
            break

    result = 0
    for i, char in enumerate(input_state):
        if char == chr(0):
            print("Fiesta~!", i)
            break
        result += i * (ord(char) - 1)
    return result


def main():
    with open("day09.input.txt") as fin:
        input_line = fin.readline().strip()
        input_state, blank_spaces = parse_input(input_line)
        print(part1_brute_force(input_state.copy()))


if __name__ == "__main__":
    main()
