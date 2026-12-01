local start_time = os.clock()


local map = {}

local file = io.open("./input.txt", "r")

if not file then
  print("File not found")
  os.exit()
end

for line in file:lines() do
  local row = {}
  for i = 1, #line do
    row[i] = line:sub(i, i)
  end
  table.insert(map, row)
end
file:close()

local dirs = {
  {-1,  0 }, --top
  { 0,  1 }, --right
  { 1,  0 }, --bottom
  { 0, -1 }, --left
}

-- top -> right
-- right -> bottom
-- bottom -> left
-- left -> top 

local dir_idx = 1
local current_dir = dirs[1]

local guard = '^'
local x, y = 1, 1

local initial_x, initial_y = x, y

      
for i, row in ipairs(map) do
  for j, c in ipairs(row) do
    if c == guard then
      x, y = i, j
      initial_x, initial_y = i, j
      break
    end
  end
end


while true do

  local next_x = x + current_dir[1]
  local next_y = y + current_dir[2]

  if next_x < 1 or next_x > #map or next_y < 1 or next_y > #map[next_x] then
    --print(next_x, next_y)
    break
  end

  if map[next_x][next_y] == '#' then
    --print(string.format("Guard hit an obstacle at (%d, %d)", next_x, next_y))
    dir_idx = dir_idx + 1
    if dir_idx > 4 then
      dir_idx = 1
    end
    current_dir = dirs[dir_idx]
  else
    map[x][y] = '0'
    x, y = next_x, next_y
    map[x][y] = '0'
    --print(string.format("Guard moved to (%d, %d)", x, y))
  end
end

local function make_key(x,y)
    return string.format("%d,%d", x, y)
end

local function is_infinite_loop(x ,y, dirs, map, dir_idx, obstacle_x, obstacle_y)
    local current_dir = dirs[dir_idx]
    local hash_map = {}

    map[obstacle_x][obstacle_y] = '#'

    while true do
        local next_x = x + current_dir[1]
        local next_y = y + current_dir[2]

        if next_x < 1 or next_x > #map or next_y < 1 or next_y > #map[next_x] then
            --print(next_x, next_y)
            map[obstacle_x][obstacle_y] = '0'
            return false;
        end

        if(map[next_x][next_y] == '#') then
            dir_idx = dir_idx + 1
            if dir_idx > 4 then
                dir_idx = 1
            end

            current_dir = dirs[dir_idx]
        else
            local key = make_key(next_x, next_y)
            hash_map[key] = hash_map[key] or {}

            if hash_map[key][dir_idx] then
                map[obstacle_x][obstacle_y] = '0'
                return true
            end

            hash_map[key][dir_idx] = {dx = dirs[dir_idx][1], dy = dirs[dir_idx][2]}
            x,y = next_x, next_y
        end
    end
end

x, y = initial_x, initial_y
map[x][y] = '^'

current_dir = dirs[1]
dir_idx = 1

local possible_obstacles = {}

for i, row in ipairs(map) do
  for j, c in ipairs(row) do
    if(c == '0') then
        table.insert(possible_obstacles, {x = i, y = j})
    end
  end
end

print("Possible obstacles: ", #possible_obstacles)
local infinites = 0

for i, obstacle in ipairs(possible_obstacles) do
    local is_infinite = is_infinite_loop(x, y, dirs, map, 1, obstacle.x, obstacle.y)
    if is_infinite then
        infinites = infinites + 1
    end
end

local end_time = os.clock()

local time_taken = end_time - start_time

print(infinites)
print("Time taken: " .. time_taken .. " seconds")

