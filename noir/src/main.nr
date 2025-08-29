use dep::date::Date;

fn main(
    // Public inputs
    today: pub date::Date, // "2025-08-29"
    committed_hash: pub [u8; 32], // Hash of (blinder || dob string)
    // Private inputs
    date_of_birth: str<10>, // "1985-03-12"
    blinder: [u8; 16], // Random 16-byte blinder
) {
    let dob = parse_birth_date(date_of_birth);

    // Assert age >= 18
    let is_18 = dob.add_years(18).lt(today);
    assert(is_18);

    // Create the concatenated input for hashing
    let mut hash_input: [u8; 26] = make_hash_input(date_of_birth, blinder);
    println(hash_input);

    let computed_hash = sha256::sha256_var(hash_input, 26);
    println(computed_hash);

    // Verify the hash matches the committed hash
    assert(computed_hash == committed_hash);
}

fn make_hash_input(dob: str<10>, blinder: [u8; 16]) -> [u8; 26] {
    let mut input: [u8; 26] = [0; 26];
    for i in 0..10 {
        input[i] = dob.as_bytes()[i];
    }
    for i in 0..16 {
        input[10 + i] = blinder[i];
    }
    input
}

pub fn parse_birth_date(birth_date: str<10>) -> date::Date {
    let date: [u8; 10] = birth_date.as_bytes();
    let date_str: str<8> =
        [date[0], date[1], date[2], date[3], date[5], date[6], date[8], date[9]].as_str_unchecked();
    Date::from_str_long_year(date_str)
}

#[test]
fn test_max_is_over_18() {
    // Private input
    let date_of_birth = "1985-03-12";
    let blinder = [108, 93, 120, 205, 15, 35, 159, 124, 243, 96, 22, 128, 16, 149, 219, 216];

    // Public input
    let today = date::Date { year: 2025, month: 8, day: 29 };
    let committed_hash = [
        186, 158, 101, 39, 49, 48, 26, 83, 242, 96, 10, 221, 121, 174, 62, 50, 136, 132, 232, 58,
        25, 32, 66, 196, 99, 85, 66, 85, 255, 1, 202, 254,
    ];

    main(today, committed_hash, date_of_birth, blinder);
}
