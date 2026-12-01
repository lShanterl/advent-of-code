#ifndef PART2_HPP
#define PART2_HPP

#include "algorithm"
#include <iostream>
#include <vector>
#include <string>
#include <ranges>
#include <array>
#include <fstream>

namespace Part2
{
	int sum = 0;

	std::array<int, 2> GetRange(const std::string line)
	{
		int startPoint = std::stoi(line.substr(0, line.find('-')));
		int endPoint = std::stoi(line.substr(line.find('-') + 1));

		//std::vector<int> range;
		//std::ranges::generate_n(std::back_inserter(range), endPoint + 1, [&startPoint]() { return startPoint++; });// there's no need to have all elements inside of an array
		std::array<int, 2> range{ startPoint,endPoint };

		return range;
	}
	void IsInRange(const std::array<int, 2>& range, const std::array<int, 2>& range2)
	{
		if (range.front() <= range2.back() && range.back() >= range2.front())
		{
			sum++;
		}
	}
	void Init()
	{
		std::ifstream stream;
		std::array < std::string, 2>lines;
		stream.open("input.txt");
		while (!stream.eof())
		{
			std::getline(stream, lines[0], ',');

			std::getline(stream, lines[1]);

			std::array<int, 2> arr1 = { GetRange(lines[0]) };
			std::array<int, 2> arr2 = { GetRange(lines[1]) };

			IsInRange(arr1, arr2);
		}
		stream.close();
		std::cout << sum << std::endl;

	}

}
	
#endif
