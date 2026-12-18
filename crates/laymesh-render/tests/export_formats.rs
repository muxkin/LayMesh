#![cfg(feature = "native")]
use laymesh_core::{
    engine::compile_source,
    model::{Host, Scene},
};
use laymesh_render::{ExportOptions, render_export};
use std::io::Cursor;

fn scene() -> Scene {
    compile_source("page=canvas(size=(25.4mm,12.7mm),background=\"none\")\npage.add(rect(size=(10mm,10mm),fill=\"#ff000080\",border_width=0),offset=(1mm,1mm))", "/export.lay",Host::default()).unwrap()
}
fn options() -> ExportOptions {
    ExportOptions {
        dpi: Some(144.),
        ..Default::default()
    }
}
fn decoded(bytes: &[u8], format: image::ImageFormat) -> image::RgbaImage {
    image::load_from_memory_with_format(bytes, format)
        .unwrap()
        .to_rgba8()
}

#[test]
fn raster_formats_round_trip_dimensions_and_alpha() {
    let scene = scene();
    let reference = decoded(
        &render_export(&scene, "png", &options()).unwrap(),
        image::ImageFormat::Png,
    );
    assert_eq!(reference.dimensions(), (144, 72));
    assert_eq!(reference.get_pixel(25, 25).0, [255, 0, 0, 128]);
    assert_eq!(reference.get_pixel(140, 70).0, [0, 0, 0, 0]);
    for (extension, format) in [
        ("tif", image::ImageFormat::Tiff),
        ("webp", image::ImageFormat::WebP),
        ("bmp", image::ImageFormat::Bmp),
        ("ico", image::ImageFormat::Ico),
        ("tga", image::ImageFormat::Tga),
        ("pam", image::ImageFormat::Pnm),
        ("pnm", image::ImageFormat::Pnm),
    ] {
        let bytes = render_export(&scene, extension, &options()).unwrap();
        let actual = decoded(&bytes, format);
        assert_eq!(actual, reference, "{extension} must retain straight RGBA");
    }
    for extension in ["pbm", "pgm", "ppm"] {
        let bytes = render_export(&scene, extension, &options()).unwrap();
        let actual = decoded(&bytes, image::ImageFormat::Pnm);
        assert_eq!(actual.dimensions(), (144, 72), "{extension}");
        assert_eq!(actual.get_pixel(140, 70).0, [255, 255, 255, 255]);
    }
    let gif = decoded(
        &render_export(&scene, "gif", &options()).unwrap(),
        image::ImageFormat::Gif,
    );
    assert_eq!(gif.get_pixel(140, 70).0[3], 0);
    assert_eq!(gif.get_pixel(25, 25).0, [255, 127, 127, 255]);
}

#[test]
fn physical_dpi_metadata_and_lossless_compression() {
    let scene = scene();
    for (name, tag) in [("none", 1), ("lzw", 5), ("deflate", 8), ("packbits", 32773)] {
        let opts = ExportOptions {
            compression: Some(name.into()),
            ..options()
        };
        let bytes = render_export(&scene, "tiff", &opts).unwrap();
        let mut decoder = tiff::decoder::Decoder::new(Cursor::new(&bytes)).unwrap();
        assert_eq!(
            decoder
                .get_tag_unsigned::<u16>(tiff::tags::Tag::Compression)
                .unwrap(),
            tag
        );
        assert_eq!(
            decoder
                .get_tag_unsigned::<u16>(tiff::tags::Tag::ResolutionUnit)
                .unwrap(),
            2
        );
        assert_eq!(
            decoder
                .get_tag(tiff::tags::Tag::XResolution)
                .unwrap()
                .into_u32_vec()
                .unwrap(),
            vec![1440000, 10000]
        );
        assert_eq!(
            decoder
                .get_tag_u16_vec(tiff::tags::Tag::ExtraSamples)
                .unwrap(),
            vec![2]
        );
        assert_eq!(
            decoded(&bytes, image::ImageFormat::Tiff)
                .get_pixel(25, 25)
                .0,
            [255, 0, 0, 128]
        );
    }
    for name in ["fast", "default", "best"] {
        let bytes = render_export(
            &scene,
            "png",
            &ExportOptions {
                compression: Some(name.into()),
                ..options()
            },
        )
        .unwrap();
        let reader = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
        assert_eq!(reader.info().pixel_dims.unwrap().xppu, 5669);
        assert_eq!(
            decoded(&bytes, image::ImageFormat::Png).dimensions(),
            (144, 72)
        );
    }
    let bytes = render_export(&scene, "bmp", &options()).unwrap();
    assert_eq!(i32::from_le_bytes(bytes[38..42].try_into().unwrap()), 5669);
    let bytes = render_export(&scene, "jpg", &options()).unwrap();
    assert_eq!(&bytes[6..11], b"JFIF\0");
    assert_eq!(bytes[13], 1);
    assert_eq!(u16::from_be_bytes(bytes[14..16].try_into().unwrap()), 144);
}

