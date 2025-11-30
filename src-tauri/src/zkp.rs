use ark_bls12_381::{Bls12_381, Fr};
use ark_ff::PrimeField;
use ark_groth16::{Groth16, ProvingKey, VerifyingKey};
use ark_r1cs_std::fields::fp::FpVar;
use ark_r1cs_std::prelude::*;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_serialize::CanonicalSerialize;
use ark_snark::SNARK;
use ark_std::rand::rngs::StdRng;
use ark_std::rand::SeedableRng;

// Define a simple circuit: proving knowledge of a square root
// x = y^2
#[derive(Clone)]
pub struct SquareRootCircuit<F: PrimeField> {
    pub x: Option<F>, // Public input
    pub y: Option<F>, // Private witness
}

impl<F: PrimeField> ConstraintSynthesizer<F> for SquareRootCircuit<F> {
    fn generate_constraints(self, cs: ConstraintSystemRef<F>) -> Result<(), SynthesisError> {
        // Allocate the private witness `y`
        let y = FpVar::new_witness(cs.clone(), || {
            self.y.ok_or(SynthesisError::AssignmentMissing)
        })?;

        // Allocate the public input `x`
        let x = FpVar::new_input(cs.clone(), || {
            self.x.ok_or(SynthesisError::AssignmentMissing)
        })?;

        // Enforce y * y == x
        y.mul_equals(&y, &x)?;

        Ok(())
    }
}

pub struct ZkpManager {
    pk: ProvingKey<Bls12_381>,
    vk: VerifyingKey<Bls12_381>,
}

impl ZkpManager {
    pub fn new() -> Self {
        let mut rng = StdRng::seed_from_u64(42);

        // Setup the circuit with dummy values to generate keys
        let circuit = SquareRootCircuit { x: None, y: None };

        let (pk, vk) = Groth16::<Bls12_381>::circuit_specific_setup(circuit, &mut rng).unwrap();

        Self { pk, vk }
    }

    pub fn generate_proof(&self, secret: u64) -> (Vec<u8>, Vec<u8>) {
        let mut rng = StdRng::seed_from_u64(123);

        let y = Fr::from(secret);
        let x = y * y;

        let circuit = SquareRootCircuit {
            x: Some(x),
            y: Some(y),
        };

        let proof = Groth16::<Bls12_381>::prove(&self.pk, circuit, &mut rng).unwrap();

        let mut proof_serialized = Vec::new();
        proof.serialize_compressed(&mut proof_serialized).unwrap();

        let mut inputs_serialized = Vec::new();
        x.serialize_compressed(&mut inputs_serialized).unwrap();

        (proof_serialized, inputs_serialized)
    }

    pub fn verify_proof(&self, proof_bytes: Vec<u8>, public_inputs_bytes: Vec<u8>) -> bool {
        use ark_serialize::CanonicalDeserialize;

        let proof = match ark_groth16::Proof::<Bls12_381>::deserialize_compressed(&proof_bytes[..])
        {
            Ok(p) => p,
            Err(_) => return false,
        };

        let x = match Fr::deserialize_compressed(&public_inputs_bytes[..]) {
            Ok(i) => i,
            Err(_) => return false,
        };

        Groth16::<Bls12_381>::verify(&self.vk, &[x], &proof).unwrap_or(false)
    }
}
