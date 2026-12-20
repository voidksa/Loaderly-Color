pub fn parse_hex(hex: &str) -> Option<u32> {
    let digits = hex.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

pub struct ColorInfo {
    pub rgb: u32,
    pub light: bool,
    pub name: &'static str,
    pub values: [String; 3],
}

pub fn details(hex: &str) -> ColorInfo {
    let (hex, c) = parse_hex(hex).map_or(("#000000", 0), |rgb| (hex, rgb));
    let raw = [c >> 16, (c >> 8) & 255, c & 255];
    let [r, g, b] = raw.map(|v| v as f64 / 255.);
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let chroma = hi - lo;
    let lightness = (hi + lo) / 2.;
    let hue = if chroma == 0. {
        0
    } else {
        (360.
            + 60.
                * if hi == r {
                    (g - b) / chroma
                } else if hi == g {
                    (b - r) / chroma + 2.
                } else {
                    (r - g) / chroma + 4.
                })
        .round() as usize
            % 360
    };
    let saturation = if chroma == 0. {
        0.
    } else {
        chroma / (1. - (2. * lightness - 1.).abs())
    };
    let luminance = [r, g, b]
        .iter()
        .zip([0.2126, 0.7152, 0.0722])
        .map(|(&v, w)| {
            w * if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        })
        .sum::<f64>();
    let name = if lightness < 0.025 {
        "Black"
    } else if lightness > 0.975 {
        "White"
    } else if saturation < 0.08 {
        "Gray"
    } else if (249..260).contains(&hue) {
        "Indigo"
    } else {
        [
            "Red", "Orange", "Yellow", "Lime", "Green", "Mint", "Cyan", "Azure", "Blue", "Violet",
            "Magenta", "Rose",
        ][((hue + 15) / 30) % 12]
    };
    ColorInfo {
        rgb: c,
        light: luminance > 0.255,
        name,
        values: [
            hex.into(),
            format!("rgb({}, {}, {})", raw[0], raw[1], raw[2]),
            format!(
                "hsl({}, {}%, {}%)",
                hue,
                (saturation * 100.).round(),
                (lightness * 100.).round()
            ),
        ],
    }
}

#[test]
fn rgb() {
    assert_eq!(details("#D8C4BB").values[2], "hsl(19, 27%, 79%)");
    assert_eq!(details("#FF0000").values[1], "rgb(255, 0, 0)");
}

#[test]
fn neutral_colors_have_no_saturation() {
    let black = details("#000000");
    assert!(!black.light);
    assert_eq!(black.name, "Black");
    let white = details("#FFFFFF");
    assert!(white.light);
    assert_eq!(white.values[2], "hsl(0, 0%, 100%)");
}

#[test]
fn malformed_colors_are_rejected() {
    for invalid in ["", "#+12345", "#ZZZZZZ", "123456", "invalid"] {
        assert_eq!(parse_hex(invalid), None);
    }
}
