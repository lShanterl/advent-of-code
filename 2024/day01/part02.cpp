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

	list1.reserve(1024);
	list2.reserve(1024);
	int x1, x2;
	int line_count = 0;
	auto start = std::chrono::high_resolution_clock::now();

	while (file >> x1 >> x2) {
		++list1[x1];
		++list2[x2];
		++line_count;
	}

	auto similarity_score = 0;

	for (auto& [k, v] : list1) {
		if (list2.find(k) != list2.end()) {
			similarity_score += list2[k] * k * v;
		}
	}

	printf("Similarity score: %d\n", similarity_score);

	auto end = std::chrono::high_resolution_clock::now();
	std::chrono::duration<double> elapsed = end - start;
	auto us = std::chrono::duration_cast<std::chrono::microseconds>(elapsed).count();
	std::cout << "Elapsed time: " << us << "us\n";
}

