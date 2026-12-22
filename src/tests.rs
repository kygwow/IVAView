use super::*;
use data::Pixels;
#[test]
fn transparency_preview_matches_alpha_and_preserves_margins() {
    use prefs::Background::*;
    for data in [
        Pixels::Color(vec![0, 255, 0, 0, 255, 0, 0, 128, 0, 0, 255, 255]),
        Pixels::Wide(vec![0, 65535, 0, 0, 65535, 0, 0, 32896, 0, 0, 65535, 65535]),
        Pixels::Linear(vec![
            0.,
            1.,
            0.,
            0.,
            1.,
            0.,
            0.,
            128. / 255.,
            0.,
            0.,
            1.,
            1.,
        ]),
    ] {
        let frame = Frame::new(3, 1, data).unwrap();
        let view = View {
            range: frame.bounds,
            ..Default::default()
        };
        let mut pixels = vec![0; 72 * 26];
        for (bg, transparent, half) in [
            (Checkerboard, 0xe8e8e8, 0xf47474),
            (Black, 0, 0x800000),
            (White, 0xffffff, 0xff7f7f),
        ] {
            view::preview(&mut pixels, 72, 26, &frame, &view, bg);
            assert_eq!(pixels[0], 0x0c0f15);
            assert_eq!(pixels[72], transparent);
            assert_eq!(pixels[72 + 24], half);
            assert_eq!(pixels[72 + 48], 0xff);
            if bg == Checkerboard {
                assert_eq!(pixels[72 + 12], 0xbcbcbc);
            }
        }
    }
}
#[test]
fn transparency_preferences_upgrade_and_roundtrip() {
    let mut prefs: prefs::Prefs = serde_json::from_str("{}").unwrap();
    assert_eq!(prefs.background, prefs::Background::Checkerboard);
    for (value, _) in prefs::Background::OPTIONS {
        prefs.background = value;
        let restored: prefs::Prefs =
            serde_json::from_slice(&serde_json::to_vec(&prefs).unwrap()).unwrap();
        assert_eq!(restored.background, value);
    }
}
#[test]
fn word_preview_matches_levels() {
    let f = Frame::new(3, 1, Pixels::Word(vec![1000, 1510, 2020])).unwrap();
    let v = View {
        range: [1000., 2020.],
        ..Default::default()
    };
    let mut p = [0; 3];
    view::preview(&mut p, 3, 1, &f, &v, Default::default());
    assert_eq!(p, [0, 0x808080, 0xffffff]);
    assert_eq!(f.sample(1)[0], 1510.);
}
#[test]
fn float_nonfinite_and_constant() {
    let f = Frame::new(4, 1, Pixels::Float(vec![f32::NAN, -2., 4., f32::INFINITY])).unwrap();
    assert_eq!(f.auto, [-2., 4.]);
    let f = Frame::new(2, 1, Pixels::Float(vec![0.; 2])).unwrap();
    assert_eq!(f.bounds, [0., 1.]);
}
#[test]
fn anchor_unchanged() {
    let mut v = View::default();
    v.pan = vec2(14., -20.);
    let p = vec2(-145., 34.);
    let q = (p - v.pan) / v.zoom;
    v.magnify(2., p);
    assert_eq!((p - v.pan) / v.zoom, q);
    v.fit();
    assert_eq!(v.pan, Vec2::ZERO);
}
#[test]
fn pages_roundtrip() {
    use tiff::encoder::{colortype::Gray16, TiffEncoder};
    let file = std::env::temp_dir().join(format!("iva-stack-{}.tif", std::process::id()));
    {
        let mut enc = TiffEncoder::new(std::fs::File::create_new(&file).unwrap()).unwrap();
        for i in 0..36 {
            enc.write_image::<Gray16>(2, 1, &[i, 65535 - i]).unwrap();
        }
    }
    let mut s = Stack::open(&file).unwrap();
    assert!(s.multiple());
    assert!(Stack::thumbnail(&file).unwrap().1);
    s.index().unwrap();
    assert_eq!(s.count, 36);
    for i in (0..36).chain([1, 35, 0]) {
        let f = s.get(i).unwrap();
        assert_eq!(f.sample(0)[0], i as f32);
        assert_eq!(f.sample(1)[0], 65535. - i as f32);
        assert!(Arc::ptr_eq(&f, &s.get(i).unwrap()));
    }
    assert!(s.get(36).is_err());
    drop(s);
    std::fs::remove_file(file).unwrap();
}
#[test]
fn reject_mismatched_plane() {
    assert!(Frame::new(3, 2, Pixels::Gray(vec![5; 3])).is_err());
}
#[test]
fn lut_handles_full_u16_domain() {
    let f = Frame::new(65536, 1, Pixels::Word((0..=u16::MAX).collect())).unwrap();
    let mut p = vec![0; 65536 * 3 * 3];
    view::preview(
        &mut p,
        65536 * 3,
        3,
        &f,
        &View {
            range: [0., 65535.],
            ..Default::default()
        },
        Default::default(),
    );
    for i in 0..=65535 {
        assert_eq!(p[3 * i + 1], ((i as f32 / 257.).round() as u32) * 0x010101);
    }
}
#[test]
fn rgb16_preserves_low_bits() {
    let f = Frame::new(1, 1, Pixels::Wide(vec![1024, 1025, 1026, 65535])).unwrap();
    let mut p = [0];
    view::preview(
        &mut p,
        1,
        1,
        &f,
        &View {
            range: [1024., 1026.],
            ..Default::default()
        },
        Default::default(),
    );
    assert_eq!(p, [0x0080ff]);
    assert_eq!(f.sample(0), [1024., 1025., 1026.]);
}

