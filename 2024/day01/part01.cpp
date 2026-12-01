#include <iostream>
#include <fstream>
#include <string>
#include <sstream>
#include <map>
#include <chrono>

int main()
{
	std::fstream file("./input.txt", std::ios_base::in);
	
	std::map<int, int> list1;
	std::map<int, int> list2;

	std::string line;

	int x1, x2;
	int line_count = 0;
	auto start = std::chrono::high_resolution_clock::now();


	while (file >> x1 >> x2) {
		++list1[x1];
		++list2[x2];
		++line_count;
	}

	auto l1 = list1.begin();
	auto l2 = list2.begin();

	auto dist = 0;
	
	for (int i{}; i < line_count; ++i) {

		dist += abs(l1->first - l2->first);

		if (l1->second > 1) --l1->second;
		else ++l1;
		
		if(l2->second > 1) --l2->second;
		else ++l2;
	}

	printf("Distance: %d\n",dist);

	auto end = std::chrono::high_resolution_clock::now();
	std::chrono::duration<double> elapsed = end - start;
	auto us = std::chrono::duration_cast<std::chrono::microseconds>(elapsed).count();
	std::cout << "Elapsed time: " << us << "us\n";
}

