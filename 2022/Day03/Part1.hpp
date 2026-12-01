#ifndef PART1
#define PART1

#include <iostream>
#include <fstream>
#include <string>
#include <vector>

void Part1()
{
	std::fstream file;
	std::string line;
	std::vector<std::string> rucksacks;

	rucksacks.reserve(100);

	const std::string chara = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

	std::vector<char> characters;

	for (int i = 0; i < chara.length(); i++)
		characters.emplace_back(chara[i]);

	uint32_t sum = 0;

	file.open("input.txt");

	while (std::getline(file, line))
	{
		std::string firstPart = line.substr(0, line.length() / 2);
		std::string secondPart = line.substr(line.length() / 2);

		for(uint32_t i = 0 ; i < characters.size() ; i++)
		{
			if(firstPart.contains(characters[i]) && secondPart.contains(characters[i]))
			{
				sum += i + 1;
			}

		}

		rucksacks.emplace_back(line);
	}
	file.close();

	std::cout << sum << '\n';
}
#endif
