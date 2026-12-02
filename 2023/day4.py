from collections import defaultdict

with open("day4.input.txt", "r") as fin:
    lines = [line.strip() for line in fin]

total_points = 0
card_counts: defaultdict[int, int] = defaultdict(lambda: 0)

for line in lines:
    card_number_str, remainder = line.split(": ", 1)
    card_number = int(card_number_str.removeprefix("Card "))

    card_counts[card_number] += 1

    winning_number_str, my_number_str = remainder.split(" | ", 1)
    winning_numbers = [
        int(number) for number in winning_number_str.split(" ") if len(number) > 0
    ]
    my_numbers = [int(number) for number in my_number_str.split(" ") if len(number) > 0]

    this_card_winners = len(
        [number for number in my_numbers if number in winning_numbers]
    )
    if this_card_winners > 0:
        this_card_points = 2 ** (this_card_winners - 1)
    else:
        this_card_points = 0

    for i in range(card_number + 1, card_number + this_card_winners + 1):
        card_counts[i] += card_counts[card_number]

    total_points += this_card_points

print(total_points, "total.")
print(sum(card_counts.values()), "total")
