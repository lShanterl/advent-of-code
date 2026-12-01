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
	void init()
	{
		int cycles = 0;
		int xValue = 1;
		int signalStrength = 0;
		std::string line;
		std::fstream file("input.txt");
		while(std::getline(file,line))
		{
			std::stringstream ss(line);
			ss >> line;
			bool signal = true;
			if(line == "noop")
			{
				cycles += 1;
				if (signal)
					switch (cycles)
					{
					case 20:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 60:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 100:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 140:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 180:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 220:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					}
				else
					continue;
			}
			else if (line == "addx")
			{
				signal = true;
				ss >> line;
				for(int i = 0 ; i < 2 ; i++)
				{
					cycles++;
					if (signal)
						switch (cycles)
						{
						case 20:
							signalStrength += cycles * xValue;
							signal = false;
							break;
						case 60:
							signalStrength += cycles * xValue;
							signal = false;
							break;
						case 100:
							signalStrength += cycles * xValue;
							signal = false;
							break;
						case 140:
							signalStrength += cycles * xValue;
							signal = false;
							break;
						case 180:
							signalStrength += cycles * xValue;
							signal = false;
							break;
						case 220:
							signalStrength += cycles * xValue;
							signal = false;
							break;
						}
					else
						continue;
				}
				xValue += std::stoi(line);
				if (signal)
					switch (cycles)
					{
					case 20:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 60:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 100:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 140:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 180:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					case 220:
						signalStrength += cycles * xValue;
						signal = false;
						break;
					}
				else
					continue;
			}
		}
		std::cout << signalStrength << std::endl;
	}
	
}
#endif