//! Pokémon Champions' regulations as Showdown plays them: each one's VGC,
//! VGC best-of-3 and Battle Stadium Singles formats, their rulesets and the
//! regulation's banlist (`config/formats.ts` at the pinned commit,
//! generated into `regulation/data.rs`).
//!
//! Every regulation here plays on Showdown's `champions` mod, the one
//! Champions dex ([`crate::champions`]): regulations differ in what teams
//! may bring, not in mechanics. A regulation Showdown plays on a mod of
//! its own, with other move and ability data (Reg M-B's frozen
//! `championsregmb`), isn't one.

use crate::{AbilityId, ItemId, MoveId, SpeciesId};

mod data;

pub use data::Regulation;

/// One of a regulation's Showdown formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RegulationFormatKind {
    /// Doubles, bring 6 pick 4, Open Team Sheets (`gen9championsvgc2026reg…`).
    Vgc,
    /// The VGC format's best-of-3 ladder, Force Open Team Sheets (`…bo3`).
    VgcBestOf3,
    /// Battle Stadium Singles, bring 6 pick 3 (`gen9championsbssreg…`).
    Bss,
}

impl RegulationFormatKind {
    /// The three, in [`RegulationInfo::formats`]' order.
    pub const ALL: [RegulationFormatKind; 3] =
        [RegulationFormatKind::Vgc, RegulationFormatKind::VgcBestOf3, RegulationFormatKind::Bss];

    const fn index(self) -> usize {
        match self {
            RegulationFormatKind::Vgc => 0,
            RegulationFormatKind::VgcBestOf3 => 1,
            RegulationFormatKind::Bss => 2,
        }
    }
}

/// A Showdown format of a regulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegulationShowdownFormat {
    /// Showdown's id (`gen9championsvgc2026regmd`).
    pub id: &'static str,
    /// Showdown's name (`[Gen 9 Champions] VGC 2026 Reg M-D`).
    pub name: &'static str,
    /// Its `ruleset`, as written in `config/formats.ts`.
    pub ruleset: &'static [&'static str],
}

/// A `banlist` entry of a regulation, as Showdown's `validateBanRule`
/// reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Ban {
    /// `pokemon:<forme>`: that forme.
    Pokemon(SpeciesId),
    /// `basepokemon:<species>`: the species and its formes.
    BasePokemon(SpeciesId),
    /// `move:<move>`.
    Move(MoveId),
    /// `ability:<ability>`.
    Ability(AbilityId),
    /// `item:<item>`.
    Item(ItemId),
}

/// What a regulation is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegulationInfo {
    /// Its name (`M-D`).
    pub name: &'static str,
    /// Its formats, by [`RegulationFormatKind`] (`Vgc`, `VgcBestOf3`, `Bss`).
    pub formats: [RegulationShowdownFormat; 3],
    /// Its banlist, in Showdown's order: the same in each of its formats.
    pub bans: &'static [Ban],
}

impl Regulation {
    /// Its name (`M-D`).
    pub const fn name(self) -> &'static str {
        self.info().name
    }

    /// One of its Showdown formats.
    pub const fn format(self, kind: RegulationFormatKind) -> &'static RegulationShowdownFormat {
        &self.info().formats[kind.index()]
    }

    /// The Showdown id of one of its formats (`gen9championsbssregmd`).
    pub const fn showdown_id(self, kind: RegulationFormatKind) -> &'static str {
        self.format(kind).id
    }

    /// The regulation and format a Showdown format id names, compared as
    /// Showdown ids (`[Gen 9 Champions] VGC 2026 Reg M-D` too).
    pub fn from_showdown_id(id: &str) -> Option<(Regulation, RegulationFormatKind)> {
        Regulation::ALL.iter().find_map(|&r| {
            RegulationFormatKind::ALL.into_iter().find(|&k| crate::id_eq(r.showdown_id(k), id)).map(|k| (r, k))
        })
    }
}
