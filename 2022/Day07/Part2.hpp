#pragma once

#ifndef  PART2_HPP
#define PART2_HPP

#include <algorithm>
#include <iostream>
#include <fstream>
#include <string>
#include <vector>
#include <sstream>

namespace part2
{
	struct directory
	{
		directory(directory* parent, std::string name) : parent(parent), name(name) {}
		directory* parent;
		directory* currentDir;
		std::vector<directory*> subdirectories;
		std::vector<std::string> files;
		int fileSize = 0;
		std::string name;
	};

	int sum = 0;

	std::vector<int> directories_size;

	int checkFileSize(directory* dir, int& total)
	{

		directories_size.emplace_back(dir->fileSize);

		for (auto& subdir : dir->subdirectories)
		{
			total = checkFileSize(subdir, total);
		}

		return total;
	}

	void init()
	{
		directory root(nullptr, "root");
		std::fstream file("input.txt");
		std::string line;
		root.currentDir = &root;

		while (std::getline(file, line))
		{
			std::stringstream ss(line);
			ss >> line;
			if (line[0] == '$')
			{
				ss >> line;

				if (line == "cd")
				{
					ss >> line;
					if (line == "/")
					{
						continue;
					}
					else if (line == "..")
					{
						root.currentDir = root.currentDir->parent;
						//std::cout << "[cd ..]Current directory: " << root.currentDir->name << std::endl;
					}
					else
					{
						root.currentDir->subdirectories.emplace_back(new directory(root.currentDir, line));
						root.currentDir = root.currentDir->subdirectories.back();
						//std::cout << "[cd x]Current directory: " << root.currentDir->name << std::endl;
					}
				}
			}
			else if (isdigit(line[0]))
			{
				directory* dir = root.currentDir;
				while (dir != nullptr)
				{
					dir->fileSize += std::stoi(line);
					dir = dir->parent;
				}
			}
		}
		int totalSpace = 70000000;
		int spaceNeeded = 30000000;

		sum = checkFileSize(&root, sum);

		totalSpace -= root.fileSize;
		spaceNeeded = spaceNeeded - totalSpace;

		std::vector<int> bigEnough;

		auto isBig = [spaceNeeded](int n) { return n > spaceNeeded; };

		for (auto& value : directories_size)
		{
			if (isBig(value))
				bigEnough.emplace_back(value);
		}
		std::sort(bigEnough.begin(), bigEnough.end());

		std::cout << "Space available: " << totalSpace << std::endl;
		std::cout << "Space needed: " << spaceNeeded << std::endl;

		std::cout << "Part2 -->[" << bigEnough.front() << "]" << std::endl;
	}
}

#endif // PART2_HPP
