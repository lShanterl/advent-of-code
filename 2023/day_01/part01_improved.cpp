#include <iostream>
#include <fstream>
#include <string>

int main()
{
    std::fstream file;
    file.open("input.txt", std::ios::in);

    int sum{ 0 };
    std::string str{};

    while (std::getline(file, str))
    {
        uint64_t first_pos{ str.find_first_of("0123456789")};
        uint64_t last_pos{ str.find_last_of("0123456789") };
        sum += (str[first_pos] - '0') * 10 + str[last_pos] - '0';
    }

    std::cout << sum << std::endl;
}