#[test]
fn filenames_sort_without_integer_overflow() {
    let mut files = [
        "z10.tif",
        "z00002.tif",
        "z2000000000000000000000000.tif",
        "Z2.TIF",
        "z11.tif",
    ];
    files.sort_by(|a, b| browser::natural(a, b));
    assert_eq!(
        files,
        [
            "Z2.TIF",
            "z00002.tif",
            "z10.tif",
            "z11.tif",
            "z2000000000000000000000000.tif"
        ]
    );
}
#[test]
fn orientation_tracks_source_pixel() {
    let f = Frame::new(3, 2, Pixels::Gray(vec![1, 2, 3, 4, 5, 6])).unwrap();
    let mut v = View::default();
    v.rotate(true);
    assert_eq!(v.dim(&f), vec2(2., 3.));
    assert_eq!(v.source(&f, vec2(0., 0.)), Some(3));
    assert_eq!(v.source(&f, vec2(1., 2.)), Some(2));
    v.flip[0] = true;
    assert_eq!(v.source(&f, vec2(0., 0.)), Some(0));
    for _ in 0..4 {
        let d = v.dim(&f);
        let mut idx = vec![];
        for y in 0..d.y as usize {
            for x in 0..d.x as usize {
                idx.push(v.source(&f, vec2(x as f32, y as f32)).unwrap())
            }
        }
        idx.sort();
        assert_eq!(idx, vec![0, 1, 2, 3, 4, 5]);
        v.rotate(false);
    }
}
#[test]
fn settings_roundtrip_and_defaults() {
    let mut p: prefs::Prefs =
        serde_json::from_str(r#"{"filters":[4,2],"remember":false}"#).unwrap();
    assert!(!p.remember);
    assert_eq!(p.theme, prefs::Theme::Dark);
    assert_eq!(p.cache, 96);
    p.favorites = Some(vec![("Test".to_owned(), PathBuf::from("sample"))]);
    let saved = serde_json::to_vec(&p).unwrap();
    let q: prefs::Prefs = serde_json::from_slice(&saved).unwrap();
    assert_eq!(q.filters, [4, 2]);
    assert_eq!(q.favorites, p.favorites);
}
#[test]
fn exact_pixels_bypass_resampling() {
    let v = View {
        filter: 3,
        ..Default::default()
    };
    let f = Frame::new(2, 1, Pixels::Gray(vec![0, 255])).unwrap();
    assert_eq!(v.params(&f, vec2(2., 1.))[3], 0.);
    assert_eq!(v.params(&f, vec2(4., 2.))[3], 3.);
}
#[test]
fn folder_scan_keeps_supported_files_and_children() {
    let base = std::env::temp_dir().join(format!("iva-folder-test-{}", std::process::id()));
    std::fs::create_dir(&base).unwrap();
    let child = base.join("하위 폴더");
    std::fs::create_dir(&child).unwrap();
    for s in [
        "a10.JPG", "a2.tiff", "data.csv", "data.txt", "A.nPz", "Z.HDF5",
    ] {
        std::fs::write(base.join(s), []).unwrap();
    }
    let (files, dirs) = browser::scan(&base).unwrap();
    assert_eq!(
        files,
        ["A.nPz", "a2.tiff", "a10.JPG", "data.csv", "Z.HDF5"].map(|s| base.join(s))
    );
    assert_eq!(dirs, [child.clone()]);
    for s in [
        "a10.JPG", "a2.tiff", "data.csv", "data.txt", "A.nPz", "Z.HDF5",
    ] {
        std::fs::remove_file(base.join(s)).unwrap();
    }
    std::fs::remove_dir(child).unwrap();
    std::fs::remove_dir(base).unwrap();
}

#[test]
fn context_menu_selects_both_resize_kernels() {
    use egui::{pos2, Event, PointerButton::*, Rect, Shape};
    let ctx = egui::Context::default();
    ctx.style_mut(|s| s.animation_time = 0.);
    let mut filters = [0; 2];
    let mut saves = 0;
    let mut draw = |p, button: Option<(egui::PointerButton, bool)>| {
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(800., 600.))),
            ..Default::default()
        };
        input.events.push(Event::PointerMoved(p));
        if let Some((button, pressed)) = button {
            input.events.push(Event::PointerButton {
                pos: p,
                button,
                pressed,
                modifiers: Default::default(),
            });
        }
        let out = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let r = ui.allocate_rect(ui.max_rect(), egui::Sense::click());
                r.context_menu(|ui| {
                    if actions::resize_menu(ui, &mut filters, 0.5) {
                        saves += 1
                    }
                });
            });
        });
        out.shapes
            .into_iter()
            .filter_map(|s| {
                if let Shape::Text(t) = s.shape {
                    Some((t.galley.text().to_owned(), t.pos + t.galley.size() * 0.5))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    for (column, kernel) in [(0, "Lanczos 3"), (1, "Bicubic")] {
        let origin = pos2(120., 140.);
        draw(origin, None);
        draw(origin, Some((Secondary, true)));
        draw(origin, Some((Secondary, false)));
        draw(origin, None);
        let rows = draw(origin, None);
        let menu = rows
            .iter()
            .find(|(s, _)| s.contains("Resize"))
            .expect("resize entry")
            .1;
        draw(menu, None);
        draw(menu, None);
        // Repaint while hovering. A stretching separator used to grow the popup
        // by the footer height every frame and eventually push choices away.
        for _ in 0..36 {
            let rows = draw(menu, None);
            if let Some((_, footer)) = rows.iter().find(|(text, _)| text.starts_with("Gold marks"))
            {
                assert!(
                    (footer.y - menu.y).abs() < 200.,
                    "oversized popup: {footer:?}"
                );
            }
        }
        let rows = draw(menu, None);
        assert!(rows.iter().any(|(s, _)| s.starts_with("Gold marks")));
        let mut choices: Vec<_> = rows
            .iter()
            .filter(|(s, _)| s == kernel)
            .map(|x| x.1)
            .collect();
        choices.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(choices.len(), 2, "{rows:?}");
        let click = choices[column];
        draw(click, None);
        draw(click, Some((Primary, true)));
        draw(click, Some((Primary, false)));
    }
    assert_eq!(filters, [4, 2]);
    assert_eq!(saves, 2);
}

#[test]
fn mappings_preserve_defaults_and_roundtrip() {
    use input::{Action, Click, WHEEL};
    let mut p: prefs::Prefs = serde_json::from_str(r#"{"filters":[3,1]}"#).unwrap();
    assert_eq!(p.input.pairs[WHEEL].resolve(1, 1), (Action::Zoom, 1));
    assert_eq!(p.input.pairs[WHEEL].resolve(-1, 5), (Action::Pages, -1));
    assert_eq!(p.input.pairs[2].resolve(1, 5), (Action::Files, 1));
    p.input.pairs[WHEEL].action = Action::Files;
    p.input.pairs[WHEEL].reverse = true;
    p.input.pairs[2].action = Action::Off;
    p.input.clicks[0] = Click::Inspector;
    let restored: prefs::Prefs = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert_eq!(restored.input, p.input);
    assert_eq!(
        restored.input.pairs[WHEEL].resolve(1, 5),
        (Action::Files, -1)
    );
    assert_eq!(restored.filters, [3, 1]);
}

#[test]
fn stack_actions_keep_file_and_frame_navigation_separate() {
    use input::{Action, Binding};
    let mut b = Binding {
        action: Action::StackOrFiles,
        reverse: false,
    };
    assert_eq!(b.resolve(1, 1), (Action::Files, 1));
    assert_eq!(b.resolve(1, 2), (Action::Pages, 1));
    b.reverse = true;
    assert_eq!(b.resolve(1, 17), (Action::Pages, -1));
    b.action = Action::Pages;
    assert_eq!(b.resolve(1, 1), (Action::Pages, -1));
    let old: prefs::Prefs = serde_json::from_str("{}").unwrap();
    assert!(!old.pin_stack);
}
#[test]
fn folder_selection_preserves_context_and_descendants() {
    let mut nav = browser::Browser::default();
    let root = std::env::current_dir().unwrap();
    let a = root.join("A");
    let b = root.join("B");
    let c = a.join("C");
    nav.children
        .insert(root.clone(), vec![a.clone(), b.clone()]);
    nav.children.insert(a.clone(), vec![c.clone()]);
    nav.select_path(&a);
    nav.build_rows();
    let visible = |n: &browser::Browser| {
        n.rows
            .iter()
            .map(|(_, p)| p.clone())
            .skip_while(|p| p != &root)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        visible(&nav),
        [root.clone(), a.clone(), c.clone(), b.clone()]
    );
    nav.select_path(&b);
    nav.build_rows();
    assert_eq!(
        visible(&nav),
        [root.clone(), a.clone(), c.clone(), b.clone()]
    );
    nav.select_path(&root);
    nav.build_rows();
    assert_eq!(
        visible(&nav),
        [root.clone(), a.clone(), c.clone(), b.clone()]
    );
    nav.expanded.remove(&a);
    nav.rows.clear();
    nav.build_rows();
    assert_eq!(visible(&nav), [root, a, b]);
}

#[test]
fn tree_label_and_expander_have_separate_click_targets() {
    let ctx = egui::Context::default();
    let mut nav = browser::Browser::default();
    let root = PathBuf::from(std::path::MAIN_SEPARATOR_STR);
    let child = root.join("folder");
    nav.select_path(&root);
    nav.children.insert(root.clone(), vec![child.clone()]);
    let mut click = |x: f32| {
        let pos = egui::pos2(x, 48.);
        let mut result = None;
        for pressed in [None, Some(true), Some(false)] {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(240., 350.),
                )),
                ..Default::default()
            };
            input.events.push(egui::Event::PointerMoved(pos));
            if let Some(pressed) = pressed {
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(action) = App::tree_rows(&mut nav, ui, 290.) {
                        result = Some(action)
                    }
                });
            });
        }
        result
    };
    assert_eq!(click(100.), Some((child.clone(), true)));
    assert_eq!(click(32.), Some((child, false)));
}
#[test]
fn probe_roundtrip_at_all_orientations() {
    let f = Frame::new(9, 5, Pixels::Gray(vec![0; 45])).unwrap();
    let size = vec2(790., 531.);
    for turns in 0..4 {
        for flip in [[true, false], [false, true], [true, true], [false, false]] {
            for aspect in [1., 20., 0.05] {
                let v = View {
                    aspect,
                    turns,
                    flip,
                    zoom: 2.3,
                    pan: vec2(-39., 25.),
                    ..Default::default()
                };
                for i in 0..45 {
                    let q = v.image_point(&f, size, v.pixel_center(&f, i, size));
                    assert_eq!(v.source(&f, q), Some(i));
                }
            }
        }
    }
}

