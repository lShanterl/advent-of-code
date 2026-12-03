with open("input.txt") as f:
    map = [list(l.strip()) for l in f.readlines()]

trees_coordinates = {
    (r, c)
    for r, row in enumerate(map)
    for c, char in enumerate(row)
    if char == '#'
}

squares = 0

for x1, y1 in trees_coordinates:
    for x2, y2 in trees_coordinates:
        if(x1, y1) == (x2, y2): continue
        dx = x2 - x1
        dy = y2 - y1

        if(x2 + dy, y2-dx) in trees_coordinates and (x1 + dy, y1 - dx) in trees_coordinates:
            squares += 1

print(squares // 4)