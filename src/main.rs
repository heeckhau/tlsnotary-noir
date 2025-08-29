use noir::{
    barretenberg::{
        prove::{prove_ultra_honk, prove_ultra_honk_keccak},
        srs::{setup_srs, setup_srs_from_bytecode},
        verify::{get_ultra_honk_verification_key, verify_ultra_honk_keccak},
    },
    witness::from_vec_str_to_witness_map,
};

const PROGRAM_JSON: &str = include_str!("../noir/target/noir.json");
const PROVER_TOML: &str = include_str!("../noir/Prover.toml");

fn main() {
    // 1. Load bytecode string from JSON
    let json: serde_json::Value = serde_json::from_str(PROGRAM_JSON).unwrap();
    let bytecode = json["bytecode"].as_str().expect("Missing bytecode");

    // Step 2: Parse Prover.toml
    let parsed: toml::Value = toml::from_str(PROVER_TOML).expect("Invalid TOML");

    // Step 3: Build ordered Vec<String> as expected by from_vec_str_to_witness_map
    let mut inputs: Vec<String> = vec![];

    for key in ["transcript_data", "blinder", "committed_hash"] {
        let arr = parsed
            .get(key)
            .and_then(|v| v.as_array())
            .unwrap_or_else(|| panic!("Missing or invalid array for {}", key));

        inputs.extend(arr.iter().map(|val| val.as_integer().unwrap().to_string()));
    }

    // Convert to Vec<&str> as expected by noir-rs
    println!("Input length: {}", inputs.len());
    println!("First 5 inputs: {:?}", &inputs[..5]);
    println!("Last 5 inputs: {:?}", &inputs[inputs.len() - 5..]);
    let input_refs: Vec<&str> = inputs.iter().map(String::as_str).collect();

    let witness = from_vec_str_to_witness_map(input_refs).unwrap();
    // 4. Setup SRS (auto-download if needed)
    setup_srs_from_bytecode(bytecode, None, false).unwrap();

    // 5. Load or compute verification key

    let vk = get_ultra_honk_verification_key(bytecode, false).expect("VK generation failed");

    // 6. Generate proof (set low_memory_mode = false or true as needed)
    let proof = prove_ultra_honk(bytecode, witness, vk, false).expect("Proof failed");

    println!("Proof generated ({} bytes)", proof.len());
    println!("Proof: 0x{}", hex::encode(&proof));
}
