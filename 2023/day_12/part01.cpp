#include <iostream>
#include <string>
#include <vector>
#include <fstream>
#include <chrono>
#include <string_view>
#include <span>
#include <unordered_map>

int arrangements(std::string pattern, const std::vector<int>& nums, const uint_fast64_t idx,std::unordered_map<std::string, uint_fast64_t>&  pattern_memo)
{
	int sum{};

	for (uint_fast64_t i = idx; i < pattern.size(); ++i)
	{
		if (pattern[i] == '?')
		{
			pattern[i] = '.';
			sum += arrangements(pattern, nums, i + 1);
			pattern[i] = '#';
			sum += arrangements(pattern, nums, i + 1);

			return sum;
		}
	}

	bool is_valid{ true };
	uint_fast64_t current_num_idx = 0;

	for (uint_fast64_t i = 0; i < pattern.size(); ++i)
	{
		if (pattern[i] == '#')
		{
			uint_fast64_t k = i;
			while (i < pattern.size() && pattern[i] == '#') ++i;
			
			if (current_num_idx < nums.size() && (i - k) != nums[current_num_idx]) is_valid = false;
			else ++current_num_idx;
		}
		if (!is_valid) return 0;
	}

	return current_num_idx == nums.size() ? 1 : 0;
}

void unfold_pattern(std::string& pattern, std::vector<int>& nums)
{
	std::string_view pattern_view{ pattern };
	std::span<int> nums_span{ nums };

	pattern.reserve(5 * pattern.size() + 1);
	nums.reserve(5 * nums.size());

	for (uint_fast64_t i = 0; i < 5; ++i)
	{
		pattern += pattern_view;
		pattern += '?';

		nums.insert(nums.end(), nums_span.begin(), nums_span.end());
	}
}

int main()
{
	auto start = std::chrono::high_resolution_clock::now();
	std::ifstream file("input.txt");
	std::string line{};
	std::vector<std::string> lines{};

	uint_fast64_t sum{};

	std::string pattern{};
	std::vector<int> nums{};
	uint_fast64_t counter{};
	std::unordered_map<std::string, uint_fast64_t> pattern_memo{};
	while (std::getline(file, line))
	{
		std::stringstream ss(line);
		nums.clear();
		pattern.clear();

		ss >> pattern;

		while (std::getline(ss, line, ','))
		{
			nums.push_back(std::stoi(line));
		}
		lines.push_back(line);

		unfold_pattern(pattern, nums);
		
		sum += arrangements(pattern, nums, 0, pattern_memo);
		++counter;
		printf("%llu\n", counter);
	}
	file.close();

	std::cout << sum << std::endl;

	auto end = std::chrono::high_resolution_clock::now();
    std::chrono::duration<double> elapsed = end - start;
	std::cout << elapsed.count() << "s" << std::endl;
}