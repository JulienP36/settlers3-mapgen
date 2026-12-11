use eframe::egui::{pos2, Pos2, Rect, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    Square,
    Oblique,
}

impl Projection {
    fn shear(self) -> f32 {
        match self {
            Self::Square => 0.0,
            Self::Oblique => 0.5,
        }
    }

    pub fn project(self, point: Vec2) -> Vec2 {
        Vec2::new(point.x - self.shear() * point.y, point.y)
    }

    fn unproject(self, point: Vec2) -> Vec2 {
        Vec2::new(point.x + self.shear() * point.y, point.y)
    }

    pub fn fit_scale(self, viewport: Rect, side: usize) -> f32 {
        let available = (viewport.size() - Vec2::splat(32.0)).max(Vec2::splat(1.0));
        let side = (side as f32).max(1.0);
        (available.x / (side * (1.0 + self.shear()))).min(available.y / side)
    }
}

#[derive(Clone, Copy)]
pub struct Camera {
    center: Pos2,
    pub scale: f32,
}

impl Camera {
    pub fn fit(viewport: Rect, side: usize, projection: Projection) -> Self {
        let middle = side as f32 * 0.5;
        Self {
            center: pos2(middle, middle),
            scale: projection.fit_scale(viewport, side),
        }
    }

    /// Keep the representative map position and relative zoom across sizes.
    pub fn retarget(&mut self, from_side: usize, to_side: usize) {
        let ratio = to_side as f32 / from_side as f32;
        self.center = (self.center.to_vec2() * ratio).to_pos2();
        self.scale /= ratio;
    }

    pub fn screen(&self, point: Pos2, viewport: Rect, projection: Projection) -> Pos2 {
        viewport.center() + projection.project(point - self.center) * self.scale
    }

    fn world(&self, point: Pos2, viewport: Rect, projection: Projection) -> Pos2 {
        self.center + projection.unproject((point - viewport.center()) / self.scale)
    }

    pub fn cell_at(
        &self,
        point: Pos2,
        viewport: Rect,
        projection: Projection,
        side: usize,
    ) -> Option<(usize, usize)> {
        if !viewport.contains(point) {
            return None;
        }
        let world = self.world(point, viewport, projection);
        let range = 0.0..side as f32;
        (range.contains(&world.x) && range.contains(&world.y))
            .then(|| (world.x as usize, world.y as usize))
    }

    pub fn pan(&mut self, movement: Vec2, projection: Projection) {
        self.center -= projection.unproject(movement / self.scale);
    }

    pub fn zoom(&mut self, factor: f32, anchor: Pos2, viewport: Rect, projection: Projection) {
        let before = self.world(anchor, viewport, projection);
        self.scale = (self.scale * factor).clamp(0.04, 32.0);
        self.center += before - self.world(anchor, viewport, projection);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    #[test]
    fn both_projections_preserve_cells_through_zoom_and_pan() {
        let rect = Rect::from_min_size(pos2(20.0, 50.0), vec2(850.0, 720.0));
        for projection in [Projection::Square, Projection::Oblique] {
            let mut camera = Camera::fit(rect, 768, projection);
            let world = pos2(100.5, 300.5);
            let anchor = camera.screen(world, rect, projection);
            assert_eq!(
                camera.cell_at(anchor, rect, projection, 768),
                Some((100, 300))
            );
            camera.zoom(2.0, anchor, rect, projection);
            camera.pan(vec2(38.0, -21.0), projection);
            let shifted = anchor + vec2(38.0, -21.0);
            assert!((camera.screen(world, rect, projection) - shifted).length() < 0.01);
            assert_eq!(
                camera.cell_at(shifted, rect, projection, 768),
                Some((100, 300))
            );
        }
    }

    #[test]
    fn fit_keeps_all_four_corners_visible_and_rejects_empty_space() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(700.0, 600.0));
        let projection = Projection::Oblique;
        let camera = Camera::fit(rect, 768, projection);
        for corner in [
            pos2(0., 0.),
            pos2(768., 0.),
            pos2(768., 768.),
            pos2(0., 768.),
        ] {
            assert!(rect.contains(camera.screen(corner, rect, projection)));
        }
        assert_eq!(camera.cell_at(rect.left_top(), rect, projection, 768), None);
    }
}
