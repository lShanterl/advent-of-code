#include <iostream>
#include <string>
#include <vector>
#include <fstream>
#include <chrono>
#include <unordered_map>

struct CustomHasher
{
    std::size_t operator()(const std::vector<std::string>& s) const noexcept
    {
        std::size_t h1 = 0;
        std::hash<std::string> hasher{};

        for (const auto& line : s)
                h1 = hasher(line) ^ (h1 << 1);

        return h1;
    }
};
struct CustomEqual
{
	bool operator()(const std::vector<std::string>& lhs, const std::vector<std::string>& rhs) const
	{
		return lhs == rhs;
	}
};

void go_north(std::vector<std::string>& lines)
{
	for (int i = 1; i < lines.size(); ++i)
		for (int j = 0; j < lines[i].size(); ++j)
		{
			if (lines[i][j] == 'O')
			{
				int k = i;

				while (k > 0 && lines[k - 1][j] == '.')
				{
					std::swap(lines[k - 1][j], lines[k][j]);
					k--;
				}
			}
		}
}
void go_south(std::vector<std::string>& lines)
{
	for (int i = lines.size() - 2; i >= 0; --i)
		for (int j = 0; j < lines[i].size(); ++j)
		{
			if (lines[i][j] == 'O')
			{
				int k = i;

				while (k < lines.size() - 1 && lines[k + 1][j] == '.')
				{
					std::swap(lines[k + 1][j], lines[k][j]);
					k++;
				}
			}
		}
}
void go_east(std::vector<std::string>& lines)
{
	for (int i = 0; i < lines.size(); ++i)
		for (int j = lines[i].size() - 2; j >= 0; --j)
		{
			if (lines[i][j] == 'O')
			{
				int k = j;

				while (k < lines[i].size() - 1 && lines[i][k + 1] == '.')
				{
					std::swap(lines[i][k + 1], lines[i][k]);
					k++;
				}
			}
		}
}
void go_west(std::vector<std::string>& lines)
{
	for (int i = 0; i < lines.size(); ++i)
		for (int j = 1; j < lines[i].size(); ++j)
		{
			if (lines[i][j] == 'O')
			{
				int k = j;

				while (k > 0 && lines[i][k - 1] == '.')
				{
					std::swap(lines[i][k - 1], lines[i][k]);
					k--;
				}
			}
		}
}

std::pair<uint_fast64_t, uint_fast64_t> get_loop_length(std::vector<std::string>& lines)
{
	std::unordered_map<std::vector<std::string>, int, CustomHasher, CustomEqual> map{};

	map.emplace(lines, 0);

	for(uint_fast64_t i = 1; i < 1000000000; ++i)
	{
		go_north(lines);
		go_west(lines);
		go_south(lines);
		go_east(lines);

		if (map.contains(lines))
			return std::make_pair(i,i - map[lines]);
		map.try_emplace(lines, i);
	}
	return std::make_pair(0,0);
}

int main()
{
	auto start = std::chrono::high_resolution_clock::now();

	std::string line{};
	std::vector<std::string> lines{};

	std::ifstream file("input.txt");

	while (std::getline(file, line)) lines.push_back(line);
	file.close();

	int sum{};

	std::pair< uint_fast64_t, uint_fast64_t> loop_length = get_loop_length(lines);

	for (int i = 0; i < (1000000000 - loop_length.first) % loop_length.second; ++i)
	{
		go_north(lines);
		go_west(lines);
		go_south(lines);
		go_east(lines);
	}

	for(int i = 0; i < lines.size(); ++i)
		for(int j = 0; j < lines[i].size(); ++j)
			sum += lines[i][j] == 'O' ? lines.size() - i : 0;

	std::cout << sum << std::endl;

	auto end = std::chrono::high_resolution_clock::now();
    std::chrono::duration<double> elapsed = end - start;
	std::cout << elapsed.count() << "s" << std::endl;
}