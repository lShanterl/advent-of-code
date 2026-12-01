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
#include <algorithm>

namespace part2
{
	struct Monkey;

	inline std::vector<Monkey> monkeys;

	struct Monkey
	{
		std::vector<int> m_items;

		void m_Inspect()
		{
			for (auto& item : m_items)
			{
				inspectCount++;
				if (m_operationValue != 0)
					switch (m_operationChar)
					{
					case '+':
						item += m_operationValue;
						break;
					case '*':
						item *= m_operationValue;
						break;
					default:
						std::cout << "Error\n";
						break;
					}
				else
					switch (m_operationChar)
					{
					case '+':
						item += item;
						break;
					case '*':
						item *= item;
						break;
					default:
						std::cout << "Error\n";
						break;
					}

				//crazy ass math formulas?

				if (item % m_divisibleBy == 0)
				{
					monkeys[m_monkeyTrue].m_items.push_back(item);
				}
				else
				{
					monkeys[m_monkeyFalse].m_items.push_back(item);
				}
			}
			m_items.clear();
		}
		char m_operationChar = NULL;
		int m_operationValue = NULL;
		int m_divisibleBy = NULL;
		int m_monkeyTrue = NULL;
		int m_monkeyFalse = NULL;

		int inspectCount = 0;
	};


	void ReadData()
	{
		std::fstream file("input.txt");
		std::string line;

		while (std::getline(file, line))
		{
			std::stringstream ss(line);
			std::string additionalLine = line;
			ss >> line;
			if (line.empty())
				continue;

			if (line == "Monkey")
			{
				monkeys.push_back(Monkey());
			}
			else if (line == "Starting")
			{
				ss >> line; // get rid of "items:"
				while (ss >> line)
				{
					std::erase(line, ','); // get rid of the comma
					monkeys.back().m_items.push_back(std::stoi(line));
				}
			}
			else if (line == "Operation:")
			{
				ss >> line; // get rid of "new"
				ss >> line; // get rid of "="
				ss >> line; // get rid of "old"
				ss >> monkeys.back().m_operationChar;
				ss >> monkeys.back().m_operationValue;
			}
			else if (line == "Test:")
			{
				size_t pos = additionalLine.find_last_of(' ');
				monkeys.back().m_divisibleBy = std::stoi(additionalLine.substr(pos + 1));
			}
			else
			{
				ss >> line; // get rid of "If"
				if (line == "true:")
				{
					size_t pos = additionalLine.find_last_of(' ');

					monkeys.back().m_monkeyTrue = std::stoi(additionalLine.substr(pos + 1));
				}
				else
				{
					size_t pos = additionalLine.find_last_of(' ');

					monkeys.back().m_monkeyFalse = std::stoi(additionalLine.substr(pos + 1));
				}
			}
		}
	}

	void init()
	{
		ReadData();

		for (int i = 0; i < 20; i++)
			for (auto& monkey : monkeys)
			{
				monkey.m_Inspect();
			}

		std::sort(monkeys.begin(), monkeys.end(), [](const Monkey& a, const Monkey& b)
			{
				return a.inspectCount > b.inspectCount;
			});

		for (auto& monkey : monkeys)
		{
			std::cout << monkey.inspectCount << '\n';
		}

		std::cout << monkeys[0].inspectCount * monkeys[1].inspectCount << '\n';

	}
}
#endif