use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Painter, PointerButton, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Vec2,
};

use crate::anim::AnimState;
use crate::game::{Board, CellState, GameStatus};
use crate::theme::Palette;

const CELL_GAP: f32 = 3.0;
const BOARD_PAD: f32 = 14.0;

pub enum BoardAction {
    Reveal(usize, usize),
    Flag(usize, usize),
    Chord(usize, usize),
}

fn compute_cell_size(avail: Vec2, rows: usize, cols: usize) -> f32 {
    let rows_f = rows as f32;
    let cols_f = cols as f32;
    let max_cell_w = ((avail.x - BOARD_PAD * 2.0) - CELL_GAP * (cols_f - 1.0)) / cols_f;
    let max_cell_h = ((avail.y - BOARD_PAD * 2.0) - CELL_GAP * (rows_f - 1.0)) / rows_f;
    max_cell_w.min(max_cell_h).clamp(14.0, 44.0)
}

pub fn draw_board(
    ui: &mut egui::Ui,
    board: &Board,
    palette: &Palette,
    anim: &AnimState,
    now: f64,
) -> (Vec<BoardAction>, Rect) {
    let mut actions = Vec::new();
    let rows = board.config.rows;
    let cols = board.config.cols;

    let avail = ui.available_size();
    let cell_size = compute_cell_size(avail, rows, cols);

    let grid_w = cols as f32 * cell_size + (cols as f32 - 1.0) * CELL_GAP;
    let grid_h = rows as f32 * cell_size + (rows as f32 - 1.0) * CELL_GAP;
    let frame_size = Vec2::new(grid_w + BOARD_PAD * 2.0, grid_h + BOARD_PAD * 2.0);

    let (outer_rect, _) = ui.allocate_exact_size(frame_size, Sense::hover());
    let painter = ui.painter_at(outer_rect);

    let frame_stroke = if board.status == GameStatus::Won {
        Stroke::new(2.0, palette.win_glow)
    } else {
        Stroke::new(1.0, palette.cell_border)
    };
    painter.rect(
        outer_rect,
        CornerRadius::same(14),
        palette.board_frame,
        frame_stroke,
        StrokeKind::Inside,
    );

    let origin = outer_rect.min + Vec2::splat(BOARD_PAD);
    let corner = CornerRadius::same(((cell_size * 0.18) as u8).clamp(3, 8));

    for r in 0..rows {
        for c in 0..cols {
            let min = origin
                + Vec2::new(
                    c as f32 * (cell_size + CELL_GAP),
                    r as f32 * (cell_size + CELL_GAP),
                );
            let rect = Rect::from_min_size(min, Vec2::splat(cell_size));
            let resp = ui.interact(rect, ui.scope_id().with(("cell", r, c)), Sense::click());

            let cell = board.cell(r, c);
            match cell.state {
                CellState::Hidden | CellState::Flagged => {
                    let fill = if resp.is_pointer_button_down_on() {
                        palette.cell_hidden_pressed
                    } else if resp.hovered() {
                        palette.cell_hidden_hover
                    } else {
                        palette.cell_hidden
                    };

                    painter.rect_filled(rect, corner, fill);
                    let inner = rect.shrink(1.0);
                    painter.line_segment(
                        [
                            inner.left_top() + Vec2::new(3.0, 0.5),
                            inner.right_top() + Vec2::new(-3.0, 0.5),
                        ],
                        Stroke::new(1.2, palette.cell_highlight),
                    );
                    painter.line_segment(
                        [
                            inner.left_bottom() + Vec2::new(3.0, -0.5),
                            inner.right_bottom() + Vec2::new(-3.0, -0.5),
                        ],
                        Stroke::new(1.5, palette.cell_shadow),
                    );

                    if cell.state == CellState::Flagged {
                        if board.status == GameStatus::Lost && !cell.has_mine {
                            painter.rect_filled(rect, corner, palette.wrong_flag_bg);
                            draw_wrong_flag(&painter, rect, palette);
                        } else {
                            draw_flag(&painter, rect, palette);
                        }
                    }
                }
                CellState::Revealed => {
                    let progress = anim.tile_progress((r, c), now);
                    let anim_rect = if progress < 1.0 {
                        let scale = 0.72 + 0.28 * progress;
                        Rect::from_center_size(rect.center(), rect.size() * scale)
                    } else {
                        rect
                    };

                    let is_exploded = board.exploded_at == Some((r, c));
                    let bg = if is_exploded {
                        palette.mine_exploded_bg
                    } else if (r + c) % 2 == 0 {
                        palette.cell_revealed_a
                    } else {
                        palette.cell_revealed_b
                    };

                    painter.rect(
                        anim_rect,
                        corner,
                        bg,
                        Stroke::new(1.0, palette.cell_border),
                        StrokeKind::Inside,
                    );

                    if cell.has_mine {
                        draw_mine(&painter, anim_rect, palette, is_exploded);
                    } else if cell.adjacent_mines > 0 {
                        let num_color = palette.numbers[(cell.adjacent_mines - 1) as usize];
                        painter.text(
                            anim_rect.center(),
                            Align2::CENTER_CENTER,
                            cell.adjacent_mines.to_string(),
                            FontId::proportional(cell_size * 0.56),
                            num_color,
                        );
                    }
                }
            }

            if resp.clicked() {
                match cell.state {
                    CellState::Hidden => actions.push(BoardAction::Reveal(r, c)),
                    CellState::Revealed if cell.adjacent_mines > 0 => {
                        actions.push(BoardAction::Chord(r, c));
                    }
                    _ => {}
                }
            } else if resp.secondary_clicked() {
                if matches!(cell.state, CellState::Hidden | CellState::Flagged) {
                    actions.push(BoardAction::Flag(r, c));
                }
            } else if resp.clicked_by(PointerButton::Middle) && cell.state == CellState::Revealed {
                actions.push(BoardAction::Chord(r, c));
            }
        }
    }

    (actions, outer_rect)
}

