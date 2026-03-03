use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

fn is_prime(n: u64) -> bool {
    if n <= 1 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    let root = (n as f64).sqrt() as u64;
    for i in (3..=root).step_by(2) {
        if n % i == 0 {
            return false;
        }
    }
    true
}

fn main() {
    let limit: u64 = 100_000;
    let num_threads = 10;

    let next_number = Arc::new(Mutex::new(2u64));
    let prime_count = Arc::new(Mutex::new(0u64));

    let mut handles = vec![];

    for thread_id in 0..num_threads {
        let next_number = Arc::clone(&next_number);
        let prime_count = Arc::clone(&prime_count);

        let handle = thread::spawn(move || {
            let start = Instant::now();
            let mut local_count = 0u64;

            loop {
                let n = {
                    let mut num = next_number.lock().unwrap();
                    if *num > limit {
                        break;
                    }
                    let current = *num;
                    *num += 1;
                    current
                };

                if is_prime(n) {
                    local_count += 1;
                }
            }

            let mut count = prime_count.lock().unwrap();
            *count += local_count;

            let elapsed = start.elapsed();
            println!(
                "Thread {:2} | time: {:.3}s | primes found: {}",
                thread_id,
                elapsed.as_secs_f64(),
                local_count
            );
        });

        handles.push(handle);
    }

    let total_start = Instant::now();

    for handle in handles {
        handle.join().unwrap();
    }

    let final_count = prime_count.lock().unwrap();
    println!("-------------------------------------------");
    println!("Total primes up to {}: {}", limit, final_count);
    println!("Total time: {:.3}s", total_start.elapsed().as_secs_f64());
}
