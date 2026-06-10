// You are managing a fleet of $N$ servers. You receive a list of requested maintenance windows, where each request is represented by a tuple [start_time, end_time].
// A single maintenance engineer can only work on one server at a time. However, to minimize downtime, you want to identify the maximum number of non-overlapping maintenance requests that a single engineer can fulfill from the provided list.
// Write a function that accepts a list of time intervals and returns the count of the maximum compatible subset of intervals.
// **Input/Output**:

// - **Input**: A list of integer pairs `[[s1, e1], [s2, e2], ...]`. (Time is represented as integers, e.g., 900 for 9:00 AM).
// - **Output**: An integer representing the count of tasks.

// **Constraints**:

// - `1 <= N <= 10^5`
// - `0 <= start_time < end_time <= 2400`
// - If a task ends at time `T`, the engineer can immediately start a new task at time `T`.

// **Example**:

// - *Input*: `[[900, 1030], [1000, 1100], [1030, 1130], [1100, 1200]]`
// - *Logic*:
//   - Task A: 900-1030
//   - Task B: 1000-1100 (Overlaps A)
//   - Task C: 1030-1130 (Compatible with A)
//   - Task D: 1100-1200 (Compatible with B, but B overlaps A. Check A->C... C overlaps D? Yes, 1130 vs 1100.)
//   - *Optimal Set*: Task A (900-1030) + Task D (1100-1200). Count = 2.
//   - *Alternative Optimal*: Task B (1000-1100) + Task D (1100-1200). Count = 2.
// - *Output*: `2`

fn main() {
    // Example Testcase
    let t1 = vec![[900, 1030], [1000, 1100], [1030, 1130], [1100, 1200]]; // expected 2
    println!("Test 1 : {}",max_non_overlapping(t1));

    // No Overlapping
    let t2 = vec![[900,1000],[1000,1100],[1100,1200]]; // expected 3
    println!("Test 2 : {}",max_non_overlapping(t2));

    // All Overlapping
    let t3 = vec![[900,1200],[900,1100],[900,1000]]; // expected 1
    println!("Test 3 : {}",max_non_overlapping(t3));

    // Single task
    let t4 = vec![[900,1000]]; // expected 1
    println!("Test 4 : {}",max_non_overlapping(t4));

    // Empty List
    let t5 = vec![]; // expected 0
    println!("Test 5 : {}",max_non_overlapping(t5));
}

fn max_non_overlapping(mut intervals : Vec<[i32;2]> ) -> i32 {
    // check for empty list
    if intervals.is_empty() {
        return 0;
    }
    
    // Sorting by end time
    intervals.sort_unstable_by_key(|iv| iv[1]);

    // Always Picking the first task
    let mut count = 1;
    let mut last_end = intervals[0][1];

    for iv in &intervals[1..] {
        if iv[0] >= last_end {
            count +=1;
            last_end = iv[1];
        }
    }

    count

}