// noir/src/main.nr
fn main(input: [u8; 5], expected_sum: pub u32) {
    let mut sum = 0u32;
    for i in 0..5 {
        sum += input[i] as u32;
    }

    assert(sum == expected_sum);
}
