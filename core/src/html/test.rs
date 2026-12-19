//! Tests for HTML module

use crate::html::dimensions::{BoxBounds, Position, Size};
use crate::html::text_format::{FormatSpans, TextFormat, TextSpan};
use crate::string::{WStr, WString};
use swf::{Rectangle, Twips};

#[test]
fn position_add() {
    let pos1 = Position::from((12, 31));
    let pos2 = Position::from((1, -160));

    assert_eq!(pos1 + pos2, (13, -129).into());
}

#[test]
fn position_add_assign() {
    let mut pos1 = Position::from((12, 31));
    let pos2 = Position::from((1, -160));

    pos1 += pos2;

    assert_eq!(pos1, (13, -129).into());
}

#[test]
fn into_swf_rectangle() {
    let pos = Position::from((Twips::new(3), Twips::new(5)));
    let size = Size::from((Twips::new(20), Twips::new(80)));
    let bounds = BoxBounds::from_position_and_size(pos, size);
    let rect: Rectangle<Twips> = bounds.into();

    assert_eq!(
        rect,
        Rectangle {
            x_min: Twips::new(3),
            x_max: Twips::new(23),
            y_min: Twips::new(5),
            y_max: Twips::new(85),
        }
    );
}

#[test]
fn from_swf_rectangle() {
    let rect = Rectangle {
        x_min: Twips::new(3),
        x_max: Twips::new(23),
        y_min: Twips::new(5),
        y_max: Twips::new(85),
    };
    let bounds = BoxBounds::from(rect);
    let (pos, size) = bounds.into_position_and_size();

    assert_eq!(
        (pos, size),
        (
            (Twips::new(3), Twips::new(5)).into(),
            (Twips::new(20), Twips::new(80)).into(),
        )
    )
}

#[test]
fn bounds_extents() {
    let pos = Position::from((Twips::new(3), Twips::new(5)));
    let size = Size::from((Twips::new(20), Twips::new(80)));
    let bounds = BoxBounds::from_position_and_size(pos, size);
    let extent_pos = Position::from((bounds.extent_x(), bounds.extent_y()));

    assert_eq!(extent_pos, (Twips::new(23), Twips::new(85)).into());
}

#[test]
fn bounds_union() {
    let pos1 = Position::from((Twips::new(3), Twips::new(5)));
    let size1 = Size::from((Twips::new(20), Twips::new(80)));
    let bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let pos2 = Position::from((Twips::new(50), Twips::new(75)));
    let size2 = Size::from((Twips::new(10), Twips::new(3)));
    let bounds2 = BoxBounds::from_position_and_size(pos2, size2);

    let union = bounds1 + bounds2;

    assert_eq!(
        union.into_position_and_size(),
        (
            (Twips::new(3), Twips::new(5)).into(),
            (Twips::new(57), Twips::new(80)).into(),
        )
    );
}

#[test]
fn bounds_unionassign() {
    let pos1 = Position::from((Twips::new(3), Twips::new(5)));
    let size1 = Size::from((Twips::new(20), Twips::new(80)));
    let mut bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let pos2 = Position::from((Twips::new(50), Twips::new(75)));
    let size2 = Size::from((Twips::new(10), Twips::new(3)));
    let bounds2 = BoxBounds::from_position_and_size(pos2, size2);

    bounds1 += bounds2;

    assert_eq!(
        bounds1.into_position_and_size(),
        (
            (Twips::new(3), Twips::new(5)).into(),
            (Twips::new(57), Twips::new(80)).into(),
        )
    );
}

#[test]
fn bounds_union_reverse() {
    let pos1 = Position::from((Twips::new(3), Twips::new(5)));
    let size1 = Size::from((Twips::new(20), Twips::new(80)));
    let bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let pos2 = Position::from((Twips::new(50), Twips::new(75)));
    let size2 = Size::from((Twips::new(10), Twips::new(3)));
    let bounds2 = BoxBounds::from_position_and_size(pos2, size2);

    let union = bounds2 + bounds1;

    assert_eq!(
        union.into_position_and_size(),
        (
            (Twips::new(3), Twips::new(5)).into(),
            (Twips::new(57), Twips::new(80)).into(),
        )
    );
}

#[test]
fn bounds_unionassign_reverse() {
    let pos1 = Position::from((Twips::new(3), Twips::new(5)));
    let size1 = Size::from((Twips::new(20), Twips::new(80)));
    let bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let pos2 = Position::from((Twips::new(50), Twips::new(75)));
    let size2 = Size::from((Twips::new(10), Twips::new(3)));
    let mut bounds2 = BoxBounds::from_position_and_size(pos2, size2);

    bounds2 += bounds1;

    assert_eq!(
        bounds2.into_position_and_size(),
        (
            (Twips::new(3), Twips::new(5)).into(),
            (Twips::new(57), Twips::new(80)).into(),
        )
    );
}

