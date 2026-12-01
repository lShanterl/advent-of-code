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
  
        
  for i, row in ipairs(map) do
    for j, c in ipairs(row) do
      if c == guard then
        x, y = i, j
        break
      end
    end
  end

  while true do

    local next_x = x + current_dir[1]
    local next_y = y + current_dir[2]
  
    if next_x < 1 or next_x > #map or next_y < 1 or next_y > #map[next_x] then
      print(next_x, next_y)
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
      map[x][y] = 'x'
      x, y = next_x, next_y
      map[x][y] = guard
      --print(string.format("Guard moved to (%d, %d)", x, y))
    end
  end

  local count = 1

  for i, row in ipairs(map) do
    for j, c in ipairs(row) do
      if c == 'x' then
        count = count + 1
      end
    end
  end

  print(count)