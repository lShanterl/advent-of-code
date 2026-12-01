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

	//std::cout << pattern << std::endl;

	if (pattern_memo.contains(pattern)) return pattern_memo[pattern];

	for (uint_fast64_t i = idx; i < pattern.size(); ++i)
	{
		if (pattern[i] == '?')
		{
			pattern[i] = '.';
			sum += arrangements(pattern, nums, i + 1, pattern_memo);
			pattern[i] = '#';
			sum += arrangements(pattern, nums, i + 1, pattern_memo);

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
			else
			{
				++current_num_idx;
			}
		}
		if (!is_valid) return 0;
	}

	return current_num_idx == nums.size() ? 1 : 0;
}

void unfold_pattern(std::string& pattern, std::vector<int>& nums)
{
	std::string pattern_view { pattern };
	std::span<int> nums_span{ nums };

	pattern.reserve(pattern.size() * 5 + 1 * 5);
	nums.reserve(nums.size() * 5);

	for (uint_fast64_t i = 0; i < 5; ++i)
	{
		pattern.append(pattern_view);
		pattern += '?';

		nums.insert(nums.end(), nums_span.begin(), nums_span.end());
	}
	pattern.pop_back();
	std::cout << pattern << std::endl;

	for (const auto& num : nums)
	{
		std::cout << num << " ";
	}
	std::cout << std::endl;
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

		//unfold_pattern(pattern, nums);
		
		sum += arrangements(pattern, nums, 0, pattern_memo);
	}
	file.close();

	std::cout << sum << std::endl;

	auto end = std::chrono::high_resolution_clock::now();
    std::chrono::duration<double> elapsed = end - start;
	std::cout << elapsed.count() << "s" << std::endl;
}