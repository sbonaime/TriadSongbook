use crate::chord::theory::{pitch_name, ToneDegree};
use crate::guitar::fretboard::FretPosition;
use crate::pdf::layout;
use lopdf::ObjectId;

pub fn render_page(
    diagrams: &[(crate::chord::theory::Chord, Vec<FretPosition>)],
    _page_index: usize,
    song_name: Option<&str>,
    _font_id: ObjectId,
    _bold_font_id: ObjectId,
) -> Vec<u8> {
    let mut content = String::new();
    content.push_str("0 G\n");

    let neck_left = layout::LEFT_MARGIN;
    let neck_width = layout::PAGE_WIDTH - layout::LEFT_MARGIN - layout::RIGHT_MARGIN;
    let block_height = layout::DIAGRAM_SPACING;

    if let Some(song_name) = song_name {
        draw_song_title(&mut content, song_name, neck_left, layout::PAGE_HEIGHT - 18.0);
    }

    content.push_str("0 G 0.65 w\n");
    for index in 1..diagrams.len() {
        let upper_block_bottom = layout::PAGE_HEIGHT - layout::TOP_MARGIN
            - index as f64 * block_height;
        let lower_block_bottom = upper_block_bottom - block_height;
        let upper_neck_bottom = upper_block_bottom + 35.0;
        let lower_neck_top = lower_block_bottom + 35.0 + 47.0;
        let separator_y = (upper_neck_bottom + lower_neck_top) * 0.5;
        line(
            &mut content,
            neck_left,
            separator_y,
            neck_left + neck_width,
            separator_y,
            0.65,
        );
        circle_outline(
            &mut content,
            neck_left + neck_width * 0.5,
            separator_y,
            1.5,
        );
    }

    for (index, (chord, positions)) in diagrams.iter().enumerate() {
        let block_bottom = layout::PAGE_HEIGHT - layout::TOP_MARGIN
            - (index as f64 + 1.0) * block_height;
        draw_diagram(&mut content, chord, positions, neck_left, block_bottom, neck_width);
    }

    content.into_bytes()
}

fn draw_diagram(
    content: &mut String,
    chord: &crate::chord::theory::Chord,
    positions: &[FretPosition],
    left: f64,
    block_bottom: f64,
    width: f64,
) {
    let neck_y = block_bottom + 35.0;
    let neck_height = 47.0;
    let fret_width = width / 25.0;
    let title_y = neck_y + neck_height + 9.0;
    draw_chord_header(content, chord, left, title_y);

    content.push_str("0 G 0.8 w\n");
    let nut_x = left + 18.0;
    let fret_start = nut_x;
    let fret_end = left + width;

    for string in 0..6 {
        let y = neck_y + neck_height - string as f64 * neck_height / 5.0;
        line(content, fret_start, y, fret_end, y, 0.8);
    }

    content.push_str("0 G 1 w\n");
    line(content, nut_x, neck_y, nut_x, neck_y + neck_height, 4.0);
    content.push_str("0 G 0.7 w\n");
    for fret in 1..=24 {
        let x = nut_x + fret as f64 * fret_width;
        line(content, x, neck_y, x, neck_y + neck_height, 0.7);
    }

    draw_fret_markers(content, nut_x, fret_width, neck_y, neck_height);
    draw_fret_numbers(content, nut_x, fret_width, neck_y);

    let radius = 5.2_f64.min(fret_width * 0.36);
    for position in positions {
        let x = if position.fret == 0 {
            nut_x - fret_width * 0.5
        } else {
            nut_x + (position.fret as f64 - 0.5) * fret_width
        };
        let y = neck_y + neck_height - position.string as f64 * neck_height / 5.0;
        let (r, g, b) = tone_color(position.degree);
        circle(content, x, y, radius, r, g, b);
        let label = pitch_name(position.pitch_class, chord.prefer_flats);
        let font_size = if label.len() == 2 { 6.4 } else { 7.0 };
        let text_width = font_size * label.len() as f64 * 0.48;
        text(
            content,
            font_size,
            x - text_width * 0.5,
            y - font_size * 0.32,
            label,
            false,
            true,
        );
    }
}

fn draw_chord_header(
    content: &mut String,
    chord: &crate::chord::theory::Chord,
    left: f64,
    baseline_y: f64,
) {
    let font_size = 13.0;
    let text_width = font_size * chord.name.len() as f64 * 0.58;
    let badge_width = (text_width + 18.0).max(34.0);
    let badge_height = 18.0;
    let badge_x = left;
    let badge_y = baseline_y - 5.0;

    content.push_str("0.12 0.18 0.24 rg\n");
    rectangle(content, badge_x, badge_y, badge_width, badge_height);
    content.push_str("0.90 0.30 0.20 rg\n");
    rectangle(content, badge_x, badge_y, 3.0, badge_height);

    text(
        content,
        font_size,
        badge_x + 9.0,
        baseline_y,
        &escape_pdf_text(&chord.name),
        true,
        true,
    );
}