#[test]
fn follow_system_tracks_live_changes_and_fixed_modes_ignore_them() {
    use prefs::Theme;
    let mut pref = prefs::Prefs::default();
    pref.theme = Theme::System;
    let restored: prefs::Prefs =
        serde_json::from_slice(&serde_json::to_vec(&pref).unwrap()).unwrap();
    assert_eq!(restored.theme, Theme::System);
    let ctx = egui::Context::default();
    let frame = |theme| {
        let _ = ctx.run(
            egui::RawInput {
                system_theme: Some(theme),
                ..Default::default()
            },
            |_| {},
        );
        ctx.theme()
    };
    restored.theme.apply(&ctx);
    assert_eq!(frame(egui::Theme::Light), egui::Theme::Light);
    assert_eq!(frame(egui::Theme::Dark), egui::Theme::Dark);
    Theme::Dark.apply(&ctx);
    assert_eq!(frame(egui::Theme::Light), egui::Theme::Dark);
    Theme::Light.apply(&ctx);
    assert_eq!(frame(egui::Theme::Dark), egui::Theme::Light);
}

#[test]
fn tree_width_and_horizontal_scroll() {
    let mut pref = prefs::Prefs::default();
    pref.tree_width = 420.;
    let restored: prefs::Prefs =
        serde_json::from_slice(&serde_json::to_vec(&pref).unwrap()).unwrap();
    assert_eq!(restored.folder_width(800.), 420.);
    assert!(restored.folder_width(350.) < 350.);
    let ctx = egui::Context::default();
    let mut nav = browser::Browser::default();
    let root = PathBuf::from(std::path::MAIN_SEPARATOR_STR);
    nav.select_path(&root);
    nav.children
        .insert(root.clone(), vec![root.join("long-folder-name-".repeat(8))]);
    let mut offset = 0.;
    for i in 0..6 {
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(240., 350.),
            )),
            ..Default::default()
        };
        input
            .events
            .push(egui::Event::PointerMoved(egui::pos2(120., 60.)));
        if i == 3 {
            input.events.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(-40., 0.),
                modifiers: Default::default(),
            });
        }
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                App::tree_rows(&mut nav, ui, 290.);
                let id = ui.make_persistent_id(egui::Id::new("folder-tree"));
                offset = egui::scroll_area::State::load(ctx, id).unwrap().offset.x;
                assert!(ui.min_rect().width() <= 240.);
            });
        });
    }
    assert!(offset > 0.);
}

