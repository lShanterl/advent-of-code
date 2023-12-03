#include <iostream>
#include <string>
#include <vector>
#include <fstream>

bool is_symbol(const char c)
{
	return c != '.' && (c < '0' || c > '9');
}

int main()
{
	std::ifstream file("input.txt");
	std::string line{};
	std::vector<std::string> lines{};

	int sum{};

	while (std::getline(file, line)) lines.emplace_back(line);

	for (size_t i = 0; i < lines.size(); ++i)
	{
		for (size_t j = 0; j < lines[i].size(); ++j)
		{
			std::vector<int> gears;
			if (is_symbol(lines[i][j]))
			{
				for (size_t k = i - 1; k <= i + 1; ++k)
				{
					for (size_t l = j - 1; l <= j + 1; ++l)
					{
						if (isdigit(lines[k][l]))
						{
							std::string num{ lines[k][l] };
							int l_copy = l;

							while (l_copy + 1 < lines[k].size() && isdigit(lines[k][++l_copy]))
								num += lines[k][l_copy];

							l_copy = l;

							while (l_copy - 1 >= 0 && isdigit(lines[k][--l_copy]))
								num = lines[k][l_copy] + num;

							if (num.size() > 0) l = l_copy + num.size() + 1;

							gears.push_back(std::stoi(num));
						}
					}
				}
				int sum_engine{ 1 };

				if (gears.size() > 1)
				{
					for (const auto e : gears)
						sum_engine *= e;
					sum += sum_engine;
				}
			}
		}
	}

	file.close();

	std::cout << sum << std::endl;
}
