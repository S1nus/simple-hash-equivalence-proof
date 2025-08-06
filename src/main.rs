use std::fs;
use eq_common::ZKStackEqProofInput;
use celestia_types::{Blob, AppVersion};
use sha3::{Digest, Keccak256};
use ark_test_curves::{bls12_381::Fr, PrimeField, Field};

fn main() {
    let input_json = fs::read_to_string("proof_input.json").unwrap_or_else(|_| {
        panic!("Failed reading proof JSON input from path: proof_input.json")
    });

    let input: ZKStackEqProofInput =
        serde_json::from_str(&input_json).expect("Failed deserializing proof input");

    // Step 1: Obtain the Celestia commitment for the blob
    let blob = Blob::new(
        input.namespace_id,
        input.data,
        AppVersion::from_u64(5).unwrap(),
    )
    .expect("Failed creating blob");

    let public_data = blob.commitment.hash();
    let alpha = Fr::from_le_bytes_mod_order(public_data);
    println!("alpha: {:?}", alpha);

    let mut hasher = Keccak256::new();
    hasher.update(&blob.data);
    let keccak_hash = hasher.finalize();
    let beta = Fr::from_le_bytes_mod_order(&keccak_hash);
    println!("beta: {:?}", beta);

    let powers_of_alpha = powers_of_n(alpha, public_data.len() as u64);
    println!("Length of powers_of_alpha: {:?}", powers_of_alpha.len());
    let powers_of_beta = powers_of_n(beta, blob.data.len() as u64);
    println!("Length of powers_of_beta: {:?}", powers_of_beta.len());

}

fn powers_of_n(n: Fr, k: u64) -> Vec<Fr> {
    let mut powers = Vec::new();
    let mut power = Fr::ONE;
    for _ in 0..k {
        powers.push(power);
        power *= n;
    }
    powers
}