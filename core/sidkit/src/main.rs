pub mod guard;

use std::{env, fs, io};

use sha2::{Digest, Sha256};

use guard::{describe, GuardNode, NodeState};

fn generate_key(seed: &str) -> String {
    format!("{:x}", Sha256::digest(seed.as_bytes()))
}

fn main() -> io::Result<()> {
    let key = generate_key("capsule-alpha");
    println!("Ключ доступу: {key}");
    if let Some(path) = env::args().nth(1) {
        fs::write(&path, &key)?;
        println!("Ключ записано у {path}");
    }

    let mut node = GuardNode {
        id: String::from("N-01"),
        state: NodeState::Inactive,
    };
    println!("{}", describe(&node));
    node.escalate();
    println!("{}", describe(&node));
    node.lock(String::from("INC-7"));
    println!("{}", describe(&node));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_key_is_deterministic() {
        assert_eq!(generate_key("alpha"), generate_key("alpha"));
    }

    #[test]
    fn generate_key_differs_for_different_seed() {
        assert_ne!(generate_key("alpha"), generate_key("beta"));
    }

    #[test]
    fn generate_key_matches_sha256_reference() {
        assert_eq!(
            generate_key("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn generate_key_handles_empty_seed() {
        assert_eq!(
            generate_key(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
