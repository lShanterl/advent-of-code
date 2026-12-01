#include <iostream>
#include <string>
#include <vector>
#include <fstream>
#include <chrono>
#include <string_view>

int main()
{
	auto start = std::chrono::high_resolution_clock::now();
	std::string line{};
	std::vector<std::string> lines{};

	std::ifstream file("input.txt");

	while (std::getline(file, line)) lines.push_back(line);
	
	file.close();

	int sum{};

	for (int i = 0; i < lines[0].size(); ++i)
		sum += lines[0][i] == 'O' ? lines.size() : 0;

	for(int i = 1; i < lines.size(); ++i)
		for (int j = 0; j < lines[i].size(); ++j)
		{
			if (lines[i][j] == 'O')
			{
				int k = i;

				while (k > 0 && lines[k-1][j] == '.')
				{
					std::swap(lines[k-1][j], lines[k][j]);
					k--;
				}

				sum += lines.size() - k;
			}
		}

	std::cout << sum << std::endl;

	auto end = std::chrono::high_resolution_clock::now();
    std::chrono::duration<double> elapsed = end - start;
	std::cout << elapsed.count() << "s" << std::endl;
}