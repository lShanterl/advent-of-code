#include <iostream>
#include <fstream>
#include <string>
#include <unordered_set>
#include <vector>
void GetMarker(const int desiredMarkerSize)
{
	std::fstream file("input.txt");
	std::string line;
	std::getline(file, line);
	file.close();

	std::unordered_set<char> marker;

	while(marker.size() != desiredMarkerSize)
	{
		for (int i = 0; i < line.size(); i++)
		{

			std::vector<char> value;
			for(int x = 0 ; x < desiredMarkerSize; x++)
			{
				value.emplace_back(line[i + x]);

			}

			if (value.size() == desiredMarkerSize)
			{
				for (int y = 0; y < desiredMarkerSize; y++)
				{
					marker.insert(value[y]);

				}
				if (marker.size() == desiredMarkerSize)
				{
					std::cout << "Found" << std::endl;

					std::cout << i + marker.size() << std::endl;
					break;
				}
				else
				{
					marker.clear();
				}
			}

		}
		
	}

}

constexpr int Part1 = 4;
constexpr int Part2 = 14;

int main()
{
	GetMarker(Part1);
	GetMarker(Part2);
}