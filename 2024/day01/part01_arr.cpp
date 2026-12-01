#include <iostream>
#include <fstream>
#include <string>
#include <sstream>
#include <map>
#include <chrono>
#include <algorithm>

int main()
{
	std::fstream file("./input.txt", std::ios_base::in);
	
	std::vector<int> list1;
	std::vector<int> list2;

	int x1, x2;
	auto start = std::chrono::high_resolution_clock::now();


	while (file >> x1 >> x2) {
		list1.emplace_back(x1);
		list2.emplace_back(x2);
	}

	std::sort(list1.begin(), list1.end());
	std::sort(list2.begin(), list2.end());

	int dist{};

	for (int i{}; i < list1.size(); i++) {
		dist += std::abs(list1[i] - list2[i]);
	}

	printf("Distance: %d\n", dist);

	auto end = std::chrono::high_resolution_clock::now();
	std::chrono::duration<double> elapsed = end - start;
	auto us = std::chrono::duration_cast<std::chrono::microseconds>(elapsed).count();
	std::cout << "Elapsed time: " << us << "us\n";
}

