# Deliverable 2 – Maximum Subarray Sum (CSES 1643)

## 1. Problem Description

The task is to find the maximum possible sum of a contiguous, non-empty subarray.

The input contains the number of elements, followed by the array values. We need to print the largest sum that can be obtained by adding a continuous section of the array.

For example, if the input is:

```
8
-1 3 -2 5 3 -5 2 2

```

The output is:

```
9

```

The maximum sum comes from the subarray `3 -2 5 3`, which gives `9`.

The main challenge is finding the best section without checking every possible subarray. The input can contain up to 200,000 elements, so I use algorithms that only need to go through the array once. I also use `i64` for the values and sums because the result can be larger than the range of a 32-bit integer.

## 2. Algorithms

I implemented two different algorithms to solve this problem.

### Algorithm 1 – Kadane's Algorithm

This is my main solution.

The `max_subarray_kadane()` function goes through the array from left to right. It uses two variables: `current_sum` and `best_sum`.

The variable `current_sum` stores the maximum sum of a subarray that ends at the current position. The variable `best_sum` stores the largest subarray sum found so far.

For each new number, I have two choices. I can add it to the previous subarray, or start a new subarray with that number. I use `number.max(current_sum + number)` to choose the larger value.

After that, I compare `current_sum` with `best_sum`. If the current subarray has a larger sum, I update `best_sum`.

I initialize both variables with the first element instead of zero. This is important because the subarray must contain at least one element. It also makes the algorithm work correctly when all numbers are negative. In that case, it returns the largest individual number instead of zero.

### Algorithm 2 – Prefix Sums with Minimum Previous Prefix

The second algorithm uses prefix sums instead of keeping track of the best subarray ending at the current position.

A prefix sum is the sum of all elements from the beginning of the array up to the current position. The sum of a subarray can be calculated by subtracting an earlier prefix sum from the current prefix sum.

The `max_subarray_prefix_min()` function keeps track of three values: `prefix_sum`, `minimum_prefix_sum` and `best_sum`.

For each number, I first add it to `prefix_sum`. Then I subtract the smallest prefix sum seen earlier from the current prefix sum. This gives the sum of a possible subarray ending at the current position. I compare this value with `best_sum` and keep the larger one.

After checking the current subarray, I update `minimum_prefix_sum` if the current prefix sum is smaller. The order is important because the minimum prefix sum must come from before the current position. This ensures that the selected subarray is not empty.

I implemented this algorithm as a second approach to compare it with Kadane's algorithm.

### Input Handling and Main Function

The `parse_input()` function reads the input values. It first reads the number of elements and then stores the following values in a vector of `i64` numbers.

In `main()`, I check whether the program was started with the `--benchmark` argument. If it was, the benchmark function is called. Otherwise, the program reads the normal CSES input, uses Kadane's algorithm to calculate the answer and prints the result.

## 3. Correctness

In Kadane's algorithm, the maximum subarray ending at the current position is either the current number alone or the previous maximum subarray ending at the previous position plus the current number. The algorithm checks both choices and keeps the larger result.

After processing each number, `best_sum` stores the largest sum found so far. Since the algorithm processes every position, it finds the maximum sum of any non-empty contiguous subarray.

The prefix-sum algorithm uses the fact that a subarray sum is the difference between two prefix sums. For each position, it subtracts the smallest prefix sum found before that position. This gives the largest possible subarray sum ending at the current position.

Both algorithms should return the same maximum sum for every valid input. I added unit tests to check the sample input, arrays containing only negative numbers, a single-element array, positive numbers, different combinations of positive and negative numbers, and the input parser. The CSES integration tests also check the program's output against the expected output files.

## 4. Time and Space Complexity

Let `n` be the number of elements in the input array.

- Kadane's algorithm: O(n) time because it processes each element once.
- Prefix sums with minimum previous prefix: O(n) time because it also processes each element once.
- Auxiliary space: O(1) for both algorithms because they only use a fixed number of variables.

The input array itself requires O(n) space when it is stored in memory. This is separate from the additional working space used by the algorithms.

