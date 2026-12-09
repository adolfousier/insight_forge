// tests/pdf_page_figures_tests.rs
//
// Real-code tests for where `pdf_page_graphics` places an image on the
// rendered page, and for `pdf_page_figures` deciding which placed images are
// read on their own. Every rule here was confirmed to go RED when the rule it
// guards is removed.
//
// `render_figure` is not tested here: it shells out to `pdftoppm`, which this
// runner does not carry. Everything it is handed is computed by the pure
// functions below.
//
// This crate is a binary with no library target, so a test outside `server/`
// cannot `use` its modules. The `#[path]` line below compiles `server/services/`
// into this test crate a second time instead, the same trick
// `tests/pdf_text_sandbox_tests.rs` uses. That brings the inline test modules
// of those files along, so a plain `cargo test` runs them twice.
// `cargo test pdf_page_figures` matches only the module named below, which
// holds this file's own tests.

// The binary's `main` is not part of this crate, so nothing else is unused
// here and rustc says so on every compile. Silenced for this copy only.
#[allow(dead_code)]
#[path = "../server/services/mod.rs"]
mod services;

mod pdf_page_figures {
    use super::services::pdf::pdf_page_figures::{
        FIGURE_MIN_DETAIL_GAIN, FigureCrop, figure_crop, figures_to_read, page_figures_to_read,
    };
    use super::services::pdf::pdf_page_graphics::{PageLayout, PlacedImage, measure_page};
    use super::services::pdf::pdf_page_figures::PROVIDER_LONG_EDGE_CEILING_PX;
    use image::{DynamicImage, RgbImage};
    use lopdf::{Dictionary, Document, Object, Stream, dictionary};

