use crate::{Bitmap, check, load_reference, read_stream};
use hayro_jbig2::{DecodeSettings, File, PageBitmap};

fn rows_from_bitmap(bitmap: &PageBitmap) -> Bitmap {
    let width = bitmap.width() as usize;
    bitmap
        .rows()
        .map(|row| {
            (0..width)
                .map(|x| row[x / 32] & (0x8000_0000 >> (x % 32)) != 0)
                .collect()
        })
        .collect()
}

#[test]
fn striped() {
    check("page_striped", "truchet");
}

#[test]
fn striped_unknown_height() {
    check("page_striped_unknown_height", "truchet");
}

#[test]
fn striped_last_stripe_implicit() {
    check("page_striped_last_stripe_implicit", "truchet");
}

#[test]
fn striped_single_stripe() {
    check("page_striped_single_stripe", "truchet");
}

#[test]
fn striped_no_end_of_stripe() {
    check("page_striped_no_end_of_stripe", "truchet");
}

#[test]
fn progressive_step_by_step() {
    let data = read_stream("page_striped");
    let reference = load_reference("truchet");
    let file = File::new(
        &data,
        &DecodeSettings {
            strict: true,
            ..Default::default()
        },
    )
    .unwrap();
    let page = file.page(0).unwrap();

    let mut progressive = page.decode_progressive().unwrap();
    assert!(progressive.total_segments() > 2);
    assert_eq!(progressive.processed_segments(), 0);
    assert!(!progressive.is_done());

    let mut steps = 0;
    while progressive.step().unwrap() {
        steps += 1;
        assert!(progressive.processed_segments() <= progressive.total_segments());
        assert_eq!(progressive.bitmap().width() as usize, reference[0].len());
    }
    assert!(steps >= 2);
    assert!(progressive.is_done());
    // Subsequent step calls are idempotent once finished.
    assert!(!progressive.step().unwrap());

    let rows = rows_from_bitmap(&progressive.finish());
    assert_eq!(rows, reference);
}
