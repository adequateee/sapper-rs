use eframe::egui::{self, Color32};

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub card_bg: Color32,
    pub board_frame: Color32,
    pub cell_hidden: Color32,
    pub cell_hidden_hover: Color32,
    pub cell_hidden_pressed: Color32,
    pub cell_highlight: Color32,
    pub cell_shadow: Color32,
    pub cell_revealed_a: Color32,
    pub cell_revealed_b: Color32,
    pub cell_border: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub flag_red: Color32,
    pub flag_pole: Color32,
    pub mine_body: Color32,
    pub mine_exploded_bg: Color32,
    pub wrong_flag_bg: Color32,
    pub win_glow: Color32,
    pub numbers: [Color32; 8],
}

impl Palette {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self::midnight()
        } else {
            Self::nordic()
        }
    }

    pub fn midnight() -> Self {
        Self {
            dark: true,
            bg: Color32::from_rgb(20, 22, 34),
            card_bg: Color32::from_rgb(30, 33, 50),
            board_frame: Color32::from_rgb(25, 28, 43),
            cell_hidden: Color32::from_rgb(56, 62, 92),
            cell_hidden_hover: Color32::from_rgb(72, 80, 118),
            cell_hidden_pressed: Color32::from_rgb(44, 49, 74),
            cell_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 36),
            cell_shadow: Color32::from_rgba_unmultiplied(8, 10, 18, 95),
            cell_revealed_a: Color32::from_rgb(32, 35, 52),
            cell_revealed_b: Color32::from_rgb(36, 39, 58),
            cell_border: Color32::from_rgb(44, 48, 70),
            text_muted: Color32::from_rgb(148, 156, 184),
            accent: Color32::from_rgb(122, 162, 247),
            flag_red: Color32::from_rgb(247, 118, 142),
            flag_pole: Color32::from_rgb(203, 213, 225),
            mine_body: Color32::from_rgb(218, 224, 242),
            mine_exploded_bg: Color32::from_rgb(190, 48, 72),
            wrong_flag_bg: Color32::from_rgb(110, 44, 62),
            win_glow: Color32::from_rgb(115, 218, 202),
            numbers: [
                Color32::from_rgb(122, 162, 247), // 1 - sky blue
                Color32::from_rgb(158, 206, 106), // 2 - sage green
                Color32::from_rgb(247, 118, 142), // 3 - coral
                Color32::from_rgb(187, 154, 247), // 4 - lavender
                Color32::from_rgb(255, 158, 100), // 5 - amber
                Color32::from_rgb(125, 207, 255), // 6 - cyan
                Color32::from_rgb(224, 175, 104), // 7 - gold
                Color32::from_rgb(169, 177, 214), // 8 - silver
            ],
        }
    }

    pub fn nordic() -> Self {
        Self {
            dark: false,
            bg: Color32::from_rgb(240, 243, 248),
            card_bg: Color32::from_rgb(255, 255, 255),
            board_frame: Color32::from_rgb(225, 230, 240),
            cell_hidden: Color32::from_rgb(196, 205, 222),
            cell_hidden_hover: Color32::from_rgb(179, 190, 212),
            cell_hidden_pressed: Color32::from_rgb(164, 176, 198),
            cell_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 160),
            cell_shadow: Color32::from_rgba_unmultiplied(110, 122, 148, 90),
            cell_revealed_a: Color32::from_rgb(248, 250, 253),
            cell_revealed_b: Color32::from_rgb(241, 244, 250),
            cell_border: Color32::from_rgb(218, 224, 236),
            text_muted: Color32::from_rgb(104, 114, 138),
            accent: Color32::from_rgb(59, 110, 228),
            flag_red: Color32::from_rgb(225, 56, 78),
            flag_pole: Color32::from_rgb(54, 62, 82),
            mine_body: Color32::from_rgb(38, 44, 62),
            mine_exploded_bg: Color32::from_rgb(235, 72, 92),
            wrong_flag_bg: Color32::from_rgb(252, 202, 210),
            win_glow: Color32::from_rgb(22, 163, 122),
            numbers: [
                Color32::from_rgb(37, 99, 235),   // 1
                Color32::from_rgb(22, 148, 74),   // 2
                Color32::from_rgb(220, 38, 68),   // 3
                Color32::from_rgb(124, 58, 237),  // 4
                Color32::from_rgb(194, 65, 12),   // 5
                Color32::from_rgb(8, 145, 178),   // 6
                Color32::from_rgb(55, 65, 81),    // 7
                Color32::from_rgb(100, 116, 139), // 8
            ],
        }
    }

    pub fn apply_visuals(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.bg;
        visuals.window_fill = self.card_bg;
        visuals.widgets.noninteractive.bg_fill = self.card_bg;
        visuals.widgets.inactive.bg_fill = self.cell_hidden;
        visuals.widgets.hovered.bg_fill = self.cell_hidden_hover;
        visuals.selection.bg_fill = self.accent;
        ctx.set_visuals(visuals);
    }
}
