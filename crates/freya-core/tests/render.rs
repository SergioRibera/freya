use freya::prelude::*;
use freya_engine::prelude::{
    SkColor,
    SkImage,
};
use freya_testing::prelude::*;

#[cfg(target_os = "linux")]
#[test]
fn color_font_palette_renders_selection_and_span_override() {
    use std::collections::HashMap;

    let mut test = launch_test(|| {
        rect()
            .font_family("Freya Palette Test")
            .font_size(48.)
            .child(label().text("A"))
            .child(label().font_palette(1).text("A"))
            .child(paragraph().font_palette(1).span(
                Span::new("A").font_palette(FontPalette::new(1).with_override(0, Color::BLUE)),
            ))
    });
    test.set_fonts(HashMap::from([(
        "Freya Palette Test",
        include_bytes!("fixtures/Palette.ttf").as_slice(),
    )]));
    test.sync_and_update();

    let image = SkImage::from_encoded(test.render())
        .and_then(|image| image.make_raster_image(None, None))
        .unwrap();
    let pixels = image.peek_pixels().unwrap();
    for expected in [SkColor::RED, SkColor::GREEN, SkColor::BLUE] {
        assert!(
            (0..pixels.height()).any(|row| {
                (0..pixels.width()).any(|column| pixels.get_color((column, row)) == expected)
            }),
            "missing glyph color {expected:?}"
        );
    }
}

fn decoration_style(decoration: TextDecoration, rich_text: bool) -> f32 {
    let mut test = launch_test(move || {
        rect()
            .expanded()
            .background(Color::WHITE)
            .padding(8.)
            .font_family("NotoSans")
            .font_size(24.)
            .color(Color::BLACK)
            .text_decoration(decoration)
            .maybe(!rich_text, |element| {
                element.child(label().text("gggggggggggg"))
            })
            .maybe(rich_text, |element| {
                element.child(
                    paragraph()
                        .span("gggggggggggg")
                        .span(Span::new("gggggggggggg").text_decoration(TextDecoration::none())),
                )
            })
    });
    test.set_fonts(std::collections::HashMap::from([(
        "NotoSans",
        include_bytes!("../../freya-edit/tests/NotoSans-Regular.ttf").as_slice(),
    )]));
    test.sync_and_update();

    let image = SkImage::from_encoded(test.render())
        .and_then(|image| image.make_raster_image(None, None))
        .unwrap();
    let pixels = image.peek_pixels().unwrap();
    (0..pixels.height())
        .flat_map(|row| (0..pixels.width()).map(move |column| (column, row)))
        .map(|point| {
            let color = pixels.get_color(point);
            f32::from(color.r().saturating_sub(color.g())) / 255.0
        })
        .sum()
}

#[test]
fn text_decoration_renders_on_labels_and_spans() {
    let underline = TextDecoration::underline().color(Color::RED);
    let thick_underline = underline.thickness_multiplier(2.);
    let default = decoration_style(underline, false);
    let unscaled = decoration_style(underline.thickness_multiplier(1.), false);
    let doubled = decoration_style(thick_underline, false);

    assert!(default > 0.);
    assert_eq!(default, unscaled);
    assert!((doubled / default - 2.).abs() < 0.1);

    let span = decoration_style(thick_underline, true);
    assert!(span > 0. && (span - doubled).abs() < 2.);

    let dashed = decoration_style(thick_underline.style(TextDecorationStyle::Dashed), true);
    let gaps = decoration_style(thick_underline.mode(TextDecorationMode::Gaps), true);
    assert!(dashed > 0. && dashed < span);
    assert!(gaps > 0. && gaps < span);
}

#[test]
pub fn basic_render() {
    fn app() -> impl IntoElement {
        let mut show_popup = use_state(|| true);

        rect()
            .child(
                Popup::new()
                    .on_close_request(move |_| show_popup.set(false))
                    .maybe(show_popup(), |popup| {
                        popup
                            .child(PopupTitle::new("Title".to_string()))
                            .child(PopupContent::new().child("Hello, World!"))
                    }),
            )
            .child(
                Button::new()
                    .child("Open")
                    .on_press(move |_| show_popup.toggle()),
            )
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let data = test.render();

    assert!(!data.is_empty());
}

fn render_filled_text(fill: Fill, left_padding: f32) -> SkImage {
    let mut test = launch_test(move || {
        rect()
            .width(Size::px(400.))
            .height(Size::px(200.))
            .background(Color::WHITE)
            .padding((0., 0., 0., left_padding))
            .child(
                label()
                    .width(Size::px(300.))
                    .text_align(TextAlign::Center)
                    .font_size(28.)
                    .color(fill.clone())
                    .text("A somewhat long line that wraps around"),
            )
    });
    test.sync_and_update();

    SkImage::from_encoded(test.render())
        .and_then(|image| image.make_raster_image(None, None))
        .unwrap()
}

#[test]
pub fn gradient_text_is_not_clipped() {
    fn dark_column_bounds(fill: Fill) -> (i32, i32) {
        let image = render_filled_text(fill, 0.);
        let pixels = image.peek_pixels().unwrap();
        let dark: Vec<i32> = (0..pixels.width())
            .filter(|&x| (0..pixels.height()).any(|y| pixels.get_color((x, y)).r() < 128))
            .collect();

        (dark[0], dark[dark.len() - 1])
    }

    let solid = dark_column_bounds(Color::BLACK.into());
    let gradient = dark_column_bounds(
        LinearGradient::new()
            .stop((Color::BLACK, 0.))
            .stop((Color::BLACK, 100.))
            .into(),
    );

    assert_eq!(
        solid, gradient,
        "gradient text does not cover the same columns as solid text"
    );
}

#[test]
pub fn gradient_text_fits_aligned_text() {
    for alignment in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
        let mut test = launch_test(move || {
            rect()
                .width(Size::px(400.))
                .height(Size::px(100.))
                .background(Color::WHITE)
                .child(
                    label()
                        .width(Size::px(300.))
                        .font_size(28.)
                        .text_align(alignment)
                        .color(
                            LinearGradient::new()
                                .angle(90.)
                                .stop((Color::RED, 0.))
                                .stop((Color::BLACK, 100.)),
                        )
                        .text("Gradient text"),
                )
        });
        test.sync_and_update();

        let image = SkImage::from_encoded(test.render())
            .and_then(|image| image.make_raster_image(None, None))
            .unwrap();
        let pixels = image.peek_pixels().unwrap();
        let text_pixels: Vec<_> = (0..pixels.width())
            .flat_map(|x| (0..pixels.height()).map(move |y| (x, y)))
            .filter_map(|(x, y)| {
                let color = pixels.get_color((x, y));
                (color.g() < 100).then_some((x, color.r()))
            })
            .collect();

        let left = text_pixels.iter().map(|(x, _)| *x).min().unwrap();
        let right = text_pixels.iter().map(|(x, _)| *x).max().unwrap();

        let start_red = text_pixels
            .iter()
            .filter(|(x, _)| *x < left + 10)
            .map(|(_, red)| *red)
            .min()
            .unwrap();
        let end_red = text_pixels
            .iter()
            .filter(|(x, _)| *x > right - 10)
            .map(|(_, red)| *red)
            .max()
            .unwrap();

        assert!(
            start_red < 50,
            "gradient starts too late for {alignment:?}: {start_red} ({left}..{right})"
        );
        assert!(
            end_red > 180,
            "gradient ends too early for {alignment:?}: {end_red} ({left}..{right})"
        );
    }
}

