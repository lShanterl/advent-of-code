#include <iostream>
#include <fstream>
#include <vector>
#include <string>

#include "Enums.hpp"
#include "Parts.hpp"

// Opponent 
// A - Rock
// B - Paper
// C - Scissors

// Elf
// X - Rock
// Y - Paper
// Z - Scissors

//Score for each shape
// Rock - 1
// Paper - 2
// Scissors - 3

int main()
{
	std::cout << Part2::CalculateScore() << std::endl;
}