#[test]
fn mat_view_buttons_do_not_change_component() {
    let ctx = egui::Context::default();
    let mut m = workspace::Workspace::new(Arc::new(mat::Document::default()), 0);
    m.adapt_view((2, 79), Default::default());
    assert!(m.matrix);
    m.adapt_view((256, 256), Default::default());
    assert!(!m.matrix);
    let mut component = mat::Component::Phase;
    for (x, expected, plot) in [
        (36., false, None),
        (98., true, None),
        (158., false, Some(false)),
        (218., false, Some(true)),
        (36., false, None),
    ] {
        for down in [None, Some(true), Some(false)] {
            let pos = egui::pos2(x, 24.);
            let mut input = egui::RawInput::default();
            input.events.push(egui::Event::PointerMoved(pos));
            if let Some(pressed) = down {
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    workspace::view_picker(ui, &mut m, 240.);
                    workspace::component_picker(ui, &mut component);
                });
            });
        }
        assert_eq!(expected, m.matrix);
        assert_eq!(plot, m.plot.as_ref().map(|p| p.scatter));
        m.toggle();
        m.adapt_view((79, 2), Default::default());
        assert_eq!(expected, m.matrix);
        m.toggle();
        m.adapt_view((256, 256), Default::default());
        assert_eq!(expected, m.matrix);
        assert_eq!(plot, m.plot.as_ref().map(|p| p.scatter));
        assert_eq!(component, mat::Component::Phase);
    }
}

