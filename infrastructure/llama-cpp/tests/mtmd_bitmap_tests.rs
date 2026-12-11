#![cfg(feature = "mtmd")]

use infrastructure_llama_cpp::mtmd::MtmdBitmap;

#[test]
fn cloned_bitmap_retains_the_image_when_the_original_drops() {
    let original = MtmdBitmap::from_image_data(1, 1, &[1, 2, 3]).unwrap();
    let clone = original.clone();
    assert_eq!(original.bitmap, clone.bitmap);
    drop(original);
    assert_eq!(clone.nx(), 1);
    assert_eq!(clone.ny(), 1);
}
