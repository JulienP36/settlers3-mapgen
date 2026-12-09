pub(super) struct TerrainGrid {
    pub side: usize,
    pub ids: Vec<u8>,
}

impl TerrainGrid {
    pub(super) fn replace(&mut self, source: u8, target: u8) {
        for row in 1..self.side - 1 {
            let from = row * self.side + 1;
            let to = (row + 1) * self.side - 1;
            for id in &mut self.ids[from..to] {
                if *id == source {
                    *id = target;
                }
            }
        }
    }

    pub(super) fn replace_touching(&mut self, source: u8, neighbour: u8, target: u8) {
        self.replace_touching_except(source, neighbour, target, &[]);
    }

    pub(super) fn replace_touching_except(
        &mut self,
        source: u8,
        neighbour: u8,
        target: u8,
        protected: &[bool],
    ) {
        // With a distinct trigger, a replacement cannot change another cell's eligibility.
        debug_assert_ne!(neighbour, source);
        debug_assert_ne!(neighbour, target);
        let side = self.side;
        for row in 1..side - 1 {
            for i in row * side + 1..(row + 1) * side - 1 {
                if self.ids[i] == source
                    && !protected.get(i).copied().unwrap_or(false)
                    && self.neighbours(i).iter().any(|&j| self.ids[j] == neighbour)
                {
                    self.ids[i] = target;
                }
            }
        }
    }

    /// Neighbours of an interior cell in the native six-direction order.
    pub(super) fn neighbours(&self, i: usize) -> [usize; 6] {
        let side = self.side;
        [i + side, i + side + 1, i + 1, i - side, i - side - 1, i - 1]
    }
}
