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

	int similarity_score{};

	for (int i{}; i < list1.size(); i++) {
            similarity_score += (std::upper_bound(list2.begin(), list2.end(), list1[i]) - std::lower_bound(list2.begin(), list2.end(), list1[i])) * list1[i];
	    //similarity_score += std::count(list2.begin(), list2.end(), list1[i]) * list1[i];
	}
	

	printf("Similarity score: %d\n", similarity_score);

	auto end = std::chrono::high_resolution_clock::now();
	std::chrono::duration<double> elapsed = end - start;
	auto us = std::chrono::duration_cast<std::chrono::microseconds>(elapsed).count();
	std::cout << "Elapsed time: " << us << "us\n";
}

