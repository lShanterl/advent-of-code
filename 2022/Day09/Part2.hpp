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
	struct pair_hash {
		inline std::size_t operator()(const std::pair<int, int>& v) const {
			return v.first ^ v.second * 3;
		}
	};
	std::unordered_set<std::pair<int, int>, pair_hash> uniquePositions;

	std::vector<std::pair<int, int>> knotPositions;

	void nextTailPosition()
	{
		for(int i = 0 ; i < knotPositions.size() - 1; i++)
		{
			const std::pair<int, int> difference = std::make_pair(knotPositions[i].first - knotPositions[i + 1].first, knotPositions[i].second - knotPositions[i + 1].second);

			int dx = 0, dy = 0;

			if(difference.first == 0 && difference.second == 2)
			{
				dx = 0;
				dy = 1;
			}
			else if (difference.first == 0 && difference.second == -2)
			{
				dx = 0;
				dy = -1;
			}
			else if (difference.first == 2 && difference.second == 0)
			{
				dx = 1;
				dy = 0;
			}
			else if (difference.first == -2 && difference.second == 0)
			{
				dx = -1;
				dy = 0;
			}
			else if(difference.first == 2 && difference.second == 1)
			{
				dx = 1;
				dy = 1;
			}
			else if(difference.first == 2 && difference.second == -1)
			{
				dx = 1;
				dy = -1;
			}
			else if(difference.first == -2 && difference.second == 1)
			{
				dx = -1;
				dy = 1;
			}
			else if (difference.first == -2 && difference.second == -1)
			{
				dx = -1;
				dy = -1;
			}
			else if (difference.first == 1 && difference.second == 2)
			{
				dx = 1;
				dy = 1;
			}
			else if (difference.first == 1 && difference.second == -2)
			{
				dx = 1;
				dy = -1;
			}
			else if (difference.first == -1 && difference.second == 2)
			{
				dx = -1;
				dy = 1;
			}
			else if (difference.first == -1 && difference.second == -2)
			{
				dx = -1;
				dy = -1;
			}
			else if(difference.first == -2 && difference.second == -2)
			{
				dx = -1;
				dy = -1;
			}
			else if (difference.first == 2 && difference.second == 2)
			{
				dx = 1;
				dy = 1;
			}
			else if (difference.first == -2 && difference.second == 2)
			{
				dx = -1;
				dy = 1;
			}
			else if (difference.first == 2 && difference.second == -2)
			{
				dx = 1;
				dy = -1;
			}
			else
			{

			}
			knotPositions[i + 1].first += dx;
			knotPositions[i + 1].second += dy;

			uniquePositions.insert(knotPositions.back());
		}
	}
	

	void init()
	{

		for(int i = 0; i < 10 ; i++)
		{
			knotPositions.push_back(std::make_pair(0, 0));
		}

		std::pair<int, int>* head = &knotPositions.front();
		std::pair<int, int>* tail = &knotPositions.back();
		std::fstream file;
		std::string line;
		file.open("input.txt");
		uniquePositions.insert(std::make_pair(0,0));

		while (std::getline(file, line))
		{
			std::stringstream ss(line);
			ss >> line;

			if (line == "U")
			{
				ss >> line;
				for(int i = 0; i < std::stoi(line) ; i++)
				{
					head->first++;
					nextTailPosition();
				}
			}
			else if (line == "D")
			{
				ss >> line;
				for (int i = 0; i < std::stoi(line); i++)
				{
					head->first--;

					nextTailPosition();
				}
			}
			else if (line == "L")
			{
				ss >> line;

				for (int i = 0; i < std::stoi(line); i++)
				{
					head->second--;

					nextTailPosition();
				}
			}
			else if (line == "R")
			{
				ss >> line;

				for (int i = 0; i < std::stoi(line); i++)
				{
					head->second++;
					nextTailPosition();
				}

			}

			//std::cout << knotPositions[9].first << " " << knotPositions[9].second << std::endl;
		}
		std::cout << "Unique Positions: " << uniquePositions.size()  << std::endl;
	}
	
	
}
#endif