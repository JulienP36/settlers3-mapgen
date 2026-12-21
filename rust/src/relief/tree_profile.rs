//! Editable tree quotas and forest placement, independent of start bonuses.

use super::EngineMode;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaplingPlacement {
    Everywhere,
    ForestsOnly,
    OutsideForests,
}

impl SaplingPlacement {
    pub fn key(self) -> &'static str {
        match self {
            Self::Everywhere => "everywhere",
            Self::ForestsOnly => "forests_only",
            Self::OutsideForests => "outside_forests",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SaplingProfile {
    pub enabled: bool,
    pub in_global_pool: bool,
    pub global_share_percent: f64,
    pub quota_percent: f64,
    pub placement: SaplingPlacement,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ForestProfile {
    pub enabled: bool,
    pub share_percent: f64,
    pub trees_per_forest: f64,
    pub variation_percent: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TreeProfile {
    pub base_quota_percent: f64,
    pub palm_quota_percent: f64,
    pub saplings: SaplingProfile,
    pub forests: ForestProfile,
}

impl TreeProfile {
    pub fn preset(engine: EngineMode) -> Self {
        let upgraded = engine == EngineMode::Upgraded;
        Self {
            base_quota_percent: 100.0,
            palm_quota_percent: 100.0,
            saplings: SaplingProfile {
                enabled: upgraded,
                in_global_pool: false,
                global_share_percent: 0.0,
                quota_percent: if upgraded { 39.0 } else { 0.0 },
                placement: if upgraded {
                    SaplingPlacement::ForestsOnly
                } else {
                    SaplingPlacement::Everywhere
                },
            },
            forests: ForestProfile {
                enabled: upgraded,
                share_percent: if upgraded { 30.0 } else { 0.0 },
                trees_per_forest: if upgraded { 21.6 } else { 1.0 },
                variation_percent: 0.0,
            },
        }
    }

    fn numbers(&mut self) -> [(&mut f64, f64, f64); 7] {
        [
            (&mut self.base_quota_percent, 0.0, 500.0),
            (&mut self.palm_quota_percent, 0.0, 500.0),
            (&mut self.saplings.global_share_percent, 0.0, 100.0),
            (&mut self.saplings.quota_percent, 0.0, 200.0),
            (&mut self.forests.share_percent, 0.0, 100.0),
            (&mut self.forests.trees_per_forest, 1.0, 100.0),
            (&mut self.forests.variation_percent, 0.0, 100.0),
        ]
    }

    pub(super) fn normalized(mut self, engine: EngineMode) -> Self {
        for ((value, min, max), (fallback, _, _)) in self
            .numbers()
            .into_iter()
            .zip(Self::preset(engine).numbers())
        {
            *value = if value.is_finite() {
                (value.clamp(min, max) * 10.0).round_ties_even() / 10.0
            } else {
                *fallback
            };
        }
        self
    }

    pub fn is_valid(mut self) -> bool {
        self.numbers()
            .into_iter()
            .all(|(value, min, max)| (min..=max).contains(value))
    }
}
