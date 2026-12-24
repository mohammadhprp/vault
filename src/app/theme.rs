use super::State;
use rune::{Color, El, TextStyle, row, text};
pub struct Theme {
    pub bg: Color,
    pub side: Color,
    pub panel: Color,
    pub input: Color,
    pub border: Color,
    pub ink: Color,
    pub muted: Color,
    pub blue: Color,
    pub accent: Color,
    pub selected: Color,
    pub hover: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}
impl Theme {
    pub fn new(dark: bool) -> Self {
        let c = |light, d| Color::srgb(if dark { d } else { light });
        Self {
            bg: c(0xffffff, 0x17171a),
            side: c(0xf5f5f7, 0x202024),
            panel: c(0xffffff, 0x29292e),
            input: c(0xf0f0f3, 0x303035),
            border: c(0xe4e4e7, 0x38383f),
            ink: c(0x18181b, 0xf4f4f5),
            muted: c(0x62626b, 0xa1a1aa),
            blue: c(0x304ffe, 0x536dfe),
            accent: c(0x304ffe, 0xa2b4ff),
            selected: c(0xe8ecff, 0x293359),
            hover: c(0xebebef, 0x303036),
            success: c(0x15803d, 0x4ade80),
            warning: c(0xa16207, 0xfacc15),
            danger: c(0xdc2626, 0xff6b6b),
        }
    }
    pub fn label(&self, s: &str) -> El {
        text(s.to_owned())
            .font(TextStyle::new(13., 500.))
            .color(self.ink)
            .truncate()
    }
    pub fn meta(&self, s: &str) -> El {
        text(s.to_owned())
            .font(TextStyle::new(12., 400.))
            .color(self.muted)
            .truncate()
    }
    pub fn title(&self, s: &str) -> El {
        text(s.to_owned())
            .font(TextStyle::new(17., 600.))
            .color(self.ink)
            .truncate()
    }
    pub fn field(&self, child: El) -> El {
        self.input_box(child.single_line().align_y(rune::Align::Center))
    }
    pub fn input_box(&self, child: El) -> El {
        child
            .h(32.)
            .w_full()
            .px(10.)
            .fill(self.input)
            .radius(8.)
            .border(1., self.border)
            .min_w(0.)
            .color(self.ink)
    }
    pub fn icon_button(
        &self,
        key: &str,
        label: &str,
        glyph: &'static rune::Icon,
        action: impl Fn(&mut State) + 'static,
    ) -> El {
        row()
            .key(key.to_owned())
            .label(label.to_owned())
            .role("button")
            .focusable(true)
            .size(30., 30.)
            .center()
            .radius(8.)
            .hover_fill(self.hover)
            .child(rune::icon(glyph, 17.).color(self.muted))
            .on_press(move |s: &mut State| {
                s.touch();
                action(s)
            })
    }
    pub fn search(&self, input: El, shortcut: bool) -> El {
        let mut field = row()
            .items_center()
            .h(32.)
            .gap(6.)
            .px(10.)
            .fill(self.input)
            .radius(8.)
            .child(rune::icon(&super::icons::SEARCH, 15.).color(self.muted))
            .child(
                input
                    .single_line()
                    .align_y(rune::Align::Center)
                    .h(32.)
                    .min_w(0.)
                    .grow(1.)
                    .color(self.ink),
            );
        if shortcut {
            field = field.child(self.meta("⌘F"))
        }
        field
    }
    pub fn button(
        &self,
        key: &str,
        label: &str,
        primary: bool,
        action: impl Fn(&mut State) + 'static,
    ) -> El {
        row()
            .key(key.to_owned())
            .label(label.to_owned())
            .role("button")
            .focusable(true)
            .center()
            .px(12.)
            .h(30.)
            .radius(8.)
            .fill(if primary {
                self.blue
            } else {
                self.input.alpha(0.)
            })
            .hover_fill(if primary {
                self.blue.alpha(0.85)
            } else {
                self.hover
            })
            .child(
                self.label(label)
                    .color(if primary { Color::WHITE } else { self.accent }),
            )
            .on_press(move |s: &mut State| {
                s.touch();
                action(s)
            })
    }
    pub fn option(
        &self,
        key: &str,
        label: &str,
        glyph: &'static rune::Icon,
        selected: bool,
        action: impl Fn(&mut State) + 'static,
    ) -> El {
        let mut line = row()
            .key(key.to_owned())
            .label(label.to_owned())
            .role("button")
            .focusable(true)
            .h(34.)
            .items_center()
            .px(10.)
            .gap(10.)
            .radius(8.)
            .hover_fill(self.hover)
            .child(rune::icon(glyph, 17.).color(if selected { self.accent } else { self.muted }))
            .child(self.label(label).min_w(0.).grow(1.).color(if selected {
                self.accent
            } else {
                self.ink
            }));
        if selected {
            line = line.child(rune::icon(&super::icons::CHECK, 16.).color(self.accent))
        }
        line.on_press(move |s: &mut State| {
            s.touch();
            action(s)
        })
    }
}