fn draw_song_title(content: &mut String, song_name: &str, left: f64, baseline_y: f64) {
    let font_size = 18.0;
    let text_width = font_size * song_name.len() as f64 * 0.58;
    let title_x =
        left + (layout::PAGE_WIDTH - layout::LEFT_MARGIN - layout::RIGHT_MARGIN - text_width)
            * 0.5;

    text(
        content,
        font_size,
        title_x,
        baseline_y,
        &escape_pdf_text(song_name),
        true,
        false,
    );
}

fn tone_color(degree: ToneDegree) -> (f64, f64, f64) {
    match degree {
        ToneDegree::Root => (0.82, 0.12, 0.12),
        ToneDegree::Third => (0.10, 0.38, 0.82),
        ToneDegree::Fifth => (0.08, 0.55, 0.28),
        ToneDegree::Other => (0.95, 0.55, 0.08),
    }
}

fn draw_fret_markers(content: &mut String, nut_x: f64, fret_width: f64, neck_y: f64, neck_height: f64) {
    content.push_str("0 G\n");
    for fret in [3, 5, 7, 9, 15, 17, 19, 21] {
        let x = nut_x + (fret as f64 - 0.5) * fret_width;
        let y = neck_y + neck_height * 0.5;
        circle_outline(content, x, y, 1.8);
    }
    for fret in [12, 24] {
        let x = nut_x + (fret as f64 - 0.5) * fret_width;
        circle_outline(content, x, neck_y + neck_height * 0.27, 1.8);
        circle_outline(content, x, neck_y + neck_height * 0.73, 1.8);
    }
}

fn draw_fret_numbers(content: &mut String, nut_x: f64, fret_width: f64, neck_y: f64) {
    let y = neck_y - 12.0;
    for fret in 0..=24 {
        let x = if fret == 0 {
            nut_x - fret_width * 0.5
        } else {
            nut_x + (fret as f64 - 0.5) * fret_width
        };
        text(content, 5.8, x - 3.0, y, &fret.to_string(), false, false);
    }
}

fn line(content: &mut String, x1: f64, y1: f64, x2: f64, y2: f64, width: f64) {
    content.push_str(&format!("{width:.2} w {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S\n"));
}

fn rectangle(content: &mut String, x: f64, y: f64, width: f64, height: f64) {
    content.push_str(&format!("{x:.2} {y:.2} {width:.2} {height:.2} re f\n"));
}

fn circle(content: &mut String, cx: f64, cy: f64, radius: f64, r: f64, g: f64, b: f64) {
    content.push_str(&format!("{r:.3} {g:.3} {b:.3} rg\n"));
    for step in 0..32 {
        let angle1 = step as f64 * std::f64::consts::TAU / 32.0;
        let angle2 = (step + 1) as f64 * std::f64::consts::TAU / 32.0;
        let x1 = cx + radius * angle1.cos();
        let y1 = cy + radius * angle1.sin();
        let x2 = cx + radius * angle2.cos();
        let y2 = cy + radius * angle2.sin();
        if step == 0 {
            content.push_str(&format!("{x1:.2} {y1:.2} m\n"));
        }
        content.push_str(&format!("{x2:.2} {y2:.2} l\n"));
    }
    content.push_str("h f\n");
}

fn circle_outline(content: &mut String, cx: f64, cy: f64, radius: f64) {
    for step in 0..32 {
        let angle1 = step as f64 * std::f64::consts::TAU / 32.0;
        let angle2 = (step + 1) as f64 * std::f64::consts::TAU / 32.0;
        let x1 = cx + radius * angle1.cos();
        let y1 = cy + radius * angle1.sin();
        let x2 = cx + radius * angle2.cos();
        let y2 = cy + radius * angle2.sin();
        if step == 0 {
            content.push_str(&format!("{x1:.2} {y1:.2} m\n"));
        }
        content.push_str(&format!("{x2:.2} {y2:.2} l\n"));
    }
    content.push_str("h S\n");
}

fn text(content: &mut String, size: f64, x: f64, y: f64, text: &str, bold: bool, white: bool) {
    content.push_str(if white { "1 g\n" } else { "0 g\n" });
    content.push_str("BT\n");
    content.push_str(if bold { "/F2 " } else { "/F1 " });
    content.push_str(&format!("{size:.2} Tf 1 0 0 1 {x:.2} {y:.2} Tm "));
    content.push_str(&format!("({text}) Tj\n"));
    content.push_str("ET\n");
}

fn escape_pdf_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}