#[test]
fn bounds_position_add() {
    let pos1 = Position::from((Twips::new(3), Twips::new(5)));
    let size1 = Size::from((Twips::new(20), Twips::new(80)));
    let bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let pos2 = Position::from((Twips::new(-2), Twips::new(20)));

    let bounds2 = bounds1 + pos2;

    assert_eq!(
        bounds2.into_position_and_size(),
        (
            (Twips::new(1), Twips::new(25)).into(),
            (Twips::new(20), Twips::new(80)).into(),
        )
    );
}

#[test]
fn bounds_position_addassign() {
    let pos1 = Position::from((Twips::new(3), Twips::new(5)));
    let size1 = Size::from((Twips::new(20), Twips::new(80)));
    let mut bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let pos2 = Position::from((Twips::new(-2), Twips::new(20)));

    bounds1 += pos2;

    assert_eq!(
        bounds1.into_position_and_size(),
        (
            (Twips::new(1), Twips::new(25)).into(),
            (Twips::new(20), Twips::new(80)).into(),
        )
    );
}

#[test]
fn bounds_size_add() {
    let pos1 = Position::from((Twips::new(3), Twips::new(5)));
    let size1 = Size::from((Twips::new(20), Twips::new(80)));
    let bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let size2 = Size::from((Twips::new(-2), Twips::new(20)));

    let bounds2 = bounds1 + size2;

    assert_eq!(
        bounds2.into_position_and_size(),
        (
            (Twips::new(3), Twips::new(5)).into(),
            (Twips::new(18), Twips::new(100)).into(),
        )
    );
}

#[test]
fn bounds_size_addassign() {
    let pos1 = Position::from((Twips::new(3), Twips::new(5)));
    let size1 = Size::from((Twips::new(20), Twips::new(80)));
    let mut bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let size2 = Size::from((Twips::new(-2), Twips::new(20)));

    bounds1 += size2;

    assert_eq!(
        bounds1.into_position_and_size(),
        (
            (Twips::new(3), Twips::new(5)).into(),
            (Twips::new(18), Twips::new(100)).into(),
        )
    );
}

#[test]
fn bounds_with_size() {
    let pos1 = Position::from((Twips::ZERO, Twips::new(5760)));
    let size1 = Size::from((Twips::new(7900), Twips::new(500)));
    let bounds1 = BoxBounds::from_position_and_size(pos1, size1);

    let size2 = Size::from((Twips::new(7780), Twips::new(500)));
    let bounds2 = bounds1.with_size(size2);

    assert_eq!(bounds2.into_position_and_size(), (pos1, size2))
}

#[test]
fn textformat_merge() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("First")),
        size: Some(10.0),
        bold: None,
        italic: None,
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("Second")),
        size: Some(10.0),
        bold: Some(false),
        italic: None,
        ..Default::default()
    };

    let merged = tf1.merge_matching_properties(tf2);

    assert_eq!(merged.font, None);
    assert_eq!(merged.size, Some(10.0));
    assert_eq!(merged.bold, None);
    assert_eq!(merged.italic, None);
}

#[test]
fn textformat_mix() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("first")),
        size: Some(10.0),
        bold: None,
        italic: None,
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("second")),
        size: Some(10.0),
        bold: Some(false),
        italic: None,
        ..Default::default()
    };

    let mixed = tf1.mix_with(tf2);

    assert_eq!(mixed.font, Some(WString::from_utf8("first")));
    assert_eq!(mixed.size, Some(10.0));
    assert_eq!(mixed.bold, Some(false));
    assert_eq!(mixed.italic, None);
}

#[test]
fn formatspans_set_default() {
    let mut fs = FormatSpans::new();

    let tf1 = TextFormat {
        font: Some(WString::from_utf8("first")),
        size: Some(10.0),
        bold: None,
        italic: None,
        ..Default::default()
    };

    fs.set_default_format(tf1);

    let out_tf1 = fs.default_format();

    assert_eq!(out_tf1.font, Some(WString::from_utf8("first")));
    assert_eq!(out_tf1.size, Some(10.0));
    assert_eq!(out_tf1.bold, None);
    assert_eq!(out_tf1.italic, None);

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("second")),
        size: Some(10.0),
        bold: Some(false),
        italic: None,
        ..Default::default()
    };

    fs.set_default_format(tf2);

    let out_tf2 = fs.default_format();

    assert_eq!(out_tf2.font, Some(WString::from_utf8("second")));
    assert_eq!(out_tf2.size, Some(10.0));
    assert_eq!(out_tf2.bold, Some(false));
    assert_eq!(out_tf2.italic, None);
}

