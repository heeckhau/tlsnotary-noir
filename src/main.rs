use noir::{
    barretenberg::{
        prove::prove_ultra_honk,
        srs::setup_srs_from_bytecode,
        verify::{get_ultra_honk_verification_key, verify_ultra_honk},
    },
    witness::from_vec_str_to_witness_map,
};
use serde_json::Value;

const PROGRAM_JSON: &str = include_str!("../noir/target/noir.json");

fn main() {
    // 1. Load bytecode from program.json
    let json: Value = serde_json::from_str(PROGRAM_JSON).unwrap();
    let bytecode = json["bytecode"].as_str().unwrap();

    // 2. Build byte input
    // let blinder = [
    //     108, 93, 120, 205, 15, 35, 159, 124, 243, 96, 22, 128, 16, 149, 219, 216,
    // ];
    // let committed_hash = [
    //     186, 158, 101, 39, 49, 48, 26, 83, 242, 96, 10, 221, 121, 174, 62, 50, 136, 132, 232, 58,
    //     25, 32, 66, 196, 99, 85, 66, 85, 255, 1, 202, 254,
    // ];
    let date_of_birth = "1985-03-12".to_string();
    let today = [2025, 08, 29];

    // 3. Flatten inputs: first input (array of 5 bytes), then public expected sum
    let mut inputs: Vec<String> = vec![];
    inputs.push(today[2].to_string());
    inputs.push(today[1].to_string());
    inputs.push(today[0].to_string());

    // inputs.extend(committed_hash.iter().map(|b| b.to_string()));
    // inputs.push(date_of_birth);
    inputs.extend(date_of_birth.bytes().map(|b| b.to_string()));
    // inputs.extend(blinder.iter().map(|b| b.to_string()));

    println!("🔢 Inputs: {:?}", inputs);

    let input_refs: Vec<&str> = inputs.iter().map(String::as_str).collect();
    let witness = from_vec_str_to_witness_map(input_refs).unwrap();

    // 4. Setup SRS
    setup_srs_from_bytecode(bytecode, None, false).unwrap();

    // 5. Verification key
    let vk = get_ultra_honk_verification_key(bytecode, false).unwrap();

    // 6. Generate proof
    let proof = prove_ultra_honk(bytecode, witness.clone(), vk.clone(), false).unwrap();
    println!("✅ Proof generated ({} bytes)", proof.len());

    // 7. Verify
    let is_valid = verify_ultra_honk(proof, vk).expect("Verification failed");

    if is_valid {
        println!("✅ Proof verified successfully");
    } else {
        println!("❌ Proof failed to verify");
    }
}