#[test]
fn jpeg_quality_and_matte_and_webp_encoder_controls_are_effective() {
    let mut noise = image::RgbaImage::new(144, 72);
    for (x, y, p) in noise.enumerate_pixels_mut() {
        *p = image::Rgba([
            ((x * 53 + y * 17) % 256) as u8,
            ((x * 29 + y * 73) % 256) as u8,
            ((x * 91 + y * 37) % 256) as u8,
            128,
        ]);
    }
    let mut bytes = Cursor::new(Vec::new());
    noise.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    let mut host = Host::default();
    host.files.insert("/noise.png".into(), bytes.into_inner());
    let busy=compile_source("page=canvas(size=(25.4mm,12.7mm),background=\"none\")\npage.add(image(src=\"/noise.png\"),size=(25.4mm,12.7mm))", "/quality.lay",host).unwrap();
    let jpeg_low = render_export(
        &busy,
        "jpeg",
        &ExportOptions {
            quality: Some(10.),
            ..options()
        },
    )
    .unwrap();
    let jpeg_high = render_export(
        &busy,
        "jpeg",
        &ExportOptions {
            quality: Some(95.),
            ..options()
        },
    )
    .unwrap();
    assert!(jpeg_high.len() > jpeg_low.len() * 2);
    let matte = render_export(
        &scene(),
        "jpg",
        &ExportOptions {
            background: Some("#0000ff".into()),
            quality: Some(100.),
            ..options()
        },
    )
    .unwrap();
    let actual = decoded(&matte, image::ImageFormat::Jpeg);
    assert!(actual.get_pixel(140, 70).0[2] > 250);
    assert!(actual.get_pixel(25, 25).0[0].abs_diff(128) < 4);
    assert!(actual.get_pixel(25, 25).0[2].abs_diff(127) < 4);
    let low = render_export(
        &busy,
        "webp",
        &ExportOptions {
            webp_lossless: Some(false),
            quality: Some(10.),
            webp_method: Some(0),
            webp_alpha_quality: Some(60),
            ..options()
        },
    )
    .unwrap();
    let high = render_export(
        &busy,
        "webp",
        &ExportOptions {
            webp_lossless: Some(false),
            quality: Some(95.),
            webp_method: Some(6),
            ..options()
        },
    )
    .unwrap();
    assert!(high.len() > low.len());
    assert!(high.windows(4).any(|chunk| chunk == b"VP8 "));
    assert_eq!(
        decoded(&high, image::ImageFormat::WebP).get_pixel(25, 25).0[3],
        128
    );
    let near = render_export(
        &busy,
        "webp",
        &ExportOptions {
            webp_near_lossless: Some(60),
            webp_method: Some(6),
            ..options()
        },
    )
    .unwrap();
    assert!(near.windows(4).any(|chunk| chunk == b"VP8L"));
    assert_eq!(
        decoded(&near, image::ImageFormat::WebP).dimensions(),
        (144, 72)
    );
}

