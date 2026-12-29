use crate::font_types::{FontFace, VariationAxis};
use std::collections::HashSet;
use std::path::PathBuf;

const WIDTHS: [(&str, f32); 8] = [
    ("ultracondensed", 50.0),
    ("extracondensed", 62.5),
    ("condensed", 75.0),
    ("semicondensed", 87.5),
    ("semiexpanded", 112.5),
    ("expanded", 125.0),
    ("extraexpanded", 150.0),
    ("ultraexpanded", 200.0),
];

const STYLE_WORDS: [&str; 20] = [
    "thin",
    "hairline",
    "extralight",
    "ultralight",
    "light",
    "regular",
    "normal",
    "book",
    "medium",
    "semibold",
    "demibold",
    "bold",
    "extrabold",
    "ultrabold",
    "black",
    "heavy",
    "extrablack",
    "ultrablack",
    "italic",
    "oblique",
];

#[derive(Debug, Default, PartialEq)]
struct Extra {
    width: Option<f32>,
    opsz: Option<f32>,
}

fn longest<'a, T>(s: &str, items: &'a [T], word: impl Fn(&T) -> &str) -> Option<&'a T> {
    items
        .iter()
        .filter(|i| s.starts_with(word(i)))
        .max_by_key(|i| word(i).len())
}

fn extra_of(family: &str, base: &str) -> Option<Extra> {
    let family = family.trim().to_lowercase();
    let base = base.trim().to_lowercase();
    if base.is_empty() {
        return None;
    }
    let rest = family.strip_prefix(&base)?;
    if !(rest.is_empty() || rest.starts_with([' ', '-', '_'])) {
        return None;
    }
    let squashed: String = rest
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '.')
        .collect();
    let mut s = squashed.as_str();
    let mut extra = Extra::default();
    while !s.is_empty() {
        if s.starts_with(|c: char| c.is_ascii_digit()) {
            let end = s
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(s.len());
            let size: f32 = s[..end].parse().ok()?;
            s = s[end..].strip_prefix("pt")?;
            if extra.opsz.replace(size).is_some() {
                return None;
            }
            continue;
        }
        if let Some((word, value)) = longest(s, &WIDTHS, |(w, _)| *w) {
            if extra.width.replace(*value).is_some() {
                return None;
            }
            s = &s[word.len()..];
            continue;
        }
        let word = longest(s, &STYLE_WORDS, |w| *w)?;
        s = &s[word.len()..];
    }
    Some(extra)
}

fn axis<'a>(vf: &'a FontFace, tag: &str) -> Option<&'a VariationAxis> {
    vf.axes.iter().find(|a| a.tag == tag)
}

fn in_range(a: &VariationAxis, value: f32) -> bool {
    value >= a.min - 0.5 && value <= a.max + 0.5
}

fn reaches(vf: &FontFace, tag: &str, value: f32, without_axis: f32) -> bool {
    match axis(vf, tag) {
        Some(a) => in_range(a, value),
        None => (value - without_axis).abs() < 0.5,
    }
}

pub fn covers(vf: &FontFace, face: &FontFace) -> bool {
    if !vf.is_variable || vf.axes.is_empty() || face.is_variable {
        return false;
    }
    let Some(extra) = extra_of(&face.family, &vf.family) else {
        return false;
    };
    let slant =
        face.italic == vf.italic || axis(vf, "ital").is_some() || axis(vf, "slnt").is_some();
    let opsz = match extra.opsz {
        Some(size) => axis(vf, "opsz").is_some_and(|a| in_range(a, size)),
        None => true,
    };
    slant
        && opsz
        && reaches(vf, "wght", f32::from(face.weight), f32::from(vf.weight))
        && reaches(vf, "wdth", extra.width.unwrap_or(100.0), 100.0)
}

pub fn redundant_statics(files: &[ParsedFile]) -> HashSet<PathBuf> {
    let variable: Vec<&FontFace> = files
        .iter()
        .flat_map(|(_, faces)| faces)
        .filter(|f| f.is_variable && !f.axes.is_empty())
        .collect();
    if variable.is_empty() {
        return HashSet::new();
    }
    files
        .iter()
        .filter(|(_, faces)| {
            !faces.is_empty()
                && faces
                    .iter()
                    .all(|face| variable.iter().any(|vf| covers(vf, face)))
        })
        .map(|(path, _)| path.clone())
        .collect()
}

