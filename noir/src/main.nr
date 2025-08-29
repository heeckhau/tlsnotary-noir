// File: src/main.nr

fn main(teststring: str<10>, committed_hash: pub [u8; 32]) {
    assert(teststring == "teststring");
    let hash = [
        60, 135, 39, 224, 25, 164, 43, 68, 70, 103, 165, 135, 182, 0, 18, 81, 190, 202, 218, 187,
        179, 107, 254, 216, 8, 122, 146, 193, 136, 130, 209, 17,
    ];
    assert(committed_hash == hash);

    let computed_hash = sha256::sha256_var(teststring.as_bytes(), 10);

    assert(computed_hash == committed_hash);
}
