use super::EngineMode;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct StoneProfile {
    pub anchor_density_percent: f64,
    pub average_quantity: f64,
    pub groups_enabled: bool,
    pub group_share_percent: f64,
    pub stones_per_group: f64,
    pub variation_percent: f64,
}

impl StoneProfile {
    pub fn preset(engine: EngineMode) -> Self {
        let upgraded = engine == EngineMode::Upgraded;
        Self {
            anchor_density_percent: 100.0,
            average_quantity: if upgraded { 10.0 } else { 6.5 },
            groups_enabled: upgraded,
            group_share_percent: if upgraded { 30.0 } else { 0.0 },
            stones_per_group: if upgraded { 8.0 } else { 1.0 },
            variation_percent: 0.0,
        }
    }

    fn numbers(&mut self) -> [(&mut f64, f64, f64, f64); 5] {
        [
            (&mut self.anchor_density_percent, 0.0, 200.0, 10.0),
            (&mut self.average_quantity, 1.0, 12.0, 2.0),
            (&mut self.group_share_percent, 0.0, 100.0, 10.0),
            (&mut self.stones_per_group, 1.0, 1000.0, 10.0),
            (&mut self.variation_percent, 0.0, 100.0, 10.0),
        ]
    }

    pub(super) fn normalized(mut self, engine: EngineMode) -> Self {
        for ((value, min, max, scale), (fallback, _, _, _)) in self
            .numbers()
            .into_iter()
            .zip(Self::preset(engine).numbers())
        {
            *value = if value.is_finite() {
                (value.clamp(min, max) * scale).round() / scale
            } else {
                *fallback
            };
        }
        self
    }

    pub fn is_valid(mut self) -> bool {
        self.numbers()
            .into_iter()
            .all(|(value, min, max, _)| (min..=max).contains(value))
    }
}
