#pragma once

#ifndef PART2_HPP
#define PART2_HPP
#include <iostream>
#include <fstream>
#include <string>
#include <sstream>
#include <unordered_set>
#include <array>
#include <cmath>

namespace part2
{
	std::string screenAsRow = "";
	std::vector<std::string> finalScreen;
	bool breakpoint = false;

	void CheckRows(int& cycles)
	{
		if(screenAsRow.length() % 40 == 0)
		{
			finalScreen.push_back(screenAsRow);
			screenAsRow = "";
			cycles = 0;
		}
	}
	void init()
	{
		std::vector<std::string> screen;
		int spriteMidPosition = 1;
		int cycles = 0;
		int screenIndex = 0;
		for (int i = 0; i < 6; i++)
		{
			std::string dots = "........................................";
			screen.push_back(dots);
		}
		std::string line;
		std::fstream file("input.txt");
		while (std::getline(file, line))
		{
			std::stringstream ss(line);
			ss >> line;
			if (line == "noop")
			{
				cycles += 1;
				if (cycles - 1 == spriteMidPosition - 1 || cycles - 1 == spriteMidPosition || cycles - 1 == spriteMidPosition + 1)
				{
					screenAsRow += '#';
				}
				else
				{
					screenAsRow += '.';
				}
				CheckRows(cycles);
			}
			else if (line == "addx")
			{
				ss >> line;
				for (int i = 0; i < 2; i++)
				{
					cycles++;
					if (cycles - 1 == spriteMidPosition - 1 || cycles - 1 == spriteMidPosition || cycles - 1 == spriteMidPosition + 1)
					{
						screenAsRow += '#';
					}
					else
					{
						screenAsRow += '.';
					}
					CheckRows(cycles);
				}
				spriteMidPosition += std::stoi(line);
			}
		}
		for (auto& row : finalScreen)
		{
			std::cout << row << std::endl;
		}
	}
}
#endif