use std::{fs, cmp::max};
use eq_common::ZKStackEqProofInput;
use celestia_types::{Blob, AppVersion};
use sha3::{Digest, Keccak256};
use ark_test_curves::{bls12_381::Fr, PrimeField, Field, AdditiveGroup};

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

    let num_powers = max(public_data.len(), blob.data.len());
    let powers_of_alpha = powers_of_n(alpha, num_powers as u64);
    println!("Length of powers_of_alpha: {:?}", powers_of_alpha.len());
    let powers_of_beta = powers_of_n(beta, num_powers as u64);
    println!("Length of powers_of_beta: {:?}", powers_of_beta.len());

    let public_alpha_uhf = uhf(public_data, &powers_of_alpha);
    let public_beta_uhf = uhf(public_data, &powers_of_beta);
    println!("public_alpha_uhf: {:?}", public_alpha_uhf);
    println!("public_beta_uhf: {:?}", public_beta_uhf);

    let private_alpha_uhf = uhf(&blob.data, &powers_of_alpha);
    let private_beta_uhf = uhf(&blob.data, &powers_of_beta);
    println!("private_alpha_uhf: {:?}", private_alpha_uhf);
    println!("private_beta_uhf: {:?}", private_beta_uhf);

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

fn uhf(data: &[u8], powers_of_challenge: &[Fr]) -> Fr {
    let mut sum = Fr::ZERO;
    for i in 0..data.len() {
        let power = powers_of_challenge[i];
        let byte = Fr::from(data[i]);
        sum += byte * power;
    }
    sum
}