#[test]
fn clipboard_omits_viewer_backdrop() {
    let ctx = egui::Context::default();
    let frame = Frame::new(2, 1, Pixels::Color(vec![200, 30, 50, 0, 255, 0, 0, 128])).unwrap();
    let output = ctx.run(Default::default(), |ctx| {
        assert!(View::default().copy_image(&frame, ctx));
    });
    assert!(output.platform_output.commands.iter().any(|command|matches!(command,
        egui::OutputCommand::CopyImage(image) if image.pixels[0].a()==0 && image.pixels[1].a()==128)));
}

#[test]
fn mat_auto_view_preferences() {
    let mut p: prefs::Prefs = serde_json::from_str("{}").unwrap();
    assert!(p.array_view.automatic);
    assert_eq!(p.array_view.threshold, 8);
    assert!(p.array_view.matrix((8, 79)));
    assert!(p.array_view.matrix((79, 8)));
    assert!(!p.array_view.matrix((9, 9)));
    p.array_view.threshold = 2;
    assert!(!p.array_view.matrix((79, 3)));
    assert!(p.array_view.matrix((2, 79)));
    p.array_view.automatic = false;
    assert!(!p.array_view.matrix((1, 79)));
    p.array_view.default_matrix = true;
    assert!(p.array_view.matrix((256, 256)));
    let q: prefs::Prefs = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert_eq!(q.array_view, p.array_view);
    let mut m = workspace::Workspace::new(Arc::new(mat::Document::default()), 0);
    m.select_view(false);
    m.adapt_view((10, 10), q.array_view);
    assert!(!m.matrix);
    m.refresh_view(q.array_view, true);
    m.adapt_view((10, 10), q.array_view);
    assert!(m.matrix);
}