#[test]
fn invalid_options_and_codec_dimensions_fail_before_encoding() {
    assert!(render_export(&scene(), "svg", &options()).is_ok());
    let invalid = [
        (
            "png",
            ExportOptions {
                quality: Some(90.),
                ..options()
            },
        ),
        (
            "jpg",
            ExportOptions {
                quality: Some(0.),
                ..options()
            },
        ),
        (
            "tif",
            ExportOptions {
                compression: Some("jpeg".into()),
                ..options()
            },
        ),
        (
            "png",
            ExportOptions {
                webp_method: Some(4),
                ..options()
            },
        ),
        (
            "webp",
            ExportOptions {
                webp_method: Some(7),
                ..options()
            },
        ),
        (
            "webp",
            ExportOptions {
                webp_lossless: Some(false),
                webp_near_lossless: Some(50),
                ..options()
            },
        ),
        (
            "jpg",
            ExportOptions {
                background: Some("#ffffffff".into()),
                ..options()
            },
        ),
    ];
    for (extension, opts) in invalid {
        assert!(
            render_export(&scene(), extension, &opts).is_err(),
            "{extension}: {opts:?}"
        );
    }
    assert!(
        render_export(
            &scene(),
            "ico",
            &ExportOptions {
                dpi: Some(300.),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        render_export(
            &scene(),
            "webp",
            &ExportOptions {
                dpi: Some(25400.),
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        render_export(
            &scene(),
            "png",
            &ExportOptions {
                dpi: Some(f64::NAN),
                ..Default::default()
            }
        )
        .is_err()
    );
}

#[test]
fn pixel_safety_budget_defaults_to_1b_and_supports_custom_or_unlimited_max_pixels() {
    assert_eq!(laymesh_render::DEFAULT_MAX_PIXELS, 1_000_000_000);

    // 16:9 PPT slide (320 x 180 mm) @ default 1200 DPI = 15,118 x 8,504 = 128,563,472 px (> 100M)
    let (ppt_w, ppt_h) = laymesh_render::raster_dimensions(320.0, 180.0, 1200.0, "png").unwrap();
    assert!((ppt_w as u64) * (ppt_h as u64) > 100_000_000);

    // 635 x 635 mm (25 x 25 in) @ 1200 DPI = 30,000 x 30,000 = 900,000,000 px (9 亿像素 <= 10 亿)
    let (big_w, big_h) = laymesh_render::raster_dimensions(635.0, 635.0, 1200.0, "png").unwrap();
    assert_eq!((big_w, big_h), (30_000, 30_000));

    // 846.67 x 635 mm @ 1200 DPI = 40,000 x 30,000 = 1,200,000,000 px (12 亿像素 > 10 亿默认上限)
    let err = laymesh_render::raster_dimensions(846.67, 635.0, 1200.0, "png").unwrap_err();
    assert!(err.message.contains("1000000000"), "{err:?}");

    // Raising max_pixels to 20 亿 (Some(2_000_000_000)) or unlimited (Some(0)) allows 12 亿像素:
    let (u_w, u_h) = laymesh_render::raster_dimensions_with_limit(
        846.67,
        635.0,
        1200.0,
        "png",
        Some(2_000_000_000),
    )
    .unwrap();
    assert_eq!((u_w, u_h), (40_000, 30_000));
    let (inf_w, inf_h) =
        laymesh_render::raster_dimensions_with_limit(1270.0, 1270.0, 1200.0, "png", Some(0))
            .unwrap();
    assert_eq!((inf_w, inf_h), (60_000, 60_000)); // 36 亿像素 allowed when max_pixels = 0 (unlimited)!

    // BMP physical 32-bit 4 GiB header limit still catches >1.07B px BMP even in unlimited mode:
    let bmp_err =
        laymesh_render::raster_dimensions_with_limit(846.67, 635.0, 1200.0, "bmp", Some(0))
            .unwrap_err();
    assert!(bmp_err.message.contains("4 GiB"), "{bmp_err:?}");

    // Config & ExportOptions custom max_pixels enforcement:
    let resolved = laymesh_render::config::export_options(
        &serde_json::json!({"export": {"max_pixels": 5_000}}),
        "png",
        &ExportOptions::default(),
    )
    .unwrap();
    assert_eq!(resolved.max_pixels, Some(5_000));
    // scene() at 144 DPI is 144 x 72 = 10,368 px > 5,000 custom cap:
    let custom_err = render_export(
        &scene(),
        "png",
        &ExportOptions {
            dpi: Some(144.0),
            max_pixels: Some(5_000),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert!(custom_err.message.contains("5000"), "{custom_err:?}");

    // End-to-end >100M pixel (254 x 127 mm = 10 x 5 in @ 1440 DPI -> 14,400 x 7,200 = 103,680,000 px) tiled 8192x8192 rasterization:
    let big_scene = compile_source(
        "p = canvas(size=(254mm, 127mm), background=\"#112233\")\np.add(rect(size=(50mm, 50mm), fill=\"#ff0000\", border_width=0), offset=(190mm, 38mm))",
        "/big.lay",
        Host::default(),
    )
    .unwrap();
    let frame = laymesh_render::render_rgba(&laymesh_render::to_display_list(&big_scene).unwrap(), 1440.0).unwrap();
    assert_eq!((frame.width, frame.height), (14_400, 7_200));
    assert_eq!(frame.rgba.len(), 14_400 * 7_200 * 4);
    // Tile 0 (x = 100, y = 100) has background #112233:
    let bg_idx = (100 * 14_400 + 100) * 4;
    assert_eq!(&frame.rgba[bg_idx..bg_idx + 4], &[0x11, 0x22, 0x33, 0xff]);
    // Tile 1 across x >= 8192 seam (x = 12_000 -> ~211.7mm inside [190mm, 240mm], y = 3_600 -> 63.5mm inside [38mm, 88mm]) has red rect #ff0000:
    let fg_idx = (3_600 * 14_400 + 12_000) * 4;
    assert_eq!(&frame.rgba[fg_idx..fg_idx + 4], &[0xff, 0x00, 0x00, 0xff]);
}
