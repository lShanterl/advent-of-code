input = open("input.txt", "r")

positions = { char: i for (i, char) in enumerate("roygbv") }
waypoints = [c for c in input.read()]

last_waypoint = 'r'
dist = 0

for waypoint in waypoints:
    n = len(positions)
    delta_dist = ((positions[waypoint] - positions[last_waypoint]) % n + n) % n
    last_waypoint = waypoint

    dist += delta_dist or n
    

print(dist)
