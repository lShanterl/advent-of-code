local start_time = os.clock()

local map = {}

local file = io.open("./input.txt", "r")

if not file then
  print("File not found")
  os.exit()
end

-- populate the map
for line in file:lines() do
  local row = {}
  for i = 1, #line do
    row[i] = line:sub(i, i)
  end
  table.insert(map, row)
end
file:close()

-- self explanatory I think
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

local function get_guard_position(map,guard)
  
  for i, row in ipairs(map) do
    for j, c in ipairs(row) do
      if c == guard then
        return i, j
      end
    end
  end
  return -1, -1
end 

local function make_key(x,y, dir_idx)
  return x * 140 + y + dir_idx * 140 * 140;
end

local function make_key_without_dir(x,y)
  return x * 140 + y;
end

local function get_obstacles_in_path(map, dirs, x, y, dir_idx)
  local possible_obstacles = {}
  local seen_positions = {}

  while true do

    local next_x = x + current_dir[1]
    local next_y = y + current_dir[2]
  
    if next_x < 1 or next_x > #map or next_y < 1 or next_y > #map[next_x] then
      --print(next_x, next_y)
      break
    end
  
    if map[next_x][next_y] == '#' then
      dir_idx = dir_idx % 4 + 1
      current_dir = dirs[dir_idx]
    else
      local position_key = make_key_without_dir(next_x, next_y)

      if not seen_positions[position_key] then
        table.insert(possible_obstacles, { x = next_x, y = next_y, dir_idx = dir_idx })
        seen_positions[position_key] = true
      end

      map[x][y] = '0'
      x, y = next_x, next_y
      map[x][y] = '0'
    end
  end

  return possible_obstacles
end

local function is_infinite_loop(x ,y, dirs, map, dir_idx, obstacle_x, obstacle_y)
    local current_dir = dirs[dir_idx]
    local hash_map = {}

    map[obstacle_x][obstacle_y] = '#'

    while true do
        local next_x = x + current_dir[1]
        local next_y = y + current_dir[2]

        if next_x < 1 or next_x > #map or next_y < 1 or next_y > #map[next_x] then
            map[obstacle_x][obstacle_y] = '0'
            return false;
        end

        if(map[next_x][next_y] == '#') then
            dir_idx = dir_idx % 4 + 1

            current_dir = dirs[dir_idx]
        else
            local key = make_key(next_x, next_y, dir_idx)

            if hash_map[key] ~= nil then
                map[obstacle_x][obstacle_y] = '0'
                return true
            end

            hash_map[key] = true;
            x,y = next_x, next_y
        end
    end
end


current_dir = dirs[1]
dir_idx = 1

local gx, gy = get_guard_position(map, guard)
map[gx][gy] = guard

local possible_obstacles = get_obstacles_in_path(map, dirs, gx, gy, dir_idx)


print("Possible obstacles: ", #possible_obstacles)
local infinites = 0

for i, obstacle in ipairs(possible_obstacles) do
    local previous_x, previous_y = gx, gy
    gx, gy = obstacle.x, obstacle.y

    local is_infinite = is_infinite_loop(previous_x, previous_y, dirs, map, obstacle.dir_idx, obstacle.x, obstacle.y)
    if is_infinite then
        infinites = infinites + 1
    end
end

local end_time = os.clock()

local time_taken = end_time - start_time

print(infinites)
print("Time taken: " .. time_taken .. " seconds")