    /// An image XObject of `w` x `h` samples at 0.4 bytes per pixel.
    fn image(w: i64, h: i64) -> Stream {
        Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => w,
                "Height" => h,
            },
            vec![0u8; (w * h) as usize * 2 / 5],
        )
    }

    fn boxed(values: [i64; 4]) -> Object {
        Object::Array(values.iter().map(|v| Object::Integer(*v)).collect())
    }

    /// Lay out one page. `page_attrs` go on the page, `tree_attrs` on its
    /// parent `Pages` node, so inheritance can be exercised. A MediaBox of
    /// 600x800 is set on the parent unless the page overrides it.
    fn layout_of(
        content: &[u8],
        xobjects: Vec<(&str, Stream)>,
        page_attrs: Dictionary,
        tree_attrs: Dictionary,
    ) -> PageLayout {
        let mut doc = Document::with_version("1.5");
        let mut xobject_dict = dictionary! {};
        for (name, stream) in xobjects {
            let id = doc.add_object(stream);
            xobject_dict.set(name.as_bytes().to_vec(), Object::Reference(id));
        }
        let resources_id = doc.add_object(dictionary! { "XObject" => xobject_dict });
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.to_vec()));

        let pages_id = doc.new_object_id();
        let mut page = dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content_id,
            "Resources" => resources_id,
        };
        for (key, value) in page_attrs.into_iter() {
            page.set(key, value);
        }
        let page_id = doc.add_object(page);
        let mut tree = dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
            "MediaBox" => boxed([0, 0, 600, 800]),
        };
        for (key, value) in tree_attrs.into_iter() {
            tree.set(key, value);
        }
        doc.objects.insert(pages_id, Object::Dictionary(tree));
        let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
        doc.trailer.set("Root", catalog_id);

        measure_page(&doc, page_id).1
    }

    /// A 200x100 pt image drawn with its lower-left corner at (10, 20).
    const DRAW: &[u8] = b"q 200 0 0 100 10 20 cm /Im Do Q";

    fn one_image(page_attrs: Dictionary, tree_attrs: Dictionary) -> PageLayout {
        layout_of(DRAW, vec![("Im", image(400, 200))], page_attrs, tree_attrs)
    }

    fn assert_rect(layout: &PageLayout, expected: (f64, f64, f64, f64)) {
        assert_eq!(layout.images.len(), 1, "{layout:?}");
        let placed = layout.images[0];
        let actual = (placed.x, placed.y, placed.width, placed.height);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        assert!(
            near(actual.0, expected.0)
                && near(actual.1, expected.1)
                && near(actual.2, expected.2)
                && near(actual.3, expected.3),
            "placed at {actual:?}, expected {expected:?}"
        );
    }

    // -------------------------------------------------------------------
    // Placement on the rendered page
    // -------------------------------------------------------------------

    #[test]
    fn an_image_is_placed_top_down_with_its_samples() {
        let layout = one_image(dictionary! {}, dictionary! {});
        assert_eq!((layout.width, layout.height), (600.0, 800.0));
        // y flipped: the draw's top edge is at 120 pt from the bottom of 800.
        assert_rect(&layout, (10.0, 680.0, 200.0, 100.0));
        assert_eq!(
            (layout.images[0].pixel_width, layout.images[0].pixel_height),
            (400, 200)
        );
        assert!((layout.images[0].bpp - 0.4).abs() < 1e-9);
    }

    #[test]
    fn the_crop_box_is_the_page_the_renderer_draws() {
        let layout = one_image(
            dictionary! { "CropBox" => boxed([5, 10, 505, 710]) },
            dictionary! {},
        );
        assert_eq!((layout.width, layout.height), (500.0, 700.0));
        // x 10 - 5; top edge 120 - 10 = 110 from the bottom of 700.
        assert_rect(&layout, (5.0, 590.0, 200.0, 100.0));
    }

    #[test]
    fn a_draw_is_clipped_to_the_page_box() {
        let layout = one_image(
            dictionary! { "CropBox" => boxed([100, 0, 600, 800]) },
            dictionary! {},
        );
        // Only x 100..210 of the draw is on the page.
        assert_rect(&layout, (0.0, 680.0, 110.0, 100.0));
    }

    #[test]
    fn a_quarter_turn_swaps_the_page_and_turns_the_box_clockwise() {
        let layout = one_image(dictionary! { "Rotate" => 90 }, dictionary! {});
        assert_eq!((layout.width, layout.height), (800.0, 600.0));
        assert_rect(&layout, (20.0, 10.0, 100.0, 200.0));
    }

    #[test]
    fn a_half_turn_mirrors_both_axes() {
        let layout = one_image(dictionary! { "Rotate" => 180 }, dictionary! {});
        assert_eq!((layout.width, layout.height), (600.0, 800.0));
        assert_rect(&layout, (390.0, 20.0, 200.0, 100.0));
    }

    #[test]
    fn a_three_quarter_turn_turns_the_box_counter_clockwise() {
        let layout = one_image(dictionary! { "Rotate" => 270 }, dictionary! {});
        assert_eq!((layout.width, layout.height), (800.0, 600.0));
        assert_rect(&layout, (680.0, 390.0, 100.0, 200.0));
    }

    #[test]
    fn rotation_and_boxes_are_inherited_from_the_page_tree() {
        let layout = one_image(
            dictionary! {},
            dictionary! { "Rotate" => -270, "CropBox" => boxed([0, 0, 600, 800]) },
        );
        // -270 is the same turn as 90.
        assert_eq!((layout.width, layout.height), (800.0, 600.0));
        assert_rect(&layout, (20.0, 10.0, 100.0, 200.0));
    }

    #[test]
    fn a_turned_draw_is_placed_by_all_four_corners() {
        // A 45-degree turn: the unit square's far corner (1, 1) lands at
        // (200, 200), the top of the box, and no other corner reaches it.
        let layout = layout_of(
            b"q 100 100 -100 100 200 0 cm /Im Do Q",
            vec![("Im", image(400, 200))],
            dictionary! {},
            dictionary! {},
        );
        assert_rect(&layout, (100.0, 600.0, 200.0, 200.0));
    }

    #[test]
    fn an_image_inside_a_form_is_placed_through_the_form_matrix() {
        // No resources of its own: the form resolves `/Im` through the page's.
        let form = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Form",
                "Matrix" => vec![
                    1.into(), 0.into(), 0.into(), 1.into(), 50.into(), 0.into(),
                ],
            },
            DRAW.to_vec(),
        );
        let layout = layout_of(
            b"/Fm Do",
            vec![("Fm", form), ("Im", image(400, 200))],
            dictionary! {},
            dictionary! {},
        );
        assert_rect(&layout, (60.0, 680.0, 200.0, 100.0));
    }

    #[test]
    fn images_that_cannot_be_rerendered_are_not_listed() {
        let off_page = b"q 100 0 0 100 700 20 cm /Im Do Q";
        let layout = layout_of(
            off_page,
            vec![("Im", image(400, 200))],
            dictionary! {},
            dictionary! {},
        );
        assert!(layout.images.is_empty(), "off-page draw listed: {layout:?}");

        let sampleless = Stream::new(
            dictionary! { "Type" => "XObject", "Subtype" => "Image" },
            vec![0u8; 64],
        );
        let layout = layout_of(
            DRAW,
            vec![("Im", sampleless)],
            dictionary! {},
            dictionary! {},
        );
        assert!(
            layout.images.is_empty(),
            "sample-less image listed: {layout:?}"
        );
    }

    // -------------------------------------------------------------------
    // Which images are read on their own, and from what crop
    // -------------------------------------------------------------------

    /// `Smoke-Ventilation-System-Shaft-Analysis.pdf` p9 as the child measured
    /// it: a landscape A4 page and its 220 ppi Appendix A floor plan.
    fn smoke_vent_p9() -> PageLayout {
        PageLayout {
            width: 842.0,
            height: 595.0,
            images: vec![
                // The letterhead logo on every page: dense, 332 ppi, tiny.
                PlacedImage {
                    x: 712.0,
                    y: 25.9,
                    width: 85.6,
                    height: 45.0,
                    pixel_width: 395,
                    pixel_height: 208,
                    bpp: 0.108,
                },
                PlacedImage {
                    x: 35.5,
                    y: 106.9,
                    width: 760.5,
                    height: 425.1,
                    pixel_width: 2325,
                    pixel_height: 1300,
                    bpp: 0.067,
                },
            ],
        }
    }

    #[test]
    fn an_embedded_floor_plan_is_read_at_the_provider_ceiling() {
        let layout = smoke_vent_p9();
        // The page is rendered at 72 DPI: 842 px on its long edge.
        let crop =
            figure_crop(&layout.images[1], &layout, 842).expect("floor plan not selected");
        assert_eq!(crop.dpi, 142);
        let long = crop.width.max(crop.height);
        assert!(
            long <= PROVIDER_LONG_EDGE_CEILING_PX && long >= PROVIDER_LONG_EDGE_CEILING_PX - 5,
            "crop long edge {long} should sit just under the ceiling"
        );
        assert_eq!((crop.x, crop.y), (70, 210));
    }

    #[test]
    fn letterhead_is_left_to_the_page_render() {
        let layout = smoke_vent_p9();
        assert_eq!(figure_crop(&layout.images[0], &layout, 842), None);
        assert_eq!(figures_to_read(&layout, 842).len(), 1);
    }

    #[test]
    fn sparse_samples_are_not_a_figure() {
        let layout = smoke_vent_p9();
        let mut template = layout.images[1];
        template.bpp = 0.01;
        assert_eq!(figure_crop(&template, &layout, 842), None);
    }

    #[test]
    fn a_figure_the_page_already_shows_at_native_detail_costs_nothing() {
        // Smoke-Vent p5: a 193x347 sample section drawn over 197x354 pt. The
        // 72 DPI render already shows more pixels than the image holds.
        let layout = PageLayout {
            width: 595.0,
            height: 842.0,
            images: vec![PlacedImage {
                x: 70.9,
                y: 313.0,
                width: 196.7,
                height: 353.7,
                pixel_width: 193,
                pixel_height: 347,
                bpp: 0.53,
            }],
        };
        assert!(figures_to_read(&layout, 842).is_empty());
    }

    /// A 300x300 pt figure on an A4 page rendered at 72 DPI is shown at 300
    /// px.
    fn square_figure(native: u32) -> (PlacedImage, PageLayout) {
        let placed = PlacedImage {
            x: 100.0,
            y: 100.0,
            width: 300.0,
            height: 300.0,
            pixel_width: native,
            pixel_height: native,
            bpp: 0.3,
        };
        let layout = PageLayout {
            width: 595.0,
            height: 842.0,
            images: vec![placed],
        };
        (placed, layout)
    }

    #[test]
    fn the_detail_gain_is_a_floor() {
        let at_floor = (300.0 * FIGURE_MIN_DETAIL_GAIN) as u32;
        let (placed, layout) = square_figure(at_floor);
        assert!(figure_crop(&placed, &layout, 842).is_some());
        let (placed, layout) = square_figure(at_floor - 1);
        assert_eq!(figure_crop(&placed, &layout, 842), None);
    }

    #[test]
    fn a_figure_under_the_ceiling_is_rendered_at_its_own_resolution() {
        // 900 samples over 300 pt is 216 ppi.
        let (placed, layout) = square_figure(900);
        assert_eq!(
            figure_crop(&placed, &layout, 842),
            Some(FigureCrop {
                dpi: 216,
                x: 300,
                y: 300,
                width: 900,
                height: 900,
            })
        );
    }

    #[test]
    fn the_gain_is_measured_against_the_page_image_actually_sent() {
        // The same 900-sample figure on a page the renderer had to shrink to
        // 421 px shows at 150 px, so it gains more, but on a page rendered at
        // 1800 px it already shows at 641 px and gains too little.
        let (placed, layout) = square_figure(900);
        assert!(figure_crop(&placed, &layout, 421).is_some());
        assert_eq!(figure_crop(&placed, &layout, 1800), None);
    }

    #[test]
    fn a_figure_below_the_area_floor_is_skipped_however_dense() {
        // 100x100 pt on A4 is 2% of the page.
        let layout = PageLayout {
            width: 595.0,
            height: 842.0,
            images: vec![PlacedImage {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
                pixel_width: 1000,
                pixel_height: 1000,
                bpp: 0.5,
            }],
        };
        assert!(figures_to_read(&layout, 842).is_empty());
    }

    // -------------------------------------------------------------------
    // Asked of the page image the pipeline sends, and labelled for the model
    // -------------------------------------------------------------------

    /// A blank page image of `width` x `height`, encoded the way the pipeline
    /// holds a rendered page.
    fn page_image(width: u32, height: u32) -> String {
        use base64::Engine as _;
        let mut png = Vec::new();
        DynamicImage::ImageRgb8(RgbImage::new(width, height))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        )
    }

    #[test]
    fn the_page_image_actually_sent_sets_the_gain() {
        // p9 as rendered today, 842x595: the plan is re-read. The same page
        // had the renderer sent it at 1600 px, the plan would already show at
        // 1445 px and gain too little.
        let layout = smoke_vent_p9();
        assert_eq!(
            page_figures_to_read(&page_image(842, 595), &layout).len(),
            1
        );
        assert!(page_figures_to_read(&page_image(1600, 1130), &layout).is_empty());
    }

    #[test]
    fn an_unreadable_page_image_leaves_figures_to_the_page_render() {
        let layout = smoke_vent_p9();
        assert!(
            page_figures_to_read("data:image/png;base64,@@@", &layout).is_empty()
        );
    }
}
