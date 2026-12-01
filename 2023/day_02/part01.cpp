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

	const std::pair<char, int> pairs[] = {
		{'r', 12},
		{'g', 13},
		{'b', 14}
	};

	while (std::getline(file, line))
	{
		line = line.substr(line.find_first_of(':') + 1);
		std::stringstream ss{ line };

		bool is_playable{ true };

		while (std::getline(ss, line, ';'))
		{
			size_t idx{ 0 };
			int rgb[3] = { 0 };

			while ((idx = line.find_first_of("0123456789", idx)) != std::string::npos)
			{
				size_t idx2{ line.find_first_of("rgb", idx) };

				int number{ std::stoi(line.substr(idx, idx2 - idx)) };
				char color{ line[idx2] };

				idx = line.find_first_of(',', idx);

				for (int i = 0; i < 3; i++)
				{
					if (color == pairs[i].first)
					{
						rgb[i] += number;
						if (rgb[i] > pairs[i].second)
						{
							is_playable = false;
							idx = -1;
							break;
						}
					}
				}
			}
			if (!is_playable)
				break;
		}
		if (is_playable)
			sum += current_game;

		current_game++;
	}
	file.close();

	std::cout << "Sum: " << sum << '\n';
}