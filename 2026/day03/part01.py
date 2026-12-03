with open("input.txt") as f:
    map = [l.strip() for l in f.readlines()]

trees_coordinates = {
    (r, c)
    for r, row in enumerate(map)
    for c, char in enumerate(row)
    if char == '#'
}

squares = 0

for r1, c1 in trees_coordinates:
    for r2, c2 in trees_coordinates:
        if r1 < r2 and (c2 - c1) == (r2 - r1):
            if (r1,c2) in trees_coordinates and (r2, c1) in trees_coordinates:
                squares += 1


print(squares)
        