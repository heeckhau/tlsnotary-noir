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
const PROVER_TOML: &str = include_str!("../noir/Prover.toml");

fn main() {
    // 1. Load bytecode from program.json
    let json: Value = serde_json::from_str(PROGRAM_JSON).unwrap();
    let bytecode = json["bytecode"].as_str().unwrap();

    // 2. Parse Prover.toml inputs
    let parsed: toml::Value = toml::from_str(PROVER_TOML).unwrap();
    let x = parsed.get("x").unwrap().as_integer().unwrap().to_string();
    let y = parsed.get("y").unwrap().as_integer().unwrap().to_string();
    let input_refs = vec![x.as_str(), y.as_str()];

    // 3. Build witness
    let witness = from_vec_str_to_witness_map(input_refs).unwrap();

    // 4. Setup SRS
    setup_srs_from_bytecode(bytecode, None, false).unwrap();

    // 5. Generate verification key
    let vk = get_ultra_honk_verification_key(bytecode, false).unwrap();

    // 6. Generate proof
    let proof = prove_ultra_honk(bytecode, witness.clone(), vk.clone(), false).unwrap();
    println!("✅ Proof generated ({} bytes)", proof.len());

    // 7. Verify proof
    let is_valid = verify_ultra_honk(proof, vk).expect("Verification failed to run");

    if is_valid {
        println!("✅ Proof verified successfully");
    } else {
        println!("❌ Proof failed to verify");
    }
}
