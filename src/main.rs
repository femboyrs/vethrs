use k256::ecdsa::SigningKey;
use rand_chacha::ChaCha20Rng;
use rand_core::{RngCore, SeedableRng, OsRng};
use rayon::prelude::*;
use tiny_keccak::{Hasher, Keccak};
use std::sync::atomic::{AtomicBool, Ordering, AtomicU64};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::thread;
use hex;

fn eth_address_from_pubkey(pubkey: &[u8]) -> [u8; 20] {
    let mut hasher = Keccak::v256();
    let mut hash = [0u8; 32];
    hasher.update(pubkey);
    hasher.finalize(&mut hash);
    let mut addr = [0u8; 20];
    addr.copy_from_slice(&hash[12..]);
    addr
}

fn main() {
    let prefix = std::env::args()
        .nth(1)
        .expect("Usage: ./vethrs <prefix>")
        .to_lowercase();

    if !prefix.chars().all(|c| "0123456789abcdef".contains(c)) {
        panic!("Prefix must be hex (0-9, a-f)");
    }

    let expected: f64 = 16f64.powi(prefix.len() as i32);
    println!("Searching for vanity prefix '{}'", prefix);
    println!("Expected average tries: {:.0}", expected);

    let found = Arc::new(AtomicBool::new(false));
    let counter = Arc::new(AtomicU64::new(0));
    let start = Instant::now();
    let prefix_shared = prefix.clone();

    {
        let found_flag = found.clone();
        let counter_flag = counter.clone();
        thread::spawn(move || {
            loop {
                if found_flag.load(Ordering::Relaxed) {
                    break;
                }
                let tried = counter_flag.load(Ordering::Relaxed);
                let elapsed = start.elapsed().as_secs_f64();
                if elapsed > 0.0 {
                    let speed = tried as f64 / elapsed;
                    let eta = if speed > 0.0 { expected / speed } else { 0.0 };
                    println!(
                        "[LOG] Tried: {} | Speed: {:.0} keys/s | Elapsed: {:.1}s | ETA: {:.1}s",
                        tried, speed, elapsed, eta
                    );
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        });
    }

    (0u64..u64::MAX).into_par_iter().for_each(|_| {
        if found.load(Ordering::Relaxed) {
            return;
        }

        thread_local! {
            static RNG: std::cell::RefCell<ChaCha20Rng> =
                std::cell::RefCell::new(ChaCha20Rng::from_rng(OsRng).unwrap());
        }

        RNG.with(|rng_cell| {
            let mut rng = rng_cell.borrow_mut();
            let mut sk_bytes = [0u8; 32];
            rng.fill_bytes(&mut sk_bytes);
            let signing_key = SigningKey::from_bytes(&sk_bytes.into()).unwrap();

            let verifying_key = signing_key.verifying_key();
            let pubkey_bytes = verifying_key.to_encoded_point(false);
            let pubkey = pubkey_bytes.as_bytes();
            let addr = eth_address_from_pubkey(&pubkey[1..]);

            let addr_hex = hex::encode(addr);
            counter.fetch_add(1, Ordering::Relaxed);

            if addr_hex.starts_with(&prefix_shared) {
                let priv_hex = hex::encode(sk_bytes);
                println!("\n[+] Found match in {:?}!", start.elapsed());
                println!("Address: 0x{}", addr_hex);
                println!("Private key: 0x{}", priv_hex);
                found.store(true, Ordering::Relaxed);
            }
        });
    });
}
