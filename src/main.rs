// Collatz Conjecture Analyzer

// Take any positive integer and apply: if even divide by 2, if odd multiply by 3 and add 1
// Count steps until reaching 1
// Find which starting number under 1000 takes the most steps

fn main() {
    println!("Welcome to the Collatz Conjecture Analyzer!");

    let mut max_steps = 0;
    let mut number_with_max_steps = 0;

    for start in 1..1000 {
        let mut current: u64 = start as u64;
        let mut steps = 0;

        while current != 1 {
            if current % 2 == 0 {
                current /= 2;
            } else {
                current = current * 3 + 1;
            }
            steps += 1;
        }

        println!("Number {} took {} steps", start, steps);

        if steps > max_steps {
            max_steps = steps;
            number_with_max_steps = start;
        }
    }

    println!();
    println!("Number with the most steps: {} ({} steps)", number_with_max_steps, max_steps);
}