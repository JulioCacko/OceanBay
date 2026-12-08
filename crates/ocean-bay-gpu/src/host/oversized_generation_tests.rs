use super::{downscaled, oversized_generation_warning};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn an_output_larger_than_its_window_names_the_downscale() {
    // #2445: 4K frames in a 1440p window (a 1440p monitor's whole
    // screen, or a 1440p window on a 4K monitor): two thirds each way,
    // 56% more pixels made than shown.
    let (kw, kh, surplus) = downscaled((3840, 2160), (2560, 1440)).unwrap();
    assert!(close(kw, 2.0 / 3.0) && close(kh, 2.0 / 3.0) && close(surplus, 5.0 / 9.0));
    let said = oversized_generation_warning((3840, 2160), (2560, 1440)).unwrap();
    assert!(
        said.starts_with(
            "frame generation is making 3840x2160 frames shown in a 2560x1440 window, which scales them down (to 67% of their width and 67% of their height): 56% of each generated frame's pixels"
        ),
        "{said}"
    );
    assert!(said.contains("OCEAN_BAY_RESOLUTION=2560x1440"), "{said}");
    // 4K in a 1080p window: three quarters.
    assert!(close(
        downscaled((3840, 2160), (1920, 1080)).unwrap().2,
        0.75
    ));
}

#[test]
fn a_stretched_window_scales_down_only_one_axis() {
    // 4K stretched across a 5120x1440 ultrawide client: scaled up across
    // (all its columns' samples shown), two thirds down.
    let (kw, kh, surplus) = downscaled((3840, 2160), (5120, 1440)).unwrap();
    assert!(close(kw, 1.0) && close(kh, 2.0 / 3.0) && close(surplus, 1.0 / 3.0));
    let said = oversized_generation_warning((3840, 2160), (5120, 1440)).unwrap();
    assert!(
        said.contains("(to 100% of their width and 67% of their height): 33%"),
        "{said}"
    );
    // A 5120x1440 output in a 3440x1440 window: across only.
    let (kw, kh, _) = downscaled((5120, 1440), (3440, 1440)).unwrap();
    assert!(close(kw, 3440.0 / 5120.0) && close(kh, 1.0));
}

#[test]
fn an_output_that_fits_its_window_or_an_unknown_size_says_nothing() {
    assert_eq!(downscaled((2560, 1440), (2560, 1440)), None);
    // A 1440p output in a 4K window is scaled up: nothing to say.
    assert_eq!(downscaled((2560, 1440), (3840, 2160)), None);
    assert_eq!(downscaled((3840, 2160), (0, 0)), None);
    assert_eq!(
        oversized_generation_warning((1920, 1080), (2560, 1440)),
        None
    );
}
