#include <iostream>
#include <fstream>
#include <string>

int main()
{
    std::fstream file;
    file.open("input.txt", std::ios::in);

    int sum{ 0 };
    std::string str{};

    const std::pair<std::string, std::string> arr[]{
        {"one", "one1one"},
		{"two", "two2two"},
        {"three", "three3three"},
        {"four", "four4four"},
        {"five", "five5five"},
        {"six", "six6six"},
		{"seven", "seven7seven"},
		{"eight", "eight8eight"},
		{"nine", "nine9nine"},
    };

    while (std::getline(file, str))
    {
        for(const auto& [str1, str2] : arr)
		{
            int pos{ 0 };
			while ((pos = str.find(str1, pos)) != std::string::npos)
			{
                str.replace(pos, str1.size(), str2);
                pos += str2.size();
			}
		}
        uint64_t first_pos{ str.find_first_of("0123456789")};
        uint64_t last_pos{ str.find_last_of("0123456789") };

        sum += (str[first_pos] - '0') * 10 + str[last_pos] - '0';
    }

    std::cout << sum << std::endl;
}