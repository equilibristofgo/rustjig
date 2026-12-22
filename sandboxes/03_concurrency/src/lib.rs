use std::thread;

pub fn parallel_sum(values: &[i64], workers: usize) -> i64 {
    if values.is_empty() || workers == 0 {
        return 0;
    }
    let chunk_size = values.len().div_ceil(workers);
    thread::scope(|scope| {
        let handles: Vec<_> = values
            .chunks(chunk_size)
            .map(|chunk| scope.spawn(move || chunk.iter().copied().sum::<i64>()))
            .collect();
        handles
            .into_iter()
            .filter_map(|h| h.join().ok())
            .sum::<i64>()
    })
}

#[cfg(test)]
mod tests {
    use super::parallel_sum;

    #[test]
    fn sums_across_threads() {
        let data: Vec<i64> = (1..=100).collect();
        assert_eq!(parallel_sum(&data, 4), 5050);
    }

    #[test]
    fn handles_empty_input() {
        assert_eq!(parallel_sum(&[], 4), 0);
    }
}
