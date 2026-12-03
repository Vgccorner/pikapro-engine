//! IDs are append-only across Showdown versions: the generated tables must
//! follow the ID ledger (`src/ids/<kind>.txt`, which datagen only appends
//! to), and the ledger's entries as of a release must never move.

use pikapro_data::{champions, gen9, to_id};

/// The Showdown IDs of a ledger, in ID order.
fn ledger(text: &str) -> Vec<&str> {
    text.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect()
}

/// FNV-1a over the first `n` entries, each followed by a newline.
fn prefix_digest(ids: &[&str], n: usize) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for id in &ids[..n] {
        for byte in id.bytes().chain([b'\n']) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

/// A table's row names, in ID order.
type Names = fn(&pikapro_data::Dex) -> Vec<&'static str>;

/// Each table's ledger, its row names, and the entry count and digest of
/// the prefix that pikapro 0.3.0 shipped. New entries may follow it; it
/// never changes.
const LEDGERS: [(&str, &str, Names, usize, u64); 4] = [
    (
        "species",
        include_str!("../src/ids/species.txt"),
        |dex| dex.species.iter().map(|r| r.name).collect(),
        1388,
        0x556c_c5fe_9669_4d30,
    ),
    (
        "moves",
        include_str!("../src/ids/moves.txt"),
        |dex| dex.moves.iter().map(|r| r.name).collect(),
        851,
        0x227b_f29e_1fee_32e9,
    ),
    (
        "abilities",
        include_str!("../src/ids/abilities.txt"),
        |dex| dex.abilities.iter().map(|r| r.name).collect(),
        319,
        0x4104_ec18_fbea_a868,
    ),
    (
        "items",
        include_str!("../src/ids/items.txt"),
        |dex| dex.items.iter().map(|r| r.name).collect(),
        581,
        0x4bd8_5965_bc76_3f72,
    ),
];

#[test]
fn released_ids_never_move() {
    for (kind, text, _, released, digest) in LEDGERS {
        let ids = ledger(text);
        assert!(ids.len() >= released, "the {kind} ledger lost entries");
        assert_eq!(prefix_digest(&ids, released), digest, "an existing {kind} ID moved or changed");
    }
}

#[test]
fn tables_follow_the_ledger() {
    for (kind, text, names, ..) in LEDGERS {
        let ids = ledger(text);
        for dex in [&gen9::DEX, &champions::DEX] {
            let rows = names(dex);
            assert_eq!(rows.len(), ids.len(), "{} {kind}: table and ledger lengths differ", dex.name);
            for (i, (name, id)) in rows.iter().zip(&ids).enumerate() {
                assert_eq!(to_id(name), *id, "{} {kind} {i}: the table's {name} isn't the ledger's {id}", dex.name);
            }
        }
    }
}
