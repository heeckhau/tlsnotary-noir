use noir::{
    barretenberg::{
        prove::prove_ultra_honk,
        srs::setup_srs_from_bytecode,
        verify::{get_ultra_honk_verification_key, verify_ultra_honk},
    },
    witness::from_vec_str_to_witness_map,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

const PROGRAM_JSON: &str = include_str!("../noir/target/noir.json");

fn main() {
    // 1. Load bytecode from program.json
    let json: Value = serde_json::from_str(PROGRAM_JSON).unwrap();
    let bytecode = json["bytecode"].as_str().unwrap();

    let birthday = "1985-03-12".to_string();
    let blinder = [
        108, 93, 120, 205, 15, 35, 159, 124, 243, 96, 22, 128, 16, 149, 219, 216,
    ];

    let mut preimage = Vec::with_capacity(26);
    preimage.extend_from_slice(birthday.as_bytes());
    preimage.extend_from_slice(&blinder);
    let hash = Sha256::digest(&preimage);

    let committed_hash = [
        186, 158, 101, 39, 49, 48, 26, 83, 242, 96, 10, 221, 121, 174, 62, 50, 136, 132, 232, 58,
        25, 32, 66, 196, 99, 85, 66, 85, 255, 1, 202, 254,
    ];

    assert_eq!(hash.as_slice(), committed_hash);

    let mut inputs: Vec<String> = vec![];
    inputs.push("29".to_string());
    inputs.push("8".to_string());
    inputs.push("2025".to_string());
    inputs.extend(hash.iter().map(|b| b.to_string()));
    inputs.extend(birthday.bytes().map(|b| b.to_string()));
    inputs.extend(blinder.iter().map(|b| b.to_string()));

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