#[test]
fn formatspans_resolve_position() {
    let tf = Default::default();
    let fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(2, &tf),
            TextSpan::with_length_and_format(3, &tf),
            TextSpan::with_length_and_format(1, &tf),
            TextSpan::with_length_and_format(1, &tf),
            TextSpan::with_length_and_format(2, &tf),
        ],
    );

    assert_eq!(Some((0, 0)), fs.resolve_position_as_span(0));
    assert_eq!(Some((0, 1)), fs.resolve_position_as_span(1));
    assert_eq!(Some((1, 0)), fs.resolve_position_as_span(2));
    assert_eq!(Some((1, 1)), fs.resolve_position_as_span(3));
    assert_eq!(Some((1, 2)), fs.resolve_position_as_span(4));
    assert_eq!(Some((2, 0)), fs.resolve_position_as_span(5));
    assert_eq!(Some((3, 0)), fs.resolve_position_as_span(6));
    assert_eq!(Some((4, 0)), fs.resolve_position_as_span(7));
    assert_eq!(Some((4, 1)), fs.resolve_position_as_span(8));
    assert_eq!(None, fs.resolve_position_as_span(9));
}

#[test]
fn formatspans_ensure_span_break() {
    let tf = Default::default();
    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(2, &tf),
            TextSpan::with_length_and_format(3, &tf),
            TextSpan::with_length_and_format(1, &tf),
            TextSpan::with_length_and_format(1, &tf),
            TextSpan::with_length_and_format(2, &tf),
        ],
    );

    let breakpoint = fs.ensure_span_break_at(4);
    assert_eq!(Some(2), breakpoint);

    assert_eq!(Some((0, 0)), fs.resolve_position_as_span(0));
    assert_eq!(Some((0, 1)), fs.resolve_position_as_span(1));
    assert_eq!(Some((1, 0)), fs.resolve_position_as_span(2));
    assert_eq!(Some((1, 1)), fs.resolve_position_as_span(3));
    assert_eq!(Some((2, 0)), fs.resolve_position_as_span(4));
    assert_eq!(Some((3, 0)), fs.resolve_position_as_span(5));
    assert_eq!(Some((4, 0)), fs.resolve_position_as_span(6));
    assert_eq!(Some((5, 0)), fs.resolve_position_as_span(7));
    assert_eq!(Some((5, 1)), fs.resolve_position_as_span(8));
    assert_eq!(None, fs.resolve_position_as_span(9));
}

#[test]
fn formatspans_ensure_span_break_redundant() {
    let tf = &Default::default();
    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(2, tf),
            TextSpan::with_length_and_format(3, tf),
            TextSpan::with_length_and_format(1, tf),
            TextSpan::with_length_and_format(1, tf),
            TextSpan::with_length_and_format(2, tf),
        ],
    );

    let breakpoint = fs.ensure_span_break_at(5);
    assert_eq!(Some(2), breakpoint);

    assert_eq!(Some((0, 0)), fs.resolve_position_as_span(0));
    assert_eq!(Some((0, 1)), fs.resolve_position_as_span(1));
    assert_eq!(Some((1, 0)), fs.resolve_position_as_span(2));
    assert_eq!(Some((1, 1)), fs.resolve_position_as_span(3));
    assert_eq!(Some((1, 2)), fs.resolve_position_as_span(4));
    assert_eq!(Some((2, 0)), fs.resolve_position_as_span(5));
    assert_eq!(Some((3, 0)), fs.resolve_position_as_span(6));
    assert_eq!(Some((4, 0)), fs.resolve_position_as_span(7));
    assert_eq!(Some((4, 1)), fs.resolve_position_as_span(8));
    assert_eq!(None, fs.resolve_position_as_span(9));
}

#[test]
fn formatspans_span_boundaries() {
    let tf = &Default::default();
    let fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(2, tf),
            TextSpan::with_length_and_format(3, tf),
            TextSpan::with_length_and_format(1, tf),
            TextSpan::with_length_and_format(1, tf),
            TextSpan::with_length_and_format(2, tf),
        ],
    );

    assert_eq!((0, 5), fs.get_span_boundaries(0, 9));
    assert_eq!((0, 3), fs.get_span_boundaries(1, 6));
    assert_eq!((1, 2), fs.get_span_boundaries(2, 3));
    assert_eq!((1, 5), fs.get_span_boundaries(3, 11));
    assert_eq!((1, 4), fs.get_span_boundaries(4, 7));
    assert_eq!((2, 5), fs.get_span_boundaries(5, 8));
}