## 5. Benchmark Results

I tested both algorithms using the 15 CSES test input files downloaded through the provided template.

Each algorithm is measured seven times for every test case, after one warm-up run. The warm-up run is not included in the measurements. I use Rust's `Instant` timer to measure the execution time, sort the seven measurements and report the median.

I use the median because it is less affected by an unusually slow or fast measurement than a single run. Both algorithms are tested with the same input. Before measuring their execution times, the benchmark also checks that they return the same maximum subarray sum.

The benchmark results were:

**Test case 1 – 1.in**
- Input length: 10
- Maximum subarray sum: 10
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 2 – 10.in**
- Input length: 200,000
- Maximum subarray sum: 360019999220
- Kadane's algorithm: 0.130 ms
- Prefix sums with minimum prefix: 0.173 ms

**Test case 3 – 11.in**
- Input length: 1
- Maximum subarray sum: 1
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 4 – 12.in**
- Input length: 1
- Maximum subarray sum: -2
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 5 – 13.in**
- Input length: 5
- Maximum subarray sum: -1
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 6 – 14.in**
- Input length: 2
- Maximum subarray sum: -2
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 7 – 15.in**
- Input length: 1
- Maximum subarray sum: -1000000000
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 8 – 2.in**
- Input length: 10
- Maximum subarray sum: -1
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 9 – 3.in**
- Input length: 10
- Maximum subarray sum: 185
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 10 – 4.in**
- Input length: 10
- Maximum subarray sum: 154
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 11 – 5.in**
- Input length: 10
- Maximum subarray sum: 383
- Kadane's algorithm: 0.000 ms
- Prefix sums with minimum prefix: 0.000 ms

**Test case 12 – 6.in**
- Input length: 200,000
- Maximum subarray sum: 200000
- Kadane's algorithm: 0.123 ms
- Prefix sums with minimum prefix: 0.170 ms

**Test case 13 – 7.in**
- Input length: 200,000
- Maximum subarray sum: -1
- Kadane's algorithm: 0.141 ms
- Prefix sums with minimum prefix: 0.169 ms

**Test case 14 – 8.in**
- Input length: 200,000
- Maximum subarray sum: 231210956017
- Kadane's algorithm: 0.140 ms
- Prefix sums with minimum prefix: 0.171 ms

**Test case 15 – 9.in**
- Input length: 200,000
- Maximum subarray sum: 184607318819
- Kadane's algorithm: 0.130 ms
- Prefix sums with minimum prefix: 0.169 ms

The file names appear in alphabetical order in the benchmark output. This is why `10.in` to `15.in` are displayed before `2.in` to `9.in`.

The five test cases with 200,000 elements are the most useful for comparing the execution times. In these cases, Kadane's algorithm had a median reported time of 0.130 ms, while the prefix-sum algorithm had a median reported time of 0.170 ms. This means Kadane's algorithm was approximately 23.5% faster in these measurements.

For the smaller test cases, both algorithms were too fast for the displayed precision, so the results appear as `0.000 ms`. This does not mean that execution took no time. The values are rounded to three decimal places.

Both algorithms have O(n) time complexity, but Kadane's algorithm was faster in the larger test cases on my machine. The results depend on the input files, computer hardware and system activity while the benchmark is running. They should therefore be treated as measurements from my machine rather than universal performance results.

## 6. Conclusion

In this deliverable, I implemented two approaches for finding the maximum sum of a contiguous, non-empty subarray.

Kadane's algorithm is my main solution because it directly keeps track of the best subarray ending at the current position. The prefix-sum approach solves the same problem by comparing the current prefix sum with the smallest earlier prefix sum.

Both algorithms have O(n) time complexity and O(1) auxiliary space. In my benchmark, Kadane's algorithm was faster on the five test cases containing 200,000 elements, while the smaller test cases were too fast to show a difference at three decimal places. I used the prefix-sum implementation as a second approach to compare the results and check my main solution.

Through this implementation, I gained a better understanding of Kadane's algorithm, prefix sums and how two different approaches can solve the same array problem.
