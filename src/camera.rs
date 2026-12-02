use eframe::egui::{Pos2, Rect, Vec2};

pub const CELL_GAP: f32 = 3.0;
pub const BOARD_PAD: f32 = 14.0;
pub const MIN_ZOOM: f32 = 0.4;
pub const MAX_ZOOM: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoardCamera {
    pub pan: Vec2,
    pub zoom: f32,
}

impl Default for BoardCamera {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BoardLayout {
    pub outer_rect: Rect,
    pub origin: Pos2,
    pub cell_size: f32,
    pub gap: f32,
    pub rows: usize,
    pub cols: usize,
}

impl BoardCamera {
    pub fn reset(&mut self) {
        self.pan = Vec2::ZERO;
        self.zoom = 1.0;
    }

    pub fn base_cell_size(canvas_size: Vec2, rows: usize, cols: usize) -> f32 {
        let rows_f = rows as f32;
        let cols_f = cols as f32;
        let max_cell_w = ((canvas_size.x - BOARD_PAD * 2.0) - CELL_GAP * (cols_f - 1.0)) / cols_f;
        let max_cell_h = ((canvas_size.y - BOARD_PAD * 2.0) - CELL_GAP * (rows_f - 1.0)) / rows_f;
        max_cell_w.min(max_cell_h).clamp(14.0, 44.0)
    }

    pub fn zoom_at(&mut self, canvas_center: Pos2, anchor: Pos2, factor: f32) {
        let old_zoom = self.zoom;
        let new_zoom = (old_zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let ratio = new_zoom / old_zoom;
        let rel = anchor - (canvas_center + self.pan);
        self.pan = anchor - canvas_center - rel * ratio;
        self.zoom = new_zoom;
    }

    pub fn clamp_pan(&mut self, canvas_rect: Rect, rows: usize, cols: usize) {
        let layout = self.layout(canvas_rect, rows, cols);
        let margin = 60.0_f32
            .min(canvas_rect.width() * 0.4)
            .min(canvas_rect.height() * 0.4);
        let max_pan_x =
            (canvas_rect.width() * 0.5 + layout.outer_rect.width() * 0.5 - margin).max(0.0);
        let max_pan_y =
            (canvas_rect.height() * 0.5 + layout.outer_rect.height() * 0.5 - margin).max(0.0);
        self.pan.x = self.pan.x.clamp(-max_pan_x, max_pan_x);
        self.pan.y = self.pan.y.clamp(-max_pan_y, max_pan_y);
    }

    pub fn layout(&self, canvas_rect: Rect, rows: usize, cols: usize) -> BoardLayout {
        let base = Self::base_cell_size(canvas_rect.size(), rows, cols);
        let cell_size = base * self.zoom;
        let gap = CELL_GAP * self.zoom;
        let pad = BOARD_PAD * self.zoom;
        let grid_w = cols as f32 * cell_size + (cols as f32 - 1.0) * gap;
        let grid_h = rows as f32 * cell_size + (rows as f32 - 1.0) * gap;
        let frame_size = Vec2::new(grid_w + pad * 2.0, grid_h + pad * 2.0);
        let center = canvas_rect.center() + self.pan;
        let outer_rect = Rect::from_center_size(center, frame_size);
        let origin = outer_rect.min + Vec2::splat(pad);

        BoardLayout {
            outer_rect,
            origin,
            cell_size,
            gap,
            rows,
            cols,
        }
    }
}

impl BoardLayout {
    pub fn cell_rect(&self, r: usize, c: usize) -> Rect {
        let min = self.origin
            + Vec2::new(
                c as f32 * (self.cell_size + self.gap),
                r as f32 * (self.cell_size + self.gap),
            );
        Rect::from_min_size(min, Vec2::splat(self.cell_size))
    }

    pub fn hit_test(&self, pos: Pos2) -> Option<(usize, usize)> {
        let local = pos - self.origin;
        if local.x < 0.0 || local.y < 0.0 {
            return None;
        }
        let step = self.cell_size + self.gap;
        let c = (local.x / step).floor() as usize;
        let r = (local.y / step).floor() as usize;
        if r >= self.rows || c >= self.cols {
            return None;
        }
        let in_cell_x = local.x - c as f32 * step;
        let in_cell_y = local.y - r as f32 * step;
        if in_cell_x <= self.cell_size && in_cell_y <= self.cell_size {
            Some((r, c))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_at_keeps_anchor_point_fixed_on_screen() {
        let canvas = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(800.0, 600.0));
        let mut cam = BoardCamera::default();
        let anchor = Pos2::new(520.0, 210.0);

        let layout_before = cam.layout(canvas, 16, 16);
        let rel_before = (anchor - layout_before.outer_rect.center()) / cam.zoom;

        cam.zoom_at(canvas.center(), anchor, 2.0);
        assert!((cam.zoom - 2.0).abs() < 1e-4);

        let layout_after = cam.layout(canvas, 16, 16);
        let rel_after = (anchor - layout_after.outer_rect.center()) / cam.zoom;

        assert!((rel_before.x - rel_after.x).abs() < 1e-3);
        assert!((rel_before.y - rel_after.y).abs() < 1e-3);
    }

    #[test]
    fn hit_test_maps_screen_pos_to_cell_and_ignores_gaps() {
        let canvas = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(600.0, 600.0));
        let mut cam = BoardCamera::default();
        cam.pan = Vec2::new(24.0, -16.0);
        cam.zoom = 1.5;

        let layout = cam.layout(canvas, 9, 9);
        let target = layout.cell_rect(3, 5);
        assert_eq!(layout.hit_test(target.center()), Some((3, 5)));

        // Between column 5 and column 6 lies a gap
        let gap_x = target.right() + layout.gap * 0.5;
        assert_eq!(layout.hit_test(Pos2::new(gap_x, target.center().y)), None);

        // Outside the board entirely
        assert_eq!(layout.hit_test(Pos2::new(0.0, 0.0)), None);
    }

    #[test]
    fn clamp_pan_prevents_losing_board_offscreen() {
        let canvas = Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 500.0));
        let mut cam = BoardCamera {
            pan: Vec2::new(50_000.0, -50_000.0),
            zoom: 1.0,
        };
        cam.clamp_pan(canvas, 9, 9);
        let layout = cam.layout(canvas, 9, 9);
        assert!(layout.outer_rect.intersects(canvas));
    }
}
