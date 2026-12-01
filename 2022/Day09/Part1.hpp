#pragma once

#ifndef PART1_HPP
#define PART1_HPP
#include <iostream>
#include <fstream>
#include <string>
#include <sstream>
#include <unordered_set>
#include <array>
#include <cmath>

namespace part1
{
	struct pair_hash {
		inline std::size_t operator()(const std::pair<int, int>& v) const {
			return v.first ^ v.second;
		}
	};
	class Snake
	{
	public:
		Snake() { uniqueTailPositions.insert(std::make_pair(0, 0)); }
		std::array<int, 2> headPos = { 0,0 };
		std::array<int, 2> tailPos = { 0,0 };
		std::array<int, 2> lastHeadPos = { 0,0 };
		std::unordered_set<std::pair<int, int>, pair_hash> uniqueTailPositions;

		void follow()
		{
			if (std::abs(headPos[0] - tailPos[0]) == 2)
			{
				tailPos = lastHeadPos;
				uniqueTailPositions.insert(std::make_pair(tailPos[0], tailPos[1]));
			}
			else if (std::abs(headPos[1] - tailPos[1]) == 2)
			{
				tailPos = lastHeadPos;
				uniqueTailPositions.insert(std::make_pair(tailPos[0], tailPos[1]));

			}
		}
	};
	void init()
	{
		Snake snake;
		std::fstream file;
		std::string line;
		file.open("input.txt");
		while (std::getline(file, line))
		{
			std::stringstream ss(line);
			ss >> line;

			if(line == "R")
			{
				ss >> line;

				for(size_t i = 0 ; i < std::stoi(line) ; i++)
				{
					snake.lastHeadPos = snake.headPos;
					snake.headPos[1]++;
					snake.follow();
				}
				
			}
			else if(line == "L")
			{
				ss >> line;

				for (size_t i = 0; i < std::stoi(line); i++)
				{
					snake.lastHeadPos = snake.headPos;
					snake.headPos[1]--;
					snake.follow();
				}
			}
			else if(line == "U")
			{
				ss >> line;

				for (size_t i = 0; i < std::stoi(line); i++)
				{
					snake.lastHeadPos = snake.headPos;
					snake.headPos[0]--;
					snake.follow();
				}
			}
			else if (line == "D")
			{
				ss >> line;

				for (size_t i = 0; i < std::stoi(line); i++)
				{
					snake.lastHeadPos = snake.headPos;
					snake.headPos[0]++;
					snake.follow();
				}
			}
			std::cout << "Head: " << snake.headPos[0] << " " << snake.headPos[1] << std::endl;
			std::cout << "Tail: " << snake.tailPos[0] << " " << snake.tailPos[1] << std::endl;
			std::cout << snake.uniqueTailPositions.size() << std::endl;
		}
	}
	
}
#endif