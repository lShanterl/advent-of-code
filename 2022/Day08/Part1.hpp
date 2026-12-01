#pragma once

#ifndef PART1_HPP
#define PART1_HPP
#include <iostream>
#include <fstream>
#include <vector>
#include <string>

namespace part1
{
	bool isVisible(std::vector<std::vector<int>> forest, int x, int y)
	{
		int number = forest[x][y];
		bool lockedLeft = false;
		bool lockedRight = false;
		bool lockedUp = false;
		bool lockedDown = false;

		for (int i = 0; i < forest.size(); i++)
		{
			if (i != y)
			{
				if (i < y && lockedLeft == false)
				{
					if (forest[x][i] >= number)
					{
						lockedLeft = true;
						continue;
					}

				}
				else if (i > y && lockedRight == false)
				{
					if (forest[x][i] >= number)
					{
						lockedRight = true;
						continue;
					}

				}
			}
		}
		for (int i = 0; i < forest.size(); i++)
		{
			if (i != x)
			{
				if (i < x && lockedUp == false)
				{
					if (forest[i][y] >= number)
					{
						lockedUp = true;
						continue;
					}

				}
				else if (i > x && lockedDown == false)
				{
					if (forest[i][y] >= number)
					{
						lockedDown = true;
						continue;
					}
				}
			}
		}

		if (lockedLeft == false || lockedRight == false || lockedUp == false || lockedDown == false)
		{
			return true;
		}
		else
		{
			return false;
		}
	}

	void init()
	{
		std::fstream file;
		std::string line;
		std::vector<std::string> plainText;
		std::vector<std::vector<int>> forest;

		file.open("template.txt");
		while (std::getline(file, line))
		{
			plainText.push_back(line);
		}

		int visibleTrees = 0;

		for (int x = 0; x < plainText.size(); x++)
		{
			forest.push_back(std::vector<int>());
			for (int y = 0; y < plainText[x].size(); y++)
			{
				char c = plainText[x][y];
				forest[x].push_back(std::stoi(&c));
			}
		}

		std::vector<int> places;

		for (int x = 0; x < plainText.size(); x++)
		{
			for (int y = 0; y < plainText[x].size(); y++)
			{
				//std::cout << " ";
				//
				//std::cout << forest[x][y];

				if (x - 1 < 0 || x + 1 >= plainText.size() || y - 1 < 0 || y + 1 >= plainText[x].size())
				{
					visibleTrees++;
				}
				else if (forest[x][y] > forest[x - 1][y] || forest[x][y] > forest[x + 1][y] || forest[x][y] > forest[x][y - 1] || forest[x][y] > forest[x][y + 1])
				{
					if (isVisible(forest, x, y))
					{
						visibleTrees++;
						places.push_back(forest[x][y]);
					}
				}
			}
			//std::cout << std::endl;
		}
		std::cout << visibleTrees << std::endl;

		//std::cout << "Places: ";
		//for (int i = 0; i < places.size(); i++)
		//{
		//	std::cout << places[i] << " ";
		//}
	}
}
#endif