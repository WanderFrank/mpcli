use ratatui::style::{Color, Modifier, Style};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ColorTheme {
    #[default]
    Default,
    Zebra,
    Midnight,
    Nord,
    Solar,
    Paper,
    Dawn,
    Dracula,
    Gruvbox,
    Forest,
    Ocean,
    Ember,
    Mono,
    HighContrast,
}

impl ColorTheme {
    pub const ALL: [ColorTheme; 14] = [
        Self::Default,
        Self::Zebra,
        Self::Midnight,
        Self::Nord,
        Self::Solar,
        Self::Paper,
        Self::Dawn,
        Self::Dracula,
        Self::Gruvbox,
        Self::Forest,
        Self::Ocean,
        Self::Ember,
        Self::Mono,
        Self::HighContrast,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Zebra => "Zebra",
            Self::Midnight => "Midnight",
            Self::Nord => "Nord",
            Self::Solar => "Solar",
            Self::Paper => "Paper",
            Self::Dawn => "Dawn",
            Self::Dracula => "Dracula",
            Self::Gruvbox => "Gruvbox",
            Self::Forest => "Forest",
            Self::Ocean => "Ocean",
            Self::Ember => "Ember",
            Self::Mono => "Mono",
            Self::HighContrast => "HighContrast",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Default => "без чередования фона",
            Self::Zebra => "серые полосы между карточками",
            Self::Midnight => "тёмный фон, синие полосы",
            Self::Nord => "холодные тона, полосы",
            Self::Solar => "светлый фон, тёплые полосы",
            Self::Paper => "светлая бумага, холодные полосы",
            Self::Dawn => "светлый рассвет, мягкие полосы",
            Self::Dracula => "фиолетовый акцент, полосы",
            Self::Gruvbox => "тёплый ретро, полосы",
            Self::Forest => "зелёные тона, полосы",
            Self::Ocean => "бирюзовый, полосы",
            Self::Ember => "тёплый уголь, полосы",
            Self::Mono => "минимализм без полос",
            Self::HighContrast => "жёсткий контраст, полосы",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::Default => Palette {
                border: Color::DarkGray,
                status: Color::Gray,
                unread_fg: Color::White,
                read_fg: Color::Gray,
                meta_fg: Color::DarkGray,
                sender_fg: Color::White,
                content_fg: Color::Gray,
                highlight_bg: Color::DarkGray,
                highlight_fg: Color::Cyan,
                field_fg: Color::White,
                field_focus_fg: Color::Black,
                field_focus_bg: Color::Cyan,
                error: Color::Red,
                hint: Color::DarkGray,
                canvas_bg: None,
                row_even_bg: None,
                row_odd_bg: None,
            },
            Self::Zebra => Palette {
                border: Color::Gray,
                status: Color::Gray,
                unread_fg: Color::White,
                read_fg: Color::Gray,
                meta_fg: Color::DarkGray,
                sender_fg: Color::White,
                content_fg: Color::Gray,
                highlight_bg: Color::Rgb(40, 60, 90),
                highlight_fg: Color::Cyan,
                field_fg: Color::White,
                field_focus_fg: Color::Black,
                field_focus_bg: Color::Cyan,
                error: Color::Red,
                hint: Color::DarkGray,
                canvas_bg: Some(Color::Rgb(18, 18, 20)),
                row_even_bg: Some(Color::Rgb(18, 18, 20)),
                row_odd_bg: Some(Color::Rgb(32, 32, 36)),
            },
            Self::Midnight => Palette {
                border: Color::Rgb(60, 80, 120),
                status: Color::Rgb(140, 160, 190),
                unread_fg: Color::Rgb(220, 230, 255),
                read_fg: Color::Rgb(140, 155, 180),
                meta_fg: Color::Rgb(100, 120, 160),
                sender_fg: Color::Rgb(180, 210, 255),
                content_fg: Color::Rgb(160, 175, 200),
                highlight_bg: Color::Rgb(50, 90, 140),
                highlight_fg: Color::Rgb(230, 240, 255),
                field_fg: Color::Rgb(220, 230, 255),
                field_focus_fg: Color::Rgb(10, 20, 40),
                field_focus_bg: Color::Rgb(120, 180, 255),
                error: Color::Rgb(255, 120, 120),
                hint: Color::Rgb(100, 120, 160),
                canvas_bg: Some(Color::Rgb(12, 16, 28)),
                row_even_bg: Some(Color::Rgb(12, 16, 28)),
                row_odd_bg: Some(Color::Rgb(22, 30, 48)),
            },
            Self::Nord => Palette {
                border: Color::Rgb(76, 86, 106),
                status: Color::Rgb(136, 192, 208),
                unread_fg: Color::Rgb(236, 239, 244),
                read_fg: Color::Rgb(144, 164, 174),
                meta_fg: Color::Rgb(94, 129, 172),
                sender_fg: Color::Rgb(143, 188, 187),
                content_fg: Color::Rgb(216, 222, 233),
                highlight_bg: Color::Rgb(67, 76, 94),
                highlight_fg: Color::Rgb(136, 192, 208),
                field_fg: Color::Rgb(236, 239, 244),
                field_focus_fg: Color::Rgb(46, 52, 64),
                field_focus_bg: Color::Rgb(136, 192, 208),
                error: Color::Rgb(191, 97, 106),
                hint: Color::Rgb(76, 86, 106),
                canvas_bg: Some(Color::Rgb(46, 52, 64)),
                row_even_bg: Some(Color::Rgb(46, 52, 64)),
                row_odd_bg: Some(Color::Rgb(59, 66, 82)),
            },
            Self::Solar => Palette {
                border: Color::Rgb(147, 161, 161),
                status: Color::Rgb(101, 123, 131),
                unread_fg: Color::Rgb(7, 54, 66),
                read_fg: Color::Rgb(88, 110, 117),
                meta_fg: Color::Rgb(147, 161, 161),
                sender_fg: Color::Rgb(38, 139, 210),
                content_fg: Color::Rgb(88, 110, 117),
                highlight_bg: Color::Rgb(238, 232, 213),
                highlight_fg: Color::Rgb(181, 137, 0),
                field_fg: Color::Rgb(7, 54, 66),
                field_focus_fg: Color::Rgb(253, 246, 227),
                field_focus_bg: Color::Rgb(38, 139, 210),
                error: Color::Rgb(220, 50, 47),
                hint: Color::Rgb(147, 161, 161),
                canvas_bg: Some(Color::Rgb(253, 246, 227)),
                row_even_bg: Some(Color::Rgb(253, 246, 227)),
                row_odd_bg: Some(Color::Rgb(238, 232, 213)),
            },
            Self::Paper => Palette {
                border: Color::Rgb(180, 184, 192),
                status: Color::Rgb(90, 98, 112),
                unread_fg: Color::Rgb(36, 41, 51),
                read_fg: Color::Rgb(100, 108, 122),
                meta_fg: Color::Rgb(140, 148, 160),
                sender_fg: Color::Rgb(55, 100, 180),
                content_fg: Color::Rgb(70, 78, 92),
                highlight_bg: Color::Rgb(220, 228, 242),
                highlight_fg: Color::Rgb(30, 70, 150),
                field_fg: Color::Rgb(36, 41, 51),
                field_focus_fg: Color::Rgb(250, 250, 252),
                field_focus_bg: Color::Rgb(55, 100, 180),
                error: Color::Rgb(200, 55, 55),
                hint: Color::Rgb(140, 148, 160),
                canvas_bg: Some(Color::Rgb(250, 250, 252)),
                row_even_bg: Some(Color::Rgb(250, 250, 252)),
                row_odd_bg: Some(Color::Rgb(236, 238, 244)),
            },
            Self::Dawn => Palette {
                border: Color::Rgb(200, 170, 165),
                status: Color::Rgb(130, 100, 95),
                unread_fg: Color::Rgb(60, 40, 40),
                read_fg: Color::Rgb(120, 95, 90),
                meta_fg: Color::Rgb(180, 150, 145),
                sender_fg: Color::Rgb(180, 85, 70),
                content_fg: Color::Rgb(100, 75, 70),
                highlight_bg: Color::Rgb(245, 220, 210),
                highlight_fg: Color::Rgb(140, 55, 45),
                field_fg: Color::Rgb(60, 40, 40),
                field_focus_fg: Color::Rgb(255, 248, 245),
                field_focus_bg: Color::Rgb(180, 85, 70),
                error: Color::Rgb(200, 50, 60),
                hint: Color::Rgb(180, 150, 145),
                canvas_bg: Some(Color::Rgb(255, 248, 245)),
                row_even_bg: Some(Color::Rgb(255, 248, 245)),
                row_odd_bg: Some(Color::Rgb(245, 228, 220)),
            },
            Self::Dracula => Palette {
                border: Color::Rgb(98, 114, 164),
                status: Color::Rgb(139, 233, 253),
                unread_fg: Color::Rgb(248, 248, 242),
                read_fg: Color::Rgb(189, 147, 249),
                meta_fg: Color::Rgb(98, 114, 164),
                sender_fg: Color::Rgb(255, 121, 198),
                content_fg: Color::Rgb(248, 248, 242),
                highlight_bg: Color::Rgb(68, 71, 90),
                highlight_fg: Color::Rgb(139, 233, 253),
                field_fg: Color::Rgb(248, 248, 242),
                field_focus_fg: Color::Rgb(40, 42, 54),
                field_focus_bg: Color::Rgb(189, 147, 249),
                error: Color::Rgb(255, 85, 85),
                hint: Color::Rgb(98, 114, 164),
                canvas_bg: Some(Color::Rgb(40, 42, 54)),
                row_even_bg: Some(Color::Rgb(40, 42, 54)),
                row_odd_bg: Some(Color::Rgb(52, 55, 70)),
            },
            Self::Gruvbox => Palette {
                border: Color::Rgb(146, 131, 116),
                status: Color::Rgb(215, 153, 33),
                unread_fg: Color::Rgb(251, 241, 199),
                read_fg: Color::Rgb(168, 153, 132),
                meta_fg: Color::Rgb(146, 131, 116),
                sender_fg: Color::Rgb(250, 189, 47),
                content_fg: Color::Rgb(235, 219, 178),
                highlight_bg: Color::Rgb(80, 73, 69),
                highlight_fg: Color::Rgb(184, 187, 38),
                field_fg: Color::Rgb(251, 241, 199),
                field_focus_fg: Color::Rgb(40, 40, 40),
                field_focus_bg: Color::Rgb(215, 153, 33),
                error: Color::Rgb(204, 36, 29),
                hint: Color::Rgb(146, 131, 116),
                canvas_bg: Some(Color::Rgb(40, 40, 40)),
                row_even_bg: Some(Color::Rgb(40, 40, 40)),
                row_odd_bg: Some(Color::Rgb(60, 56, 54)),
            },
            Self::Forest => Palette {
                border: Color::Rgb(86, 120, 90),
                status: Color::Rgb(142, 192, 124),
                unread_fg: Color::Rgb(230, 240, 230),
                read_fg: Color::Rgb(140, 160, 140),
                meta_fg: Color::Rgb(100, 130, 100),
                sender_fg: Color::Rgb(166, 226, 140),
                content_fg: Color::Rgb(200, 215, 200),
                highlight_bg: Color::Rgb(45, 70, 50),
                highlight_fg: Color::Rgb(200, 240, 180),
                field_fg: Color::Rgb(230, 240, 230),
                field_focus_fg: Color::Rgb(20, 35, 25),
                field_focus_bg: Color::Rgb(142, 192, 124),
                error: Color::Rgb(220, 100, 90),
                hint: Color::Rgb(86, 120, 90),
                canvas_bg: Some(Color::Rgb(22, 32, 26)),
                row_even_bg: Some(Color::Rgb(22, 32, 26)),
                row_odd_bg: Some(Color::Rgb(32, 46, 36)),
            },
            Self::Ocean => Palette {
                border: Color::Rgb(70, 130, 150),
                status: Color::Rgb(120, 200, 210),
                unread_fg: Color::Rgb(230, 250, 255),
                read_fg: Color::Rgb(130, 170, 180),
                meta_fg: Color::Rgb(80, 140, 155),
                sender_fg: Color::Rgb(100, 220, 230),
                content_fg: Color::Rgb(190, 220, 230),
                highlight_bg: Color::Rgb(30, 80, 95),
                highlight_fg: Color::Rgb(180, 250, 255),
                field_fg: Color::Rgb(230, 250, 255),
                field_focus_fg: Color::Rgb(10, 30, 40),
                field_focus_bg: Color::Rgb(80, 200, 210),
                error: Color::Rgb(255, 130, 120),
                hint: Color::Rgb(70, 130, 150),
                canvas_bg: Some(Color::Rgb(14, 28, 36)),
                row_even_bg: Some(Color::Rgb(14, 28, 36)),
                row_odd_bg: Some(Color::Rgb(24, 44, 54)),
            },
            Self::Ember => Palette {
                border: Color::Rgb(140, 90, 70),
                status: Color::Rgb(230, 160, 100),
                unread_fg: Color::Rgb(255, 235, 220),
                read_fg: Color::Rgb(180, 140, 120),
                meta_fg: Color::Rgb(160, 110, 90),
                sender_fg: Color::Rgb(255, 180, 120),
                content_fg: Color::Rgb(230, 200, 180),
                highlight_bg: Color::Rgb(90, 45, 30),
                highlight_fg: Color::Rgb(255, 210, 160),
                field_fg: Color::Rgb(255, 235, 220),
                field_focus_fg: Color::Rgb(40, 15, 10),
                field_focus_bg: Color::Rgb(230, 140, 80),
                error: Color::Rgb(255, 100, 80),
                hint: Color::Rgb(140, 90, 70),
                canvas_bg: Some(Color::Rgb(28, 16, 12)),
                row_even_bg: Some(Color::Rgb(28, 16, 12)),
                row_odd_bg: Some(Color::Rgb(42, 24, 18)),
            },
            Self::Mono => Palette {
                border: Color::Rgb(90, 90, 90),
                status: Color::Rgb(160, 160, 160),
                unread_fg: Color::Rgb(240, 240, 240),
                read_fg: Color::Rgb(140, 140, 140),
                meta_fg: Color::Rgb(110, 110, 110),
                sender_fg: Color::Rgb(220, 220, 220),
                content_fg: Color::Rgb(180, 180, 180),
                highlight_bg: Color::Rgb(70, 70, 70),
                highlight_fg: Color::Rgb(255, 255, 255),
                field_fg: Color::Rgb(240, 240, 240),
                field_focus_fg: Color::Rgb(20, 20, 20),
                field_focus_bg: Color::Rgb(200, 200, 200),
                error: Color::Rgb(220, 80, 80),
                hint: Color::Rgb(110, 110, 110),
                canvas_bg: Some(Color::Rgb(18, 18, 18)),
                row_even_bg: None,
                row_odd_bg: None,
            },
            Self::HighContrast => Palette {
                border: Color::White,
                status: Color::Yellow,
                unread_fg: Color::White,
                read_fg: Color::Rgb(200, 200, 200),
                meta_fg: Color::Yellow,
                sender_fg: Color::Cyan,
                content_fg: Color::White,
                highlight_bg: Color::Yellow,
                highlight_fg: Color::Black,
                field_fg: Color::White,
                field_focus_fg: Color::Black,
                field_focus_bg: Color::Yellow,
                error: Color::Red,
                hint: Color::Gray,
                canvas_bg: Some(Color::Black),
                row_even_bg: Some(Color::Black),
                row_odd_bg: Some(Color::Rgb(28, 28, 28)),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub border: Color,
    pub status: Color,
    pub unread_fg: Color,
    pub read_fg: Color,
    pub meta_fg: Color,
    pub sender_fg: Color,
    pub content_fg: Color,
    pub highlight_bg: Color,
    pub highlight_fg: Color,
    pub field_fg: Color,
    pub field_focus_fg: Color,
    pub field_focus_bg: Color,
    pub error: Color,
    pub hint: Color,
    /// Full-screen / card background. `None` keeps the terminal default.
    pub canvas_bg: Option<Color>,
    pub row_even_bg: Option<Color>,
    pub row_odd_bg: Option<Color>,
}

impl Palette {
    pub fn has_zebra(self) -> bool {
        self.row_even_bg.is_some() || self.row_odd_bg.is_some()
    }

    pub fn row_bg(self, index: usize) -> Option<Color> {
        if index % 2 == 0 {
            self.row_even_bg
        } else {
            self.row_odd_bg
        }
    }

    pub fn canvas_style(self) -> Style {
        match self.canvas_bg {
            Some(bg) => Style::default().bg(bg),
            None => Style::default(),
        }
    }

    /// Foreground text on the theme canvas (for cards / non-zebra rows).
    pub fn text(self, fg: Color) -> Style {
        self.canvas_style().fg(fg)
    }

    pub fn item_style(self, index: usize, unread: bool) -> Style {
        let mut style = Style::default().fg(if unread {
            self.unread_fg
        } else {
            self.read_fg
        });
        if unread {
            style = style.add_modifier(Modifier::BOLD);
        }
        if let Some(bg) = self.row_bg(index).or(self.canvas_bg) {
            style = style.bg(bg);
        }
        style
    }

    pub fn highlight_style(self) -> Style {
        Style::default()
            .bg(self.highlight_bg)
            .fg(self.highlight_fg)
            .add_modifier(Modifier::BOLD)
    }
}
