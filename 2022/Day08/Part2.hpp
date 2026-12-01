#pragma once
#ifndef PART2_HPP
#define PART2_HPP
#include <iostream>
#include <fstream>
#include <vector>
#include <string>


namespace part2
{
	int highestScore = 0;

	void HighScore(std::vector<std::vector<int>> forest, int x, int y)
	{
		int number = forest[x][y];

		int leftScore = 0;
		int rightScore = 0;
		int upScore = 0;
		int downScore = 0;

		for(int i = x - 1; i >= 0 ; i--)
		{
			if(forest[i][y] < number)
			{
				upScore++;
				continue;
			}
			upScore++;
			break;
		}
		for (int i = x + 1; i < forest.size(); i++)
		{
			if (forest[i][y] < number)
			{
				downScore++;
				continue;
			}
			downScore++;
			break;
		}
		for (int i = y - 1; i >= 0; i--)
		{
			if (forest[x][i] < number)
			{
				leftScore++;
				continue;
			}
			leftScore++;
			break;
		}
		for (int i = y + 1; i < forest.size(); i++)
		{
			if (forest[x][i] < number)
			{
				rightScore++;
				continue;
			}
			rightScore++;
			break;
		}

		int score = leftScore * rightScore * upScore * downScore;

		if (score > highestScore)
		{
			highestScore = score;
		}
	}

	void init()
	{
		std::fstream file;
		std::string line;
		std::vector<std::string> plainText;
		std::vector<std::vector<int>> forest;

		file.open("input.txt");
		while (std::getline(file, line))
		{
			plainText.push_back(line);
		}

		for (int x = 0; x < plainText.size(); x++)
		{
			forest.push_back(std::vector<int>());
			for (int y = 0; y < plainText[x].size(); y++)
			{
				char c = plainText[x][y];
				forest[x].push_back(std::stoi(&c));
			}
		}

		for (int x = 0; x < plainText.size(); x++)
		{
			for (int y = 0; y < plainText[x].size(); y++)
			{
				//std::cout << " ";
				//
				//std::cout << forest[x][y];

				if (x - 1 < 0 || x + 1 >= plainText.size() || y - 1 < 0 || y + 1 >= plainText[x].size())
				{
					
				}
				else if (forest[x][y] > forest[x - 1][y] || forest[x][y] > forest[x + 1][y] || forest[x][y] > forest[x][y - 1] || forest[x][y] > forest[x][y + 1])
				{
					HighScore(forest, x, y);
				}
			}
			//std::cout << std::endl;
		}
		std::cout << highestScore << std::endl;

		//std::cout << "Places: ";
		//for (int i = 0; i < places.size(); i++)
		//{
		//	std::cout << places[i] << " ";
		//}
	}
}
#endif
