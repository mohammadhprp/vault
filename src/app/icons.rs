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
glyph!(KEY, "M8 7a5 5 0 1 1 0 10A5 5 0 1 1 8 7 M13 12h9v3 M18 12v3");
glyph!(
    CARD,
    "M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2 M2 10h20 M6 15h4"
);
glyph!(NOTE, "M5 3h14v13l-5 5H5z M14 21v-5h5 M9 8h6 M9 12h4");
glyph!(
    PERSON,
    "M12 3a4 4 0 1 1 0 8a4 4 0 1 1 0-8 M4 21q0-7 8-7t8 7z"
);
glyph!(TERMINAL, "M4 6l6 6-6 6 M12 18h8");
glyph!(COPY, "M8 8h12v13H8z M4 16H3V3h12v1");
glyph!(
    TRASH,
    "M3 6h18 M9 6V3h6v3 M6 6l1 15h10l1-15 M10 10v7 M14 10v7"
);
glyph!(STAR, "M12 2l3 6 7 1-5 5 1 7-6-3-6 3 1-7-5-5 7-1z");
pub const TYPES: [&Icon; 9] = [
    &VAULT, &KEY, &NOTE, &CARD, &PERSON, &TERMINAL, &STAR, &CLOCK, &TRASH,
];
