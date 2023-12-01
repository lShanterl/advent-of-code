#include <iostream>
#include <fstream>
#include <string>
#include <array>

//48 - 57

int main()
{
    std::fstream file;
    file.open("input.txt", std::ios::in);

    int sum{ 0 };
    std::string str{};

    const std::array<std::string,9> arr{
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine"
    };

    while (std::getline(file, str))
    {
       
        std::string num{0,0};

        int first_value{ -1 };
        int last_value{ -1 };

        for (int i = 0; i < str.size(); i++)
        {
            char c = str[i];
            if (c >= 48 && c <= 57)
                if(first_value == -1)
                    first_value = c  - '0';
                else
                    last_value = c - '0';
            else
            {
                int n = arr.size();
                for (int j = 0; j < n; j++)
                {
                    int n2 = i + arr[j].size();

                    if (!(n2 > str.size()) && str.substr(i, arr[j].size()) == arr[j])
                    {
                        if (first_value == -1)
                            first_value = j + 1;
                        else
                            last_value = j + 1;
                        break;
                    }
                }
            }
        }

        if(last_value == -1)
            last_value = first_value;

        sum += 10 * first_value + last_value;
    }

    std::cout << sum << std::endl;
}