pub type ParsedFile = (PathBuf, Vec<FontFace>);

pub fn leave_out_statics(
    files: Vec<ParsedFile>,
    keep_static: bool,
) -> (Vec<ParsedFile>, Vec<String>) {
    if keep_static {
        return (files, Vec::new());
    }
    let covered = redundant_statics(&files);
    let (left_out, kept): (Vec<ParsedFile>, Vec<ParsedFile>) = files
        .into_iter()
        .partition(|(path, _)| covered.contains(path));
    let names = left_out
        .iter()
        .map(|(path, _)| {
            path.file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
        .collect();
    (kept, names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font_types::{Classification, FontFormat, FontSource};

    fn ax(tag: &str, min: f32, default: f32, max: f32) -> VariationAxis {
        VariationAxis {
            tag: tag.into(),
            min,
            default,
            max,
        }
    }

    fn face(family: &str, weight: u16, italic: bool, axes: Vec<VariationAxis>) -> FontFace {
        FontFace {
            id: String::new(),
            path: String::new(),
            preview_path: None,
            face_index: 0,
            family: family.into(),
            style: String::new(),
            postscript_name: None,
            foundry: None,
            license: None,
            license_url: None,
            format: FontFormat::Ttf,
            is_variable: !axes.is_empty(),
            axes,
            weight,
            italic,
            monospaced: false,
            classification: Classification::Sans,
            scripts: Vec::new(),
            features: Vec::new(),
            glyph_count: 0,
            file_size: 0,
            file_key: None,
            created_at: None,
            source: FontSource::Managed,
            installable: true,
            deactivatable: true,
            active: false,
        }
    }

    fn open_sans(italic: bool) -> FontFace {
        face(
            "Open Sans",
            400,
            italic,
            vec![
                ax("wdth", 75.0, 100.0, 100.0),
                ax("wght", 300.0, 400.0, 800.0),
            ],
        )
    }

    #[test]
    fn reads_width_and_optical_size_from_the_family_name() {
        assert_eq!(extra_of("Open Sans", "Open Sans"), Some(Extra::default()));
        assert_eq!(
            extra_of("Open Sans SemiCondensed", "Open Sans"),
            Some(Extra {
                width: Some(87.5),
                opsz: None
            })
        );
        assert_eq!(
            extra_of("Inter 18pt", "Inter"),
            Some(Extra {
                width: None,
                opsz: Some(18.0)
            })
        );
        assert_eq!(
            extra_of("Open Sans Condensed ExtraBold", "Open Sans"),
            Some(Extra {
                width: Some(75.0),
                opsz: None
            })
        );
        assert_eq!(
            extra_of("Open Sans Light", "Open Sans"),
            Some(Extra::default())
        );
        assert_eq!(extra_of("Roboto Serif", "Roboto"), None);
        assert_eq!(extra_of("Roboto Mono", "Roboto"), None);
        assert_eq!(extra_of("Robotomono", "Roboto"), None);
        assert_eq!(extra_of("Inter Display", "Inter"), None);
        assert_eq!(extra_of("Inter 18", "Inter"), None);
        assert_eq!(extra_of("Anything", ""), None);
    }

    #[test]
    fn google_fonts_statics_are_covered_by_their_variable_font() {
        let upright = open_sans(false);
        let italic = open_sans(true);
        assert!(covers(&upright, &face("Open Sans", 400, false, vec![])));
        assert!(covers(&upright, &face("Open Sans", 800, false, vec![])));
        assert!(covers(
            &upright,
            &face("Open Sans Condensed", 700, false, vec![])
        ));
        assert!(covers(
            &upright,
            &face("Open Sans SemiCondensed", 300, false, vec![])
        ));
        assert!(covers(&italic, &face("Open Sans", 700, true, vec![])));
        assert!(!covers(&upright, &face("Open Sans", 700, true, vec![])));

        let inter = face(
            "Inter",
            400,
            false,
            vec![
                ax("opsz", 14.0, 14.0, 32.0),
                ax("wght", 100.0, 400.0, 900.0),
            ],
        );
        assert!(covers(&inter, &face("Inter 18pt", 900, false, vec![])));
        assert!(covers(&inter, &face("Inter 28pt", 100, false, vec![])));
        assert!(!covers(&inter, &face("Inter 48pt", 400, false, vec![])));
    }

    #[test]
    fn keeps_styles_the_variable_font_cannot_draw() {
        let upright = open_sans(false);
        assert!(!covers(&upright, &face("Open Sans", 100, false, vec![])));
        assert!(!covers(
            &upright,
            &face("Open Sans Expanded", 400, false, vec![])
        ));
        assert!(!covers(
            &upright,
            &face("Open Sans 12pt", 400, false, vec![])
        ));
        assert!(!covers(&upright, &face("Roboto", 400, false, vec![])));
        assert!(!covers(&upright, &open_sans(false)));

        let weight_only = face("Lora", 400, false, vec![ax("wght", 400.0, 400.0, 700.0)]);
        assert!(!covers(
            &weight_only,
            &face("Lora Condensed", 400, false, vec![])
        ));

        let width_only = face("Fit", 400, false, vec![ax("wdth", 50.0, 100.0, 100.0)]);
        assert!(covers(
            &width_only,
            &face("Fit Condensed", 400, false, vec![])
        ));
        assert!(!covers(&width_only, &face("Fit", 700, false, vec![])));

        let slanted = face(
            "Recursive",
            400,
            false,
            vec![
                ax("slnt", -15.0, 0.0, 0.0),
                ax("wght", 300.0, 400.0, 1000.0),
            ],
        );
        assert!(covers(&slanted, &face("Recursive", 400, true, vec![])));
    }

    #[test]
    fn picks_only_whole_files_that_a_variable_font_in_the_drop_covers() {
        let p = |s: &str| PathBuf::from(format!("/drop/{s}"));
        let files = vec![
            (
                p("OpenSans-VariableFont_wdth,wght.ttf"),
                vec![open_sans(false)],
            ),
            (
                p("OpenSans-Italic-VariableFont_wdth,wght.ttf"),
                vec![open_sans(true)],
            ),
            (
                p("static/OpenSans-Bold.ttf"),
                vec![face("Open Sans", 700, false, vec![])],
            ),
            (
                p("static/OpenSans_Condensed-Italic.ttf"),
                vec![face("Open Sans Condensed", 400, true, vec![])],
            ),
            (
                p("static/OpenSans-Thin.ttf"),
                vec![face("Open Sans", 100, false, vec![])],
            ),
            (p("Other.ttf"), vec![face("Other", 400, false, vec![])]),
            (p("broken.ttf"), vec![]),
            (
                p("mixed.ttc"),
                vec![
                    face("Open Sans", 400, false, vec![]),
                    face("Other", 400, false, vec![]),
                ],
            ),
        ];
        let got = redundant_statics(&files);
        let want: HashSet<PathBuf> = [
            p("static/OpenSans-Bold.ttf"),
            p("static/OpenSans_Condensed-Italic.ttf"),
        ]
        .into_iter()
        .collect();
        assert_eq!(got, want);

        let statics_only: Vec<ParsedFile> = files[2..].to_vec();
        assert!(redundant_statics(&statics_only).is_empty());
    }

    #[test]
    fn the_setting_decides_whether_statics_are_left_out() {
        let p = |s: &str| PathBuf::from(format!("/drop/{s}"));
        let files = vec![
            (
                p("Lora-VariableFont_wght.ttf"),
                vec![face(
                    "Lora",
                    400,
                    false,
                    vec![ax("wght", 400.0, 400.0, 700.0)],
                )],
            ),
            (
                p("static/Lora-Bold.ttf"),
                vec![face("Lora", 700, false, vec![])],
            ),
            (
                p("static/Lora-Italic.ttf"),
                vec![face("Lora", 400, true, vec![])],
            ),
        ];

        let (kept, names) = leave_out_statics(files.clone(), false);
        let kept: Vec<PathBuf> = kept.into_iter().map(|(path, _)| path).collect();
        assert_eq!(
            kept,
            vec![p("Lora-VariableFont_wght.ttf"), p("static/Lora-Italic.ttf")]
        );
        assert_eq!(names, vec!["Lora-Bold.ttf".to_string()]);

        let (kept, names) = leave_out_statics(files, true);
        assert_eq!(kept.len(), 3);
        assert!(names.is_empty());
    }
}
