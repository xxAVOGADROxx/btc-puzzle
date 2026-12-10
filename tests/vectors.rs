//! Comprobamos nuestra implementación contra la librería k256 y contra puzzles ya resueltos.

use btc_puzzle::address::{address, compressed, h160_from_address, hash160};
use btc_puzzle::field::Fe;
use btc_puzzle::point::{self, mul_g};
use btc_puzzle::random_u128;
use btc_puzzle::walk::Walker;
use k256::elliptic_curve::sec1::ToEncodedPoint;

fn reference_pubkey(k: u128) -> Vec<u8> {
    let mut b = [0u8; 32];
    b[16..].copy_from_slice(&k.to_be_bytes());
    let sk = k256::SecretKey::from_slice(&b).unwrap();
    sk.public_key().to_encoded_point(true).as_bytes().to_vec()
}

#[test]
fn field_inverse() {
    for _ in 0..50 {
        let a = Fe::from_hex(&format!("{:032x}{:032x}", random_u128(), random_u128()));
        assert_eq!(a * a.inv(), Fe::ONE);
        assert_eq!((a - a), Fe::ZERO);
        assert_eq!(a + (-a), Fe::ZERO);
    }
}

#[test]
fn g_is_on_curve() {
    assert!(point::g().is_on_curve());
}

#[test]
fn scalar_mul_matches_k256() {
    for _ in 0..30 {
        let k = random_u128() | 1;
        let p = mul_g(k).unwrap();
        assert!(p.is_on_curve());
        assert_eq!(compressed(&p).to_vec(), reference_pubkey(k), "k = {k:#x}");
    }
}

#[test]
fn puzzle_1_and_14() {
    assert_eq!(address(&mul_g(1).unwrap()), "1BgGZ9tcN4rm9KBzDn7KprQz87SZ26SAMH");
    let p14 = mul_g(0x2930).unwrap();
    assert_eq!(address(&p14), "1ErZWg5cFCe4Vw5BzgfzB74VNLaXEiEkhk");
    let pk: String = compressed(&p14).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(pk, "03b4f1de58b8b41afe9fd4e5ffbdafaeab86c5db4769c15d6e6011ae7351e54759");
}

#[test]
fn address_roundtrip() {
    let h = h160_from_address("1PWo3JeB9jrGwfHDNpdGK54CRas7fsVzXU").unwrap();
    assert_eq!(btc_puzzle::address::address_from_h160(&h), "1PWo3JeB9jrGwfHDNpdGK54CRas7fsVzXU");
    assert!(h160_from_address("1PWo3JeB9jrGwfHDNpdGK54CRas7fsVzXV").is_err());
}

#[test]
fn walker_matches_scalar_mul() {
    let mut w = Walker::new(64);
    let mut out = Vec::new();
    // incluye bases pequeñas donde aparece el caso x_T == x_Q (s = i)
    for s in [0u128, 1, 5, 63, 64, 1000, random_u128() >> 1] {
        let mut base = mul_g(s);
        let mut k = s;
        for _ in 0..3 {
            w.next_block(base, &mut out);
            for p in &out {
                k += 1;
                assert_eq!(*p, mul_g(k), "s = {s}, k = {k}");
            }
            base = *out.last().unwrap();
        }
    }
}

#[test]
fn hash160_of_known_pubkey() {
    let h = hash160(&compressed(&mul_g(0x2930).unwrap()));
    assert_eq!(h, h160_from_address("1ErZWg5cFCe4Vw5BzgfzB74VNLaXEiEkhk").unwrap());
}
