use rune::Icon;

macro_rules! glyph {
    ($name:ident,$path:literal) => {
        pub static $name: Icon = Icon {
            name: stringify!($name), view: 24.,
            body: concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d=""#,$path,r#""/>"#),
        };
    };
}
glyph!(
    VAULT,
    "M5 3h14q2 0 2 2v14q0 2-2 2H5q-2 0-2-2V5q0-2 2-2 M12 8a4 4 0 1 1 0 8a4 4 0 1 1 0-8 M12 6v2 M12 16v2 M6 12h2 M16 12h2"
);
glyph!(
    GENERATOR,
    "M20 10a8 8 0 0 0-14-4L3 9 M3 4v5h5 M4 14a8 8 0 0 0 14 4l3-3 M21 20v-5h-5"
);
glyph!(CLOCK, "M12 3a9 9 0 1 1 0 18a9 9 0 1 1 0-18 M12 7v5l3 2");
glyph!(
    SETTINGS,
    "M3 7h3 M10 7h11 M3 17h11 M18 17h3 M8 5a2 2 0 1 1 0 4a2 2 0 1 1 0-4 M16 15a2 2 0 1 1 0 4a2 2 0 1 1 0-4"
);
glyph!(KEY, "M10 12a6 6 0 1 1 3 3l-2 2H8v3H5v2H2v-3z M16 8h.1");
glyph!(
    CARD,
    "M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2 M2 10h20 M6 15h4"
);
glyph!(NOTE, "M5 3h14v13l-5 5H5z M14 21v-5h5 M9 8h6 M9 12h4");
glyph!(
    PERSON,
    "M12 3a4 4 0 1 1 0 8a4 4 0 1 1 0-8 M4 21q0-7 8-7t8 7z"
);
glyph!(
    TERMINAL,
    "M4 4h16q2 0 2 2v12q0 2-2 2H4q-2 0-2-2V6q0-2 2-2 M6 9l3 3-3 3 M12 15h5"
);
glyph!(
    COPY,
    "M10 8h9q2 0 2 2v9q0 2-2 2h-9q-2 0-2-2v-9q0-2 2-2 M5 16q-2 0-2-2V5q0-2 2-2h9q2 0 2 2"
);
glyph!(
    GRID,
    "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z"
);
glyph!(
    LOCK,
    "M6 10h12q2 0 2 2v7q0 2-2 2H6q-2 0-2-2v-7q0-2 2-2 M7 10V7a5 5 0 0 1 10 0v3 M12 14v3"
);
glyph!(DOWN, "M6 9l6 6 6-6");
glyph!(RIGHT, "M9 6l6 6-6 6");
glyph!(
    EYE,
    "M2 12Q12 -4 22 12Q12 28 2 12z M9 12a3 3 0 1 1 6 0a3 3 0 1 1-6 0"
);
glyph!(
    HIDE,
    "M3 3l18 18 M2 12l4-5 M9 5Q17 3 22 12l-3 4 M2 12q6 10 14 6"
);
glyph!(
    WAND,
    "M3 18l12-12 3 3L6 21z M12 9l3 3 M6 3v5 M3.5 5.5h5 M19 14v6 M16 17h6"
);
glyph!(ARROW, "M6 18L18 6 M7 6h11v11");
glyph!(CODE, "M7 7l-5 5 5 5 M17 7l5 5-5 5 M14 4l-4 16");
glyph!(
    MAIL,
    "M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2 M3 7l9 6 9-6"
);
glyph!(CLOUD, "M7 19a5 5 0 0 1-1-10a7 7 0 0 1 13 2a4 4 0 0 1-1 8z");
glyph!(SEARCH, "M17 10a7 7 0 1 1-14 0a7 7 0 1 1 14 0 M15 15l6 6");
glyph!(
    TRASH,
    "M3 6h18 M9 6V3h6v3 M6 6l1 15h10l1-15 M10 10v7 M14 10v7"
);
glyph!(STAR, "M12 2l3 6 7 1-5 5 1 7-6-3-6 3 1-7-5-5 7-1z");
pub const TYPES: [&Icon; 9] = [
    &GRID, &KEY, &NOTE, &CARD, &PERSON, &TERMINAL, &STAR, &CLOCK, &TRASH,
];

// Use only local artwork. A vault must never fetch favicons for saved domains.
pub fn badge(item: &crate::bitwarden::Item, size: f32) -> rune::El {
    use rune::{Color, TextStyle, icon, row, text};
    let name = item.get("name");
    let (tone, glyph) = if item.kind == 1 {
        let url = url::Url::parse(item.get("uri")).ok();
        let domain = url.as_ref().and_then(url::Url::domain).unwrap_or_default();
        match domain.strip_prefix("www.").unwrap_or(domain) {
            "github.com" | "gitlab.com" | "bitbucket.org" => (0x414458, Some(&CODE)),
            "icloud.com" | "dropbox.com" => (0x1679d3, Some(&CLOUD)),
            "mail.proton.me" | "mail.google.com" | "outlook.live.com" => (0x7253cf, Some(&MAIL)),
            _ => {
                let palette = [0x5164ce, 0xbd5264, 0x098575, 0x9357bc, 0xb35c2c, 0x3977bc];
                let index = name
                    .bytes()
                    .fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
                (palette[index % palette.len()], None)
            }
        }
    } else {
        let tone = match item.kind {
            2 => 0xb27617,
            3 => 0x326eba,
            4 => 0x138578,
            _ => 0x7253bf,
        };
        (tone, Some(TYPES[item.kind as usize]))
    };
    let mark = match glyph {
        Some(symbol) => icon(symbol, size * 0.58),
        None => text(
            name.chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .collect::<String>(),
        )
        .font(TextStyle::new(size * 0.48, 600.)),
    };
    row()
        .size(size, size)
        .center()
        .radius(size * 0.27)
        .fill(Color::srgb(tone))
        .child(mark.color(Color::WHITE))
}

glyph!(
    FOLDER,
    "M4 5h5l2 2h9q2 0 2 2v9q0 2-2 2H4q-2 0-2-2V7q0-2 2-2z M2 10h20"
);