#[test]
fn formatspans_get_text_format() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        size: Some(12.0),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        size: Some(12.0),
        ..Default::default()
    };

    let fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(2, &tf1),
            TextSpan::with_length_and_format(3, &tf1),
            TextSpan::with_length_and_format(1, &tf2),
            TextSpan::with_length_and_format(1, &tf1),
            TextSpan::with_length_and_format(2, &tf1),
        ],
    );

    let first_span = fs.get_text_format(0, 1);
    assert!(first_span.font.is_some());
    assert_eq!(tf1.size, first_span.size);

    let before_the_break = fs.get_text_format(0, 5);
    assert!(before_the_break.font.is_some());
    assert_eq!(tf1.size, before_the_break.size);

    let all = fs.get_text_format(0, 100);
    assert!(all.font.is_none());
    assert_eq!(tf1.size, all.size);
}

#[test]
fn formatspans_normalize_no_spans() {
    let mut fs = FormatSpans::from_str_and_spans(WStr::from_units(b"abcdefghi"), &[]);

    fs.normalize();

    assert_eq!((0, 1), fs.get_span_boundaries(0, 9));
}

#[test]
fn formatspans_normalize_no_text() {
    let mut fs = FormatSpans::from_str_and_spans(WStr::empty(), &[]);

    fs.normalize();

    assert_eq!((0, 1), fs.get_span_boundaries(0, 0));
    assert_eq!(None, fs.resolve_position_as_span(5));
}

#[test]
fn formatspans_normalize_short_spans() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        size: Some(12.0),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        size: Some(12.0),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(1, &tf2),
        ],
    );

    fs.normalize();

    assert_eq!((0, 1), fs.get_span_boundaries(0, 5));
    assert_eq!((1, 2), fs.get_span_boundaries(5, 6));
    assert_eq!((2, 3), fs.get_span_boundaries(6, 9));
}

#[test]
fn formatspans_normalize_exact_spans() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        size: Some(12.0),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        size: Some(12.0),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    fs.normalize();

    assert_eq!((0, 1), fs.get_span_boundaries(0, 5));
    assert_eq!((1, 2), fs.get_span_boundaries(5, 9));
    assert_eq!(None, fs.resolve_position_as_span(50));
}

#[test]
fn formatspans_normalize_long_spans() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        size: Some(12.0),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        size: Some(12.0),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(2000, &tf2),
            TextSpan::with_length_and_format(5, &tf1),
        ],
    );

    fs.normalize();

    assert_eq!((0, 1), fs.get_span_boundaries(0, 5));
    assert_eq!((1, 2), fs.get_span_boundaries(5, 9));
    assert_eq!(None, fs.resolve_position_as_span(50));
}

#[test]
fn formatspans_normalize_merge_spans() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        size: Some(12.0),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf1),
        ],
    );

    fs.normalize();

    assert_eq!((0, 1), fs.get_span_boundaries(0, 9));
}

#[test]
fn formatspans_normalize_merge_many_spans() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        size: Some(12.0),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(1, &tf1),
            TextSpan::with_length_and_format(1, &tf1),
            TextSpan::with_length_and_format(2, &tf1),
            TextSpan::with_length_and_format(1, &tf1),
            TextSpan::with_length_and_format(1, &tf1),
            TextSpan::with_length_and_format(3, &tf1),
        ],
    );

    fs.normalize();

    assert_eq!((0, 1), fs.get_span_boundaries(0, 9));
}

#[test]
fn formatspans_normalize_long_spans_with_merge() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        size: Some(12.0),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        size: Some(12.0),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(2000, &tf2),
        ],
    );

    fs.normalize();

    assert_eq!((0, 1), fs.get_span_boundaries(0, 9));
    assert_eq!(None, fs.resolve_position_as_span(50));
}

#[test]
fn formatspans_normalize_set_text_format_double_cut() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    let tf3 = TextFormat {
        font: Some(WString::from_utf8("Another difference!")),
        ..Default::default()
    };

    fs.set_text_format(3, 7, &tf3);

    assert_eq!((0, 1), fs.get_span_boundaries(0, 3));
    assert_eq!((1, 2), fs.get_span_boundaries(3, 7));
    assert_eq!((2, 3), fs.get_span_boundaries(7, 9));
}

#[test]
fn formatspans_normalize_set_text_format_single_cut() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    let tf3 = TextFormat {
        font: Some(WString::from_utf8("Another difference!")),
        ..Default::default()
    };

    fs.set_text_format(3, 5, &tf3);

    assert_eq!((0, 1), fs.get_span_boundaries(0, 3));
    assert_eq!((1, 2), fs.get_span_boundaries(3, 5));
    assert_eq!((2, 3), fs.get_span_boundaries(5, 9));
}

#[test]
fn formatspans_normalize_set_text_format_no_cut() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    let tf3 = TextFormat {
        font: Some(WString::from_utf8("Another difference!")),
        ..Default::default()
    };

    fs.set_text_format(0, 5, &tf3);

    assert_eq!((0, 1), fs.get_span_boundaries(0, 5));
    assert_eq!((1, 2), fs.get_span_boundaries(5, 9));
}

