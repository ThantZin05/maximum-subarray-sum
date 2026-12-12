use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// ------------------------------------------------------------
// Algorithm 1: Kadane's algorithm
// Keep the best subarray sum ending at the current position.
// ------------------------------------------------------------

fn max_subarray_kadane(numbers: &[i64]) -> i64 {
    assert!(!numbers.is_empty(), "The array must not be empty");

    let mut current_sum = numbers[0];
    let mut best_sum = numbers[0];

    for &number in &numbers[1..] {
        // Either extend the previous subarray or start a new one here.
        current_sum = number.max(current_sum + number);

        // Remember the best sum found anywhere in the array.
        best_sum = best_sum.max(current_sum);
    }

    best_sum
}

// ------------------------------------------------------------
// Algorithm 2: Prefix sums with the minimum previous prefix
// A subarray sum is the difference between two prefix sums.
// ------------------------------------------------------------

fn max_subarray_prefix_min(numbers: &[i64]) -> i64 {
    assert!(!numbers.is_empty(), "The array must not be empty");

    let mut prefix_sum = 0_i64;
    let mut minimum_prefix_sum = 0_i64;
    let mut best_sum = i64::MIN;

    for &number in numbers {
        prefix_sum += number;

        // Use the smallest prefix sum seen BEFORE the current position.
        // This guarantees that the selected subarray is non-empty.
        best_sum = best_sum.max(prefix_sum - minimum_prefix_sum);

        // Update the minimum only after checking the current subarray.
        minimum_prefix_sum = minimum_prefix_sum.min(prefix_sum);
    }

    best_sum
}

// ------------------------------------------------------------
// Input parsing: first value is n, followed by n array elements.
// ------------------------------------------------------------

fn parse_input(input: &str) -> Vec<i64> {
    let mut tokens = input.split_whitespace();

    let n: usize = tokens
        .next()
        .expect("Missing array length")
        .parse()
        .expect("Invalid array length");

    let numbers: Vec<i64> = tokens
        .take(n)
        .map(|token| token.parse().expect("Invalid array value"))
        .collect();

    assert_eq!(
        numbers.len(),
        n,
        "The input does not contain the declared number of elements"
    );

    numbers
}

// ------------------------------------------------------------
// Benchmark:  Each algorithm is measured 7 times per input file.
// The median measurement is reported.
// ------------------------------------------------------------

fn median_time<F>(mut algorithm: F, repetitions: usize) -> Duration
where
    F: FnMut() -> i64,
{
    assert!(repetitions > 0, "At least one measurement is required");

    // One warm-up run is not included in the measurements.
    std::hint::black_box(algorithm());

    let mut measurements = Vec::with_capacity(repetitions);

    for _ in 0..repetitions {
        let start = Instant::now();
        let result = algorithm();
        std::hint::black_box(result);
        measurements.push(start.elapsed());
    }

    measurements.sort_unstable();
    measurements[measurements.len() / 2]
}

fn find_input_files(directory: &Path) -> Vec<PathBuf> {
    let mut input_files = Vec::new();

    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Could not read {}: {}", directory.display(), error);
            return input_files;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                if path.extension().and_then(|extension| extension.to_str()) == Some("in") {
                    input_files.push(path);
                }
            }
            Err(error) => eprintln!("Could not read a directory entry: {}", error),
        }
    }

    input_files.sort();
    input_files
}

fn run_benchmark() {
    let repetitions = 7;
    let input_directory = Path::new("tests/inout");
    let input_files = find_input_files(input_directory);

    println!("Maximum Subarray Sum benchmark");
    println!("Measurements per algorithm: {}", repetitions);
    println!("Reported measurement: median of {} runs", repetitions);
    println!();

    if input_files.is_empty() {
        eprintln!(
            "No .in files found in {}. Check that the CSES test files have been downloaded.",
            input_directory.display()
        );
        return;
    }

    for (index, filename) in input_files.iter().enumerate() {
        let input_text = match std::fs::read_to_string(filename) {
            Ok(content) => content,
            Err(error) => {
                eprintln!("Could not read {}: {}", filename.display(), error);
                continue;
            }
        };

        let numbers = parse_input(&input_text);

        // Verify that both algorithms produce the same answer.
        let kadane_result = max_subarray_kadane(&numbers);
        let prefix_result = max_subarray_prefix_min(&numbers);

        assert_eq!(
            kadane_result,
            prefix_result,
            "Algorithms disagree on {}",
            filename.display()
        );

        // Benchmark both algorithms on the same input.
        let kadane_time = median_time(|| max_subarray_kadane(&numbers), repetitions);
        let prefix_time = median_time(|| max_subarray_prefix_min(&numbers), repetitions);

        let kadane_ms = kadane_time.as_secs_f64() * 1_000.0;
        let prefix_ms = prefix_time.as_secs_f64() * 1_000.0;

        let test_name = filename
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_else(|| "unknown".into());

        println!("Test case {}: {}", index + 1, test_name);
        println!("Input length: {}", numbers.len());
        println!("Maximum subarray sum: {}", kadane_result);
        println!("Kadane's algorithm: {:.3} ms", kadane_ms);
        println!("Prefix sums with minimum prefix: {:.3} ms", prefix_ms);
        println!();
    }
}

// ------------------------------------------------------------
// Main: benchmark mode
// ------------------------------------------------------------

//https://cses.fi/problemset/result/19585485/

fn main() {
    if std::env::args().any(|argument| argument == "--benchmark") {
        run_benchmark();
        return;
    }

    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let numbers = parse_input(&input);
    let answer = max_subarray_kadane(&numbers);

    println!("{}", answer);
}

// ------------------------------------------------------------
// Unit tests for both algorithms and the input parser
// ------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::{max_subarray_kadane, max_subarray_prefix_min, parse_input};

    #[test]
    fn sample_input_returns_nine() {
        let numbers = vec![-1, 3, -2, 5, 3, -5, 2, 2];
        assert_eq!(max_subarray_kadane(&numbers), 9);
        assert_eq!(max_subarray_prefix_min(&numbers), 9);
    }

    #[test]
    fn all_negative_numbers_return_the_largest_element() {
        let numbers = vec![-8, -3, -5, -2, -7];
        assert_eq!(max_subarray_kadane(&numbers), -2);
        assert_eq!(max_subarray_prefix_min(&numbers), -2);
    }

    #[test]
    fn one_element_array_returns_that_element() {
        let numbers = vec![-10];
        assert_eq!(max_subarray_kadane(&numbers), -10);
        assert_eq!(max_subarray_prefix_min(&numbers), -10);
    }

    #[test]
    fn all_positive_numbers_return_the_total_sum() {
        let numbers = vec![2, 4, 1, 3];
        assert_eq!(max_subarray_kadane(&numbers), 10);
        assert_eq!(max_subarray_prefix_min(&numbers), 10);
    }

    #[test]
    fn both_algorithms_agree_on_various_inputs() {
        let test_cases = vec![
            vec![1, -2, 3, 4, -1],
            vec![-5, -1, -8],
            vec![0, 0, 0],
            vec![5, -10, 6, 7, -2],
            vec![-2, 3, -1, 4, -5, 2],
        ];

        for numbers in test_cases {
            assert_eq!(
                max_subarray_kadane(&numbers),
                max_subarray_prefix_min(&numbers),
                "The algorithms disagree for {:?}",
                numbers
            );
        }
    }

    #[test]
    fn parser_reads_the_declared_array() {
        let numbers = parse_input("5\n1 -2 3 4 -1\n");
        assert_eq!(numbers, vec![1, -2, 3, 4, -1]);
    }
}
