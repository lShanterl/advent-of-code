#ifndef PART2
#define PART2

#include <iostream>
#include <fstream>
#include <string>
#include <vector>

void Part2()
{
	std::fstream file;

	const std::string chara = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

	std::vector<char> characters;

	for (int i = 0; i < chara.length(); i++)
		characters.emplace_back(chara[i]);

	uint32_t sum = 0;

	std::vector<std::string> firstLine;
	std::vector<std::string> secondLine;
	std::vector<std::string> thirdLine;

	file.open("input.txt");

	while (!file.eof())
	{
		std::string line;
		std::getline(file, line);
		firstLine.emplace_back(line);
		std::getline(file, line);
		secondLine.emplace_back(line);
		std::getline(file, line);
		thirdLine.emplace_back(line);

		for (uint32_t i = 0; i < characters.size(); i++)
		{
			if (firstLine.back().contains(characters[i]) && secondLine.back().contains(characters[i]) && thirdLine.back().contains(characters[i]))
			{
				sum += i + 1;
			}
		}
	}
	file.close();

	std::cout << sum << std::endl;

}
#endif
