#pragma once
#pragma once

#ifndef PART2_HPP
#define PART2_HPP

#include <iostream>
#include <vector>
#include <fstream>
#include <string>
#include <array>
#include <sstream>

namespace part2
{
	void init()
	{
		std::fstream file;
		std::string line;

		std::array<int, 9> pos = { 1,5,9,13,17,21,25,29,33 };

		std::vector<std::vector<char>> columns;
		std::vector<char> column;
		columns.resize(9);

		file.open("input.txt");
		while (std::getline(file, line) && line[1] != '1')
		{
			for (int i = 0; i < 9; i++)
			{
				if (pos[i] < line.size() && line[pos[i]] != ' ')
				{
					bool flag = false;
					if (line[pos[i]] == ']')
						flag = true;

					columns[i].push_back(line[pos[i]]);
				}
			}
		}
		file.close();

		for (auto& c : columns)
		{
			std::reverse(c.begin(), c.end());
		}

		file.open("input.txt");
		while (std::getline(file, line))
		{

			if (line.empty())
			{
				while (std::getline(file, line))
				{
					std::stringstream ss(line);

					std::array<int, 3> tokens;
					std::vector<std::string> temp;

					while (std::getline(ss, line, ' '))
						temp.emplace_back(line);

					tokens[0] = std::stoi(temp[1]); // amount of crates to move
					tokens[1] = std::stoi(temp[3]); // selected column
					tokens[2] = std::stoi(temp[5]); // destination column

					std::vector<char> multipleCrates;

					for (int i = 0; i < tokens[0]; i++)
					{
						multipleCrates.emplace_back(columns[tokens[1] - 1].back());
						columns[tokens[1] - 1].pop_back();
					}
					std::reverse(multipleCrates.begin(), multipleCrates.end());

					columns[tokens[2] - 1].insert(columns[tokens[2] - 1].end(), multipleCrates.begin(), multipleCrates.end());
				}
			}
		}
		file.close();

		for (auto& column : columns)
		{
			std::cout << column.back();
		}
		std::cout << std::endl;

	}
}

#endif