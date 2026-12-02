import time

input = open("input.txt", "r")
text = input.read()

start_time = time.time()

order = "roygbv"

positions = { char: i for (i, char) in enumerate(order) }
waypoint_count = { char: text.count(char) for char in set(text) }

last_waypoint = 'r'
dist = 0

best_path = ""

for char in order:
    idx = order.find(last_waypoint)
    for waypoint in order[idx::-1] + order[:idx:-1]:
        if waypoint_count.get(waypoint) and waypoint_count[waypoint] > 0:
            best_path += waypoint * waypoint_count[waypoint]
            waypoint_count[waypoint] = 0
            last_waypoint = waypoint
            break


last_waypoint = 'r'
# print(best_path) damn thought sorting will not work and here we are...
for waypoint in best_path:
    n = len(positions)
    delta_dist = ((positions[waypoint] - positions[last_waypoint]) % n + n) % n
    last_waypoint = waypoint

    dist += delta_dist or n

print((time.time() - start_time) * 1000)

print(dist)
print(best_path)