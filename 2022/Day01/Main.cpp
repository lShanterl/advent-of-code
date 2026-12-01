#include <iostream>
#include <fstream>
#include <string>
#include <vector>
#include <algorithm>

struct Elf {
    std::vector<uint32_t> backpack;
    const uint32_t CaloriesAmount() const {
        uint32_t Sum = 0;
        for (auto item : backpack)
            Sum += item;
        return Sum;
    }
};

int main() {
    std::ifstream input;
    std::vector<Elf> Elves;
    input.open("data.txt");
    int ElvesCount = 0;
    Elves.emplace_back(Elf{});
    std::string calories;
    while (std::getline(input, calories))
    {
		if(calories.length() != 0)
		{
			Elves[ElvesCount].backpack.emplace_back(static_cast<uint32_t>(std::stoi(calories)));
		}
        else
        {
            Elves.emplace_back(Elf{});
            ElvesCount++;
        }
    }
    input.close();
    //auto highest = *std::max_element(Elves.begin(), Elves.end(), [](const Elf& a, const Elf& b) {return a.CaloriesAmount() < b.CaloriesAmount(); }); // it was great for part one

    std::sort(Elves.begin(), Elves.end(), [](const Elf& a, const Elf& b) {return a.CaloriesAmount() > b.CaloriesAmount(); });
    std::cout << "Number of elves: " << Elves.size() << " Highest Calories Amount: " << (Elves[0].CaloriesAmount() + Elves[1].CaloriesAmount() + Elves[2].CaloriesAmount());
}
