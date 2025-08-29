// File: src/main.nr

fn main(teststring: str<10>, committed_hash: pub [u8; 32], blinder: [u8; 16]) {
    assert(teststring == "teststring");
    let teststring_hash = [
        60, 135, 39, 224, 25, 164, 43, 68, 70, 103, 165, 135, 182, 0, 18, 81, 190, 202, 218, 187,
        179, 107, 254, 216, 8, 122, 146, 193, 136, 130, 209, 17,
    ];
    let computed_hash = sha256::sha256_var(teststring.as_bytes(), 10);

    assert(computed_hash == teststring_hash);

    let hc_blinder: [u8; 16] =
        [108, 93, 120, 205, 15, 35, 159, 124, 243, 96, 22, 128, 16, 149, 219, 216];

    assert(blinder == hc_blinder);

    let mut hash_input: [u8; 26] = [0; 26];
    for i in 0..10 {
        hash_input[i] = teststring.as_bytes()[i];
    }
    for i in 0..16 {
        hash_input[10 + i] = blinder[i];
    }
    let computed_hash = sha256::sha256_var(hash_input, 26);
    assert(computed_hash == committed_hash);
}