#[test]
fn formatspans_set_text_format_empty_range() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    let tf3 = TextFormat {
        font: Some(WString::from_utf8("Another difference!")),
        ..Default::default()
    };

    fs.set_text_format(9, 10, &tf3);
    fs.set_text_format(12, 15, &tf3);
    fs.set_text_format(3, 3, &tf3);
    fs.set_text_format(7, 2, &tf3);

    assert!(fs.span(2).is_none());
    assert_eq!((0, 1), fs.get_span_boundaries(0, 5));
    assert_eq!((1, 2), fs.get_span_boundaries(5, 9));
    assert_eq!(tf1.font, fs.get_text_format(0, 5).font);
    assert_eq!(tf2.font, fs.get_text_format(5, 9).font);
}

#[test]
fn formatspans_set_text_format_clamp_end() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[TextSpan::with_length_and_format(9, &tf1)],
    );

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    fs.set_text_format(6, 20, &tf2);

    assert!(fs.span(2).is_none());
    assert_eq!((0, 1), fs.get_span_boundaries(0, 6));
    assert_eq!((1, 2), fs.get_span_boundaries(6, 9));
    assert_eq!(tf1.font, fs.get_text_format(0, 6).font);
    assert_eq!(tf2.font, fs.get_text_format(6, 9).font);
}

#[test]
fn formatspans_replace_text_inbounds() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    fs.replace_text(3, 6, WStr::from_units(b"123"));

    assert_eq!(WStr::from_units(b"abc123ghi"), fs.text());

    assert_eq!((0, 1), fs.get_span_boundaries(0, 3));
    assert_eq!((1, 2), fs.get_span_boundaries(3, 9));
}

#[test]
fn formatspans_replace_text_edgebounds() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    fs.replace_text(8, 35, WStr::from_units(b"123"));

    assert_eq!(WStr::from_units(b"abcdefgh123"), fs.text());

    assert_eq!((0, 1), fs.get_span_boundaries(0, 5));
    assert_eq!((1, 2), fs.get_span_boundaries(5, 8));
    assert_eq!((2, 3), fs.get_span_boundaries(8, 11));
}

#[test]
fn formatspans_replace_text_oob() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    fs.replace_text(24, 35, WStr::from_units(b"123"));

    assert_eq!(WStr::from_units(b"abcdefghi123"), fs.text());

    assert_eq!((0, 1), fs.get_span_boundaries(0, 5));
    assert_eq!((1, 2), fs.get_span_boundaries(5, 9));
    assert_eq!((2, 3), fs.get_span_boundaries(9, 12));
}

#[test]
fn formatspans_replace_text_degenerate() {
    let tf1 = TextFormat {
        font: Some(WString::from_utf8("same!")),
        ..Default::default()
    };

    let tf2 = TextFormat {
        font: Some(WString::from_utf8("difference!")),
        ..Default::default()
    };

    let mut fs = FormatSpans::from_str_and_spans(
        WStr::from_units(b"abcdefghi"),
        &[
            TextSpan::with_length_and_format(5, &tf1),
            TextSpan::with_length_and_format(4, &tf2),
        ],
    );

    fs.replace_text(52, 35, WStr::from_units(b"123"));

    assert_eq!(WStr::from_units(b"abcdefghi"), fs.text());

    assert_eq!((0, 1), fs.get_span_boundaries(0, 5));
    assert_eq!((1, 2), fs.get_span_boundaries(5, 9));
}

#[test]
fn formatspans_html_img_attributes() {
    use crate::html::text_format::TextSpanImageAlign;

    let fs = FormatSpans::from_html(
        WStr::from_units(
            b"5<img src='ico_gold' align='baseline' width='4' vspace='-10' hspace='3'/>",
        ),
        TextFormat::default(),
        None,
        false,
        false,
        8,
    );
    let image = fs
        .iter_spans()
        .find_map(|(_, _, _, span)| span.image.as_ref())
        .expect("the img tag makes a span with an image");
    assert_eq!(image.src, WString::from_utf8("ico_gold"));
    assert_eq!(image.align, Some(TextSpanImageAlign::Baseline));
    assert_eq!(image.width, Some(4.0));
    assert_eq!(image.height, None);
    assert_eq!(image.vspace, Some(-10.0));
    assert_eq!(image.hspace, Some(3.0));
}

