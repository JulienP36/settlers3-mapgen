use super::{EngineMode, TerrainFamily, TerrainProfile};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DecorationFamily {
    BigStones,
    DecorativeStones,
    BorderStones,
    SmallStones,
    Bushes,
    Cacti,
    DeadTrees,
    Graves,
    Skeletons,
    SmallBushes,
    SmallFlowers,
    SmallPlants,
    Stumps,
    Toadstools,
    Wrecks,
    Reeds,
    Reefs,
}

impl DecorationFamily {
    pub const ALL: [Self; 17] = [
        Self::BigStones,
        Self::DecorativeStones,
        Self::BorderStones,
        Self::SmallStones,
        Self::Bushes,
        Self::Cacti,
        Self::DeadTrees,
        Self::Graves,
        Self::Skeletons,
        Self::SmallBushes,
        Self::SmallFlowers,
        Self::SmallPlants,
        Self::Stumps,
        Self::Toadstools,
        Self::Wrecks,
        Self::Reeds,
        Self::Reefs,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::BigStones => "big_stones",
            Self::DecorativeStones => "decorative_stones",
            Self::BorderStones => "border_stones",
            Self::SmallStones => "small_stones",
            Self::Bushes => "bushes",
            Self::Cacti => "cacti",
            Self::DeadTrees => "dead_trees",
            Self::Graves => "graves",
            Self::Skeletons => "skeletons",
            Self::SmallBushes => "small_bushes",
            Self::SmallFlowers => "small_flowers",
            Self::SmallPlants => "small_plants",
            Self::Stumps => "stumps",
            Self::Toadstools => "toadstools",
            Self::Wrecks => "wrecks",
            Self::Reeds => "reeds",
            Self::Reefs => "reefs",
        }
    }

    pub fn required_terrain(self) -> Option<TerrainFamily> {
        match self {
            Self::Cacti | Self::DeadTrees | Self::Skeletons => Some(TerrainFamily::Desert),
            Self::Reeds => Some(TerrainFamily::Swamp),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DecorationProfile {
    rates: [f64; DecorationFamily::ALL.len()],
    pub grass_variants: bool,
}

impl DecorationProfile {
    pub fn preset(engine: EngineMode) -> Self {
        let mut profile = Self {
            rates: [100.0; DecorationFamily::ALL.len()],
            grass_variants: false,
        };
        if engine == EngineMode::Classic {
            *profile.rate_mut(DecorationFamily::Reefs) = 0.0;
        }
        profile
    }

    pub fn rate(&self, family: DecorationFamily) -> f64 {
        self.rates[family as usize]
    }

    pub fn rate_mut(&mut self, family: DecorationFamily) -> &mut f64 {
        &mut self.rates[family as usize]
    }

    pub(super) fn normalized(mut self, engine: EngineMode) -> Self {
        let preset = Self::preset(engine);
        for family in DecorationFamily::ALL {
            let rate = self.rate_mut(family);
            *rate = if rate.is_finite() {
                (rate.clamp(0.0, 500.0) * 10.0).round_ties_even() / 10.0
            } else {
                preset.rate(family)
            };
        }
        self
    }

    pub(super) fn with_terrain(mut self, terrain: TerrainProfile) -> Self {
        for family in DecorationFamily::ALL {
            if family
                .required_terrain()
                .is_some_and(|required| terrain.rate(required).effective() == 0.0)
            {
                *self.rate_mut(family) = 0.0;
            }
        }
        self
    }

    pub fn is_valid(self) -> bool {
        self.rates.iter().all(|rate| (0.0..=500.0).contains(rate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_terrain_masks_decorations_and_preserves_saved_rates() {
        let mut terrain = TerrainProfile::preset(EngineMode::Classic);
        terrain.rate_mut(TerrainFamily::Desert).enabled = false;
        terrain.rate_mut(TerrainFamily::Swamp).enabled = false;
        let profile = DecorationProfile::preset(EngineMode::Classic);
        let effective = profile.with_terrain(terrain);
        for family in [
            DecorationFamily::Cacti,
            DecorationFamily::DeadTrees,
            DecorationFamily::Skeletons,
            DecorationFamily::Reeds,
        ] {
            assert_eq!(profile.rate(family), 100.0);
            assert_eq!(effective.rate(family), 0.0);
        }
        assert_eq!(effective.rate(DecorationFamily::SmallFlowers), 100.0);
    }
}