pub fn cell_center(
    outer_rect: Rect,
    board: &Board,
    r: usize,
    c: usize,
    avail_size: Vec2,
) -> Pos2 {
    let cell_size = compute_cell_size(avail_size, board.config.rows, board.config.cols);
    outer_rect.min
        + Vec2::splat(BOARD_PAD)
        + Vec2::new(
            c as f32 * (cell_size + CELL_GAP) + cell_size * 0.5,
            r as f32 * (cell_size + CELL_GAP) + cell_size * 0.5,
        )
}

pub fn draw_particles(ui: &egui::Ui, anim: &AnimState) {
    let painter = ui.painter();
    for p in &anim.particles {
        let alpha = (p.life / p.max_life).clamp(0.0, 1.0);
        let c = Color32::from_rgba_unmultiplied(
            p.color[0],
            p.color[1],
            p.color[2],
            (p.color[3] as f32 * alpha) as u8,
        );
        painter.circle_filled(
            Pos2::new(p.pos[0], p.pos[1]),
            p.size * (0.4 + 0.6 * alpha),
            c,
        );
    }
}

fn draw_flag(painter: &Painter, rect: Rect, palette: &Palette) {
    let c = rect.center();
    let s = rect.width();
    let pole_x = c.x - s * 0.14;
    let top_y = c.y - s * 0.28;
    let bot_y = c.y + s * 0.28;

    painter.line_segment(
        [Pos2::new(pole_x, top_y), Pos2::new(pole_x, bot_y)],
        Stroke::new((s * 0.08).max(1.5), palette.flag_pole),
    );
    painter.line_segment(
        [
            Pos2::new(c.x - s * 0.25, bot_y),
            Pos2::new(c.x + s * 0.18, bot_y),
        ],
        Stroke::new((s * 0.09).max(1.8), palette.flag_pole),
    );
    let pennant = vec![
        Pos2::new(pole_x + 1.0, top_y),
        Pos2::new(c.x + s * 0.28, top_y + s * 0.15),
        Pos2::new(pole_x + 1.0, top_y + s * 0.31),
    ];
    painter.add(Shape::convex_polygon(
        pennant,
        palette.flag_red,
        Stroke::NONE,
    ));
}

fn draw_wrong_flag(painter: &Painter, rect: Rect, palette: &Palette) {
    draw_flag(painter, rect, palette);
    let r = rect.shrink(rect.width() * 0.22);
    let stroke = Stroke::new((rect.width() * 0.09).max(1.8), palette.flag_red);
    painter.line_segment([r.left_top(), r.right_bottom()], stroke);
    painter.line_segment([r.right_top(), r.left_bottom()], stroke);
}

fn draw_mine(painter: &Painter, rect: Rect, palette: &Palette, exploded: bool) {
    let c = rect.center();
    let radius = rect.width() * 0.23;
    let body_color = if exploded {
        Color32::WHITE
    } else {
        palette.mine_body
    };
    let spike_len = rect.width() * 0.34;
    let spike_stroke = Stroke::new((rect.width() * 0.07).max(1.4), body_color);

    for i in 0..4 {
        let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(angle.cos(), angle.sin()) * spike_len;
        painter.line_segment([c - dir, c + dir], spike_stroke);
    }
    painter.circle_filled(c, radius, body_color);
    painter.circle_filled(
        c - Vec2::splat(radius * 0.32),
        radius * 0.25,
        Color32::from_rgba_unmultiplied(255, 255, 255, 190),
    );
}