mod gfx_img_layout_tests {
    use super::*;
    use crate::character::{BitmapCharacter, CompressedBitmap};
    use crate::font::{DefaultFont, Font, FontType};
    use crate::html::layout::context::LayoutContext;
    use crate::html::layout::{Layout, LayoutBox, LayoutParams, lower_from_text_spans};
    use crate::tag_utils::{SwfMovie, SwfMovieData};
    use gc_arena::{Gc, Mutation, arena::rootless_mutate};
    use ruffle_render::backend::ViewportDimensions;
    use ruffle_render::backend::null::NullRenderer;
    use swf::{Font2, FontFlag, FontLayout, Glyph, Language, SwfStr};

    struct TestImgLayoutContext<'gc> {
        mc: &'gc Mutation<'gc>,
        font: Font<'gc>,
        bitmaps: Vec<(String, Gc<'gc, BitmapCharacter<'gc>>)>,
    }

    impl<'gc> LayoutContext<'gc> for TestImgLayoutContext<'gc> {
        fn gc(&self) -> &'gc Mutation<'gc> {
            self.mc
        }

        fn get_embedded_font_by_name(
            &self,
            _name: &str,
            _font_type: FontType,
            _is_bold: bool,
            _is_italic: bool,
            _movie: Option<SwfMovie<'gc>>,
        ) -> Option<Font<'gc>> {
            Some(self.font)
        }

        fn default_font(
            &mut self,
            _name: DefaultFont,
            _is_bold: bool,
            _is_italic: bool,
        ) -> Vec<Font<'gc>> {
            vec![self.font]
        }

        fn get_or_sort_device_fonts(
            &mut self,
            _name: &str,
            _is_bold: bool,
            _is_italic: bool,
        ) -> Vec<Font<'gc>> {
            vec![self.font]
        }

        fn get_bitmap_for_image(
            &mut self,
            _movie: SwfMovie<'gc>,
            name: &WStr,
        ) -> Option<Gc<'gc, BitmapCharacter<'gc>>> {
            let key = name.to_utf8_lossy();
            self.bitmaps
                .iter()
                .find(|(n, _)| n == key.as_ref())
                .map(|(_, bmp)| *bmp)
        }
    }

    /// Creates a test font where at `size = 16px` (`320 twips`):
    /// `ascent = 12px (240 twips)`, `descent = 4px (80 twips)`, `advance = 8px (160 twips)` per glyph.
    fn make_test_font<'gc>(mc: &'gc Mutation<'gc>) -> Font<'gc> {
        let mut renderer = NullRenderer::new(ViewportDimensions {
            width: 1,
            height: 1,
            scale_factor: 1.0,
        });
        let glyphs = (b' '..=b'~')
            .map(|c| Glyph {
                shape_records: Vec::new(),
                code: u16::from(c),
                advance: 512,
                bounds: None,
            })
            .collect();
        let tag = Font2 {
            version: 2,
            id: 1,
            name: SwfStr::from_utf8_str("TestFont"),
            language: Language::Latin,
            layout: Some(FontLayout {
                ascent: 768,
                descent: 256,
                leading: 0,
                kerning: Vec::new(),
            }),
            glyphs,
            flags: FontFlag::HAS_LAYOUT,
        };
        Font::from_font2_tag(mc, &mut renderer, tag, swf::UTF_8, FontType::Embedded)
    }

    fn with_layout<F>(
        html: &str,
        images: &[(&str, u32, u32)],
        max_width_px: Option<f64>,
        word_wrap: bool,
        check: F,
    ) where
        F: for<'gc> FnOnce(&Layout<'gc>),
    {
        rootless_mutate(|mc| {
            let font = make_test_font(mc);
            let bitmaps = images
                .iter()
                .map(|&(name, width, height)| {
                    (
                        name.to_string(),
                        Gc::new(
                            mc,
                            BitmapCharacter::new(CompressedBitmap::Host { width, height }),
                        ),
                    )
                })
                .collect();
            let movie = SwfMovie::new(mc, SwfMovieData::empty(8, None));
            let mut ctx = TestImgLayoutContext { mc, font, bitmaps };

            let default_format = TextFormat {
                font: Some(WString::from_utf8("TestFont")),
                size: Some(16.0),
                leading: Some(0.0),
                ..Default::default()
            };
            let fs = FormatSpans::from_html(
                WStr::from_units(html.as_bytes()),
                default_format,
                None,
                true,
                false,
                8,
            );
            let params = LayoutParams {
                movie,
                is_input: false,
                is_word_wrap: word_wrap,
                font_type: FontType::Embedded,
            };
            let layout =
                lower_from_text_spans(&fs, &mut ctx, params, max_width_px.map(Twips::from_pixels));
            check(&layout);
        });
    }

    fn px(v: f64) -> Twips {
        Twips::from_pixels(v)
    }

    fn line_boxes<'a, 'gc>(layout: &'a Layout<'gc>, line_idx: usize) -> Vec<&'a LayoutBox<'gc>> {
        layout.lines()[line_idx].boxes_iter().collect()
    }

    #[test]
    fn gfx_img_vspace_negative_coin_deepens_descent_and_lowers_box() {
        // DAO coin: 16x16 ico_gold with vspace=-10 inline between digits ("5" and "2").
        // GFx: baseLineY = 16 - 1 + (-10) = 5px -> ascent = 5px, descent = 11px.
        // Text font (16px): ascent = 12px, descent = 4px, advance = 8px.
        with_layout(
            "5<img src='ico_gold' align='baseline' vspace='-10'/>2",
            &[("ico_gold", 16, 16)],
            Some(200.0),
            false,
            |layout| {
                assert_eq!(layout.lines().len(), 1);
                let line = &layout.lines()[0];
                assert_eq!(line.ascent(), px(12.0));
                assert_eq!(line.descent(), px(11.0));
                assert_eq!(line.bounds().offset_y(), px(0.0));
                assert_eq!(line.bounds().extent_y(), px(23.0));

                let boxes = line_boxes(layout, 0);
                assert_eq!(boxes.len(), 3);
                // "5": x=[0..8], y=[0..16] (baseline at y=12)
                assert_eq!(boxes[0].bounds().offset_x(), px(0.0));
                assert_eq!(boxes[0].bounds().extent_x(), px(8.0));
                // Coin: x=[8..24], top = baseline - 5 = 7px, bottom = baseline + 11 = 23px
                assert!(boxes[1].is_image());
                assert_eq!(boxes[1].bounds().offset_x(), px(8.0));
                assert_eq!(boxes[1].bounds().width(), px(16.0));
                assert_eq!(boxes[1].bounds().offset_y(), px(7.0));
                assert_eq!(boxes[1].bounds().extent_y(), px(23.0));
                assert_eq!(boxes[1].bounds().height(), px(16.0));
                // "2": starts after GFx's +40 twip (2px) image advance gap: x = 24 + 2 = 26px
                assert_eq!(boxes[2].bounds().offset_x(), px(26.0));
                assert_eq!(boxes[2].bounds().extent_x(), px(34.0));
            },
        );
    }

    #[test]
    fn gfx_img_vspace_positive_tooltip_divider_raises_above_baseline() {
        // DAO tooltip divider: 16x2 bitmap stretched to width=200 (height omitted -> keeps 2px!),
        // vspace=+12 -> baseLineY = 2 - 1 + 12 = 13px, ascent = 13px, descent = -11px (clamped to 0).
        with_layout(
            "<img src='divider' width='200' vspace='12'/><br/>Next",
            &[("divider", 16, 2)],
            Some(300.0),
            false,
            |layout| {
                assert_eq!(layout.lines().len(), 2);

                let line0 = &layout.lines()[0];
                assert_eq!(line0.ascent(), px(13.0));
                assert_eq!(line0.descent(), px(0.0));
                assert_eq!(line0.bounds().offset_y(), px(0.0));
                assert_eq!(line0.bounds().extent_y(), px(13.0));

                let boxes0 = line_boxes(layout, 0);
                assert_eq!(boxes0.len(), 1);
                assert!(boxes0[0].is_image());
                assert_eq!(boxes0[0].bounds().width(), px(200.0));
                assert_eq!(boxes0[0].bounds().height(), px(2.0));
                // Top at 0px, bottom at 2px -> 11px above baseline (13px).
                assert_eq!(boxes0[0].bounds().offset_y(), px(0.0));
                assert_eq!(boxes0[0].bounds().extent_y(), px(2.0));

                // Next line starts right below line 0's 13px height (leaving 11px gap under divider).
                let line1 = &layout.lines()[1];
                assert_eq!(line1.bounds().offset_y(), px(13.0));
                assert_eq!(line1.ascent(), px(12.0));
                assert_eq!(line1.descent(), px(4.0));
            },
        );
    }

    #[test]
    fn gfx_img_vspace_minus_two_rune_icon_inline_with_text() {
        // DAO rune icon: 16x16 with vspace=-2 -> baseLineY = 16 - 1 - 2 = 13px,
        // ascent = 13px, descent = 3px.
        with_layout(
            "<img src='ico_rune' vspace='-2'/>Rune",
            &[("ico_rune", 16, 16)],
            Some(200.0),
            false,
            |layout| {
                assert_eq!(layout.lines().len(), 1);
                let line = &layout.lines()[0];
                assert_eq!(line.ascent(), px(13.0));
                assert_eq!(line.descent(), px(4.0));

                let boxes = line_boxes(layout, 0);
                assert_eq!(boxes.len(), 2);
                assert!(boxes[0].is_image());
                assert_eq!(boxes[0].bounds().offset_x(), px(0.0));
                assert_eq!(boxes[0].bounds().width(), px(16.0));
                // Top = baseline(13) - ascent(13) = 0; bottom = 16px (3px below baseline).
                assert_eq!(boxes[0].bounds().offset_y(), px(0.0));
                assert_eq!(boxes[0].bounds().extent_y(), px(16.0));

                // "Rune": x = 16 + 2 = 18px; top = baseline(13) - text_ascent(12) = 1px.
                assert_eq!(boxes[1].bounds().offset_x(), px(18.0));
                assert_eq!(boxes[1].bounds().offset_y(), px(1.0));
                assert_eq!(boxes[1].bounds().extent_y(), px(17.0));
            },
        );
    }

    #[test]
    fn gfx_img_scaled_height_scales_baseline_and_descent() {
        // 32x32 bitmap scaled to 16x16 with vspace=-10:
        // baseLineY = 32 - 1 - 10 = 21px; sy = 16/32 = 0.5;
        // ascent = 21 * 0.5 = 10.5px (210 twips); descent = 16 - 10.5 = 5.5px (110 twips).
        with_layout(
            "5<img src='ico_gold' width='16' height='16' vspace='-10'/>",
            &[("ico_gold", 32, 32)],
            Some(200.0),
            false,
            |layout| {
                let line = &layout.lines()[0];
                assert_eq!(line.ascent(), px(12.0));
                assert_eq!(line.descent(), px(5.5));

                let boxes = line_boxes(layout, 0);
                assert_eq!(boxes.len(), 2);
                assert!(boxes[1].is_image());
                assert_eq!(boxes[1].bounds().width(), px(16.0));
                assert_eq!(boxes[1].bounds().height(), px(16.0));
                // Top = baseline(12) - ascent(10.5) = 1.5px; bottom = 12 + 5.5 = 17.5px.
                assert_eq!(boxes[1].bounds().offset_y(), px(1.5));
                assert_eq!(boxes[1].bounds().extent_y(), px(17.5));
            },
        );
    }

    #[test]
    fn gfx_img_hspace_does_not_widen_or_shift_box() {
        let mut without_hspace = None;
        with_layout(
            "5<img src='ico_gold' vspace='-10'/>2",
            &[("ico_gold", 16, 16)],
            Some(200.0),
            false,
            |layout| {
                let boxes = line_boxes(layout, 0);
                without_hspace = Some((
                    layout.lines()[0].bounds(),
                    boxes[1].bounds(),
                    boxes[2].bounds(),
                ));
            },
        );

        with_layout(
            "5<img src='ico_gold' hspace='20' vspace='-10'/>2",
            &[("ico_gold", 16, 16)],
            Some(200.0),
            false,
            |layout| {
                let boxes = line_boxes(layout, 0);
                let (line_b, img_b, next_b) = without_hspace.unwrap();
                assert_eq!(layout.lines()[0].bounds(), line_b);
                assert_eq!(boxes[1].bounds(), img_b);
                assert_eq!(boxes[2].bounds(), next_b);
                assert_eq!(boxes[1].bounds().width(), px(16.0));
            },
        );
    }

    #[test]
    fn gfx_img_negative_ascent_clamps_line_ascent_at_zero() {
        // 10x10 bitmap with vspace=-15 -> baseLineY = 10 - 1 - 15 = -6px,
        // ascent = -6px (line max_ascent stays 0), descent = 16px.
        with_layout(
            "<img src='low' vspace='-15'/>",
            &[("low", 10, 10)],
            Some(200.0),
            false,
            |layout| {
                assert_eq!(layout.lines().len(), 1);
                let line = &layout.lines()[0];
                assert_eq!(line.ascent(), px(0.0));
                assert_eq!(line.descent(), px(16.0));
                assert_eq!(line.bounds().offset_y(), px(0.0));
                assert_eq!(line.bounds().extent_y(), px(16.0));
                assert_eq!(layout.text_size().height(), px(16.0));

                let boxes = line_boxes(layout, 0);
                assert_eq!(boxes[0].bounds().offset_y(), px(6.0));
                assert_eq!(boxes[0].bounds().extent_y(), px(16.0));
            },
        );
    }

    #[test]
    fn gfx_img_word_wrap_uses_screen_width_not_advance() {
        // "5" is 8px wide, ico_gold is 16px wide -> total screen width = 24px (advance = 26px).
        with_layout(
            "5<img src='ico_gold'/>",
            &[("ico_gold", 16, 16)],
            Some(24.0),
            true,
            |layout| {
                assert_eq!(layout.lines().len(), 1);
            },
        );
        with_layout(
            "5<img src='ico_gold'/>",
            &[("ico_gold", 16, 16)],
            Some(23.0),
            true,
            |layout| {
                assert_eq!(layout.lines().len(), 2);
                assert!(line_boxes(layout, 1)[0].is_image());
            },
        );
    }
}
