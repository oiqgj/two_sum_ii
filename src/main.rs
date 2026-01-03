use std::cmp::Ordering;

fn main() {
    let array = vec![2, 7, 11, 15];

    let result = two_sum(&array, 9);

    println!("{:?}", result);
}

fn two_sum(numbers: &[i32], target: i32) -> Vec<i32> {
    let mut ptr_a = 0;
    let mut ptr_b = numbers.len().saturating_sub(1);

    while ptr_a < ptr_b {
        match (numbers[ptr_a] + numbers[ptr_b]).cmp(&target) {
            Ordering::Greater => ptr_b -= 1,
            Ordering::Less => ptr_a += 1,
            Ordering::Equal => return vec![(ptr_a + 1) as i32, (ptr_b + 1) as i32],
        }
    }

    vec![]
}