#[test]
pub fn gradient_text_follows_the_paragraph() {
    let offset = 50;
    let fill: Fill = LinearGradient::new()
        .angle(90.)
        .stop((Color::BLACK, 0.))
        .stop((Color::WHITE, 100.))
        .into();

    let origin_image = render_filled_text(fill.clone(), 0.);
    let moved_image = render_filled_text(fill, offset as f32);
    let origin = origin_image.peek_pixels().unwrap();
    let moved = moved_image.peek_pixels().unwrap();

    let biggest_difference = (0..origin.height())
        .flat_map(|y| (0..origin.width() - offset).map(move |x| (x, y)))
        .filter_map(|(x, y)| {
            let color = origin.get_color((x, y));
            if color == SkColor::WHITE {
                return None;
            }

            let shifted = moved.get_color((x + offset, y));
            Some(
                color
                    .r()
                    .abs_diff(shifted.r())
                    .max(color.g().abs_diff(shifted.g()))
                    .max(color.b().abs_diff(shifted.b())),
            )
        })
        .max()
        .expect("no text pixels rendered");

    assert!(
        biggest_difference <= 4,
        "the gradient did not follow the text, off by {biggest_difference} levels"
    );
}

/// Renders a `100x60` rect with the given border, offset from the pixel grid, and returns the
/// color at each of the given points, relative to the rect.
fn border_colors<const N: usize>(
    offset: f32,
    corner_radius: f32,
    border: Border,
    points: [(i32, i32); N],
) -> [SkColor; N] {
    let mut test = launch_test(move || {
        rect()
            .expanded()
            .background(Color::WHITE)
            .padding(20. + offset)
            .child(
                rect()
                    .width(Size::px(100.))
                    .height(Size::px(60.))
                    .corner_radius(corner_radius)
                    .border(border.clone()),
            )
    });
    test.sync_and_update();

    let image = SkImage::from_encoded(test.render())
        .and_then(|image| image.make_raster_image(None, None))
        .unwrap();
    let pixels = image.peek_pixels().unwrap();
    points.map(|(x, y)| pixels.get_color((x + 20, y + 20)))
}

#[test]
fn border_sides_without_width_are_not_painted() {
    for (alignment, border_y) in [
        (BorderAlignment::Inner, 57),
        (BorderAlignment::Center, 60),
        (BorderAlignment::Outer, 63),
    ] {
        for corner_radius in [0., 12., 20.] {
            for offset in [0., 0.25, 0.5, 0.75] {
                let border = Border::bottom(Color::RED, 6.).alignment(alignment);
                let [top, right, left, bottom] = border_colors(
                    offset,
                    corner_radius,
                    border,
                    [(50, 0), (100, 30), (0, 30), (50, border_y)],
                );

                let context = format!("{alignment:?}, radius {corner_radius}, offset {offset}");
                assert_eq!(top, SkColor::WHITE, "top, {context}");
                assert_eq!(right, SkColor::WHITE, "right, {context}");
                assert_eq!(left, SkColor::WHITE, "left, {context}");
                assert_eq!(bottom, SkColor::RED, "bottom, {context}");
            }
        }
    }
}

#[test]
fn border_corners_between_sides_without_width_are_not_painted() {
    // Point of the arc at 45 degrees in the bottom left corner of a fully rounded rect.
    let [corner] = border_colors(0., 999., Border::top(Color::RED, 6.), [(9, 51)]);

    assert_eq!(corner, SkColor::WHITE);
}

#[test]
fn border_wider_than_the_element_fills_it() {
    let border = Border::new().fill(Color::RED).width(40.);
    let [center] = border_colors(0., 12., border, [(50, 30)]);

    assert_eq!(center, SkColor::RED);
}
