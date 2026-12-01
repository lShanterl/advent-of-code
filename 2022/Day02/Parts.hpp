
#ifndef PARTS_HPP
#define PARTS_HPP
#include <fstream>
#include <string>
#include "Enums.hpp"

namespace Part1
{
	uint32_t CalculateScore()
	{
		std::ifstream data("input.txt");
		std::string line;
		uint32_t elfScore = 0;
		while (std::getline(data, line))
		{
			line.erase(std::remove(line.begin(), line.end(), ' '), line.end());

			if (line[0] == 'A')
			{
				if (line[1] == 'X')
					elfScore += Shape::Rock + Result::Draw;
				if (line[1] == 'Y')
					elfScore += Shape::Paper + Result::Win;
				if (line[1] == 'Z')
					elfScore += Shape::Scissors + Result::Lose;
			}
			if (line[0] == 'B')
			{
				if (line[1] == 'X')
					elfScore += Shape::Rock + Result::Lose;
				if (line[1] == 'Y')
					elfScore += Shape::Paper + Result::Draw;
				if (line[1] == 'Z')
					elfScore += Shape::Scissors + Result::Win;
			}
			if (line[0] == 'C')
			{
				if (line[1] == 'X')
					elfScore += Shape::Rock + Result::Win;
				if (line[1] == 'Y')
					elfScore += Shape::Paper + Result::Lose;
				if (line[1] == 'Z')
					elfScore += Shape::Scissors + Result::Draw;
			}
		}
		data.close();

		return elfScore;
	}
}
namespace Part2
{
	uint32_t CalculateScore()
	{
		std::ifstream data("input.txt");
			std::string line;
		uint32_t elfScore = 0;
		while (std::getline(data, line))
		{
			line.erase(std::remove(line.begin(), line.end(), ' '), line.end());

			if(line[0] == 'A')
			{
				//Rock
				if (line[1] == 'X')
					elfScore += Shape::Scissors + Result::Lose;
				if (line[1] == 'Y')
					elfScore += Shape::Rock + Result::Draw;
				if (line[1] == 'Z')
					elfScore += Shape::Paper + Result::Win;
			}
			if(line[0] == 'B')
			{
				//Paper
				if (line[1] == 'X')
					elfScore += Shape::Rock + Result::Lose;
				if (line[1] == 'Y')
					elfScore += Shape::Paper + Result::Draw;
				if (line[1] == 'Z')
					elfScore += Shape::Scissors + Result::Win;
			}
			if(line[0] == 'C')
			{
				//Scissors
				if (line[1] == 'X')
					elfScore += Shape::Paper + Result::Lose;
				if (line[1] == 'Y')
					elfScore += Shape::Scissors + Result::Draw;
				if (line[1] == 'Z')
					elfScore += Shape::Rock + Result::Win;
			}
		}
		data.close();
		return elfScore;
	}
}
#endif
