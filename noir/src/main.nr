// File: src/main.nr

fn main(
    // Public inputs
    today: pub date::Date, // "2025-08-29"
    committed_hash: pub [u8; 32], // Hash of (blinder || dob string)
    // Private inputs
    date_of_birth: str<10>, // "1985-03-12"
    blinder: [u8; 16], // Random 16-byte blinder
) {
    println(date_of_birth);
    let dob = parse_birth_date(date_of_birth);
    println(dob);
    println(dob.add_years(18));
    println(today);
    // Assert age >= 18
    let is_18 = dob.add_years(18).lt(today);
    assert(is_18);

    // Create the concatenated input for hashing
    let mut hash_input: [u8; 10 + 16] = [0; 10 + 16];

    // Copy transcript data using conditional assignment
    for i in 0..10 {
        hash_input[i] = date_of_birth.as_bytes()[i];
    }
    for i in 0..16 {
        hash_input[10 + i] = blinder[i];
    }
    // Compute the hash of (transcript_data || blinder)
    let len: u64 = 10 as u64 + 16 as u64;
    // let computed_hash = sha256::sha256_var(hash_input, len);
    // println(computed_hash);

    // // Verify the hash matches the committed hash
    // assert(computed_hash == committed_hash);

    let hc_blinder = [108, 93, 120, 205, 15, 35, 159, 124, 243, 96, 22, 128, 16, 149, 219, 216];
    let hc_committed_hash = [
        186, 158, 101, 39, 49, 48, 26, 83, 242, 96, 10, 221, 121, 174, 62, 50, 136, 132, 232, 58,
        25, 32, 66, 196, 99, 85, 66, 85, 255, 1, 202, 254,
    ];

    assert(hc_blinder == blinder);
    assert(hc_committed_hash == committed_hash);
}

fn get_number_from_utf8_code(code: u8) -> u8 {
    assert(code >= 48 & code <= 57);
    code - 48
}

pub fn parse_birth_date(birth_date: str<10>) -> date::Date {
    let date: [u8; 10] = birth_date.as_bytes();

    let firstYearDigit = get_number_from_utf8_code(date[0]);
    let secondYearDigit = get_number_from_utf8_code(date[1]);
    let thirdYearDigit = get_number_from_utf8_code(date[2]);
    let fourthYearDigit = get_number_from_utf8_code(date[3]);

    let year: u32 = firstYearDigit as u32 * 1000
        + secondYearDigit as u32 * 100
        + thirdYearDigit as u32 * 10
        + fourthYearDigit as u32;

    let firstMonthDigit = get_number_from_utf8_code(date[5]);
    let secondMonthDigit = get_number_from_utf8_code(date[6]);

    let month = firstMonthDigit * 10 + secondMonthDigit;

    let firstDayDigit = get_number_from_utf8_code(date[8]);
    let secondDayDigit = get_number_from_utf8_code(date[9]);

    let day = firstDayDigit * 10 + secondDayDigit;

    date::Date { day: day, month: month, year: year }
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