#[test]
fn orbit_rgb_depth_and_time_match_source_samples() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/orbit-rgb.ome.tif");
    let mut stack = Stack::open(&path).unwrap();
    assert_eq!(stack.spacing, [Some(0.25), Some(0.25), Some(5.)]);
    let axes = stack.layout.clone().unwrap();
    assert_eq!((axes.z, axes.c, axes.t, stack.count), (7, 1, 6, 42));
    // Reference samples are read independently from the TZYXS array with tifffile.
    for (z, t, x, y, expected) in [
        (0, 0, 196, 257, [61513., 2747., 17057.]),
        (1, 0, 115, 189, [64575., 13672., 4953.]),
        (0, 1, 102, 188, [62889., 15512., 2818.]),
        (6, 5, 81, 224, [61391., 5972., 3314.]),
    ] {
        let i = axes.index([z, 0, t]);
        assert_eq!(axes.coords(i), [z, 0, t]);
        let f = stack.get(i).unwrap();
        assert_eq!((f.w, f.h), (320, 320));
        assert_eq!(f.label(), "RGB 16");
        assert_eq!(f.sample(y * 320 + x), expected);
        for plane in data::reslice::Plane::ALL {
            let [u, v, s] = plane.axes();
            let dims = [320, 320, 7];
            let p = [x, y, z];
            let section = stack
                .section(plane, t * dims[s] + p[s], None, || false)
                .unwrap();
            assert_eq!(section.label(), "RGB 16");
            assert_eq!((section.w, section.h), (dims[u] as u32, dims[v] as u32));
            assert_eq!(
                section.sample(p[v] * dims[u] + p[u]),
                expected,
                "{plane:?} t={t}"
            );
        }
    }
}

#[test]
fn rgb_balance_preserves_raw_and_alpha() {
    let f = Frame::new(1, 1, Pixels::Color(vec![100, 150, 190, 128])).unwrap();
    let v = View {
        rgb: [2., 0.5, 0.],
        ..Default::default()
    };
    let (c, a) = v.display_pixel(&f, Vec2::ZERO);
    assert_eq!(c.map(|x| (x * 255.).round() as u8), [200, 75, 0]);
    assert_eq!((a * 255.).round() as u8, 128);
    assert_eq!(f.sample(0), [100., 150., 190.]);
    let gray = Frame::new(1, 1, Pixels::Gray(vec![100])).unwrap();
    assert_eq!(
        v.display_pixel(&gray, Vec2::ZERO).0,
        View::default().display_pixel(&gray, Vec2::ZERO).0
    );
}

#[test]
fn native_pixels_and_probe_match_fractional_ui_scaling() {
    let frame = Frame::new(256, 128, Pixels::Color(vec![0; 256 * 128 * 4])).unwrap();
    let mut view = View::default();
    view.actual_pixels();
    for dpi in [1., 1.25, 1.5, 1.75, 2., 2.5, 3.] {
        let size = vec2(800., 600.) * dpi;
        let p = view.params(&frame, size);
        assert!((p[2] - 1.).abs() < 1e-5);
        let pointer = (size * 0.5 + vec2(5.5, -7.5)) / dpi;
        let point = view.image_point(&frame, size, pointer * dpi);
        assert_eq!(view.source(&frame, point), Some(56 * 256 + 133));
    }
    let params = view.params(&frame, vec2(1365., 767.));
    assert_eq!((params[0].fract(), params[1].fract()), (0., 0.));
    view.fit();
    assert_eq!(view.scale(&frame, vec2(512., 256.)), 2.);
}

#[test]
fn mac_control_click_survives_early_modifier_release() {
    use egui::{Event, Modifiers, PointerButton::*};
    let click = |pressed, modifiers| Event::PointerButton {
        pos: egui::Pos2::ZERO,
        button: Primary,
        pressed,
        modifiers,
    };
    let mut active = false;
    for (pressed, mods, expected) in [
        (true, Modifiers::CTRL, Secondary),
        (false, Modifiers::NONE, Secondary),
        (true, Modifiers::NONE, Primary),
        (false, Modifiers::CTRL, Primary),
    ] {
        let mut events = [click(pressed, mods)];
        input::control_click(&mut events, &mut active);
        assert!(matches!(events[0],Event::PointerButton {button,..} if button==expected));
    }
    assert!(!active);
}
