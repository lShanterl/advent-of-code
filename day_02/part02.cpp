#include <iostream>
#include <fstream>
#include <string>
#include <sstream>

int main()
{
	std::fstream file;
	file.open("input.txt", std::ios::in);
	std::string line{};

	int sum{ 0 };
	int current_game{ 1 };

	while (std::getline(file, line))
	{
		line = line.substr(line.find_first_of(':') + 1);
		std::stringstream ss{ line };

		bool is_playable{ true };
		int minimum[3]{ 0 };

		while (std::getline(ss, line, ';'))
		{
			size_t idx{ 0 };

			while ((idx = line.find_first_of("0123456789", idx)) != std::string::npos)
			{
				size_t idx2{ line.find_first_of("rgb", idx) };

				int number{ std::stoi(line.substr(idx, idx2 - idx)) };
				char color{ line[idx2] };

				idx = line.find_first_of(',', idx);

				if (color == 'r')
					minimum[0] = std::max(minimum[0], number);

				else if (color == 'g')
					minimum[1] = std::max(minimum[1], number);

				else if (color == 'b')
					minimum[2] = std::max(minimum[2], number);
			}
		}
		sum += minimum[0] * minimum[1] * minimum[2];

		current_game++;
	}
	file.close();

	std::cout << "Sum: " << sum << '\n';
}