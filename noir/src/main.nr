fn main(
    // Private inputs (witnesses)
    transcript_data: [u8; 850],
    blinder: [u8; 16],
    // Public inputs
    committed_hash: pub [u8; 32],
) {
    // Create the concatenated input for hashing
    let mut hash_input: [u8; 866] = [0u8; 866];
    for i in 0..850 {
        hash_input[i] = transcript_data[i];
    }
    for i in 0..16 {
        hash_input[850 + i] = blinder[i];
    }

    let computed_hash = sha256::sha256_var(hash_input, 866);

    // Verify the hash matches the committed hash
    assert(computed_hash == committed_hash);
}

// #[test]
// fn test_main() {
//     main(1, 2);

//     // Uncomment to make test fail
//     // main(1, 1);
// }
