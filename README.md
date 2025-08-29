Experimenting with Noir circuit for TLSNotary commitments

What works:
```
nargo test
nargo execute
bb prove --bytecode_path ./target/noir.json --witness_path ./target/noir.gz -o ./target
bb write_vk -b ./target/noir.json -o ./target
bb verify -k ./target/vk -p ./target/proof
```

What does not work
```
cargo run
```

It does run if I comment the last three lines of main.nr:
```
   let computed_hash = sha256::sha256_var(hash_input, 26);
    println(computed_hash);

    // Verify the hash matches the committed hash
    assert(computed_hash == committed_hash);
```

WHY???